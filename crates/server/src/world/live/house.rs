//! Player-owned houses in the live world (`world::construction::build` and
//! `world::construction::visit`): entering a house through a town portal
//! (PortalOptionPlugin and its "con:portal" dialogue), the house built as
//! DynamicRegions of the live scene, HouseZone on the zone monitor, the
//! building-mode toggle and leaving (ConstructionInterface's 398 buttons, the
//! house portal's "enter"), the load interface 399 with its closing pulse
//! and the house teardown pulse.
//!
//! [`Visitor`] is the library's `Visit` and `Town` host over the live world
//! (a friend's house is its name prompt, [`super::talk::Script::Friend`]).
//! Refused by name (docs/construction.md): a
//! servant, StaySeated (a seated player), an NPC, familiar or ground item on
//! an instance being unloaded (super::regions).
use super::{P, host::Live};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    player::attributes::{AttributeLocation, AttributeObject, AttributeValue},
    pulses,
    world::{
        animation::{Animation, Priority},
        construction::{
            self, Error, Result,
            build::{Builder, Regions, dynamic_error},
            servant, tables,
            town::{self, Town},
            visit::{self, House, Visit},
        },
        content_api as api,
        dialogue::{self as d, Arg, Lines, Plugin, PluginBody},
        doors::Location,
        dynamic_region,
        interface_listeners::{Button, Callback},
        player_walk::{Node, NodeHandle},
        region, region_activity,
        scene::World,
        zones::{self, Zone, ZoneType},
    },
};
use std::{any::Any, collections::BTreeMap};

/// PortalOptionPlugin's class, its dialogue's key name and the house's own
/// exit portal (`world::construction::town`).
pub use construction::town::{HOUSE_PORTAL, PORTAL_CLASS, PORTAL_DIALOGUE};
/// ConstructionInterface's class and POH_HOUSE_OPTIONS_398.
pub const INTERFACE_CLASS: &str = "content.global.skill.construction.ConstructionInterface";
pub const HOUSE_OPTIONS: i32 = 398;
const BUILD_MODE_ON: i32 = 14;
const BUILD_MODE_OFF: i32 = 1;
const EXPEL_GUESTS: i32 = 15;
const LEAVE_HOUSE: i32 = 13;

/// The pulses a visit submitted.
pub enum Pending {
    /// HouseManager's 1-tick pulse closing the load interface.
    Close(Node),
    /// HouseZone's 1-tick teardown pulse.
    Teardown(House, i32, i32),
    /// checkForAndSpawnServant's 1-tick pulse (HouseManager$2).
    Spawn(Node, House),
    /// HouseServantDialogue's return pulse (`$1` sawmill, `$2` bank) after
    /// its delay.
    Return(Node, House, servant::Return, i32),
}

/// The live state of the houses beyond the managers
/// (super::construction::HouseWorld).
#[derive(Default)]
pub struct Visits {
    /// Each owner's HouseZone.
    pub zones: BTreeMap<Node, Zone<Live>>,
    /// The "houselogout" listener's exit location, by player.
    pub logout: BTreeMap<Node, Option<Location>>,
    pub pulses: Vec<(pulses::Handle, Pending)>,
    /// PortalOptionPlugin's handler object, once installed.
    pub portal: Option<option_handler::Handle>,
    /// Each house's servant NPC (super::servants).
    pub servants: Vec<super::servants::ServantNpc>,
}

pub(super) fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Service(format!("{e:?}"))
}
fn zfail(e: zones::Error) -> Error {
    match e {
        zones::Error::Null => Error::Null,
        other => dynamic_error(other),
    }
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Service(format!(
        "not ported in the live world: {what}"
    )))
}

/// The `poh_entry` attribute's HouseManager.
pub struct EntryHouse(pub House);
impl AttributeObject for EntryHouse {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn java_string(&self) -> String {
        "content.global.skill.construction.HouseManager".into()
    }
}

/// HouseZone's members on the live zone monitor: the house's own.
pub struct HouseZone(pub House);
impl zones::Behavior<Live> for HouseZone {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn enter(
        &self,
        zone: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
    ) -> zones::Result<bool> {
        if host.inner.players.contains_key(&entity.node) {
            let p = P(entity.clone());
            visit::zone_enter(&mut Visitor { live: host }, &self.0, &p).map_err(zone_error)?;
        }
        zones::base_enter(zone, host, entity)
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        logout: bool,
    ) -> zones::Result<bool> {
        if !host.inner.players.contains_key(&entity.node) {
            return Ok(true);
        }
        let p = P(entity.clone());
        visit::zone_leave(&mut Visitor { live: host }, &self.0, &p, logout).map_err(zone_error)
    }
    fn death(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        _: Option<&NodeHandle>,
    ) -> zones::Result<bool> {
        if !host.inner.players.contains_key(&entity.node) {
            return Ok(false);
        }
        let p = P(entity.clone());
        visit::zone_death(&mut Visitor { live: host }, &p).map_err(zone_error)
    }
    fn move_entity(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        _: Option<&Location>,
        _: Option<&Location>,
    ) -> zones::Result<bool> {
        if !host.inner.players.contains_key(&entity.node) {
            return Ok(true);
        }
        let p = P(entity.clone());
        visit::zone_move(&mut Visitor { live: host }, &p).map_err(zone_error)
    }
}
fn zone_error(e: Error) -> zones::Error {
    match e {
        Error::Null => zones::Error::Null,
        other => zones::Error::Binding(format!("HouseZone: {other:?}")),
    }
}

/// `Build`'s services of a house instance: a new house never holds an
/// entity, so only the error log is reached.
#[derive(Default)]
pub struct LiveBuild {
    log: Vec<String>,
}
impl<A: crate::world::scene::Assets> dynamic_region::Build<A> for LiveBuild {
    fn update_scene_graph(
        &mut self,
        _: &mut crate::world::scene::Scene<A>,
        _: &NodeHandle,
    ) -> zones::Result<()> {
        Err(zones::Error::Binding(
            "a new house region holds no player".into(),
        ))
    }
    fn npc_location(
        &mut self,
        _: &mut crate::world::scene::Scene<A>,
        _: &NodeHandle,
    ) -> zones::Result<Location> {
        Err(zones::Error::Binding(
            "a house template holds no NPC".into(),
        ))
    }
    fn copy_npc(
        &mut self,
        _: &mut crate::world::scene::Scene<A>,
        _: &NodeHandle,
        _: Location,
    ) -> zones::Result<()> {
        Err(zones::Error::Binding(
            "a house template holds no NPC".into(),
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

/// The library's host over the live world.
pub struct Visitor<'a> {
    pub live: &'a mut Live,
}
impl Visitor<'_> {
    fn attributes(&mut self, p: &P) -> crate::player::owned::Attributes {
        self.live.inner.canonical(p).player.attributes()
    }
    fn zone_of(&mut self, house: &House) -> Result<Zone<Live>> {
        let owner = self.live.house_owner(house).ok_or(Error::Null)?;
        Ok(self.live.house_zone(owner, house))
    }
}
impl construction::Host for Visitor<'_> {
    fn region_load(&mut self, region: i32) -> Result<()> {
        self.live.region(region);
        Ok(())
    }
    fn log(&mut self, origin: &str, level: &str, message: &str) {
        self.live
            .inner
            .log_line(format!("{origin} {level} {message}"));
    }
    fn static_level(&mut self, _: i32) -> Result<i32> {
        Err(Error::Service(
            "no level is read while a house is visited".into(),
        ))
    }
}
impl Builder for Visitor<'_> {
    type A = crate::world::scene::CacheAssets;
    type S = super::walk::Maps;
    type B = LiveBuild;
    fn with_world<T>(
        &mut self,
        f: impl FnOnce(&mut World<'_, Self::A, Self::S>, &mut Self::B) -> Result<T>,
    ) -> Result<T> {
        let mut build = LiveBuild::default();
        let result = {
            let walk = &mut self.live.walk;
            let mut world = walk.scene.context(&mut walk.maps);
            f(&mut world, &mut build)
        };
        for line in build.log {
            self.live.inner.log_line(line);
        }
        result
    }
    fn flag_active(&mut self, region: &region::Handle) -> Result<()> {
        dynamic_region::flag_active(self.live, region).map_err(zfail)
    }
    fn link(&mut self, house: &region::Handle, dungeon: &region::Handle) -> Result<()> {
        dynamic_region::link(self.live, house, std::slice::from_ref(dungeon)).map_err(zfail)
    }
    fn configure_zone(&mut self, _: &Regions) -> Result<()> {
        Err(Error::Service(
            "visit::construct configures the zone".into(),
        ))
    }
}
impl Town for Visitor<'_> {
    fn set_portal(&mut self, player: &P, id: i32) -> Result<()> {
        self.live
            .inner
            .canonical(player)
            .player
            .attributes()
            .set_value("con:portal", Some(AttributeValue::Int(id)));
        Ok(())
    }
    fn portal(&mut self, player: &P) -> Result<i32> {
        self.live
            .inner
            .canonical(player)
            .player
            .attributes()
            .integer("con:portal", -1)
            .map_err(|_| Error::Cast)
    }
    fn open_portal_dialogue(&mut self, player: &P) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let key = d::Registry::<Live>::dialogue_key(&d::text(PORTAL_DIALOGUE));
        let opened = interpreter.open(self.live, key, &[]);
        self.live.inner.drain(player);
        opened.map(|_| ()).map_err(fail)
    }
    fn end_portal_dialogue(&mut self, player: &P) -> Result<()> {
        // DialoguePlugin.end(): the interpreter's close (the dialogue has
        // already ended).
        let interpreter = self.live.interpreter_of(player);
        let closed = interpreter.close(self.live);
        self.live.inner.drain(player);
        closed.map(|_| ()).map_err(fail)
    }
    fn is_ironman(&mut self, player: &P) -> Result<bool> {
        Ok(self
            .live
            .inner
            .canonical(player)
            .player
            .ironman()
            .is_ironman())
    }
    fn open_friend_input(&mut self, player: &P, prompt: &str) -> Result<()> {
        self.live.friend_prompt(player, prompt).map_err(fail)
    }
    fn active_player(&mut self, name: &str) -> Result<Option<P>> {
        let repository = self.live.repository.clone();
        Ok(repository.get_player_by_name(self.live, Some(name)))
    }
    fn username(&mut self, player: &P) -> Result<String> {
        Ok(self.live.inner.slot(player).name.clone())
    }
    fn set_owner_name(&mut self, friend: &P, name: &str) -> Result<()> {
        self.live
            .inner
            .canonical(friend)
            .player
            .attributes()
            .set_value("poh_owner", Some(AttributeValue::Text(name.to_owned())));
        Ok(())
    }
    fn house_changed(&mut self, player: &P) -> Result<()> {
        self.live.house_saved(player)
    }
}

impl Visit for Visitor<'_> {
    type P = P;
    fn own_house(&mut self, player: &P) -> Result<House> {
        Ok(self.live.house_of(player))
    }
    fn entry_house(&mut self, player: &P) -> Result<Option<House>> {
        Ok(match self.attributes(player).get("poh_entry") {
            Some(AttributeValue::Object(o)) => {
                o.as_any().downcast_ref::<EntryHouse>().map(|e| e.0.clone())
            }
            None => None,
            Some(_) => return Err(Error::Cast),
        })
    }
    fn set_entry_house(&mut self, player: &P, house: &House) -> Result<()> {
        let value = AttributeValue::Object(std::sync::Arc::new(EntryHouse(house.clone())));
        self.attributes(player).set_value("poh_entry", Some(value));
        Ok(())
    }
    fn set_original_location(&mut self, player: &P, location: Option<Location>) -> Result<()> {
        let value = location.map(|l| {
            let [x, y, z] = l.coordinates();
            AttributeValue::Location(AttributeLocation::new(x, y, z))
        });
        self.attributes(player)
            .set_value(visit::ORIGINAL_LOCATION, value);
        Ok(())
    }
    fn remove_original_location(&mut self, player: &P) -> Result<()> {
        // ContentAPI removeAttribute strips "/save:" before removing: the
        // stored "/save:original-loc" stays, as in the original.
        let node = self.live.content_api_player(&player.0).map_err(fail)?;
        self.live
            .with_content_api(|h| api::state::remove_attribute(h, &node, visit::ORIGINAL_LOCATION))
            .map_err(fail)
    }
    fn attribute(&mut self, player: &P, key: &str) -> Result<bool> {
        self.attributes(player)
            .boolean(key, false)
            .map_err(|_| Error::Cast)
    }
    fn location(&mut self, player: &P) -> Result<Option<Location>> {
        self.live
            .inner
            .state
            .node_location(player.node())
            .map_err(fail)
    }
    fn teleport_location(&mut self, player: &P) -> Result<Option<Location>> {
        let actor = self.live.inner.state.actor(player.node()).map_err(fail)?;
        let to = actor.queue.state.read().entity.teleport_location.clone();
        Ok(to)
    }
    fn set_teleport(&mut self, player: &P, location: Option<Location>) -> Result<()> {
        let actor = self.live.inner.state.actor(player.node()).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location = location;
        Ok(())
    }
    fn lock(&mut self, player: &P, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&player.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut crate::world::action_locks::Clock)
            .map_err(fail)
    }
    fn debug(&mut self, player: &P, text: &str) -> Result<()> {
        // Player.debug: a message to a debugging administrator.
        if d::Host::is_debug(self.live, &player.0).map_err(fail)? {
            self.message(player, text)?;
        }
        Ok(())
    }
    fn message(&mut self, player: &P, text: &str) -> Result<()> {
        self.live.inner.message(player, text).map_err(fail)?;
        self.live.inner.drain(player);
        Ok(())
    }
    fn animate_reset(&mut self, player: &P) -> Result<()> {
        self.live
            .entity_visualize(
                player,
                Some(Animation::with(-1, 0, Some(Priority::High))),
                None,
            )
            .map_err(fail)?;
        Ok(())
    }
    fn open_load_interface(&mut self, player: &P) -> Result<()> {
        self.live
            .content_open_interface(&player.0, visit::LOAD_INTERFACE)
            .map_err(fail)?;
        // playAudio(player, POH_TELEPORT_984): once, no delay.
        self.live.inner.queue_native(
            player,
            rs09_protocol::game::updates::synth_sound(visit::TELEPORT_SOUND, 1, 0),
        );
        self.live
            .house_submit(Some(player.node()), Pending::Close(player.node()))
    }
    fn spawn_servant(&mut self, player: &P, house: &House) -> Result<()> {
        self.live.house_submit(
            Some(player.node()),
            Pending::Spawn(player.node(), house.clone()),
        )
    }
    fn set_varp(&mut self, player: &P, varp: i32, value: i32) -> Result<()> {
        self.live
            .inner
            .variables(player, |ctx, owner| {
                crate::player::variables::set_varp(ctx, Some(owner), varp, value, false)
            })
            .map_err(fail)
    }
    fn unlock_music(&mut self, player: &P, id: i32) -> Result<()> {
        zones::Host::music_unlock(self.live, &player.0, id, Some(true)).map_err(zfail)
    }
    fn unseat(&mut self, player: &P, forced: bool) -> Result<()> {
        // StaySeated.unseat (super::workshop).
        self.live.stay_seated_unseat(player, forced)
    }
    fn players_on(&mut self, region: &region::Handle, z: usize) -> Result<Vec<P>> {
        // A guest who logged out in the house stays in its chunk's list:
        // HouseZone's logout listener moves it to the portal's exit before
        // Entity.clear removes it from the exit's chunk. The original's
        // expelGuests then calls leave on that cleared player, a no-op (it
        // is at the exit, not in the house); live its slot is gone, so it
        // is left out.
        let mut players = Vec::new();
        for n in dynamic_region::assemble_player_list(region, z).map_err(zfail)? {
            let p = P(n.ok_or(Error::Null)?);
            if self.live.inner.players.contains_key(&p.node()) {
                players.push(p);
            }
        }
        Ok(players)
    }
    fn region_at(&mut self, location: &Location) -> Result<region::Handle> {
        let [x, y, _] = location.coordinates();
        Ok(self.live.walk.scene.region(((x >> 6) << 8) | (y >> 6)))
    }
    fn is_active(&mut self, region: &region::Handle) -> Result<bool> {
        Ok(region_activity::is_active(region))
    }
    fn register_region(&mut self, house: &House, id: i32) -> Result<()> {
        let zone = self.zone_of(house)?;
        zone.set_zone_type(ZoneType::Poh.id());
        zone.register_region(self.live, id).map_err(zfail)
    }
    fn unregister_region(&mut self, house: &House, id: i32) -> Result<()> {
        let zone = self.zone_of(house)?;
        zone.unregister_region(self.live, id).map_err(zfail)
    }
    fn register_logout(&mut self, player: &P, exit: Option<Location>) -> Result<()> {
        self.live
            .inner
            .houses
            .visits
            .logout
            .insert(player.node(), exit);
        Ok(())
    }
    fn clear_logout(&mut self, player: &P) -> Result<()> {
        self.live.inner.houses.visits.logout.remove(&player.node());
        Ok(())
    }
    fn remove_timer(&mut self, player: &P, identifier: &str) -> Result<()> {
        // StaySeated's timer runs in super::workshop.
        if identifier == visit::STAY_SEATED {
            return self.live.stay_seated_remove(player);
        }
        super::timers::remove_timer(self.live, &player.0, identifier).map_err(fail)
    }
    fn remove_all(&mut self, player: &P, item: i32, beast_of_burden: bool) -> Result<()> {
        if beast_of_burden {
            // removeAll(BoB): nothing without a familiar (hasFamiliar, read
            // from the live familiar managers; ContentAPI's member is not
            // bound live). A beast of burden's container is not reached.
            if !self.live.has_familiar_of(player.node()) {
                return Ok(());
            }
            return refuse("HouseZone's removeAll from a beast of burden's container");
        }
        let node = self.live.content_api_player(&player.0).map_err(fail)?;
        let container = if beast_of_burden {
            api::Container::BoB
        } else {
            api::Container::Inventory
        };
        self.live
            .with_content_api(|h| {
                api::items::remove_all(h, &node, &api::Value::Int(item), container)
            })
            .map_err(fail)?;
        Ok(())
    }
    fn stop_moving(&mut self, player: &P) -> Result<()> {
        // getPulseManager().clear(), getWalkingQueue().reset() and the
        // ClearMinimapFlag packet.
        let node = player.node();
        self.live
            .with_walk(|world| world.clear_pulses(node))
            .map_err(fail)?;
        self.live.walk_reset(player).map_err(fail)?;
        self.live.inner.queue_native(
            player,
            rs09_protocol::game::Frame {
                opcode: 153,
                payload: vec![],
            },
        );
        Ok(())
    }
    fn submit_teardown(&mut self, house: &House, region: i32, dungeon: i32) -> Result<()> {
        self.live
            .house_submit(None, Pending::Teardown(house.clone(), region, dungeon))
    }
    fn remove_region(&mut self, id: i32) -> Result<()> {
        dynamic_region::remove_region(self.live, id).map_err(zfail)
    }
    fn region_by_id(&mut self, id: i32) -> Result<region::Handle> {
        Ok(self.live.walk.scene.region(id))
    }
    fn flag_inactive(&mut self, region: &region::Handle) -> Result<()> {
        dynamic_region::flag_inactive(self.live, region, false)
            .map(|_| ())
            .map_err(zfail)
    }
}

/// PortalOptionPlugin's handler object on the portal definitions.
#[derive(Clone, Copy, Debug)]
pub struct PortalPlugin;
impl option_handler::NativeOptionHandler for PortalPlugin {}

/// PortalOptionPlugin.PortalDialogue.
pub struct PortalDialogue;
impl PluginBody<Live> for PortalDialogue {
    fn class_name(&self) -> &str {
        "PortalDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![d::Registry::<Live>::dialogue_key(&d::text(
            PORTAL_DIALOGUE,
        ))])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, PortalDialogue).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, _: &[Arg<Live>]) -> d::Result<bool> {
        let lines = Lines::new(town::OPTIONS.iter().map(|l| Some(d::text(l))).collect());
        this.options(host, &lines)?;
        this.set_stage(1);
        Ok(true)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        this.end(host)?;
        let p = P(this.player().ok_or(d::Error::Null)?);
        host.portal_choice(&p, this.stage(), button)
            .map_err(|e| d::Error::Binding(format!("{e:?}")))?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// ConstructionInterface's on(398).
pub struct HouseOptions;
impl crate::world::component_objects::NativeObject for HouseOptions {}

impl Live {
    /// `player.getHouseManager()`: made the first time it is asked for.
    pub fn house_of(&mut self, p: &P) -> House {
        self.inner
            .houses
            .managers
            .entry(p.node())
            .or_insert_with(|| House::new(Default::default()))
            .clone()
    }
    /// The owner of a house of this world.
    pub(super) fn house_owner(&self, house: &House) -> Option<Node> {
        self.inner
            .houses
            .managers
            .iter()
            .find(|(_, h)| h.same(house))
            .map(|(n, _)| *n)
    }
    /// The owner's HouseZone (`new HouseZone(this)` in the manager).
    fn house_zone(&mut self, owner: Node, house: &House) -> Zone<Live> {
        self.inner
            .houses
            .visits
            .zones
            .entry(owner)
            .or_insert_with(|| Zone::new(Some("poh-zone"), true, &[], HouseZone(house.clone())))
            .clone()
    }
    /// A 1-tick pulse of a visit (with the player it checks, if any).
    pub(super) fn house_submit(&mut self, player: Option<Node>, pending: Pending) -> Result<()> {
        let delay = match &pending {
            Pending::Return(.., delay) => *delay,
            _ => 1,
        };
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            player.map(|n| Shared::new(vec![Some(n)])),
            pulses::Class::Other,
            match pending {
                Pending::Close(_) => "content.global.skill.construction.HouseManager$1",
                Pending::Teardown(..) => "content.global.skill.construction.HouseZone$1",
                Pending::Spawn(..) => "content.global.skill.construction.HouseManager$2",
                Pending::Return(_, _, servant::Return::Sawmill(_), _) => {
                    "content.global.skill.construction.npc.HouseServantDialogue$1"
                }
                Pending::Return(_, _, servant::Return::Bank(_), _) => {
                    "content.global.skill.construction.npc.HouseServantDialogue$2"
                }
            }
            .into(),
        ));
        self.driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.inner.houses.visits.pulses.push((handle, pending));
        Ok(())
    }
    /// The body of a visit's pulse, if `pulse` is one.
    pub fn house_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let pulses = &mut self.inner.houses.visits.pulses;
        let at = pulses.iter().position(|(h, _)| h.same(pulse))?;
        let (_, pending) = pulses.remove(at);
        Some(match pending {
            Pending::Close(node) => {
                if !self.inner.players.contains_key(&node) {
                    return Some(Ok(true));
                }
                match self.inner.state.retain_node(node) {
                    Ok(h) => self
                        .content_close_interface(&h)
                        .map(|_| true)
                        .map_err(|e| format!("{e:?}")),
                    Err(e) => Err(format!("{e:?}")),
                }
            }
            Pending::Teardown(house, region, dungeon) => {
                let out = visit::teardown(&mut Visitor { live: self }, &house, region, dungeon)
                    .map(|_| true)
                    .map_err(|e| format!("HouseZone teardown: {e:?}"));
                // An owner who left the world: its manager and zone can go now.
                self.house_reclaim();
                out
            }
            Pending::Spawn(node, house) => {
                let out = self
                    .servant_pulse(node, &house, None)
                    .map_err(|e| format!("HouseManager$2: {e:?}"));
                // A retired house waiting on this pulse can go now.
                self.house_reclaim();
                out
            }
            Pending::Return(node, house, pulse, _) => {
                let out = self
                    .servant_pulse(node, &house, Some(pulse))
                    .map_err(|e| format!("HouseServantDialogue return: {e:?}"));
                self.house_reclaim();
                out
            }
        })
    }
    /// The "houselogout" listener: the player is put at the house's exit.
    pub fn house_logout_listener(&mut self, p: &P) -> std::result::Result<(), String> {
        let node = p.node();
        let Some(exit) = self.inner.houses.visits.logout.remove(&node) else {
            return Ok(());
        };
        let Some(exit) = exit else {
            return Ok(());
        };
        let slot = self
            .inner
            .players
            .get_mut(&node)
            .ok_or("a logout listener of a player not in the world")?;
        super::walk::place(&self.inner.state, node, slot, &exit).map_err(|e| format!("{e:?}"))
    }
    /// `HouseManager.leave(player)`.
    pub fn house_leave_of(&mut self, p: &P) -> Result<()> {
        visit::leave(&mut Visitor { live: self }, p)
    }

    /// `PortalOptionPlugin.newInstance(null)` and the PortalDialogue it
    /// defines, and ConstructionInterface's on(398), each if the class scan
    /// names it.
    pub fn install_houses(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if scanned.contains(&PORTAL_CLASS) {
            let plugin = option_handler::Handler::new(PORTAL_CLASS, PortalPlugin);
            let mut put = |id: i32, key: &str| {
                let definition = self.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers
                    .write()
                    .insert(key.to_owned(), Property::OptionHandler(plugin.clone()));
            };
            for location in tables::HOUSE_LOCATIONS {
                put(location.portal_id, "option:enter");
            }
            put(HOUSE_PORTAL, "option:lock");
            put(HOUSE_PORTAL, "option:enter");
            self.inner.houses.visits.portal = Some(plugin);
            let registry = self.round.talk.registry.clone();
            Plugin::prototype(PortalDialogue)
                .init(self, &registry)
                .map_err(|e| format!("{PORTAL_CLASS}: {e:?}"))?;
        }
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        if interfaces.contains(&INTERFACE_CLASS) {
            self.listeners
                .clone()
                .add(HOUSE_OPTIONS, None, Callback::button(HouseOptions))
                .map_err(|e| format!("{INTERFACE_CLASS}: {e:?}"))?;
        }
        Ok(())
    }
    pub fn is_portal_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<PortalPlugin>().is_some()
    }

    /// `PortalOptionPlugin.handle(player, node, option)`.
    pub fn portal_handle(&mut self, p: &P, id: i32, option: &str) -> Result<bool> {
        town::handle(&mut Visitor { live: self }, p, id, option)
    }

    /// PortalDialogue's answer after its first `end()`.
    fn portal_choice(&mut self, p: &P, stage: i32, button: i32) -> Result<()> {
        town::choice(&mut Visitor { live: self }, p, stage, button)
    }

    /// The friend's name prompt's answer (PortalDialogue's input handler).
    pub fn portal_friend(&mut self, p: &P, value: &str) -> Result<()> {
        town::friend(&mut Visitor { live: self }, p, value)
    }

    /// ConstructionInterface's on(398) buttons.
    pub fn house_options_button(&mut self, p: &P, button: Button) -> Result<bool> {
        let house = self.house_of(p);
        let handled = match button.button {
            BUILD_MODE_ON | BUILD_MODE_OFF => {
                visit::toggle_building_mode(
                    &mut Visitor { live: self },
                    &house,
                    p,
                    button.button == BUILD_MODE_ON,
                )?;
                self.house_saved(p)?;
                true
            }
            EXPEL_GUESTS => {
                visit::expel_guests(&mut Visitor { live: self }, &house, p)?;
                true
            }
            LEAVE_HOUSE => {
                let mut v = Visitor { live: self };
                if !visit::is_in_house(&mut v, &house, p)? {
                    v.message(p, "You can't do this outside of your house.")?;
                } else {
                    visit::leave(&mut v, p)?;
                }
                true
            }
            _ => false,
        };
        Ok(handled)
    }

    /// After a furnishing or room change (building mode, the player's own
    /// house): the manager written back to the save view, so a logout
    /// right after it saves the change. Nothing when the player left (the
    /// manager went with the logout) or has no house manager.
    pub(super) fn house_changed(&mut self, p: &P) -> Result<()> {
        let node = p.node();
        if !self.inner.players.contains_key(&node)
            || !self.inner.houses.managers.contains_key(&node)
        {
            return Ok(());
        }
        self.house_saved(p)
    }

    /// The manager written back to the save view.
    pub(super) fn house_saved(&mut self, p: &P) -> Result<()> {
        let saved = self.house_of(p).manager.read().saved();
        self.inner
            .with_profile(p, |profile| profile.persisted.house = saved)
            .map_err(fail)
    }
}
