//! Hunter's trap framework in the live world (`world::hunter`, corpus
//! `fixtures/hunter`): HunterPlugin's option handlers on the trap items
//! ("lay", "activate") and trap scenery ("check", "retrieve", "dismantle",
//! "deactivate", "investigate", "set-trap"), HunterManager as the login and
//! logout listener with its tick hook, TrapCreatePulse and
//! TrapDismantlePulse as content pulses of the player's pulse manager, the
//! catch pulse on the world's content tick, and HunterNPC's overrides
//! (`updateLocation`, `getMovementDestination`, `handleDrops`) for the NPC
//! ids `Traps` lists.
//!
//! Deviations, by name (docs/hunter.md): the tick hook's
//! `HunterManager.process` runs right after the player's walking call
//! rather than inside it; the catch pulses run with the content tick
//! listeners, after the world pulse runner; positioned trap sounds are sent
//! as plain synth sounds; HunterPlugin.getDestination from the trap's own
//! tile (one step the player's way) answers the default destination.
//! HuntingItemUseWithHandler (bait or a lit torch used on a set trap) is a
//! use-with handler keyed by the set traps' ids. A ground trap's "lay" comes
//! from the ground items' option dispatch (`hunter_ground_option`).
//! HunterNetPlugin ("catch" on the butterflies and implings, a content NPC
//! handler) runs BNetPulse as a content pulse; HunterItemPlugin ("release",
//! a global item option, and "loot" on the butterfly and impling jars) is an
//! item option handler; ImplingJarListener's "loot" is an InteractionListener
//! on the impling jars (it comes before HunterItemPlugin's "loot").
//! The Puro Puro zone (PuroPuroPlugin) is `items::puro`.
use super::{
    super::{ground_items::World, host::Live},
    Ctx, Node, P,
};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    inventory::item::Item,
    player::attributes::AttributeValue,
    pulses,
    world::{
        animation::{Animation, Graphics, Priority},
        combat_pulse as cp, combat_swing,
        doors::{Handle as Scenery, Location},
        ground_item::{self as ground, Handle as Ground},
        ground_manager as manager,
        hunter::{
            self as hunter, Error, Host, Hunting, Loc, Placement, Result, Target, Trap, Who,
            bnet::{self, BNetPulse},
        },
        packet_handlers::{
            Container as Held,
            use_with::{Event as UseEvent, HandlerData, OBJECT_TYPE},
        },
        scenery as builder,
    },
};
use rs09_protocol::game::updates;

/// The HunterPlugin object on the item and scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct HunterPlugin;
impl option_handler::NativeOptionHandler for HunterPlugin {}

/// HunterItemPlugin on the item definitions and as the global "release".
#[derive(Clone, Copy, Debug)]
pub struct HunterItemPlugin;
impl option_handler::NativeOptionHandler for HunterItemPlugin {}

/// ImplingJarListener's function in the InteractionListeners registry.
pub struct ImplingJarListener;
impl crate::world::component_objects::NativeObject for ImplingJarListener {}

/// `HuntingItemUseWithHandler`'s id among this world's use-with handlers.
pub const USE_HANDLER: usize = 26;

/// Hunter's state in this world.
#[derive(Default)]
pub struct HunterState {
    pub installed: bool,
    pub dev: bool,
    pub hunting: Hunting<usize, Scenery>,
    /// The running trap pulses with their player.
    pub pulses: Vec<(pulses::Handle, usize, hunter::SkillPulse<Scenery, Ground>)>,
    /// The running BNetPulses with their player.
    pub nets: Vec<(pulses::Handle, usize, BNetPulse<usize>)>,
    /// NPC Integer attributes BNetPulse reads and writes ("dead", "looting").
    pub npc_attributes: std::collections::HashMap<(usize, String), i32>,
    /// The impling jars' tables (ImplingLoot), made at install.
    pub jar_tables: Vec<crate::world::drop_tables::WeightBasedTable>,
    /// A table `excluding` made, for the roll that follows.
    pub excluded: Option<crate::world::drop_tables::WeightBasedTable>,
    /// The submitted catch pulses.
    pub catches: Vec<hunter::CatchPulse<usize, usize>>,
    /// NPC `hunter` attributes (the tick until which drops are withheld).
    pub npc_hunter: std::collections::HashMap<usize, i32>,
    /// What an NPC's movement destination reads of the trap owners, taken
    /// right before the NPC's tick (`Live::hunter_npc_snapshot`).
    pub owners: std::collections::HashMap<usize, Owner>,
    /// The pitfalls (`items::pitfall`).
    pub pitfall: super::pitfall::PitfallState,
    /// Kebbit tracking (`items::tracking`).
    pub tracking: super::tracking::TrackingState,
    /// Falconry (`items::falconry`).
    pub falconry: super::falconry::FalconryState,
    /// The impling classes (`items::implings`).
    pub implings: super::implings::ImplingState,
    /// Puro Puro (`items::puro`).
    pub puro: super::puro::PuroState,
}

/// A trap owner's static Hunter and Summoning levels and which of the
/// hunter gear it wears.
#[derive(Clone, Debug, Default)]
pub struct Owner {
    pub hunter: i32,
    pub summoning: i32,
    pub equipped: Vec<i32>,
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}
fn loc(l: &Location) -> Loc {
    l.coordinates()
}
fn location([x, y, z]: Loc) -> Location {
    Location::new(x, y, z)
}

/// `hunter::Host` over the live world.
pub struct Hunt<'a> {
    pub live: &'a mut Live,
}
impl Hunt<'_> {
    fn p(&mut self, node: usize) -> Result<P> {
        self.live.inner.state.retain_node(node).map(P).map_err(fail)
    }
    fn walk_step(&mut self, node: usize) -> Result<()> {
        // Entity.moveStep: west, south, east, north (the movement lock is
        // walk_path's own first check).
        let at = self
            .live
            .inner
            .state
            .node_location(node)
            .map_err(fail)?
            .ok_or(Error::Null)?;
        let [x, y, z] = at.coordinates();
        self.live
            .with_walk(|world| {
                for (dx, dy) in [(-1, 0), (0, -1), (1, 0), (0, 1)] {
                    let to = Location::new(x + dx, y + dy, z);
                    let path = world.find_path(node, to, crate::world::movement::DUMB, false)?;
                    if path.successful {
                        return world.walk_path(node, path);
                    }
                }
                Ok(())
            })
            .map_err(fail)
    }
    fn node(who: &Who<usize, usize>) -> usize {
        match who {
            Who::Player(n) | Who::Npc(n) => *n,
        }
    }
}

impl Host for Hunt<'_> {
    type Player = usize;
    type Npc = usize;
    type Scenery = Scenery;
    type Ground = Ground;

    fn hunting(&mut self) -> &mut Hunting<usize, Scenery> {
        &mut self.live.walk.hunter.hunting
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn dev_mode(&mut self) -> Result<bool> {
        Ok(self.live.walk.hunter.dev)
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        if max <= 0 {
            return Ok(0);
        }
        self.next_int(max)
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or(Error::Null)
    }
    fn log_error(&mut self, message: &str) -> Result<()> {
        self.live.inner.log_line(format!("ERR  {message}"));
        Ok(())
    }
    fn player_name(&mut self, p: &usize) -> Result<String> {
        let p = self.p(*p)?;
        Ok(self.live.inner.slot(&p).name.clone())
    }
    fn player_location(&mut self, p: &usize) -> Result<Loc> {
        let at = self.live.inner.state.node_location(*p).map_err(fail)?;
        at.map(|l| loc(&l)).ok_or(Error::Null)
    }
    fn static_level(&mut self, who: &Who<usize, usize>, skill: i32) -> Result<i32> {
        let p = self.p(Self::node(who))?;
        combat_swing::Host::static_level(self.live, &p, skill).map_err(fail)
    }
    fn add_experience(&mut self, p: &usize, skill: i32, xp: f64) -> Result<()> {
        let p = self.p(*p)?;
        let added = cp::Host::add_experience(self.live, &p, skill, xp, true);
        self.live.inner.drain(&p);
        added.map_err(fail)
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(*p)?;
        self.live.inner.message(&p, text).map_err(fail)
    }
    fn read_manager_attribute(&mut self, _: &usize) -> Result<()> {
        Ok(())
    }
    fn set_manager_attribute(&mut self, _: &usize) -> Result<()> {
        Ok(())
    }
    fn hook_tick(&mut self, _: &usize) -> Result<()> {
        // The hook is the library's tick-hook list, run after the player's
        // walking call (Live::hunter_player_tick).
        Ok(())
    }
    fn contains(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let p = self.p(*p)?;
        Ok(self
            .live
            .inner
            .canonical(&p)
            .player
            .inventory()
            .contains(id, amount))
    }
    fn free_slots(&mut self, p: &usize) -> Result<i32> {
        let p = self.p(*p)?;
        Ok(self
            .live
            .inner
            .canonical(&p)
            .player
            .inventory()
            .free_slots())
    }
    fn remove_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let p = self.p(*p)?;
        let item = Shared::new(Item::new(id, amount, 1000, &self.live.inner.items));
        let removed = Ctx(self.live).with_container(
            &Node::Player(p.0.clone()),
            Held::Inventory,
            |c, defs, ctx| c.remove(Some(&item), None, true, defs, ctx),
        );
        self.live.inner.drain(&p);
        removed.map_err(fail)
    }
    fn add_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        let p = self.p(*p)?;
        let item = Shared::new(Item::new(id, amount, 1000, &self.live.inner.items));
        let added = Ctx(self.live).with_container(
            &Node::Player(p.0.clone()),
            Held::Inventory,
            |c, defs, ctx| c.add(Some(&item), true, -1, defs, ctx),
        );
        self.live.inner.drain(&p);
        added.map(|_| ()).map_err(fail)
    }
    fn equipped(&mut self, p: &usize, id: i32) -> Result<bool> {
        let p = self.p(*p)?;
        Ok(self
            .live
            .inner
            .canonical(&p)
            .player
            .equipment()
            .contains(id, 1))
    }
    fn force_animation(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(*p)?;
        let animation = Animation::with(id, 0, Some(Priority::High));
        self.live
            .entity_visualize(&p, Some(animation), None)
            .map_err(fail)
    }
    fn reset_animation(&mut self, p: &usize) -> Result<()> {
        let p = self.p(*p)?;
        let animation = Animation::with(-1, 0, Some(Priority::High));
        self.live
            .entity_visualize(&p, Some(animation), None)
            .map_err(fail)
    }
    fn visualize(&mut self, p: &usize, animation: i32, graphics: i32) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .entity_visualize(
                &p,
                Some(Animation::new(animation)),
                Some(Graphics::new(graphics, 0, 0)),
            )
            .map_err(fail)
    }
    fn positioned_graphic(&mut self, p: &usize, id: i32, at: Loc) -> Result<()> {
        // sendPositionedGraphic(id, 0, 0, location) (super::super::graphics).
        let p = self.p(*p)?;
        if !self.live.send_positioned_graphic(&p, [id, 0, 0], at) {
            return Err(Error::Null);
        }
        Ok(())
    }
    fn audio(&mut self, p: &usize, id: i32, delay: i32, _: Option<Loc>, _: i32) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .inner
            .queue_native(&p, updates::synth_sound(id, 1, delay));
        Ok(())
    }
    fn run_pulse(
        &mut self,
        p: &usize,
        mut pulse: hunter::SkillPulse<Scenery, Ground>,
    ) -> Result<()> {
        let owner = *p;
        let player = self.p(owner)?;
        let class = match pulse.kind {
            hunter::pulses::Kind::Create { .. } => hunter::CREATE_PULSE_CLASS,
            hunter::pulses::Kind::Dismantle { .. } => hunter::DISMANTLE_PULSE_CLASS,
        };
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            class.into(),
        ));
        let mut started = Ok(());
        let submitted = self
            .live
            .run_content_pulse(&player, handle.clone(), |live| {
                started = pulse.start(&mut Hunt { live }, &owner);
                started.is_ok() && pulse.base.running
            })
            .map_err(fail)?;
        if let Err(error) = started {
            pulses::stop_base(&handle);
            return Err(error);
        }
        if submitted {
            self.live.walk.stopping_pulses.push(handle.clone());
            self.live.walk.hunter.pulses.push((handle, owner, pulse));
        }
        Ok(())
    }
    fn lock(&mut self, who: &Who<usize, usize>, ticks: i32) -> Result<()> {
        let p = self.p(Self::node(who))?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut crate::world::action_locks::Clock)
            .map_err(fail)
    }
    fn walk_reset(&mut self, who: &Who<usize, usize>) -> Result<()> {
        let p = self.p(Self::node(who))?;
        self.live.walk_reset(&p).map_err(fail)
    }
    fn move_step(&mut self, who: &Who<usize, usize>) -> Result<()> {
        self.walk_step(Self::node(who))
    }
    fn face(&mut self, who: &Who<usize, usize>, at: Loc) -> Result<()> {
        let node = match who {
            Who::Player(node) => node,
            Who::Npc(node) => {
                // `Entity.faceLocation` of an NPC (DeadfallSetting.canCatch).
                self.live
                    .npc_face_location(*node, Some(location(at)))
                    .map_err(fail)?;
                return Ok(());
            }
        };
        let p = self.p(*node)?;
        let player = self.live.inner.canonical(&p).player.clone();
        player
            .masks()
            .face_location(Some(location(at)))
            .map_err(fail)?;
        Ok(())
    }
    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(n)
            .map(|r| r.id)
            .ok_or(Error::Null)
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        self.player_location(n)
    }
    fn npc_invisible(&mut self, n: &usize) -> Result<bool> {
        // NPC.isInvisible: inactive, respawning, or invisible.
        let ticks = self.live.inner.ticks;
        let row = self.live.inner.npcs.rows.get(n).ok_or(Error::Null)?;
        let respawn = row.brain.fields.read().respawn_tick;
        let invisible = self
            .live
            .inner
            .npcs
            .ai
            .get(n)
            .is_some_and(|ai| ai.invisible);
        Ok(!self.live.inner.node_active(*n) || respawn > ticks || invisible)
    }
    fn npc_clear_pulses(&mut self, n: &usize) -> Result<()> {
        let p = self.p(*n)?;
        cp::Host::pulse_manager_clear(self.live, &p).map_err(fail)
    }
    fn npc_finalize_death(&mut self, n: &usize, killer: &usize) -> Result<()> {
        let npc = self.p(*n)?;
        let killer = self.p(*killer)?;
        super::super::subclasses::npc_finalize_death(self.live, &npc.0, &killer.0).map_err(fail)
    }
    fn npc_set_hunter(&mut self, n: &usize, value: i32) -> Result<()> {
        self.live.walk.hunter.npc_hunter.insert(*n, value);
        Ok(())
    }
    fn npc_hunter(&mut self, n: &usize) -> Result<i32> {
        Ok(*self.live.walk.hunter.npc_hunter.get(n).unwrap_or(&0))
    }
    fn npc_spawn(&mut self, n: &usize) -> Result<Loc> {
        let row = self.live.inner.npcs.rows.get(n).ok_or(Error::Null)?;
        let spawn = row.brain.fields.read().spawn.clone();
        spawn.map(|l| loc(&l)).ok_or(Error::Null)
    }
    fn npc_teleport_location(&mut self, n: &usize, at: Loc) -> Result<()> {
        let actor = self.live.inner.state.actor(*n).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location = Some(location(at));
        Ok(())
    }
    fn npc_base_destination(&mut self, _: &usize) -> Result<Option<Loc>> {
        refuse("NPC.getMovementDestination outside the NPC's walk")
    }
    fn npc_base_drops(&mut self, _: &usize, _: &usize) -> Result<()> {
        refuse("NPC.handleDrops outside the NPC's death")
    }
    fn npc_walk_radius(&mut self, n: &usize) -> Result<i32> {
        let row = self.live.inner.npcs.rows.get(n).ok_or(Error::Null)?;
        Ok(row.brain.fields.read().radius)
    }
    fn pathable_random(&mut self, n: &usize, radius: i32, center: Loc) -> Result<Loc> {
        // getPathableRandomLocalCoordinate(target, radius, center, 3).
        self.live
            .pathable_random_local(*n, radius, center)
            .map_err(fail)
    }
    fn send_graphics(&mut self, id: i32, at: Loc) -> Result<()> {
        // sendGraphics(id, location): Graphics.send's GraphicUpdateFlag
        // (super::super::graphics).
        self.live
            .send_graphics_at([id, 0, 0], at)
            .map_err(Error::Binding)
    }
    fn npc_teleport(&mut self, n: &usize, at: Loc) -> Result<()> {
        // ContentAPI.teleport(npc, location, INSTANT):
        // `properties.teleportLocation = loc`.
        self.npc_teleport_location(n, at)
    }
    fn submit_catch(&mut self, pulse: hunter::CatchPulse<usize, usize>) -> Result<()> {
        self.live.walk.hunter.catches.push(pulse);
        Ok(())
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(Animation::new(id).duration(&mut self.live.walk.animations))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        let definition = self.live.inner.items.for_id(id);
        let name = definition.read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn scenery_name(&mut self, id: i32) -> Result<String> {
        let definition = self.live.walk.scene.definitions.for_id(id);
        let name = definition.read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn new_ground(&mut self, p: &usize, id: i32, amount: i32, at: Loc) -> Result<Ground> {
        let player = self.p(*p)?;
        let item = Shared::new(Item::new(id, amount, 1000, &self.live.inner.items));
        World::with(self.live, |w| {
            ground::construct(w, &item, Some(location(at)), 200, Some(player.0.clone()))
        })
        .map_err(fail)
    }
    fn create_ground(&mut self, g: &Ground) -> Result<()> {
        World::with(self.live, |w| {
            let manager = w.ground.manager.clone();
            manager::create(w, &manager, Some(g.clone()))
        })
        .map(|_| ())
        .map_err(fail)
    }
    fn destroy_ground(&mut self, g: Option<&Ground>) -> Result<()> {
        World::with(self.live, |w| {
            let manager = w.ground.manager.clone();
            manager::destroy(w, &manager, g.cloned())
        })
        .map(|_| ())
        .map_err(fail)
    }
    fn placement(&mut self, s: &Scenery) -> Result<Placement> {
        let o = s.read();
        Ok(Placement {
            id: o.id,
            location: loc(&o.location),
            kind: o.shape,
            rotation: o.rotation,
        })
    }
    fn same(&mut self, a: &Scenery, b: &Scenery) -> bool {
        a.same(b)
    }
    fn new_scenery(&mut self, at: Placement) -> Result<Scenery> {
        crate::world::scenery_node::construct(
            &mut self.live.walk.scene.definitions,
            at.id,
            location(at.location),
            at.kind,
            at.rotation,
            false,
        )
        .map_err(fail)
    }
    fn scenery_active(&mut self, s: &Scenery) -> Result<bool> {
        Ok(s.read().active)
    }
    fn add_scenery(&mut self, s: &Scenery) -> Result<Scenery> {
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::add(&mut world, Some(s), -1, None).map_err(fail)
    }
    fn remove_scenery(&mut self, s: &Scenery) -> Result<bool> {
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::remove(&mut world, Some(s)).map_err(fail)
    }
    fn object_at(&mut self, at: Loc) -> Result<Option<Scenery>> {
        let walk = &mut self.live.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(location(at), -1, -1)
            .map_err(fail)
    }
    fn set_scenery_attribute(&mut self, s: &Scenery, key: &str, value: i32) -> Result<()> {
        let attributes = s.read().attributes.clone();
        attributes
            .write()
            .set(key, Some(AttributeValue::Int(value)));
        Ok(())
    }
    fn scenery_attribute(&mut self, s: &Scenery, key: &str, default: i32) -> Result<i32> {
        let attributes = s.read().attributes.clone();
        let guard = attributes.read();
        match guard.get(key) {
            None => Ok(default),
            Some(AttributeValue::Int(v)) => Ok(*v),
            Some(_) => Err(Error::Binding(
                "a ClassCastException: a non-integer trap attribute".into(),
            )),
        }
    }
}

impl Live {
    /// HunterPlugin.newInstance: the option handlers on the trap items and
    /// scenery, if the class scan names the plugin.
    pub fn install_hunter(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&hunter::PLUGIN_CLASS) {
            return Ok(());
        }
        let plugin = option_handler::Handler::new(hunter::PLUGIN_CLASS, HunterPlugin);
        let mut scenery: Vec<(i32, &str)> = Vec::new();
        for trap in hunter::data::TRAPS {
            let s = trap.setting();
            for &id in s.node_ids {
                if s.object_trap {
                    scenery.push((id, s.option));
                } else {
                    let definition = self.inner.items.for_id(id);
                    definition.write().handlers.insert(
                        format!("option:{}", s.option),
                        Property::OptionHandler(plugin.clone()),
                    );
                }
            }
            if s.fail_id != -1 {
                scenery.push((s.fail_id, "dismantle"));
                scenery.push((s.fail_id, "deactivate"));
            }
            for &id in s.object_ids {
                scenery.extend([(id, "deactivate"), (id, "dismantle"), (id, "investigate")]);
            }
            for node in trap.nodes() {
                for &id in node.object_ids {
                    scenery.extend([(id, "check"), (id, "retrieve")]);
                }
            }
        }
        for net in hunter::data::NET_TRAPS {
            scenery.extend([
                (net.bent, "dismantle"),
                (net.failed, "dismantle"),
                (net.net, "dismantle"),
                (net.caught, "check"),
                (net.bent, "investigate"),
                (net.failed, "investigate"),
                (net.net, "investigate"),
            ]);
        }
        for (id, option) in scenery {
            let definition = self.walk.scene.definitions.for_id(id);
            let handlers = definition.read().handlers.clone();
            handlers.write().insert(
                format!("option:{option}"),
                Property::OptionHandler(plugin.clone()),
            );
        }
        // ClassScanner.definePlugin(new HuntingItemUseWithHandler()):
        // UseWithHandler(getIds()), then each trap's set-trap ids as
        // OBJECT_TYPE keys.
        let handler = Shared::new(HandlerData {
            name: "HuntingItemUseWithHandler".into(),
            allowed_nodes: Some(hunter::use_with_ids()),
            dynamic: false,
            handler: USE_HANDLER,
        });
        for trap in hunter::data::TRAPS {
            for &id in trap.setting().object_ids {
                self.item_actions
                    .use_handlers
                    .add_handler(id, OBJECT_TYPE, &handler);
            }
        }
        self.install_hunter_nets()?;
        // ClassScanner.definePlugin(new FalconryActivityPlugin()).
        self.install_falconry()?;
        self.walk.hunter.installed = true;
        self.walk.hunter.dev = self.inner.settings.dev_mode;
        Ok(())
    }

    /// HuntingItemUseWithHandler.handle(event): the used item on a set trap.
    pub fn hunter_use_handle(&mut self, p: &P, event: &UseEvent<Node>) -> Result<bool> {
        // `event.getUsedWith() instanceof Scenery ? ... : (Scenery) event.getUsed()`.
        let object = match (&event.with, &event.used) {
            (Node::Scenery(s), _) | (_, Node::Scenery(s)) => s.clone(),
            _ => {
                return Err(Error::Binding(
                    "HuntingItemUseWithHandler: a ClassCastException".into(),
                ));
            }
        };
        // event.getUsedItem(): null unless the used node is an item.
        let item = match &event.used {
            Node::Item(item) => item.read().id(),
            _ => return Err(Error::Null),
        };
        let result = hunter::use_with_trap(&mut Hunt { live: self }, &p.node(), &object, item);
        self.inner.drain(p);
        result.map(|()| true)
    }

    /// The plugin's handler object.
    pub fn is_hunter_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<HunterPlugin>().is_some()
    }

    /// HunterPlugin.handle(player, node, option) of a ground item (a trap's
    /// "lay"), reached by the ground item's option dispatch; a false answer
    /// is InteractPlugin's "Nothing interesting happens."
    pub fn hunter_ground_option(
        &mut self,
        player: crate::world::player_walk::Node,
        item: Ground,
        option: &str,
    ) {
        let Some(p) = self.player_of(player) else {
            return;
        };
        let target = {
            let g = item.read();
            let id = g.item.read().id();
            g.location
                .clone()
                .map(|at| Target::Ground(item.clone(), id, at.coordinates()))
        };
        let result = match target {
            Some(target) => self.hunter_item_option(&p, target, option),
            None => Err(Error::Null),
        };
        match result {
            Ok(false) => {
                let _ = self
                    .inner
                    .message(&p, crate::world::legacy_interaction::NOTHING);
            }
            Ok(true) => {}
            Err(e) => self
                .inner
                .log_line(format!("{} failed: {e:?}", hunter::PLUGIN_CLASS)),
        }
        self.inner.drain(&p);
    }

    /// HunterPlugin.handle(player, node, option) of an inventory item.
    pub fn hunter_item_option(
        &mut self,
        p: &P,
        node: Target<Scenery, Ground>,
        option: &str,
    ) -> Result<bool> {
        let id = match &node {
            Target::Item(id) | Target::Ground(_, id, _) => *id,
            Target::Scenery(s) => s.read().id,
        };
        let trap = Trap::for_node(id).ok_or(Error::Null)?;
        let result = match option {
            "lay" | "activate" | "set-trap" | "trap" => {
                hunter::create(&mut Hunt { live: self }, &p.node(), trap, node)
            }
            _ => Err(Error::Binding(format!(
                "HunterPlugin.handle of an item with \"{option}\" (a ClassCastException)"
            ))),
        };
        self.inner.drain(p);
        result.map(|()| true)
    }

    /// HunterPlugin.handle(player, node, option) of a scenery.
    pub fn hunter_scenery_option(&mut self, p: &P, object: &Scenery, option: &str) -> Result<bool> {
        let id = object.read().id;
        let trap = Trap::for_node(id).ok_or(Error::Null)?;
        let node = p.node();
        let mut h = Hunt { live: self };
        let result = match option {
            "lay" | "activate" | "set-trap" | "trap" => {
                hunter::create(&mut h, &node, trap, Target::Scenery(object.clone()))
            }
            "dismantle" | "deactivate" | "retrieve" | "check" => {
                hunter::dismantle(&mut h, &node, object)
            }
            "investigate" => hunter::investigate(&mut h, &node, object),
            _ => Ok(()),
        };
        self.inner.drain(p);
        result.map(|()| true)
    }

    /// A trap pulse by identity: `Some` with whether the runner drops it.
    pub fn hunter_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let at = self
            .walk
            .hunter
            .pulses
            .iter()
            .position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task) = self.walk.hunter.pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(true));
        }
        let result = task.update(&mut Hunt { live: self }, &owner);
        if let Ok(p) = self.inner.state.retain_node(owner) {
            self.inner.drain(&P(p));
        }
        match result {
            Ok(false) => self.walk.hunter.pulses.push((handle, owner, task)),
            _ => pulses::stop_base(&handle),
        }
        Some(result)
    }

    /// A trap pulse a pulse manager stopped: `SkillPulse.stop()`.
    pub fn hunter_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Option<Result<()>> {
        let at = self
            .walk
            .hunter
            .pulses
            .iter()
            .position(|(h, ..)| h.same(pulse))?;
        let (_, owner, mut task) = self.walk.hunter.pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(()));
        }
        Some(task.stop(&mut Hunt { live: self }, &owner))
    }

    /// HunterManager as a login listener.
    pub fn hunter_login(&mut self, p: &P) -> Result<()> {
        hunter::login(&mut Hunt { live: self }, &p.node())
    }

    /// HunterManager as a logout listener.
    pub fn hunter_logout(&mut self, p: &P) -> Result<()> {
        let node = p.node();
        let result = hunter::logout(&mut Hunt { live: self }, &node);
        let state = &mut self.walk.hunter.hunting;
        state.attribute.retain(|(q, _)| *q != node);
        state.tick_hooks.retain(|(q, _)| *q != node);
        self.pitfall_logout(node);
        self.tracking_logout(node);
        result
    }

    /// The player's tick hooks: `HunterManager.process` of each.
    pub fn hunter_player_tick(&mut self, p: &P) -> Result<()> {
        let node = p.node();
        let hooked: Vec<usize> = self
            .walk
            .hunter
            .hunting
            .tick_hooks
            .iter()
            .filter(|(q, _)| *q == node)
            .map(|(_, m)| *m)
            .collect();
        for m in hooked {
            hunter::process(&mut Hunt { live: self }, m)?;
        }
        self.inner.drain(p);
        Ok(())
    }

    /// The catch pulses the world pulser holds, once a tick.
    pub fn hunter_tick(&mut self) -> std::result::Result<(), String> {
        let catches = std::mem::take(&mut self.walk.hunter.catches);
        let mut kept = Vec::new();
        for mut pulse in catches {
            let player = pulse.player;
            match pulse.update(&mut Hunt { live: self }) {
                Ok(false) => kept.push(pulse),
                Ok(true) => {}
                Err(e) => self
                    .inner
                    .log_line(format!("{} failed: {e:?}", hunter::CATCH_PULSE_CLASS)),
            }
            if let Ok(p) = self.inner.state.retain_node(player) {
                self.inner.drain(&P(p));
            }
        }
        kept.append(&mut self.walk.hunter.catches);
        self.walk.hunter.catches = kept;
        self.pitfall_tick();
        self.tracking_tick();
        self.falconry_tick();
        // Free the managers of logged-out players, then drop the wrappers of
        // dismantled, expired and logged-out traps that no pulse still holds
        // (managers first: a freed manager's trap list no longer pins them).
        let state = &mut self.walk.hunter;
        let instances: Vec<usize> = state
            .pulses
            .iter()
            .filter_map(|(_, _, p)| p.instance)
            .collect();
        state.hunting.retire_managers(instances);
        let catches = state.catches.iter().map(|c| c.wrapper);
        let dismantles = state.pulses.iter().filter_map(|(_, _, p)| match p.kind {
            hunter::pulses::Kind::Dismantle { wrapper, .. } => wrapper,
            hunter::pulses::Kind::Create { .. } => None,
        });
        let pinned: Vec<u64> = catches.chain(dismantles).collect();
        state.hunting.reclaim(pinned);
        Ok(())
    }

    /// HunterNPC.updateLocation(last) of an NPC whose id `Traps` lists.
    pub fn hunter_npc_moved(&mut self, npc: usize) -> Result<()> {
        if !self.walk.hunter.installed {
            return Ok(());
        }
        let Some(row) = self.inner.npcs.rows.get(&npc) else {
            return Ok(());
        };
        if Trap::get_node(row.id).is_none() {
            return Ok(());
        }
        hunter::npc_update_location(&mut Hunt { live: self }, &npc)
    }

    /// The imp teleport roll of `HunterNPC.tick()` (`chance` 1000, after
    /// `super.tick()`) and `checkImpact` (`chance` 10, after
    /// `super.checkImpact`), on an NPC HunterNPC's class covers.
    pub fn hunter_imp_roll(&mut self, npc: usize, chance: i32) -> Result<()> {
        if !self.walk.hunter.installed {
            return Ok(());
        }
        let Some(row) = self.inner.npcs.rows.get(&npc) else {
            return Ok(());
        };
        if Trap::get_node(row.id).is_none() {
            return Ok(());
        }
        hunter::npc_imp_roll(&mut Hunt { live: self }, &npc, chance)
    }

    /// HunterNPC.handleDrops: whether the drops are withheld (a catch).
    pub fn hunter_withholds_drops(&mut self, npc: usize) -> bool {
        let id = self.inner.npcs.rows.get(&npc).map(|r| r.id);
        if !self.walk.hunter.installed || id.and_then(Trap::get_node).is_none() {
            return false;
        }
        let ticks = *self.walk.hunter.npc_hunter.get(&npc).unwrap_or(&0);
        ticks >= self.inner.ticks
    }
}

impl Live {
    /// The trap owners an NPC's `getMovementDestination` may read (its
    /// trap type's hooks' players), before its tick: the NPC's walk runs
    /// over the walking host, without the players' skills and equipment.
    pub fn hunter_npc_snapshot(&mut self, npc: usize) {
        self.walk.hunter.owners.clear();
        if !self.walk.hunter.installed {
            return;
        }
        let Some((trap, _)) = self
            .inner
            .npcs
            .rows
            .get(&npc)
            .and_then(|r| Trap::get_node(r.id))
        else {
            return;
        };
        let hunting = &self.walk.hunter.hunting;
        let players: Vec<usize> = hunting.hooks[trap.ordinal()]
            .iter()
            .filter_map(|k| hunting.wrappers.get(&k.wrapper).map(|w| w.player))
            .collect();
        for node in players {
            let Ok(handle) = self.inner.state.retain_node(node) else {
                continue;
            };
            let p = P(handle);
            if !self.inner.players.contains_key(&node) {
                continue;
            }
            let hunter = combat_swing::Host::static_level(self, &p, hunter::HUNTER).unwrap_or(0);
            let summoning =
                combat_swing::Host::static_level(self, &p, hunter::SUMMONING).unwrap_or(0);
            let equipment = self.inner.canonical(&p).player.equipment();
            let equipped = hunter::data::GEAR
                .iter()
                .flat_map(|(_, items)| items.iter().copied())
                .filter(|&id| equipment.contains(id, 1))
                .collect();
            self.walk.hunter.owners.insert(
                node,
                Owner {
                    hunter,
                    summoning,
                    equipped,
                },
            );
        }
    }
}

/// `hunter::Host` over the NPC's walking host: what
/// `HunterNPC.getMovementDestination` reaches.
pub struct Destination<'a, 'b> {
    pub host: &'a mut super::super::walk::WalkHost<'b>,
    pub ticks: i32,
    pub location: Loc,
}
fn unreachable<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "{what} from an NPC's movement destination"
    )))
}
impl Host for Destination<'_, '_> {
    type Player = usize;
    type Npc = usize;
    type Scenery = Scenery;
    type Ground = Ground;

    fn hunting(&mut self) -> &mut Hunting<usize, Scenery> {
        &mut self.host.walk.hunter.hunting
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.ticks)
    }
    fn dev_mode(&mut self) -> Result<bool> {
        Ok(self.host.walk.hunter.dev)
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        if max <= 0 {
            return Ok(0);
        }
        self.next_int(max)
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.host.random.shared_next_int(bound).ok_or(Error::Null)
    }
    fn log_error(&mut self, _: &str) -> Result<()> {
        unreachable("SystemLogger")
    }
    fn player_name(&mut self, _: &usize) -> Result<String> {
        unreachable("Player.getName")
    }
    fn player_location(&mut self, _: &usize) -> Result<Loc> {
        unreachable("Player.getLocation")
    }
    fn static_level(&mut self, who: &Who<usize, usize>, skill: i32) -> Result<i32> {
        let Who::Player(p) = who else {
            return unreachable("an NPC's static level");
        };
        let owner = self.host.walk.hunter.owners.get(p).ok_or(Error::Null)?;
        match skill {
            hunter::HUNTER => Ok(owner.hunter),
            hunter::SUMMONING => Ok(owner.summoning),
            _ => unreachable("a static level other than Hunter and Summoning"),
        }
    }
    fn add_experience(&mut self, _: &usize, _: i32, _: f64) -> Result<()> {
        unreachable("Skills.addExperience")
    }
    fn message(&mut self, _: &usize, _: &str) -> Result<()> {
        refuse("the grenwall's note in an NPC's movement destination")
    }
    fn read_manager_attribute(&mut self, _: &usize) -> Result<()> {
        Ok(())
    }
    fn set_manager_attribute(&mut self, _: &usize) -> Result<()> {
        unreachable("the hunter-manager attribute")
    }
    fn hook_tick(&mut self, _: &usize) -> Result<()> {
        unreachable("Entity.hook")
    }
    fn contains(&mut self, _: &usize, _: i32, _: i32) -> Result<bool> {
        unreachable("the inventory")
    }
    fn free_slots(&mut self, _: &usize) -> Result<i32> {
        unreachable("the inventory")
    }
    fn remove_item(&mut self, _: &usize, _: i32, _: i32) -> Result<bool> {
        unreachable("the inventory")
    }
    fn add_item(&mut self, _: &usize, _: i32, _: i32) -> Result<()> {
        unreachable("the inventory")
    }
    fn equipped(&mut self, p: &usize, id: i32) -> Result<bool> {
        let owner = self.host.walk.hunter.owners.get(p).ok_or(Error::Null)?;
        Ok(owner.equipped.contains(&id))
    }
    fn force_animation(&mut self, _: &usize, _: i32) -> Result<()> {
        unreachable("the animator")
    }
    fn reset_animation(&mut self, _: &usize) -> Result<()> {
        unreachable("the animator")
    }
    fn visualize(&mut self, _: &usize, _: i32, _: i32) -> Result<()> {
        unreachable("the animator")
    }
    fn positioned_graphic(&mut self, _: &usize, _: i32, _: Loc) -> Result<()> {
        unreachable("a positioned graphic")
    }
    fn audio(&mut self, _: &usize, _: i32, _: i32, _: Option<Loc>, _: i32) -> Result<()> {
        unreachable("audio")
    }
    fn run_pulse(&mut self, _: &usize, _: hunter::SkillPulse<Scenery, Ground>) -> Result<()> {
        unreachable("PulseManager.run")
    }
    fn lock(&mut self, _: &Who<usize, usize>, _: i32) -> Result<()> {
        unreachable("Entity.lock")
    }
    fn walk_reset(&mut self, _: &Who<usize, usize>) -> Result<()> {
        unreachable("WalkingQueue.reset")
    }
    fn move_step(&mut self, _: &Who<usize, usize>) -> Result<()> {
        unreachable("Entity.moveStep")
    }
    fn face(&mut self, _: &Who<usize, usize>, _: Loc) -> Result<()> {
        unreachable("Entity.faceLocation")
    }
    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        self.host.npcs.rows.get(n).map(|r| r.id).ok_or(Error::Null)
    }
    fn npc_location(&mut self, _: &usize) -> Result<Loc> {
        Ok(self.location)
    }
    fn npc_invisible(&mut self, n: &usize) -> Result<bool> {
        let row = self.host.npcs.rows.get(n).ok_or(Error::Null)?;
        let respawn = row.brain.fields.read().respawn_tick;
        let invisible = self.host.npcs.ai.get(n).is_some_and(|ai| ai.invisible);
        Ok(!row.active || respawn > self.ticks || invisible)
    }
    fn npc_clear_pulses(&mut self, _: &usize) -> Result<()> {
        unreachable("PulseManager.clear")
    }
    fn npc_finalize_death(&mut self, _: &usize, _: &usize) -> Result<()> {
        unreachable("NPC.finalizeDeath")
    }
    fn npc_set_hunter(&mut self, _: &usize, _: i32) -> Result<()> {
        unreachable("the NPC's hunter attribute")
    }
    fn npc_hunter(&mut self, _: &usize) -> Result<i32> {
        unreachable("the NPC's hunter attribute")
    }
    fn npc_spawn(&mut self, _: &usize) -> Result<Loc> {
        unreachable("the NPC's spawn")
    }
    fn npc_teleport_location(&mut self, _: &usize, _: Loc) -> Result<()> {
        unreachable("a teleport")
    }
    fn npc_base_destination(&mut self, _: &usize) -> Result<Option<Loc>> {
        unreachable("NPC.getMovementDestination")
    }
    fn npc_base_drops(&mut self, _: &usize, _: &usize) -> Result<()> {
        unreachable("NPC.handleDrops")
    }
    fn npc_walk_radius(&mut self, _: &usize) -> Result<i32> {
        unreachable("the walk radius")
    }
    fn pathable_random(&mut self, _: &usize, _: i32, _: Loc) -> Result<Loc> {
        unreachable("getPathableRandomLocalCoordinate")
    }
    fn send_graphics(&mut self, _: i32, _: Loc) -> Result<()> {
        unreachable("sendGraphics")
    }
    fn npc_teleport(&mut self, _: &usize, _: Loc) -> Result<()> {
        unreachable("a teleport")
    }
    fn submit_catch(&mut self, _: hunter::CatchPulse<usize, usize>) -> Result<()> {
        unreachable("GameWorld.Pulser.submit")
    }
    fn animation_duration(&mut self, _: i32) -> Result<i32> {
        unreachable("an animation's duration")
    }
    fn item_name(&mut self, _: i32) -> Result<String> {
        unreachable("an item's name")
    }
    fn scenery_name(&mut self, _: i32) -> Result<String> {
        unreachable("a scenery's name")
    }
    fn new_ground(&mut self, _: &usize, _: i32, _: i32, _: Loc) -> Result<Ground> {
        unreachable("a ground item")
    }
    fn create_ground(&mut self, _: &Ground) -> Result<()> {
        unreachable("a ground item")
    }
    fn destroy_ground(&mut self, _: Option<&Ground>) -> Result<()> {
        unreachable("a ground item")
    }
    fn placement(&mut self, _: &Scenery) -> Result<Placement> {
        unreachable("a scenery")
    }
    fn same(&mut self, a: &Scenery, b: &Scenery) -> bool {
        a.same(b)
    }
    fn new_scenery(&mut self, _: Placement) -> Result<Scenery> {
        unreachable("a scenery")
    }
    fn scenery_active(&mut self, _: &Scenery) -> Result<bool> {
        unreachable("a scenery")
    }
    fn add_scenery(&mut self, _: &Scenery) -> Result<Scenery> {
        unreachable("a scenery")
    }
    fn remove_scenery(&mut self, _: &Scenery) -> Result<bool> {
        unreachable("a scenery")
    }
    fn object_at(&mut self, _: Loc) -> Result<Option<Scenery>> {
        unreachable("a scenery")
    }
    fn set_scenery_attribute(&mut self, _: &Scenery, _: &str, _: i32) -> Result<()> {
        unreachable("a scenery")
    }
    fn scenery_attribute(&mut self, _: &Scenery, _: &str, _: i32) -> Result<i32> {
        unreachable("a scenery")
    }
}

/// `bnet::Host` over the live world: butterfly and impling netting,
/// HunterItemPlugin and ImplingJarListener.
pub struct Net<'a> {
    pub live: &'a mut Live,
}
impl Net<'_> {
    fn hunt(&mut self) -> Hunt<'_> {
        Hunt { live: self.live }
    }
    fn p(&mut self, node: usize) -> Result<P> {
        self.live.inner.state.retain_node(node).map(P).map_err(fail)
    }
}

impl bnet::Host for Net<'_> {
    type Player = usize;
    type Npc = usize;
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        Host::random(&mut self.hunt(), max)
    }
    fn unseeded_next_int(&mut self, bound: i32) -> Result<i32> {
        // `new Random()`: the n-th unseeded construction (startup::generators).
        let generators = &mut self.live.inner.generators;
        let mut random = generators.construct_unseeded(|n| n as i64);
        random.next_bound(bound).ok_or(Error::Null)
    }
    fn shuffle(&mut self, len: usize) -> Result<Vec<usize>> {
        // Collections.shuffle(list): for i from size down to 2, swap(i - 1,
        // nextInt(i)) on the shuffle generator.
        let mut order: Vec<usize> = (0..len).collect();
        for i in (2..=len).rev() {
            let j = self
                .live
                .inner
                .generators
                .shuffle_next_int(i as i32)
                .ok_or(Error::Null)?;
            order.swap(i - 1, j as usize);
        }
        Ok(order)
    }
    fn level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        let p = self.p(*p)?;
        combat_swing::Host::level(self.live, &p, skill).map_err(fail)
    }
    fn add_experience(&mut self, p: &usize, skill: i32, xp: f64) -> Result<()> {
        Host::add_experience(&mut self.hunt(), p, skill, xp)
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        Host::message(&mut self.hunt(), p, text)
    }
    fn equipment_slot(&mut self, p: &usize, slot: i32) -> Result<Option<i32>> {
        let p = self.p(*p)?;
        let equipment = self.live.inner.canonical(&p).player.equipment();
        Ok(equipment.get(slot).map(|item| item.read().id()))
    }
    fn equipped(&mut self, p: &usize, id: i32) -> Result<bool> {
        Host::equipped(&mut self.hunt(), p, id)
    }
    fn contains(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        Host::contains(&mut self.hunt(), p, id, amount)
    }
    fn free_slots(&mut self, p: &usize) -> Result<i32> {
        Host::free_slots(&mut self.hunt(), p)
    }
    fn remove_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        Host::remove_item(&mut self.hunt(), p, id, amount)
    }
    fn add_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        Host::add_item(&mut self.hunt(), p, id, amount)
    }
    fn add_or_drop_inventory(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        // `getInventory().add(item, player)`: the inventory, else the floor.
        self.add_item_or_drop(p, id, amount)
    }
    fn remove_item_api(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        Host::remove_item(&mut self.hunt(), p, id, amount)
    }
    fn add_item_or_drop(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        let player = self.p(*p)?;
        let node = Node::Player(player.0.clone());
        let result = crate::world::global_items2::Host::add_item_or_drop(
            &mut super::everyday::Everyday(Ctx(self.live)),
            &node,
            id,
            amount,
        );
        self.live.inner.drain(&player);
        result.map_err(fail)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Host::item_name(&mut self.hunt(), id)
    }
    fn npc_name(&mut self, id: i32) -> Result<String> {
        let name = self.live.npc_definition_name(id).map_err(fail)?;
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn animate(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .entity_visualize(&p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn graphics(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .entity_visualize(&p, None, Some(Graphics::new(id, 0, 0)))
            .map_err(fail)
    }
    fn audio(&mut self, p: &usize, id: i32) -> Result<()> {
        Host::audio(&mut self.hunt(), p, id, 0, None, 8)
    }
    fn lock(&mut self, p: &usize, ticks: i32) -> Result<()> {
        Host::lock(&mut self.hunt(), &Who::Player(*p), ticks)
    }
    fn in_zone(&mut self, p: &usize, name: &str) -> Result<bool> {
        let player = self.p(*p)?;
        self.live
            .monitor(&player.0)
            .is_in_zone(Some(name))
            .map_err(fail)
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Host::animation_duration(&mut self.hunt(), id)
    }
    fn run_pulse(&mut self, p: &usize, mut pulse: BNetPulse<usize>) -> Result<()> {
        let owner = *p;
        let player = self.p(owner)?;
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            bnet::PULSE_CLASS.into(),
        ));
        let mut started = Ok(());
        let submitted = self
            .live
            .run_content_pulse(&player, handle.clone(), |live| {
                started = pulse.start(&mut Net { live }, &owner);
                started.is_ok() && pulse.running
            })
            .map_err(fail)?;
        if let Err(error) = started {
            pulses::stop_base(&handle);
            return Err(error);
        }
        if submitted {
            self.live.walk.stopping_pulses.push(handle.clone());
            self.live.walk.hunter.nets.push((handle, owner, pulse));
        }
        Ok(())
    }
    fn npc_invisible(&mut self, n: &usize) -> Result<bool> {
        Host::npc_invisible(&mut self.hunt(), n)
    }
    fn npc_active(&mut self, n: &usize) -> Result<bool> {
        Ok(self.live.inner.node_active(*n))
    }
    fn npc_dead(&mut self, n: &usize) -> Result<bool> {
        let npc = self.p(*n)?;
        crate::world::npc_behaviour::Host::is_dead(self.live, &npc).map_err(fail)
    }
    fn npc_attribute(&mut self, n: &usize, key: &str, default: i32) -> Result<i32> {
        let attributes = &self.live.walk.hunter.npc_attributes;
        Ok(*attributes.get(&(*n, key.to_owned())).unwrap_or(&default))
    }
    fn npc_set_attribute(&mut self, n: &usize, key: &str, value: i32) -> Result<()> {
        let attributes = &mut self.live.walk.hunter.npc_attributes;
        attributes.insert((*n, key.to_owned()), value);
        Ok(())
    }
    fn npc_finalize_death(&mut self, n: &usize, killer: &usize) -> Result<()> {
        Host::npc_finalize_death(&mut self.hunt(), n, killer)
    }
    fn npc_move_step(&mut self, n: &usize) -> Result<()> {
        Host::move_step(&mut self.hunt(), &Who::Npc(*n))
    }
    fn has_clue(&mut self, p: &usize) -> Result<bool> {
        let player = self.p(*p)?;
        Ok(super::pickpocket::has_clue(self.live, &player))
    }
    fn exclude_clues(&mut self, jar: usize) -> Result<()> {
        let table = self.jar_table(jar)?;
        let generators = &mut self.live.inner.generators;
        let excluded = table.excluding(generators, &crate::world::drop_tables::CLUE_SCROLL_SLOTS);
        self.live.walk.hunter.excluded = Some(excluded);
        Ok(())
    }
    fn roll(&mut self, jar: usize, excluded: bool) -> Result<Vec<(i32, i32)>> {
        use super::super::combat::death::RollLog;
        use crate::world::drop_tables::{self as tables, Looter};
        let table = if excluded {
            let made = self.live.walk.hunter.excluded.take();
            made.ok_or_else(|| fail("no excluded table"))?
        } else {
            self.jar_table(jar)?
        };
        let mut log = RollLog::default();
        let inner = &mut self.live.inner;
        let rolled = {
            let mut ctx = tables::Context::new(
                &mut inner.generators,
                &mut inner.combat.shared_tables,
                &mut log,
            );
            table.roll(&mut ctx, Looter::None, 1)
        };
        for line in log.lines {
            self.live.inner.log_line(line);
        }
        for what in log.skipped {
            self.live.inner.not_ported.skip(what);
        }
        let rolled = rolled.map_err(fail)?;
        Ok(rolled.iter().map(|item| (item.id, item.amount)).collect())
    }
}
impl Net<'_> {
    /// ImplingLoot's tables, made the first time a jar is looted (the
    /// enum's class initialiser in the original runs at the class scan).
    fn jar_table(&mut self, jar: usize) -> Result<crate::world::drop_tables::WeightBasedTable> {
        use crate::world::drop_tables::{WeightBasedTable, WeightedItem};
        if self.live.walk.hunter.jar_tables.is_empty() {
            let generators = &mut self.live.inner.generators;
            let made = bnet::JARS
                .iter()
                .map(|j| {
                    let items = j.items.iter().map(|&(id, min, max, weight)| {
                        WeightedItem::new(id, min, max, weight, false)
                    });
                    let mut table = WeightBasedTable::create(generators, items);
                    match j.clue {
                        bnet::Clue::Easy => table.insert_easy_clue(generators, j.clue_weight),
                        bnet::Clue::Medium => table.insert_medium_clue(generators, j.clue_weight),
                        bnet::Clue::Hard => table.insert_hard_clue(generators, j.clue_weight),
                    };
                    table
                })
                .collect();
            self.live.walk.hunter.jar_tables = made;
        }
        let tables = &self.live.walk.hunter.jar_tables;
        tables.get(jar).cloned().ok_or(Error::Index)
    }
}

impl Live {
    /// HunterNetPlugin and HunterItemPlugin (HunterPlugin.newInstance's
    /// ClassScanner.definePlugin) and ImplingJarListener (the scan of
    /// contentInterfaces).
    fn install_hunter_nets(&mut self) -> std::result::Result<(), String> {
        for id in bnet::net_plugin_npcs() {
            self.put_content_npc_handler(id, "option:catch", bnet::NET_PLUGIN_CLASS);
        }
        let items = option_handler::Handler::new(bnet::ITEM_PLUGIN_CLASS, HunterItemPlugin);
        option_handler::set_option_handler(
            &self.walk.ground.options.defaults(),
            Some("release".into()),
            Some(items.clone()),
        );
        for id in bnet::item_plugin_loot_ids() {
            let definition = self.inner.items.for_id(id);
            definition
                .write()
                .handlers
                .insert("option:loot".into(), Property::OptionHandler(items.clone()));
        }
        Ok(())
    }

    /// ImplingJarListener.defineListeners: `on(JARS, IntType.ITEM, "loot")`.
    pub fn install_impling_jars(&mut self) -> std::result::Result<(), String> {
        use crate::world::interaction_listeners::{Function, FunctionKind, Kind};
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&bnet::JAR_LISTENER_CLASS) {
            return Ok(());
        }
        let registry = self.item_actions.listeners.clone();
        let function = Function::new(
            FunctionKind::On,
            format!("{}$defineListeners$1", bnet::JAR_LISTENER_CLASS),
            ImplingJarListener,
        );
        let loot: Vec<u16> = "loot".encode_utf16().collect();
        registry
            .add_ids(
                &super::Ctx(self),
                &bnet::jar_ids(),
                Kind::Item.ordinal(),
                &[loot],
                function,
            )
            .map_err(|e| format!("{e:?}"))
    }

    /// HunterNetPlugin.handle(player, npc, "catch").
    pub fn hunter_catch(&mut self, p: &P, npc: usize) -> Result<bool> {
        let id = self
            .inner
            .npcs
            .rows
            .get(&npc)
            .map(|r| r.id)
            .ok_or(Error::Null)?;
        let result = bnet::catch_npc(&mut Net { live: self }, &p.node(), &npc, id);
        self.inner.drain(p);
        result
    }

    /// HunterItemPlugin's handler object.
    pub fn is_hunter_item_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<HunterItemPlugin>().is_some()
    }

    /// HunterItemPlugin.handle(player, item, option).
    pub fn hunter_item_plugin(
        &mut self,
        p: &P,
        id: i32,
        amount: i32,
        option: &str,
    ) -> Result<bool> {
        let result = bnet::item_option(&mut Net { live: self }, &p.node(), id, amount, option);
        self.inner.drain(p);
        result
    }

    /// ImplingJarListener's "loot" handler.
    pub fn impling_jar_loot(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let result = bnet::jar_loot(&mut Net { live: self }, &p.node(), id, amount);
        self.inner.drain(p);
        result
    }

    /// A BNetPulse by identity: `Some` with whether the runner drops it.
    pub fn hunter_net_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let at = self
            .walk
            .hunter
            .nets
            .iter()
            .position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task) = self.walk.hunter.nets.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(true));
        }
        let result = task.update(&mut Net { live: self }, &owner);
        if let Ok(p) = self.inner.state.retain_node(owner) {
            self.inner.drain(&P(p));
        }
        match result {
            Ok(false) => self.walk.hunter.nets.push((handle, owner, task)),
            _ => pulses::stop_base(&handle),
        }
        Some(result)
    }

    /// A BNetPulse a pulse manager stopped: `SkillPulse.stop()`.
    pub fn hunter_net_stopped(&mut self, pulse: &pulses::Handle) -> Option<Result<()>> {
        let at = self
            .walk
            .hunter
            .nets
            .iter()
            .position(|(h, ..)| h.same(pulse))?;
        let (_, owner, mut task) = self.walk.hunter.nets.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(()));
        }
        let result = task.stop(&mut Net { live: self }, &owner);
        if let Ok(p) = self.inner.state.retain_node(owner) {
            self.inner.drain(&P(p));
        }
        Some(result)
    }
}

impl Live {
    /// `getPathableRandomLocalCoordinate(target, radius, center, 3)`: up to
    /// three `ZoneBorders.getRandomLoc` draws (a new unseeded Random per
    /// coordinate) within `radius` of `center` that `Pathfinder.find` reaches
    /// (not move-near) for the target's size, else the target's location.
    pub fn pathable_random_local(
        &mut self,
        target: usize,
        radius: i32,
        center: Loc,
    ) -> std::result::Result<Loc, String> {
        let max = crate::world::content_api::api_files::Vector::derive_with_equal_components(
            f64::from(self.inner.state.max_distance),
        )
        .x - 1.0;
        let r = radius.min(crate::world::content_api::java_double_to_int(max));
        let [sw_x, sw_y, _] =
            hunter::transform(center, r.wrapping_neg(), r.wrapping_neg(), center[2]);
        let [ne_x, ne_y, _] = hunter::transform(center, r, r, center[2]);
        let size = self
            .inner
            .state
            .node_size(target)
            .map_err(|e| format!("{e:?}"))?;
        for _ in 0..3 {
            // ZoneBorders.getRandomLoc: a new Random() per coordinate with a width.
            let mut draw = |low: i32, high: i32| -> std::result::Result<i32, String> {
                if high.wrapping_sub(low) == 0 {
                    return Ok(low);
                }
                let generators = &mut self.inner.generators;
                let mut random = generators.construct_unseeded(|n| n as i64);
                let v = random
                    .next_bound(high.wrapping_sub(low).wrapping_add(1))
                    .ok_or("Random.nextInt bound")?;
                Ok(v.wrapping_add(low))
            };
            let dest = [draw(sw_x, ne_x)?, draw(sw_y, ne_y)?, center[2]];
            let path = self
                .with_walk(|world| world.find_between(location(center), location(dest), size))
                .map_err(|e| format!("{e:?}"))?;
            if path.successful && !path.move_near {
                return Ok(dest);
            }
        }
        let at = self
            .inner
            .state
            .node_location(target)
            .map_err(|e| format!("{e:?}"))?;
        at.map(|l| loc(&l))
            .ok_or_else(|| "a null location".to_string())
    }
}
