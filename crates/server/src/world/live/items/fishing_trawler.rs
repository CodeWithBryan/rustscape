//! Fishing Trawler in the live world (`world::fishing_trawler`, corpus
//! `fixtures/fishing-trawler`): FishingTrawlerActivity's waiting pulse and
//! MapArea, the sessions on a copy of region 8011 (7755 once sunk) with
//! their shared MapArea zone, Murphy and the gulls, the eight listeners of
//! FishingTrawlerInteractionHandler with their pulses, NetLootDialogue and
//! NetRepairDialogue, and the "ft-logout" listener.
//!
//! The world pulses (the waiting pulse, TrawlerPulse, SwapBoatPulse) run on
//! `GameWorld.Pulser`; the listeners' pulses on the player's pulse manager
//! (`run_content_pulse`). A player's `ft-session` attribute holds the
//! session object in the original; here it is the session's index, kept by
//! node beside the attributes ([`TrawlerWorld::sessions`]), as the
//! attribute map holds no live objects. `/save:ft-rolls` and the three
//! stats counters are saved attributes.
//!
//! Joined: the dialogue interpreter, the interface manager (overlay 366,
//! component 368, interface configs, strings), varp 391, the dynamic region
//! copy (`DynamicRegion.create`), runtime NPCs (`new NPC(id)`, `init`,
//! `clear`, the force chat mask, the walking queue), SceneryBuilder.replace,
//! the inventory and bank, the action locks, appearance render animations
//! and RandomFunction / Kotlin `Random.Default` (the world thread's
//! ThreadLocalRandom). The binding has no JVM corpus of its own.
use super::{
    super::{P, host::Live},
    Ctx, Node,
    everyday::Everyday,
};
use crate::{
    definitions::item::Shared,
    pulses,
    world::{
        action_locks,
        animation::Animation,
        component_objects::NativeObject,
        dialogue::{self as d, Arg, Entity, FacialExpression, Lines, Plugin, PluginBody},
        doors::Location,
        dynamic_region,
        fishing_trawler::{
            self as ft, Dialogue, Error, Host, Kind, Listener, Loc, Obj, PlayerPulse, Region,
            Result, Target, Trawler, WorldPulse,
        },
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::Container as Held,
        player_walk::NodeHandle,
        region,
        scenery::{self as builder, ReplaceMode},
        zones::{self, Borders, Restriction, Zone},
    },
};
use std::{collections::HashMap, sync::Mutex};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// A FishingTrawlerInteractionHandler lambda.
pub struct Lambda(pub Listener);
impl NativeObject for Lambda {}

/// The trawler's state in the live world.
#[derive(Default)]
pub struct TrawlerWorld {
    /// The file-level fields of FishingTrawlerActivity.kt and the sessions;
    /// `None` until the class is loaded (the scan names it).
    pub state: Option<Trawler<usize, usize>>,
    /// `ActivityManager.getActivity("fishing trawler")` answers it.
    pub activity: bool,
    /// The MapArea zone `FishingTrawlerSessionMapArea` (one for every
    /// session, `MapArea.zoneMaps`).
    pub session_zone: Option<Zone<Live>>,
    /// The copied regions by id.
    pub regions: HashMap<i32, region::Handle>,
    /// Each player's `ft-session`, by node.
    pub sessions: HashMap<usize, usize>,
    /// The players whose "ft-logout" listener is registered.
    pub logout: Vec<usize>,
    /// The submitted world pulses.
    pub world_pulses: Vec<(pulses::Handle, WorldPulse)>,
    /// The running player pulses with their player.
    pub player_pulses: Vec<(pulses::Handle, usize, PlayerPulse)>,
}

/// `fishing_trawler::Host` over the live world.
struct Trawl<'a> {
    live: &'a mut Live,
}

impl Trawl<'_> {
    fn p(&mut self, node: &usize) -> Result<P> {
        self.live
            .inner
            .state
            .retain_node(*node)
            .map(P)
            .map_err(fail)
    }
    fn world(&mut self) -> &mut TrawlerWorld {
        &mut self.live.round.trawler
    }
    fn ui(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut super::super::inner::Inner,
            &crate::world::interfaces::Manager,
        ) -> crate::world::interfaces::Result<()>,
    ) -> Result<()> {
        let manager = self.live.inner.canonical(p).player.manager();
        self.live.inner.current = Some(p.clone());
        let done = f(&mut self.live.inner, &manager);
        self.live.inner.drain(p);
        done.map_err(fail)
    }
    fn attributes(&mut self, p: &usize) -> Result<crate::player::owned::Attributes> {
        let p = self.p(p)?;
        Ok(self.live.inner.canonical(&p).player.attributes())
    }
    fn npc_fields(&self, n: &usize) -> Result<crate::world::npc::State> {
        self.live
            .inner
            .npcs
            .rows
            .get(n)
            .map(|row| row.brain.clone())
            .ok_or(Error::Null)
    }
    fn imp(&mut self) -> super::implings::Imp<'_> {
        super::implings::Imp { live: self.live }
    }
    fn session_zone(&mut self) -> Result<Zone<Live>> {
        // `zoneMaps["FishingTrawlerSessionMapArea"]!!`.
        self.world().session_zone.clone().ok_or(Error::Null)
    }
    fn scenery(&mut self, o: Obj) -> Result<crate::world::doors::Handle> {
        let [x, y, z] = o.at;
        let walk = &mut self.live.walk;
        // new Scenery(id, location, rotation): type 10.
        crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            o.id,
            Location::new(x, y, z),
            10,
            o.rot,
            false,
        )
        .map_err(fail)
    }
}

/// `DynamicRegion.create`'s services for a trawler copy: the templates
/// (8011, 7755) hold no NPC and no player stands on a new copy.
#[derive(Default)]
struct TrawlerBuild {
    log: Vec<String>,
}
impl<A: crate::world::scene::Assets> dynamic_region::Build<A> for TrawlerBuild {
    fn update_scene_graph(
        &mut self,
        _: &mut crate::world::scene::Scene<A>,
        _: &NodeHandle,
    ) -> zones::Result<()> {
        Err(zones::Error::Binding(
            "a new trawler region holds no player".into(),
        ))
    }
    fn npc_location(
        &mut self,
        _: &mut crate::world::scene::Scene<A>,
        _: &NodeHandle,
    ) -> zones::Result<Location> {
        Err(zones::Error::Binding(
            "a trawler template holds no NPC".into(),
        ))
    }
    fn copy_npc(
        &mut self,
        _: &mut crate::world::scene::Scene<A>,
        _: &NodeHandle,
        _: Location,
    ) -> zones::Result<()> {
        Err(zones::Error::Binding(
            "a trawler template holds no NPC".into(),
        ))
    }
    fn log_error(
        &mut self,
        _: &mut crate::world::scene::Scene<A>,
        message: &str,
    ) -> zones::Result<()> {
        self.log.push(format!("DynamicRegion ERR {message}"));
        Ok(())
    }
}

fn lines(texts: &[&str]) -> Lines {
    Lines::new(texts.iter().map(|l| Some(d::text(l))).collect())
}

impl Host for Trawl<'_> {
    type P = usize;
    type N = usize;
    fn state(&mut self) -> &mut Trawler<usize, usize> {
        let ticks = self.live.inner.ticks;
        let wait = if self.live.inner.settings.dev_mode {
            ft::WAIT_TIME_DEV
        } else {
            ft::WAIT_TIME
        };
        self.live
            .round
            .trawler
            .state
            .get_or_insert_with(|| Trawler::new(ticks, wait))
    }
    fn ticks(&mut self) -> i32 {
        self.live.inner.ticks
    }
    fn dev_mode(&mut self) -> bool {
        self.live.inner.settings.dev_mode
    }
    fn submit(&mut self, pulse: WorldPulse) -> Result<()> {
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            None,
            pulses::Class::Other,
            pulse.class().into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.world().world_pulses.push((handle, pulse));
        Ok(())
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(p)?;
        self.live.inner.message(&p, text).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn dialogue(&mut self, p: &usize, texts: &[&str]) -> Result<()> {
        let p = self.p(p)?;
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_dialogue(self.live, Some(&lines(texts)));
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn options(&mut self, p: &usize, title: &str, options: &[&str]) -> Result<()> {
        let p = self.p(p)?;
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_options(self.live, Some(d::text(title)), &lines(options));
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn guilty_dialogue(&mut self, p: &usize, texts: &[&str]) -> Result<()> {
        let p = self.p(p)?;
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_dialogues_for(
            self.live,
            Some(&Entity::Player(p.0.clone())),
            FacialExpression::Guilty.animation_id(),
            &lines(texts),
        );
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn open_dialogue(&mut self, p: &usize, key: i32) -> Result<bool> {
        let p = self.p(p)?;
        let interpreter = self.live.interpreter_of(&p);
        let opened = interpreter.open(self.live, key, &[]);
        self.live.drain_all();
        opened.map_err(fail)
    }
    fn end_dialogue(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        let interpreter = self.live.interpreter_of(&p);
        let closed = interpreter.close(self.live);
        self.live.inner.drain(&p);
        closed.map(|_| ()).map_err(fail)
    }
    fn dynamic_region(&mut self, id: i32) -> Result<Region> {
        let mut build = TrawlerBuild::default();
        let created = {
            let walk = &mut self.live.walk;
            let mut world = walk.scene.context(&mut walk.maps);
            dynamic_region::create(&mut world, &mut build, id)
        };
        for line in build.log {
            self.live.inner.log_line(line);
        }
        let handle = created.map_err(fail)?;
        let region_id = handle.read().id();
        let base = dynamic_region::base_location(&handle).coordinates();
        self.world().regions.insert(region_id, handle);
        Ok(Region {
            id: region_id,
            base,
        })
    }
    fn music(&mut self, region: &Region, music: i32) -> Result<()> {
        let handle = self
            .world()
            .regions
            .get(&region.id)
            .cloned()
            .ok_or(Error::Null)?;
        dynamic_region::set_music_id(&handle, music).map_err(fail)
    }
    fn open_overlay(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(p)?;
        self.ui(&p, |inner, m| {
            let c = inner.registry.component(id);
            crate::world::interfaces::open_overlay(inner, m, Some(c))
        })
    }
    fn open(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(p)?;
        self.ui(&p, |inner, m| {
            crate::world::interfaces::open_id(inner, m, id).map(|_| ())
        })
    }
    fn close_overlay(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        self.ui(&p, crate::world::interfaces::close_overlay)
    }
    fn teleport(&mut self, p: &usize, at: Loc) -> Result<()> {
        self.live
            .set_teleport_location_of(*p, at)
            .map_err(Error::Binding)
    }
    fn set_location(&mut self, p: &usize, [x, y, z]: Loc) -> Result<()> {
        let node = *p;
        let slot = self.live.inner.players.get_mut(&node).ok_or(Error::Null)?;
        super::super::walk::place(&self.live.inner.state, node, slot, &Location::new(x, y, z))
            .map_err(fail)
    }
    fn session_of(&mut self, p: &usize) -> Result<Option<usize>> {
        Ok(self.world().sessions.get(p).copied())
    }
    fn set_session(&mut self, p: &usize, session: usize) -> Result<()> {
        self.world().sessions.insert(*p, session);
        Ok(())
    }
    fn remove_session(&mut self, p: &usize) -> Result<()> {
        self.world().sessions.remove(p);
        Ok(())
    }
    fn rolls(&mut self, p: &usize) -> Result<i32> {
        self.attributes(p)?.integer("ft-rolls", 0).map_err(fail)
    }
    fn set_rolls(&mut self, p: &usize, rolls: i32) -> Result<()> {
        self.attributes(p)?.set_integer(ft::ROLLS_ATTRIBUTE, rolls);
        Ok(())
    }
    fn remove_rolls(&mut self, p: &usize, key: &str) -> Result<()> {
        self.attributes(p)?.remove(key);
        Ok(())
    }
    fn increment(&mut self, p: &usize, key: &str) -> Result<()> {
        // attributes.setAttribute(key, attributes.getAttribute(key, 0) + 1).
        let attributes = self.attributes(p)?;
        let read = key.strip_prefix("/save:").unwrap_or(key);
        let current = attributes.integer(read, 0).map_err(fail)?;
        attributes.set_integer(key, current.wrapping_add(1));
        Ok(())
    }
    fn logout_listener(&mut self, p: &usize, _: &str) -> Result<()> {
        let logout = &mut self.world().logout;
        if !logout.contains(p) {
            logout.push(*p);
        }
        Ok(())
    }
    fn clear_logout_listener(&mut self, p: &usize, _: &str) -> Result<()> {
        self.world().logout.retain(|n| n != p);
        Ok(())
    }
    fn lock_teleport(&mut self, p: &usize, ticks: i32) -> Result<()> {
        let p = self.p(p)?;
        let state = &mut self.live.inner.state;
        state
            .locks(&p.0)
            .map_err(fail)?
            .lock_kind(
                action_locks::Kind::Teleport,
                ticks,
                state,
                &mut action_locks::Clock,
            )
            .map_err(fail)
    }
    fn unlock_teleport(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .inner
            .state
            .locks(&p.0)
            .map_err(fail)?
            .unlock_kind(action_locks::Kind::Teleport)
            .map_err(fail)
    }
    fn lock_interactions(&mut self, p: &usize, ticks: i32) -> Result<()> {
        let p = self.p(p)?;
        let state = &mut self.live.inner.state;
        state
            .locks(&p.0)
            .map_err(fail)?
            .lock_kind(
                action_locks::Kind::Interaction,
                ticks,
                state,
                &mut action_locks::Clock,
            )
            .map_err(fail)
    }
    fn zone_register(&mut self, [x1, y1, x2, y2]: [i32; 4]) -> Result<()> {
        let zone = self.session_zone()?;
        zone.register(self.live, &Borders::new(x1, y1, x2, y2))
            .map_err(fail)
    }
    fn zone_unregister(&mut self, [x1, y1, x2, y2]: [i32; 4]) -> Result<()> {
        let zone = self.session_zone()?;
        zone.unregister(self.live, &Borders::new(x1, y1, x2, y2))
            .map_err(fail)
    }
    fn npc_new(&mut self, id: i32) -> Result<usize> {
        // `NPC(id)`: the constructor itself, no location yet.
        let npc = self.live.npc_new(id, None, None).map_err(fail)?;
        Ok(npc.node)
    }
    fn npc_walks(&mut self, n: &usize, walks: bool) -> Result<()> {
        self.npc_fields(n)?.fields.write().walks = walks;
        Ok(())
    }
    fn npc_path_bound(&mut self, n: &usize, bound: bool) -> Result<()> {
        self.npc_fields(n)?.fields.write().path_bound = bound;
        Ok(())
    }
    fn npc_location(&mut self, n: &usize, [x, y, z]: Loc) -> Result<()> {
        self.live
            .npc_set_location_field(*n, Some(Location::new(x, y, z)));
        Ok(())
    }
    fn npc_respawn(&mut self, n: &usize, respawn: bool) -> Result<()> {
        crate::world::hunter::implings::Host::set_respawn(&mut self.imp(), n, respawn).map_err(fail)
    }
    fn npc_walk_radius(&mut self, n: &usize, radius: i32) -> Result<()> {
        self.npc_fields(n)?.fields.write().radius = radius;
        Ok(())
    }
    fn npc_init(&mut self, n: &usize) -> Result<()> {
        self.live.npc_init(*n).map_err(fail)
    }
    fn npc_clear(&mut self, n: &usize) -> Result<()> {
        let handle = self.p(n)?;
        self.live.npc_clear(&handle.0).map_err(fail)
    }
    fn npc_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        crate::world::hunter::implings::Host::send_chat(&mut self.imp(), n, text).map_err(fail)
    }
    fn npc_walk_reset(&mut self, n: &usize) -> Result<()> {
        let node = *n;
        self.live
            .with_walk(|world| crate::world::movement::Context::walk_reset(world, None, node, None))
            .map_err(fail)
    }
    fn npc_add_path(&mut self, n: &usize, x: i32, y: i32, run: bool) -> Result<()> {
        // `addPath(x, y, runDisabled)`.
        let node = *n;
        self.live
            .with_walk(|world| world.queue_add_run(node, x, y, run))
            .map_err(fail)
    }
    fn replace(&mut self, remove: Obj, construct: Obj) -> Result<bool> {
        let remove = self.scenery(remove)?;
        let construct = self.scenery(construct)?;
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(&remove),
            Some(&construct),
            ReplaceMode::default(),
        )
        .map_err(fail)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        // RandomFunction.random(bound): 0 below 1.
        if bound <= 0 {
            return Ok(0);
        }
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or(Error::Null)
    }
    fn random_double(&mut self, a: f64, b: f64) -> Result<f64> {
        let v = self.live.inner.generators.shared_next_double();
        let (min, max) = (a.min(b), a.max(b));
        Ok(min + (max - min) * v)
    }
    fn roll_table(&mut self, table: &[(i32, i32)]) -> Result<i32> {
        use crate::world::drop_tables::shared::{WeightedChanceItem, roll_weighted_chance_table};
        // `listOf(*lootTable)`: a fresh list, shuffled by the roll.
        let mut rows: Vec<WeightedChanceItem> = table
            .iter()
            .map(|&(id, weight)| WeightedChanceItem {
                id,
                minimum_amount: 1,
                maximum_amount: 1,
                weight,
            })
            .collect();
        roll_weighted_chance_table(&mut self.live.inner.generators, &mut rows)
            .map(|item| item.id)
            .ok_or(Error::Null)
    }
    fn kotlin_int(&mut self, bound: i32) -> Result<i32> {
        // Kotlin's Random.Default: the world thread's ThreadLocalRandom.
        self.live
            .inner
            .generators
            .thread_local_next_int(bound)
            .ok_or(Error::NoSuchElement)
    }
    fn kotlin_bool(&mut self) -> Result<bool> {
        Ok(self.live.inner.generators.thread_local_next_boolean())
    }
    fn inventory_remove(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let player = self.p(p)?;
        let node = Node::Player(player.0.clone());
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(&player);
        removed.map_err(fail)
    }
    fn inventory_add(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let player = self.p(p)?;
        let node = Node::Player(player.0.clone());
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, amount);
        self.live.inner.drain(&player);
        added.map_err(fail)
    }
    fn lock(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock_forever(state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn unlock(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        self.live.inner.state.locks(&p.0).map_err(fail)?.unlock();
        Ok(())
    }
    fn run_pulse(&mut self, p: &usize, pulse: PlayerPulse) -> Result<()> {
        let player = self.p(p)?;
        self.live
            .round
            .trawler
            .player_pulses
            .retain(|(handle, ..)| handle.read().running);
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            pulse.class().into(),
        ));
        let submitted = self
            .live
            .run_content_pulse(&player, handle.clone(), |_| true)
            .map_err(Error::Binding)?;
        if submitted {
            self.live.walk.stopping_pulses.push(handle.clone());
            self.world().player_pulses.push((handle, *p, pulse));
        }
        Ok(())
    }
    fn animate(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .entity_visualize(&p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn set_animations(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(p)?;
        super::super::appearance::set_render(&self.live.inner, &p, id).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn default_animations(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .appearance()
            .set_default_animations();
        Ok(())
    }
    fn sync(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        super::super::appearance::sync(&self.live.inner, &p).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn fishing_level(&mut self, p: &usize) -> Result<i32> {
        let p = self.p(p)?;
        crate::world::combat_swing::Host::level(self.live, &p, 10).map_err(fail)
    }
    fn add_xp(&mut self, p: &usize, skill: i32, xp: f64) -> Result<()> {
        let p = self.p(p)?;
        let added =
            crate::world::combat_pulse::Host::add_experience(self.live, &p, skill, xp, false);
        self.live.inner.drain(&p);
        added.map_err(fail)
    }
    fn interface_config(&mut self, p: &usize, iface: i32, child: i32, hidden: bool) -> Result<()> {
        let p = self.p(p)?;
        let counter = self
            .live
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let frame = rs09_protocol::game::updates::interface_hidden(
            hidden,
            counter,
            iface.wrapping_shl(16) | child,
        );
        self.live.inner.queue_native(&p, frame);
        Ok(())
    }
    fn string(&mut self, p: &usize, text: &str, iface: i32, child: i32) -> Result<()> {
        let p = self.p(p)?;
        self.live.inner.text(&p, text, iface, child).map_err(fail)
    }
    fn varp(&mut self, p: &usize, index: i32, value: i32, save: bool) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varp(ctx, Some(owner), index, value, save)
            })
            .map_err(fail)
    }
    fn add_to_bank(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        // addItem(player, id, amount, Container.BANK): `player.bank.add(Item(id, amount))`.
        let player = self.p(p)?;
        let node = Node::Player(player.0.clone());
        let item = Everyday(Ctx(self.live)).native(id, amount);
        let added = Ctx(self.live).with_container(&node, Held::Bank, |c, defs, ctx| {
            c.add(Some(&item), true, -1, defs, ctx)
        });
        self.live.inner.drain(&player);
        added.map_err(fail)
    }
    fn add_item_or_drop(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        let player = self.p(p)?;
        let node = Node::Player(player.0.clone());
        let added = crate::world::global_items2::Host::add_item_or_drop(
            &mut Everyday(Ctx(self.live)),
            &node,
            id,
            amount,
        );
        self.live.inner.drain(&player);
        added.map_err(fail)
    }
    fn ultimate(&mut self, p: &usize) -> Result<bool> {
        let p = self.p(p)?;
        Ok(self.live.inner.canonical(&p).player.ironman().mode()
            == Some(crate::player::ironman::Mode::Ultimate))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        // Item.getName(): the definition's name.
        let name = self.live.inner.items.for_id(id).read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn player_z(&mut self, p: &usize) -> Result<i32> {
        self.live
            .inner
            .state
            .node_location(*p)
            .map_err(fail)?
            .map(|l| l.coordinates()[2])
            .ok_or(Error::Null)
    }
}

/// A MapArea zone of the class scan (`ClassScanner`'s anonymous MapZone):
/// neither class overrides `areaEnter`, `areaLeave` or `entityStep` beyond a
/// FINE log line, so the base MapZone's behaviour.
pub struct TrawlerArea;
impl zones::Behavior<Live> for TrawlerArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// NetLootDialogue (18237582) or NetRepairDialogue (18237583) with its
/// instance's fields.
struct TrawlerDialogue(Mutex<Dialogue>);
impl TrawlerDialogue {
    fn new(key: i32) -> Self {
        Self(Mutex::new(Dialogue::new(key)))
    }
    fn key(&self) -> d::Result<i32> {
        Ok(self.0.lock().map_err(|_| d::Error::Null)?.key)
    }
    fn run<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Trawl<'_>, usize, &mut Dialogue) -> Result<T>,
    ) -> d::Result<T> {
        let player = this.player().ok_or(d::Error::Null)?;
        let p = P(player);
        let mut dialogue = self.0.lock().map_err(|_| d::Error::Null)?.clone();
        let result = f(&mut Trawl { live: host }, p.node(), &mut dialogue);
        *self.0.lock().map_err(|_| d::Error::Null)? = dialogue;
        host.inner.drain(&p);
        result.map_err(|e| match e {
            Error::Null => d::Error::Null,
            other => d::Error::Binding(format!("{other:?}")),
        })
    }
}
impl PluginBody<Live> for TrawlerDialogue {
    fn class_name(&self) -> &str {
        match self.key() {
            Ok(ft::LOOT_DIALOGUE) => "NetLootDialogue",
            _ => "NetRepairDialogue",
        }
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![self.key()?])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, TrawlerDialogue::new(self.key()?)).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, _: &[Arg<Live>]) -> d::Result<bool> {
        self.run(host, this, |h, p, dialogue| {
            ft::dialogue_open(h, &p, dialogue)
        })
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        interface: i32,
        button: i32,
    ) -> d::Result<bool> {
        self.run(host, this, |h, p, dialogue| {
            ft::dialogue_handle(h, &p, dialogue, interface, button)
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// The trawler classes at start-up, each when the class scan names it:
    /// ClassScanner's MapArea zones of FishingTrawlerActivity (the waiting
    /// room's borders) and FishingTrawlerSession (no borders), the
    /// listeners of FishingTrawlerInteractionHandler, then
    /// `ActivityManager.register` of the activity (its `configure()` submits
    /// the waiting pulse) and the two dialogue plugins' `init()`.
    pub fn install_fishing_trawler(&mut self) -> std::result::Result<(), String> {
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        let initializable = crate::startup::scan::section("scan.initializable");
        fn error(class: &str) -> impl Fn(&dyn std::fmt::Debug) -> String + '_ {
            move |e| format!("{class}: {e:?}")
        }
        if interfaces.contains(&ft::ACTIVITY_CLASS) {
            // FishingTrawlerActivity's `init` runs the file's field
            // initialisers: `nextStart = GameWorld.ticks + WAIT_TIME`.
            Trawl { live: self }.state();
            let zone = Zone::new(
                Some(ft::ACTIVITY_ZONE),
                true,
                &[Restriction::RandomEvents, Restriction::Teleport],
                TrawlerArea,
            );
            let [x1, y1, x2, y2] = ft::WAITING_AREA;
            zone.register(self, &Borders::new(x1, y1, x2, y2))
                .map_err(|e| error(ft::ACTIVITY_CLASS)(&e))?;
            zone.set_uid(zones::string_hash(ft::ACTIVITY_ZONE));
        }
        if interfaces.contains(&ft::LISTENER_CLASS) {
            self.define_trawler_listeners()?;
        }
        if interfaces.contains(&ft::SESSION_CLASS) {
            let zone = Zone::new(
                Some(ft::SESSION_ZONE),
                true,
                &[
                    Restriction::Cannon,
                    Restriction::Fires,
                    Restriction::RandomEvents,
                    Restriction::Teleport,
                ],
                TrawlerArea,
            );
            zone.set_uid(zones::string_hash(ft::SESSION_ZONE));
            self.round.trawler.session_zone = Some(zone);
        }
        if initializable.contains(&ft::ACTIVITY_CLASS) {
            self.round.trawler.activity = true;
            ft::configure(&mut Trawl { live: self }).map_err(|e| error(ft::ACTIVITY_CLASS)(&e))?;
        }
        let registry = self.round.talk.registry.clone();
        for (class, key) in [
            (ft::LOOT_CLASS, ft::LOOT_DIALOGUE),
            (ft::REPAIR_CLASS, ft::REPAIR_DIALOGUE),
        ] {
            if initializable.contains(&class) {
                Plugin::prototype(TrawlerDialogue::new(key))
                    .init(self, &registry)
                    .map_err(|e| error(class)(&e))?;
            }
        }
        Ok(())
    }

    /// FishingTrawlerInteractionHandler.defineListeners: the eight `on`
    /// registrations in order.
    fn define_trawler_listeners(&mut self) -> std::result::Result<(), String> {
        let casing = super::super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        for (index, (listener, ids, kind, option)) in ft::LISTENERS.iter().enumerate() {
            let kind = match kind {
                Kind::Scenery => listeners::Kind::Scenery.ordinal(),
                Kind::Item => listeners::Kind::Item.ordinal(),
            };
            let lambda: &'static str = LAMBDAS[index];
            registry
                .add_ids(
                    &casing,
                    ids,
                    kind,
                    &[option.encode_utf16().collect()],
                    Function::new(FunctionKind::On, lambda, Lambda(*listener)),
                )
                .map_err(|e| format!("{}: {e:?}", ft::LISTENER_CLASS))?;
        }
        Ok(())
    }

    /// A FishingTrawlerInteractionHandler lambda.
    pub fn trawler_on(
        &mut self,
        listener: Listener,
        player: &Node,
        node: &Node,
    ) -> std::result::Result<bool, String> {
        let Node::Player(player) = player else {
            return Err("FishingTrawlerInteractionHandler: a node that is not a player".into());
        };
        if matches!(listener, Listener::Entrance) && !self.round.trawler.activity {
            // `ActivityManager.getActivity("fishing trawler") as
            // FishingTrawlerActivity`: null is not one.
            return Err(
                "FishingTrawlerInteractionHandler: no activity \"fishing trawler\" (NullPointerException)"
                    .into(),
            );
        }
        let target = match node {
            Node::Scenery(object) => {
                let o = object.read();
                Target::Scenery(Obj {
                    id: o.id,
                    at: o.location.coordinates(),
                    rot: o.rotation,
                })
            }
            Node::Item(item) => {
                let i = item.read();
                Target::Item {
                    id: i.id(),
                    amount: i.amount(),
                }
            }
            _ => {
                return Err(
                    "FishingTrawlerInteractionHandler: a node that is neither scenery nor an item"
                        .into(),
                );
            }
        };
        let p = P(player.clone());
        let result = ft::handle(&mut Trawl { live: self }, listener, &p.node(), target);
        self.inner.drain(&p);
        result.map_err(|e| format!("{}: {e:?}", ft::LISTENER_CLASS))
    }

    /// A trawler world pulse by identity: `Some` with whether the pulser
    /// drops it.
    pub fn trawler_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let pulses = &mut self.round.trawler.world_pulses;
        let at = pulses.iter().position(|(h, _)| h.same(pulse))?;
        let (handle, mut body) = pulses.remove(at);
        let class = body.class();
        let result = ft::world_pulse(&mut Trawl { live: self }, &mut body);
        self.drain_all();
        Some(match result {
            Ok(false) => {
                self.round.trawler.world_pulses.push((handle, body));
                Ok(false)
            }
            Ok(true) => Ok(true),
            Err(e) => Err(format!("{class}.pulse: {e:?}")),
        })
    }

    /// A listener's player pulse by identity.
    pub fn trawler_player_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let pulses = &mut self.round.trawler.player_pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut body) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(true));
        }
        let result = ft::player_pulse(&mut Trawl { live: self }, &owner, &mut body);
        self.drain_all();
        Some(match result {
            Ok(false) => {
                self.round.trawler.player_pulses.push((handle, owner, body));
                Ok(false)
            }
            Ok(true) => {
                pulses::stop_base(&handle);
                Ok(true)
            }
            Err(e) => {
                pulses::stop_base(&handle);
                Err(format!("{}.pulse: {e:?}", body.class()))
            }
        })
    }

    /// A listener's pulse stopped by its pulse manager: no `stop()`
    /// override.
    pub fn trawler_pulse_stopped(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<(), String>> {
        let pulses = &mut self.round.trawler.player_pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        pulses.remove(at);
        Some(Ok(()))
    }

    /// `TrawlerLoot.addLootAndMessage(player, level, rolls, skipJunk)`
    /// (MiscCommandSet's `::rolltrawlerloot`).
    pub fn trawler_loot(
        &mut self,
        p: &P,
        level: i32,
        rolls: i32,
        skip_junk: bool,
    ) -> std::result::Result<(), String> {
        let result = ft::add_loot_and_message(
            &mut Trawl { live: self },
            &p.node(),
            level,
            rolls,
            skip_junk,
        );
        self.inner.drain(p);
        result.map_err(|e| format!("TrawlerLoot.addLootAndMessage: {e:?}"))
    }

    /// A player left the world: a waiting passenger leaves the boat's list.
    /// The original keeps the logged-out Player in `waitingPlayers` (the
    /// waiting area has no leave handling) and starts a session with it; the
    /// live world has no player object without its slot, so the passenger
    /// goes with the slot (a deviation, scoped to logout while waiting).
    pub fn trawler_forget(&mut self, node: usize) {
        if let Some(state) = self.round.trawler.state.as_mut() {
            state.waiting.retain(|p| *p != node);
        }
    }

    /// The player's "ft-logout" listener, if registered.
    pub fn trawler_logout_listener(&mut self, p: &P) -> std::result::Result<(), String> {
        let node = p.node();
        let world = &mut self.round.trawler;
        let Some(at) = world.logout.iter().position(|n| *n == node) else {
            return Ok(());
        };
        world.logout.remove(at);
        let result = ft::logout(&mut Trawl { live: self }, &node);
        self.round.trawler.sessions.remove(&node);
        result.map_err(|e| format!("ft-logout: {e:?}"))
    }
}

/// The listeners' lambda classes, in registration order.
const LAMBDAS: [&str; 8] = [
    "content.minigame.fishingtrawler.FishingTrawlerInteractionHandler$defineListeners$1",
    "content.minigame.fishingtrawler.FishingTrawlerInteractionHandler$defineListeners$2",
    "content.minigame.fishingtrawler.FishingTrawlerInteractionHandler$defineListeners$3",
    "content.minigame.fishingtrawler.FishingTrawlerInteractionHandler$defineListeners$4",
    "content.minigame.fishingtrawler.FishingTrawlerInteractionHandler$defineListeners$5",
    "content.minigame.fishingtrawler.FishingTrawlerInteractionHandler$defineListeners$6",
    "content.minigame.fishingtrawler.FishingTrawlerInteractionHandler$defineListeners$7",
    "content.minigame.fishingtrawler.FishingTrawlerInteractionHandler$defineListeners$8",
];
