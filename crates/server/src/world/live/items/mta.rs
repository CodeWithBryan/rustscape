//! The Mage Training Arena in the live world (`world::mta`, corpus
//! `fixtures/mta`; MTAListeners: the `mta-` cases of
//! `fixtures/modern-spells`).
//!
//! Installed when `MageTrainingArenaPlugin` is in the class scan, in
//! `newInstance`'s order: the class loads (EnchantingZone's bonus shape),
//! the option handlers (the entrance doorway 10721 and the four portals'
//! "enter", the rewards guardian's "trade-with", the maze guardian's
//! "talk-to", the progress hat's "destroy"/"talk-to", the statue's
//! "observe"/"reset") and `ZoneBuilder.configure` of the Alchemists'
//! Playground, the Enchantment Chamber and the Creature Graveyard (each a
//! MapZone of the live monitors: enter, leave, teleport, death, and its
//! `interact` on scenery through super::super::content_zones' deferred
//! call, on an inventory item through super::super::items' zone check).
//! [`Arena`] is `world::mta::Host` over the live world.
//!
//! The rooms' world pulses (the playground's prices, the chamber's bonus
//! shape, the graveyard's falling bones) and the chamber's dragonstone
//! respawns run on the content tick (`mta_tick`, after the smoke
//! dungeon's) with `Pulse.update`'s counting, not at the pulser's turn:
//! the deviation the smoke dungeon names. The private dragonstones are
//! ground items whose `isAutoSpawn`, `isActive` and `respawn` overrides are
//! answered from `Grounds::mta_stones` (super::super::ground_items).
//!
//! `MTAShop` is the shop's own Component(197) with [`ShopPlugin`] and
//! [`ShopClose`], its points and restock pulses on the content tick.
//!
//! Refused by name: the Telekinetic Theatre (its `configure` builds a
//! dynamic copy of region 13463 at install, skipped here; its portal,
//! statue and guardian, `getZone`/`setUp`), `MTAZone.canRequest` (no request asks a zone here). The
//! binding has no JVM corpus of its own (the library's is fixtures/mta).
use super::super::{P, combat::Attr, host::Live};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    inventory::item::Item as NativeItem,
    world::{
        action_locks,
        animation::Animation,
        doors::{Handle as Scenery, Location},
        ground_item::Handle as Ground,
        mta::{
            self, Cont, DArg, Error, Host, Loc, Result, Room, Statics, Type, WorldPulse, alchemist,
            enchanting, graveyard, telekinetic,
        },
        player_walk::NodeHandle,
        zones::{self, Borders, EntityKind, Restriction, Zone},
    },
};
use std::collections::HashMap;

/// A scenery object as the library's node (compared by nothing, printed by
/// id).
#[derive(Clone)]
pub struct Obj(pub Scenery);
impl std::fmt::Debug for Obj {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Scenery({})", self.0.read().id)
    }
}

/// A ground item as the library's node: the same object (Java's `==`).
#[derive(Clone)]
pub struct GroundRef(pub Ground);
impl PartialEq for GroundRef {
    fn eq(&self, other: &Self) -> bool {
        self.0.same(&other.0)
    }
}
impl std::fmt::Debug for GroundRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "GroundItem({})", self.0.read().item.read().id())
    }
}

/// `MageTrainingArenaPlugin` on the definitions' handler maps.
#[derive(Clone, Copy, Debug)]
pub struct MtaPlugin;
impl option_handler::NativeOptionHandler for MtaPlugin {}

/// One room pulse: `Pulse.update`'s state.
#[derive(Clone, Copy, Debug, Default)]
pub struct PulseState {
    pub running: bool,
    pub submitted: bool,
    pub ticks_passed: i32,
    pub delay: i32,
}

/// The arena's statics and the binding's state (players and NPCs by node).
#[derive(Default)]
pub struct MtaWorld {
    /// `MageTrainingArenaPlugin` was installed (the class is in the scan).
    pub installed: bool,
    pub statics: Statics<usize, usize>,
    pub handler: Option<option_handler::Handle>,
    /// The three rooms' MapZones, by [`Room`].
    pub zones: Vec<(Room, Zone<Live>)>,
    /// The rooms' pulses, by [`WorldPulse`] (alchemist, enchanting,
    /// graveyard).
    pub pulses: [PulseState; 3],
    /// `EnchantingZone.DSPAWNS`, by player name.
    pub spawns: HashMap<String, Option<Vec<GroundRef>>>,
    /// The dragonstones' respawn pulses: the item and its due tick.
    pub respawns: Vec<(Ground, i32)>,
    /// The shop's points pulses (`Pulse(1, player)`): the player and its
    /// due tick.
    pub points: Vec<(usize, i32)>,
    /// The shop's restock pulse (`Pulse(100)`, submitted at install): the
    /// ticks it has counted.
    pub restock_ticks: i32,
}

/// `MTAShop$MTAShopPlugin` on the shop's component.
#[derive(Clone, Copy, Debug)]
pub struct ShopPlugin;
impl crate::world::component_objects::NativeObject for ShopPlugin {}

/// The shop component's close event (`viewers.remove(player)`): run on the
/// interfaces' context, which has no arena, so the player is queued in
/// `Inner::mta_shop_closed` and taken out of the viewers before anything
/// reads them (every `MTAShop.update` caller drains the queue first).
#[derive(Clone, Copy, Debug)]
pub struct ShopClose;
impl crate::world::component_objects::NativeObject for ShopClose {}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}
fn location([x, y, z]: Loc) -> Location {
    Location::new(x, y, z)
}
fn pulse_index(pulse: WorldPulse) -> usize {
    match pulse {
        WorldPulse::Alchemist => 0,
        WorldPulse::Enchanting => 1,
        WorldPulse::Graveyard => 2,
    }
}
fn room_of_class(class: &str) -> Option<Room> {
    [Room::Alchemist, Room::Enchanting, Room::Graveyard]
        .into_iter()
        .find(|r| class == room_class(*r))
}
fn room_class(room: Room) -> &'static str {
    match room {
        Room::Alchemist => alchemist::CLASS,
        Room::Enchanting => enchanting::CLASS,
        Room::Graveyard => graveyard::CLASS,
        Room::Telekinetic => telekinetic::CLASS,
    }
}

/// `world::mta::Host` over the live world.
pub struct Arena<'a> {
    pub live: &'a mut Live,
}

impl Arena<'_> {
    fn p(&mut self, node: &usize) -> Result<P> {
        self.live
            .inner
            .state
            .retain_node(*node)
            .map(P)
            .map_err(fail)
    }
    fn activity<T>(
        &mut self,
        p: &usize,
        f: impl FnOnce(&mut crate::player::saved_data::ActivityData) -> T,
    ) -> Result<T> {
        let p = self.p(p)?;
        self.live
            .inner
            .with_profile(&p, |profile| f(&mut profile.saved.activity))
            .map_err(fail)
    }
    fn container<T>(
        &mut self,
        p: &usize,
        c: Cont,
        f: impl FnOnce(
            &mut crate::inventory::container::Container,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> crate::inventory::Result<T>,
    ) -> Result<T> {
        let p = self.p(p)?;
        let which = match c {
            Cont::Inventory => crate::world::content::Container::Inventory,
            Cont::Equipment => crate::world::content::Container::Equipment,
            Cont::Bank => crate::world::content::Container::Bank,
        };
        let done = self.live.content_container(&p.0, which, f).map_err(fail);
        self.live.inner.drain(&p);
        done
    }
    fn native_item(&self, id: i32, amount: i32) -> Shared<NativeItem> {
        Shared::new(NativeItem::new(id, amount, 1000, &self.live.inner.items))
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
    fn pulse(&mut self, pulse: WorldPulse) -> &mut PulseState {
        &mut self.live.round.mta.pulses[pulse_index(pulse)]
    }
    fn zone(&self, room: Room) -> Result<Zone<Live>> {
        self.live
            .round
            .mta
            .zones
            .iter()
            .find(|(r, _)| *r == room)
            .map(|(_, z)| z.clone())
            .ok_or(Error::Null)
    }
}

impl Host for Arena<'_> {
    type P = usize;
    type N = usize;
    type S = Obj;
    type G = GroundRef;

    fn statics(&mut self) -> &mut Statics<usize, usize> {
        &mut self.live.round.mta.statics
    }

    fn started_mta(&mut self, p: &usize) -> Result<bool> {
        self.activity(p, |a| a.started_mta)
    }
    fn pizazz(&mut self, p: &usize, index: i32) -> Result<i32> {
        self.activity(p, |a| {
            usize::try_from(index)
                .ok()
                .and_then(|i| a.pizazz_points.get(i).copied())
        })?
        .ok_or_else(|| Error::Throw("java.lang.ArrayIndexOutOfBoundsException".into()))
    }
    fn increment_pizazz(&mut self, p: &usize, index: i32, amount: i32) -> Result<()> {
        self.activity(p, |a| {
            let slot = usize::try_from(index)
                .ok()
                .and_then(|i| a.pizazz_points.get_mut(i))?;
            *slot = slot.wrapping_add(amount);
            Some(())
        })?
        .ok_or_else(|| Error::Throw("java.lang.ArrayIndexOutOfBoundsException".into()))
    }
    fn decrement_pizazz(&mut self, p: &usize, index: i32, amount: i32) -> Result<()> {
        self.increment_pizazz(p, index, amount.wrapping_neg())
    }
    fn bones_to_peaches(&mut self, p: &usize) -> Result<bool> {
        self.activity(p, |a| a.bones_to_peaches)
    }
    fn set_bones_to_peaches(&mut self, p: &usize, value: bool) -> Result<()> {
        self.activity(p, |a| a.bones_to_peaches = value)
    }
    fn solved_mazes(&mut self, p: &usize) -> Result<i32> {
        self.activity(p, |a| a.solved_mazes)
    }
    fn set_solved_mazes(&mut self, p: &usize, value: i32) -> Result<()> {
        self.activity(p, |a| a.solved_mazes = value)
    }

    fn has_level(&mut self, p: &usize, skill: i32, level: i32) -> Result<bool> {
        // Skills.hasLevel: getStaticLevel(skill) >= level.
        let p = self.p(p)?;
        let have =
            crate::world::combat_swing::Host::static_level(self.live, &p, skill).map_err(fail)?;
        Ok(have >= level)
    }
    fn add_experience(&mut self, p: &usize, skill: i32, amount: f64, modded: bool) -> Result<()> {
        let p = self.p(p)?;
        let added =
            crate::world::combat_pulse::Host::add_experience(self.live, &p, skill, amount, modded)
                .map_err(fail);
        self.live.inner.drain(&p);
        added
    }

    fn send_dialogue(&mut self, p: &usize, lines: &[&str]) -> Result<()> {
        let p = self.p(p)?;
        let lines = super::super::talk::lines(lines);
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter
            .send_dialogue(self.live, Some(&lines))
            .map(|_| ());
        self.live.drain_all();
        sent.map_err(fail)
    }
    fn open_dialogue(&mut self, p: &usize, id: i32, args: &[DArg]) -> Result<()> {
        use crate::world::dialogue::Arg;
        let p = self.p(p)?;
        let mut out: Vec<Arg<Live>> = Vec::new();
        for arg in args {
            out.push(match arg {
                DArg::Bool(b) => Arg::Bool(*b),
                // The plugin object itself: its class simple name.
                DArg::Plugin => Arg::Other("MageTrainingArenaPlugin"),
                DArg::Node(_) => {
                    return refuse(
                        "MageTrainingArenaPlugin's dialogue with its node (the hat's destroy, the maze guardian)",
                    );
                }
            });
        }
        let interpreter = self.live.interpreter_of(&p);
        let opened = interpreter.open(self.live, id, &out).map(|_| ());
        self.live.inner.drain(&p);
        opened.map_err(fail)
    }
    fn has_dialogue(&mut self, p: &usize) -> Result<bool> {
        let p = self.p(p)?;
        Ok(self.live.has_dialogue(&p))
    }
    fn add_win_action(&mut self, _: &usize) -> Result<()> {
        refuse("TelekineticZone.win (the Telekinetic Theatre)")
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(p)?;
        self.live.inner.message(&p, text).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn open_overlay(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(p)?;
        self.ui(&p, |inner, m| {
            let c = inner.registry.component(id);
            crate::world::interfaces::open_overlay(inner, m, Some(c))
        })
    }
    fn close_overlay(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        self.ui(&p, crate::world::interfaces::close_overlay)
    }
    fn open_shop_interface(&mut self, p: &usize) -> Result<()> {
        // player.getInterfaceManager().open(component): the shop's own
        // Component(197) with MTAShopPlugin and the viewers' close event.
        let p = self.p(p)?;
        self.ui(&p, |inner, m| {
            let c = inner.registry.component(mta::shop::INTERFACE);
            {
                let mut c = c.write();
                c.plugin = Some(crate::world::component_objects::Plugin::new(ShopPlugin));
                c.close_event = Some(crate::world::component_objects::Close::new(ShopClose));
            }
            crate::world::interfaces::open(inner, m, Some(c)).map(|_| ())
        })
    }
    fn send_string(&mut self, p: &usize, text: &str, iface: i32, child: i32) -> Result<()> {
        let p = self.p(p)?;
        self.live.inner.text(&p, text, iface, child).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn send_interface_config(
        &mut self,
        p: &usize,
        iface: i32,
        child: i32,
        hidden: bool,
    ) -> Result<()> {
        let p = self.p(p)?;
        let sent = crate::world::dialogue::Host::send_interface_config(
            self.live,
            p.clone(),
            iface,
            child,
            hidden,
        )
        .map_err(fail);
        self.live.inner.drain(&p);
        sent
    }
    fn generate_shop_items(&mut self, p: &usize, items: &[(i32, i32)]) -> Result<()> {
        // InterfaceContainer.generateItems(p, container.toArray(), {"Buy",
        // "Value"}, 197, 16, 4, 7); a sold-out slot keeps its item at 0.
        let p = self.p(p)?;
        let items: Vec<Option<crate::inventory::item::Handle>> = items
            .iter()
            .map(|(id, amount)| Some(self.native_item(*id, *amount)))
            .collect();
        super::super::banks::generate_items(
            &mut self.live.inner,
            &p,
            &items,
            &["Buy", "Value"],
            mta::shop::INTERFACE,
            16,
            4,
            7,
        )
        .map(|_| ())
        .map_err(Error::Binding)
    }
    fn is_active(&mut self, p: &usize) -> Result<bool> {
        Ok(self.live.inner.players.contains_key(p))
    }

    fn contains_item(&mut self, p: &usize, c: Cont, id: i32, amount: i32) -> Result<bool> {
        self.container(p, c, |c, _, _| Ok(c.contains(id, amount)))
    }
    fn contains(&mut self, p: &usize, c: Cont, id: i32, amount: i32) -> Result<bool> {
        self.container(p, c, |c, _, _| Ok(c.contains(id, amount)))
    }
    fn amount(&mut self, p: &usize, c: Cont, id: i32) -> Result<i32> {
        self.container(p, c, |c, defs, _| Ok(c.amount_id(id, defs)))
    }
    fn remove(&mut self, p: &usize, c: Cont, id: i32, amount: i32) -> Result<bool> {
        let item = self.native_item(id, amount);
        self.container(p, c, |c, defs, ctx| {
            c.remove(Some(&item), None, true, defs, ctx)
        })
    }
    fn add(&mut self, p: &usize, c: Cont, id: i32, amount: i32) -> Result<bool> {
        let item = self.native_item(id, amount);
        self.container(p, c, |c, defs, ctx| c.add(Some(&item), true, -1, defs, ctx))
    }
    fn add_or_drop(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        let player = self.p(p)?;
        let node = super::Node::Player(player.0.clone());
        let result = crate::world::global_items2::Host::add_item_or_drop(
            &mut super::everyday::Everyday(super::Ctx(self.live)),
            &node,
            id,
            amount,
        );
        self.live.inner.drain(&player);
        result.map_err(fail)
    }
    fn has_space_for(&mut self, p: &usize, c: Cont, id: i32, amount: i32) -> Result<bool> {
        let item = self.native_item(id, amount);
        self.container(p, c, |c, _, _| c.has_space_for(Some(&item)))
    }
    fn free_slots(&mut self, p: &usize) -> Result<i32> {
        self.container(p, Cont::Inventory, |c, _, _| Ok(c.free_slots()))
    }
    fn has_item(&mut self, p: &usize, id: i32) -> Result<bool> {
        // Player.hasItem(item): the inventory, the equipment or the bank.
        for c in [Cont::Inventory, Cont::Equipment, Cont::Bank] {
            if self.contains_item(p, c, id, 1)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn has_an_item(&mut self, p: &usize, id: i32) -> Result<Option<Cont>> {
        for c in [Cont::Inventory, Cont::Equipment, Cont::Bank] {
            if self.contains(p, c, id, 1)? {
                return Ok(Some(c));
            }
        }
        Ok(None)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        let definition = self.live.inner.items.for_id(id);
        let name = definition.read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }

    fn location(&mut self, p: &usize) -> Result<Loc> {
        let at = self.live.inner.state.node_location(*p).map_err(fail)?;
        at.map(|l| l.coordinates()).ok_or(Error::Null)
    }
    fn teleport(&mut self, p: &usize, [x, y, z]: Loc) -> Result<()> {
        // Entity.teleport(location): `properties.teleportLocation = location`.
        let actor = self.live.inner.state.actor(*p).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location = Some(Location::new(x, y, z));
        Ok(())
    }
    fn set_location(&mut self, p: &usize, at: Loc) -> Result<()> {
        // Entity.setLocation(location) (the logout's saved tile).
        let actor = self.live.inner.state.actor(*p).map_err(fail)?;
        actor.queue.state.write().entity.location = Some(location(at));
        Ok(())
    }
    fn set_spawn(&mut self, p: &usize, at: Loc) -> Result<()> {
        let p = self.p(p)?;
        crate::world::login::Host::set_spawn_location(self.live, &p, Some(location(at)))
            .map_err(fail)
    }
    fn agility_walk(&mut self, p: &usize, start: Loc, end: Loc, anim: i32) -> Result<()> {
        let p = self.p(p)?;
        let walked = self
            .live
            .content_agility_walk(&p, start, end, anim)
            .map_err(Error::Binding);
        self.live.inner.drain(&p);
        walked
    }
    fn lock(&mut self, p: &usize, ticks: i32) -> Result<()> {
        let p = self.p(p)?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn unlock(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        self.live.inner.state.locks(&p.0).map_err(fail)?.unlock();
        Ok(())
    }
    fn animate(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .entity_visualize(&p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn manual_hit(&mut self, p: &usize, hit: i32) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .timer_manual_hit(
                &p,
                &p,
                hit,
                crate::world::combat_pulse::HitsplatType::Normal,
            )
            .map_err(Error::Binding)
    }
    fn positioned_graphics(&mut self, p: &usize, id: i32, at: Loc) -> Result<()> {
        let p = self.p(p)?;
        self.live.send_positioned_graphic(&p, [id, 0, 0], at);
        Ok(())
    }

    fn attr_int(&mut self, p: &usize, key: &str, default: i32) -> Result<i32> {
        match self.live.inner.attribute(*p, key) {
            None => Ok(default),
            Some(Attr::Int(v)) => Ok(v),
            Some(_) => Err(Error::Throw("java.lang.ClassCastException".into())),
        }
    }
    fn attr_bool(&mut self, p: &usize, key: &str, default: bool) -> Result<bool> {
        match self.live.inner.attribute(*p, key) {
            None => Ok(default),
            Some(Attr::Bool(v)) => Ok(v),
            Some(_) => Err(Error::Throw("java.lang.ClassCastException".into())),
        }
    }
    fn set_attr_int(&mut self, p: &usize, key: &str, value: i32) -> Result<()> {
        self.live.inner.set_attribute(*p, key, Attr::Int(value));
        Ok(())
    }
    fn set_attr_bool(&mut self, p: &usize, key: &str, value: bool) -> Result<()> {
        self.live.inner.set_attribute(*p, key, Attr::Bool(value));
        Ok(())
    }
    fn remove_attr(&mut self, p: &usize, key: &str) -> Result<()> {
        self.live.inner.remove_attribute(*p, key);
        Ok(())
    }
    fn alch_session(&mut self, p: &usize) -> Result<bool> {
        Ok(self.live.inner.attribute(*p, alchemist::SESSION).is_some())
    }
    fn set_alch_session(&mut self, p: &usize, indexer: i32) -> Result<()> {
        // The AlchemistSession object stands as its indexer (a temporary
        // attribute: not saved).
        self.live
            .inner
            .set_attribute(*p, alchemist::SESSION, Attr::Int(indexer));
        Ok(())
    }

    fn random(&mut self, bound: i32) -> Result<i32> {
        if bound < 1 {
            return Ok(0);
        }
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| Error::Binding("RandomFunction.random bound".into()))
    }
    fn shuffle_draw(&mut self, bound: i32) -> Result<i32> {
        // Collections.shuffle's own generator: drawn from the shared one.
        self.random(bound)
    }
    fn dev_mode(&mut self) -> Result<bool> {
        Ok(self.live.walk.hunter.dev)
    }

    fn npc_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        crate::world::hunter::implings::Host::send_chat(
            &mut super::implings::Imp { live: self.live },
            n,
            text,
        )
        .map_err(fail)
    }
    fn find_npc(&mut self, at: Loc, id: i32, distance: i32) -> Result<Option<usize>> {
        // RegionManager.getNpc(location, id, distance): the first local NPC
        // with the id.
        let local = self
            .live
            .local(
                location(at),
                distance,
                crate::world::entity_regions::Select::Npcs,
            )
            .map_err(fail)?;
        Ok(local
            .into_iter()
            .find(|n| {
                self.live
                    .inner
                    .npcs
                    .rows
                    .get(&n.node)
                    .is_some_and(|r| r.id == id)
            })
            .map(|n| n.node))
    }
    fn spawn_npc(&mut self, _: i32, _: Loc, _: bool) -> Result<usize> {
        refuse("NPC.create in the Telekinetic Theatre")
    }
    fn clear_npc(&mut self, n: &usize) -> Result<()> {
        let handle = self.live.inner.state.retain_node(*n).map_err(fail)?;
        self.live.npc_clear(&handle).map_err(fail)
    }

    fn scenery_id(&mut self, s: &Obj) -> Result<i32> {
        Ok(s.0.read().id)
    }
    fn scenery_life(&mut self, s: &Obj, default: i32) -> Result<i32> {
        let attributes = s.0.read().attributes.clone();
        let value = attributes.read().get("life").cloned();
        match value {
            None => Ok(default),
            Some(crate::player::attributes::AttributeValue::Int(v)) => Ok(v),
            Some(_) => Err(Error::Throw("java.lang.ClassCastException".into())),
        }
    }
    fn set_scenery_life(&mut self, s: &Obj, life: i32) -> Result<()> {
        let attributes = s.0.read().attributes.clone();
        attributes.write().set(
            "life",
            Some(crate::player::attributes::AttributeValue::Int(life)),
        );
        Ok(())
    }
    fn replace_scenery(&mut self, s: &Obj, to: i32, ticks: i32) -> Result<()> {
        let s = &s.0;
        use crate::world::scenery::{self as builder, ReplaceMode};
        // SceneryBuilder.replace(object, object.transform(id)[, ticks]).
        let walk = &mut self.live.walk;
        let construct = crate::world::scenery_node::transform(
            &mut walk.scene.definitions,
            s,
            to,
            None,
            None,
            None,
        )
        .map_err(fail)?;
        let mode = if ticks < 0 {
            ReplaceMode::default()
        } else {
            ReplaceMode::Temporary { clip: true, ticks }
        };
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(&mut world, Some(s), Some(&construct), mode)
            .map(|_| ())
            .map_err(fail)
    }

    fn pulse_running(&mut self, pulse: WorldPulse) -> Result<bool> {
        Ok(self.pulse(pulse).running)
    }
    fn pulse_start(&mut self, pulse: WorldPulse) -> Result<()> {
        // restart(), start(), GameWorld.getPulser().submit(pulse).
        let s = self.pulse(pulse);
        s.ticks_passed = 0;
        s.running = true;
        s.submitted = true;
        Ok(())
    }
    fn pulse_stop(&mut self, pulse: WorldPulse) -> Result<()> {
        self.pulse(pulse).running = false;
        Ok(())
    }
    fn pulse_delay(&mut self, pulse: WorldPulse, delay: i32) -> Result<()> {
        self.pulse(pulse).delay = delay;
        Ok(())
    }
    fn submit_points_pulse(&mut self, p: &usize) -> Result<()> {
        // GameWorld.getPulser().submit(new Pulse(1, player)): its first
        // pulse() a tick later (`mta_tick`).
        let due = self.live.inner.ticks.wrapping_add(1);
        self.live.round.mta.points.push((*p, due));
        Ok(())
    }
    fn register_borders(
        &mut self,
        room: Room,
        [x1, y1, x2, y2, plane]: [i32; 5],
        zero: bool,
    ) -> Result<()> {
        let zone = self.zone(room)?;
        let borders = Borders::with_plane_check(x1, y1, x2, y2, plane, zero);
        zone.register(self.live, &borders).map_err(fail)
    }

    fn ground_create(&mut self, g: &GroundRef) -> Result<()> {
        let manager = self.live.walk.ground.manager.clone();
        crate::world::ground_manager::create(self.live, &manager, Some(g.0.clone()))
            .map(|_| ())
            .map_err(fail)
    }
    fn ground_destroy(&mut self, g: &GroundRef) -> Result<()> {
        let manager = self.live.walk.ground.manager.clone();
        crate::world::ground_manager::destroy(self.live, &manager, Some(g.0.clone()))
            .map(|_| ())
            .map_err(fail)
    }
    fn ground_dragonstone(&mut self, p: &usize, at: Loc) -> Result<GroundRef> {
        // new GroundItem(new Item(6903), location, player) { isAutoSpawn,
        // isActive, isRemainPrivate: true; respawn: the respawn pulse }.
        let player = self.p(p)?;
        let item = self.native_item(enchanting::DRAGONSTONE, 1);
        let g = crate::world::ground_item::construct(
            self.live,
            &item,
            Some(location(at)),
            200,
            Some(player.0.clone()),
        )
        .map_err(fail)?;
        g.write().remain_private = true;
        self.live.walk.ground.mta_stones.push(g.clone());
        Ok(GroundRef(g))
    }
    fn ground_set_dropper(&mut self, g: &GroundRef, p: &usize) -> Result<()> {
        let player = self.p(p)?;
        g.0.write().dropper = Some(player.0.clone());
        Ok(())
    }
    fn spawns(&mut self, p: &usize) -> Result<&mut Option<Vec<GroundRef>>> {
        let player = self.p(p)?;
        let name = self.live.inner.slot(&player).name.clone();
        Ok(self.live.round.mta.spawns.entry(name).or_insert(None))
    }

    fn theatre(&mut self, _: &usize) -> Result<Option<telekinetic::Theatre<GroundRef, usize>>> {
        refuse("TelekineticZone.getZone (the Telekinetic Theatre)")
    }
    fn set_theatre(
        &mut self,
        _: &usize,
        _: Option<telekinetic::Theatre<GroundRef, usize>>,
    ) -> Result<()> {
        refuse("TelekineticZone.setZone (the Telekinetic Theatre)")
    }
    fn theatre_region(&mut self, _: Option<&usize>) -> Result<Loc> {
        refuse("TelekineticZone's DynamicRegion.create(13463) (the Telekinetic Theatre)")
    }
    fn statue_new(&mut self, _: &usize, _: Loc) -> Result<GroundRef> {
        refuse("TelekineticZone's statue (the Telekinetic Theatre)")
    }
    fn ground_location(&mut self, g: &GroundRef) -> Result<Loc> {
        g.0.read()
            .location
            .as_ref()
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn find_path(&mut self, _: Loc, _: Loc) -> Result<(bool, bool, i32)> {
        refuse("Pathfinder.find for the Telekinetic Theatre's statue")
    }
    fn submit_mover(&mut self, _: &usize, _: telekinetic::Dir) -> Result<()> {
        refuse("TelekineticZone's statue mover (the Telekinetic Theatre)")
    }
    fn camera(&mut self, _: &usize, _: mta::Camera, _: [i32; 5]) -> Result<()> {
        refuse("TelekineticZone's camera (the Telekinetic Theatre)")
    }
}

/// A room of the arena as a MapZone of the live world.
pub struct MtaArea(pub Room);

impl MtaArea {
    fn player(host: &mut Live, entity: &NodeHandle) -> zones::Result<Option<usize>> {
        Ok(match zones::Host::kind(host, entity)? {
            EntityKind::Player => Some(entity.node),
            _ => None,
        })
    }
}

fn zerr(e: Error) -> zones::Error {
    match e {
        Error::Null => zones::Error::Null,
        other => zones::Error::Binding(format!("{other:?}")),
    }
}

impl zones::Behavior<Live> for MtaArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn configure(&self, _: &Zone<Live>, host: &mut Live) -> zones::Result<()> {
        mta::configure(&mut Arena { live: host }, self.0.for_zone()).map_err(zerr)
    }
    fn enter(
        &self,
        zone: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
    ) -> zones::Result<bool> {
        let mut h = Arena { live: host };
        let Some(p) = Self::player(h.live, entity)? else {
            // The NPCs: the playground's and the chamber's guardian lookup,
            // then MapZone's enter.
            match self.0 {
                Room::Alchemist => alchemist::enter_npc(&mut h).map_err(zerr)?,
                Room::Enchanting => enchanting::enter_npc(&mut h).map_err(zerr)?,
                _ => true,
            };
            return zones::base_enter(zone, h.live, entity);
        };
        match self.0 {
            Room::Alchemist => alchemist::enter(&mut h, &p),
            Room::Enchanting => enchanting::enter(&mut h, &p),
            Room::Graveyard => graveyard::enter(&mut h, &p),
            Room::Telekinetic => telekinetic::enter(&mut h, &p),
        }
        .map_err(zerr)?;
        zones::base_enter(zone, h.live, entity)
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        logout: bool,
    ) -> zones::Result<bool> {
        let mut h = Arena { live: host };
        let Some(p) = Self::player(h.live, entity)? else {
            return Ok(true);
        };
        match self.0 {
            Room::Alchemist => alchemist::leave(&mut h, &p, logout),
            Room::Enchanting => enchanting::leave(&mut h, &p, logout),
            Room::Graveyard => graveyard::leave(&mut h, &p, logout),
            Room::Telekinetic => telekinetic::leave(&mut h, &p, logout),
        }
        .map_err(zerr)
    }
    fn teleport(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        kind: i32,
        _: Option<&<Live as zones::Host>::Target>,
    ) -> zones::Result<bool> {
        let mut h = Arena { live: host };
        let Some(p) = Self::player(h.live, entity)? else {
            return Ok(true);
        };
        mta::zone_teleport(&mut h, &p, kind).map_err(zerr)
    }
    fn death(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        _: Option<&NodeHandle>,
    ) -> zones::Result<bool> {
        if self.0 != Room::Graveyard {
            return Ok(false);
        }
        let mut h = Arena { live: host };
        let Some(p) = Self::player(h.live, entity)? else {
            return Ok(false);
        };
        graveyard::death(&mut h, &p).map_err(zerr)
    }
}

impl Live {
    /// `MageTrainingArenaPlugin.newInstance`'s parts bound here (see the
    /// module), when the class is in the scan.
    pub fn install_mta(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&mta::PLUGIN_CLASS) {
            return Ok(());
        }
        let err = |e: &dyn std::fmt::Debug| format!("{}: {e:?}", mta::PLUGIN_CLASS);
        // MTAType's class load builds the zones (EnchantingZone's static
        // BONUS_SHAPE first).
        enchanting::class_load(&mut Arena { live: self }).map_err(|e| err(&e))?;
        for room in [Room::Alchemist, Room::Enchanting, Room::Graveyard] {
            let zone = Zone::new(
                Some(room.name()),
                false,
                &[Restriction::RandomEvents, Restriction::Followers],
                MtaArea(room),
            );
            // ZoneType.SAFE.
            zone.set_zone_type(1);
            self.round.mta.zones.push((room, zone));
        }
        let plugin = option_handler::Handler::new(mta::PLUGIN_CLASS, MtaPlugin);
        self.round.mta.handler = Some(plugin.clone());
        let property = Property::OptionHandler(plugin);
        for step in mta::new_instance_order() {
            match step {
                mta::Install::Scenery(id, key) => {
                    let definition = self.walk.scene.definitions.for_id(id);
                    let handlers = definition.read().handlers.clone();
                    handlers.write().insert(key.to_owned(), property.clone());
                }
                mta::Install::Item(id, key) => {
                    let definition = self.inner.items.for_id(id);
                    definition
                        .write()
                        .handlers
                        .insert(key.to_owned(), property.clone());
                }
                mta::Install::Npc(id, key) => {
                    // NPCDefinition.forId(id).getHandlers().put(key, this):
                    // the deferred call reaches `mta_npc_option`
                    // (super::super::ported::npc_options).
                    self.put_content_npc_handler(id, key, mta::PLUGIN_CLASS);
                }
                mta::Install::Configure(Type::Telekinetic) => {
                    // The static theatre's region copy: skipped (see the
                    // module).
                }
                mta::Install::Configure(t) => {
                    let zone = self
                        .round
                        .mta
                        .zones
                        .iter()
                        .find(|(r, _)| *r == t.room())
                        .map(|(_, z)| z.clone())
                        .ok_or_else(|| err(&"no zone"))?;
                    zone.configure(self).map_err(|e| err(&e))?;
                }
                // The dialogues and spells are their own ports.
                mta::Install::Define(_) => {}
            }
        }
        self.round.mta.installed = true;
        self.walk.mta_installed = true;
        Ok(())
    }

    /// Whether this option handler is MageTrainingArenaPlugin.
    pub fn is_mta_plugin(handler: &option_handler::Handle) -> bool {
        handler.read().value::<MtaPlugin>().is_some()
    }

    /// `MageTrainingArenaPlugin.handle(player, node, option)`.
    pub fn mta_handle(
        &mut self,
        p: &P,
        id: i32,
        at: Loc,
        ground: bool,
        option: &str,
    ) -> Result<bool> {
        if id == telekinetic::STATUE || Type::for_id(id) == Some(Type::Telekinetic) {
            return refuse(&format!(
                "MageTrainingArenaPlugin's '{option}' on {id} (the Telekinetic Theatre)"
            ));
        }
        let node = mta::Node {
            id,
            location: at,
            ground,
        };
        let mut h = Arena { live: self };
        let handled = mta::handle(&mut h, &p.node(), &node, option);
        self.inner.drain(p);
        handled
    }

    /// A room's `interact(player, target, option)` from the zone monitor
    /// (super::super::content_zones' deferred call for a scenery, the item
    /// zone check for an inventory or ground item).
    pub fn mta_interact(
        &mut self,
        p: &P,
        room: Room,
        id: i32,
        name: Option<&str>,
        option: &str,
        scenery: Option<&Scenery>,
    ) -> Result<bool> {
        let object = scenery.cloned().map(Obj);
        let scenery = object.as_ref();
        let mut h = Arena { live: self };
        let node = p.node();
        let taken = match room {
            Room::Alchemist => alchemist::interact(&mut h, &node, id, name, option, scenery),
            Room::Enchanting => enchanting::interact(&mut h, &node, id),
            Room::Graveyard => graveyard::interact(&mut h, &node, id, scenery),
            Room::Telekinetic => refuse("TelekineticZone.interact (the Telekinetic Theatre)"),
        };
        self.inner.drain(p);
        taken
    }

    /// The room a recorded zone's class names, when the arena is installed
    /// here (super::super::content_zones).
    pub fn mta_room(&self, class: &str) -> Option<Room> {
        if !self.round.mta.installed {
            return None;
        }
        room_of_class(class)
    }

    /// EnchantSpell's `Shapes.forItem(item) == BONUS_SHAPE`.
    pub fn mta_shape_is_bonus(&mut self, item: i32) -> Option<bool> {
        enchanting::shape_is_bonus(&mut Arena { live: self }, item)
    }

    /// EnchantSpell's `EnchantingZone.ZONE.incrementPoints(player, index,
    /// points)`.
    pub fn mta_enchant_points(&mut self, p: &P, index: i32, points: i32) -> Result<()> {
        let mut h = Arena { live: self };
        let done = mta::increment_points(&mut h, &p.node(), Room::Enchanting, index, points);
        self.inner.drain(p);
        done
    }

    /// The shop components closed since the last drain: `viewers.remove`.
    fn mta_shop_drain_closed(&mut self) {
        for p in std::mem::take(&mut self.inner.mta_shop_closed) {
            mta::shop::close(&mut Arena { live: self }, &p);
        }
    }

    /// `MageTrainingArenaPlugin.SHOP.open(player)` (the rewards guardian's
    /// "trade-with" reaches it through `mta::handle`; RewardsGuardianDialogue
    /// through super::super::ported::mta_dialogues).
    pub fn mta_shop_open(&mut self, p: &P) -> Result<()> {
        self.mta_shop_drain_closed();
        let opened = mta::shop::open(&mut Arena { live: self }, &p.node());
        self.inner.drain(p);
        opened
    }

    /// `MTAShopPlugin.handle(player, component, opcode, button, slot,
    /// itemId)`.
    pub fn mta_shop_button(&mut self, p: &P, opcode: i32, slot: i32) -> Result<bool> {
        self.mta_shop_drain_closed();
        let handled =
            mta::shop::component_handle(&mut Arena { live: self }, &p.node(), opcode, slot);
        self.inner.drain(p);
        handled
    }

    /// The rooms' pulses and the dragonstones' respawns, once a tick (see
    /// the module's deviation).
    pub fn mta_tick(&mut self) -> std::result::Result<(), String> {
        if !self.round.mta.installed {
            return Ok(());
        }
        self.mta_shop_drain_closed();
        // The shop's points pulses (Pulse(1, player): once, then done; a
        // pulse whose player is gone is stopped by Pulse.update).
        let now = self.inner.ticks;
        let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut self.round.mta.points)
            .into_iter()
            .partition(|(_, tick)| *tick <= now);
        self.round.mta.points = wait;
        for (p, _) in due {
            if !self.inner.players.contains_key(&p) {
                continue;
            }
            let mut h = Arena { live: self };
            mta::shop::points_pulse(&mut h, &p)
                .map_err(|e| format!("MTAShop points pulse: {e:?}"))?;
            if let Ok(player) = self.inner.state.retain_node(p) {
                self.inner.drain(&P(player));
            }
        }
        // The restock pulse (Pulse(100), never done).
        self.round.mta.restock_ticks += 1;
        if self.round.mta.restock_ticks >= mta::shop::RESTOCK_DELAY {
            self.round.mta.restock_ticks = 0;
            mta::shop::restock(&mut Arena { live: self })
                .map_err(|e| format!("MTAShop restock pulse: {e:?}"))?;
        }
        // The dragonstones whose `respawn()` the ground manager called.
        for g in std::mem::take(&mut self.walk.ground.mta_respawned) {
            self.mta_stone_respawn(&g)?;
        }
        let now = self.inner.ticks;
        let due: Vec<Ground> = {
            let respawns = &mut self.round.mta.respawns;
            let (due, wait): (Vec<_>, Vec<_>) =
                respawns.drain(..).partition(|(_, tick)| *tick <= now);
            *respawns = wait;
            due.into_iter().map(|(g, _)| g).collect()
        };
        for g in due {
            // The respawn pulse's `GroundItemManager.create(item)`.
            Arena { live: self }
                .ground_create(&GroundRef(g))
                .map_err(|e| format!("{}$respawn: {e:?}", enchanting::CLASS))?;
        }
        for pulse in [
            WorldPulse::Alchemist,
            WorldPulse::Enchanting,
            WorldPulse::Graveyard,
        ] {
            let s = &mut self.round.mta.pulses[pulse_index(pulse)];
            if !s.submitted {
                continue;
            }
            if !s.running {
                s.submitted = false;
                continue;
            }
            if s.delay == 0 {
                s.delay = match pulse {
                    WorldPulse::Alchemist => {
                        if self.walk.hunter.dev {
                            alchemist::DEV_PULSE_DELAY
                        } else {
                            alchemist::PULSE_DELAY
                        }
                    }
                    WorldPulse::Enchanting => enchanting::PULSE_DELAY,
                    WorldPulse::Graveyard => graveyard::PULSE_DELAY,
                };
            }
            let s = &mut self.round.mta.pulses[pulse_index(pulse)];
            s.ticks_passed += 1;
            if s.ticks_passed < s.delay {
                continue;
            }
            s.ticks_passed = 0;
            let mut h = Arena { live: self };
            let result = match pulse {
                WorldPulse::Alchemist => alchemist::pulse(&mut h),
                WorldPulse::Enchanting => enchanting::pulse(&mut h),
                WorldPulse::Graveyard => graveyard::pulse(&mut h),
            };
            let s = &mut self.round.mta.pulses[pulse_index(pulse)];
            match result {
                Ok(true) => {
                    s.running = false;
                    s.submitted = false;
                }
                Ok(false) => {
                    if !s.running {
                        s.submitted = false;
                    }
                }
                Err(e) => {
                    // Pulse.update catches the exception and stops.
                    s.running = false;
                    s.submitted = false;
                    return Err(format!("{} pulse: {e:?}", pulse.name()));
                }
            }
        }
        Ok(())
    }

    /// A dragonstone's `respawn()`: its respawn pulse submitted
    /// (`Pulse(devMode ? 45 : RandomFunction.random(700, 800))`).
    pub fn mta_stone_respawn(&mut self, g: &Ground) -> std::result::Result<(), String> {
        let delay = enchanting::respawn_delay(&mut Arena { live: self })
            .map_err(|e| format!("{}$respawn: {e:?}", enchanting::CLASS))?;
        let due = self.inner.ticks.wrapping_add(delay);
        self.round.mta.respawns.push((g.clone(), due));
        Ok(())
    }
}
