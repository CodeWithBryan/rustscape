//! The region access handlers in the live world (`world::region_access`,
//! corpus `fixtures/region-access`): each class's scenery handler put on
//! its definitions' keys at boot when the class scan names the class.
//!
//! `Access` is the library's `Host` over the live world:
//! - ContentAPI `handleAutowalkDoor` over the door binding (super::doors),
//!   `RegionManager.getObject`, `SceneryBuilder.remove` and `add` over the
//!   cache scene, messages and the player's attributes (GameAttributes).
//! - TaverlyDungeonPlugin's `ARMOUR_SUITS` is [`AccessWorld::suits`];
//!   `NPC.create(453, location)` is a runtime NPC (super::runtime_npcs) made
//!   as ArmourSuitNPC's `AbstractNPC(id, location)` (walks on) when the class
//!   scan names ArmourSuitNPC. ArmourSuitNPC's overrides are reached where
//!   the original's virtual calls are: its `init()` from the handler,
//!   its `clear()` from [`Live::npc_clear`] (the death path's and the
//!   pulse's), its pulse as a world pulse of the driver's pulser with the
//!   suit as its node check, whose body is [`Live::access_pulse_body`].
//! - `getProperties().getCombatPulse().attack(player)` is the live combat
//!   pulse's attack; `isAttacking` and `inCombat` are the combat pulse's and
//!   the `combat-time` attribute's.
//! - GnomeStrongholdPlugin: the scenery's charge is the clicked object's;
//!   its pulses that give the charge back are world pulses of the driver's
//!   pulser (delay 4) whose body is [`Live::access_pulse_body`];
//!   `SceneryBuilder.replace(object, transform, ticks)` and `add(object,
//!   ticks)` are the scene's temporary replacement and addition;
//!   `Pathfinder.find(player, end).walk(player)` is the smart finder's
//!   path walked; AgilityHandler.walk is world::agility's over the live
//!   agility host; ForceMovement.run is the live ForceMovement pulse
//!   (super::agility).
//!
//! - GnomeStrongholdLadderListener (PluginInteractionManager's OBJECT plugin
//!   for 1747/1746): the scenery plugin step answers false at once for any
//!   other ladder (the option handler runs, as in the original); for the two
//!   at 2408,3435 its `handle` runs with the whole world right after
//!   (`Deferred::GnomeLadder`). Its MovementPulse is a location motion to
//!   the approach tile whose arrival (`Pending::GnomeLadder`) is `pulse()`:
//!   faceLocation and ClimbActionHandler.climb (world::global_handlers).
//!
//! - WildernessDitchPlugin: its MovementPulse is an option motion to the
//!   ditch whose arrival (`Pending::Ditch`) jumps; the scenery attributes
//!   `wildy_ditch`/`wildy_gate` are [`AccessWorld::scenery_attributes`];
//!   WildernessInterfacePlugin is [`WarningPlugin`] on 382.
//! - KeldagrimOptionHandlers: teleports set `teleportLocation`; the GE
//!   trapdoor's GETrapdoorDialogue is [`TrapdoorTalk`], its cart rides
//!   world pulses; KeldagrimListeners' lambdas are [`KeldagrimDoorway`]s.
//! - ShantayPassPlugin and ShantayOptionPlugin: the NPC option keys are
//!   content NPC handlers (super::super::ported::npc_options), reaching
//!   [`Live::region_access_npc_option`]; ShantayComponentPlugin is
//!   [`ShantayComponent`] on 565; the dialogues they open go through the
//!   live interpreter. ShantayDialogue and ShantayGuard are [`ShantayTalk`]
//!   native dialogue plugins; their jail and pass pulses are player pulses.
//!
//! The binding has no JVM corpus of its own.
use super::{super::host::Live, P, doors::Opener};
use crate::world::content::{everyday::Container as Holding, lumbridge::tutors};
use crate::world::dialogue::{self as dlg, Plugin, PluginBody};
use crate::world::region_access::boatman::{self as boat, BoatHost, BoatTopic};
use crate::world::region_access::dialogues::{self as dl, TalkHost};
use crate::world::region_access::keldagrim::{self as kg, CartHost, Ride};
use crate::world::region_access::rug::{self, Carpet, RugHost};
use crate::world::region_access::{DialogueArgs, DitchHost, ShantayHost};
use crate::{
    definitions::{item::Shared, option_handler},
    pulses,
    world::{
        doors::{self, Location},
        live::combat::Attr,
        region_access::{self as ra, Class, Error, Host, Node, Result, Suits},
        scenery as builder,
    },
};
use rs09_game_core::direction::Direction;
use std::collections::BTreeSet;
use std::sync::Mutex;

/// A class's handler object on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct RegionAccessPlugin(pub Class);
impl option_handler::NativeOptionHandler for RegionAccessPlugin {}

/// What the classes keep in the live world.
#[derive(Default)]
pub struct AccessWorld {
    /// TaverlyDungeonPlugin's static `ARMOUR_SUITS`.
    pub suits: Suits<P>,
    /// The NPCs that are ArmourSuitNPCs, by node.
    pub suit_nodes: BTreeSet<usize>,
    /// Whether the class scan registered ArmourSuitNPC (`AbstractNPC.forId`).
    pub suit_class: bool,
    /// The submitted pulses: ArmourSuitNPC's with its suit,
    /// GnomeStrongholdPlugin's with its scenery.
    pub pulses: Vec<(pulses::Handle, AccessPulse)>,
    /// WildernessDitchPlugin's scenery attributes (`wildy_ditch`, and the
    /// `wildy_gate` WildernessInterfacePlugin reads), by player node: the
    /// scenery and its handle.
    pub scenery_attributes: std::collections::HashMap<(usize, String), (Node, doors::Handle)>,
    /// The players with RugDestination.travel's "magic-carpet" logout
    /// listener registered, by node.
    pub carpet_logout: BTreeSet<usize>,
}

/// WildernessInterfacePlugin on component 382.
#[derive(Clone, Copy, Debug)]
pub struct WarningPlugin;
impl crate::world::component_objects::NativeObject for WarningPlugin {}

/// ShantayPassPlugin's ShantayComponentPlugin on component 565.
#[derive(Clone, Copy, Debug)]
pub struct ShantayComponent;
impl crate::world::component_objects::NativeObject for ShantayComponent {}

/// What a submitted pulse belongs to.
#[derive(Clone)]
pub enum AccessPulse {
    Suit(P),
    Charge(doors::Handle),
    /// ShantayDialogue's jail pulse: its player and the dialogue.
    Jail(P, Plugin<Live>),
    /// ShantayGuard's walk pulse: its player and the destination.
    Pass(P, [i32; 3]),
    /// A KeldagrimCartMethods ride: its player and its state.
    Cart(P, Ride<P>),
    /// RugDestination.travel's carpet pulse: its player and its fields.
    Carpet(P, Carpet),
    /// A boatman's TravelForthPulse or TravelBackPulse: its player and
    /// fields.
    Boat(P, boat::Boat),
}

/// KeldagrimListeners' `on(DOORWAY_x, SCENERY, "enter")` lambda, by its
/// registration index.
#[derive(Clone, Copy, Debug)]
pub struct KeldagrimDoorway(pub usize);
impl crate::world::component_objects::NativeObject for KeldagrimDoorway {}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The scenery of the option as the library sees it.
pub fn node_of(object: &doors::Handle) -> Node {
    let o = object.read();
    Node {
        id: o.id,
        location: o.location.coordinates(),
        rotation: o.rotation,
    }
}

/// `world::region_access`'s host over the live world, for one player (and
/// the scenery of the option, when there is one).
struct Access<'a> {
    live: &'a mut Live,
    p: Option<P>,
    door: Option<doors::Handle>,
    /// The NPC of an NPC option (ShantayPassPlugin's "bribe").
    npc: Option<P>,
    /// The ShantayDialogue or ShantayGuard being handled.
    plugin: Option<Plugin<Live>>,
}

impl Access<'_> {
    fn player(&self) -> Result<P> {
        self.p.clone().ok_or(Error::Null)
    }
    fn object(&mut self, [x, y, z]: [i32; 3]) -> Result<Option<doors::Handle>> {
        let walk = &mut self.live.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(fail)
    }
}

impl DitchHost for Access<'_> {
    fn run_ditch_pulse(&mut self, node: &Node) -> Result<()> {
        // player.getPulseManager().run(new MovementPulse(player, node) {..},
        // STANDARD): a movement to the ditch (DestinationFlag.OBJECT, the
        // scenery's reach) whose arrival is `pulse()` (Pending::Ditch).
        let p = self.player()?;
        let ditch = self.door.clone().ok_or(Error::Null)?;
        let target = self
            .live
            .inner
            .state
            .scenery_target(ditch.clone())
            .map_err(fail)?;
        let option = Shared::new(crate::world::interaction::OptionData::new(None, -1));
        let approaches = &mut self.live.walk.approaches;
        approaches.arrivals.retain(|a| a.player != p.node());
        approaches
            .arrivals
            .push(super::super::round::PendingArrival {
                option: option.clone(),
                player: p.node(),
                pending: super::super::round::Pending::Ditch(*node, ditch),
                lease: None,
            });
        let approach = crate::world::interaction::Approach {
            player: p.node(),
            target: Some(target.node),
            option: Some(option),
            kind: crate::world::interaction::ApproachKind::Option,
        };
        let motion = self
            .live
            .with_walk(|world| world.follow_motion(approach, crate::world::movement::SMART))
            .map_err(fail)?;
        motion.base().write().class_name = format!("{}$1", ra::DITCH_CLASS);
        let player = p.node();
        self.live
            .with_walk(|world| world.run_motion(player, motion))
            .map_err(fail)
    }
    fn face(&mut self, [x, y, z]: [i32; 3]) -> Result<()> {
        let p = self.player()?;
        self.live
            .inner
            .canonical(&p)
            .player
            .masks()
            .face_location(Some(Location::new(x, y, z)))
            .map(drop)
            .map_err(fail)
    }
    fn scenery_attribute(&mut self, key: &str) -> Result<Option<Node>> {
        let p = self.player()?;
        let kept = self
            .live
            .round
            .access
            .scenery_attributes
            .get(&(p.node(), key.to_owned()))
            .cloned();
        Ok(kept.map(|(node, handle)| {
            // handleAutowalkDoor's door is the kept scenery itself.
            if key == ra::WILDY_GATE {
                self.door = Some(handle);
            }
            node
        }))
    }
    fn set_scenery_attribute(&mut self, key: &str, node: &Node) -> Result<()> {
        let p = self.player()?;
        let handle = self.door.clone().ok_or(Error::Null)?;
        self.live
            .round
            .access
            .scenery_attributes
            .insert((p.node(), key.to_owned()), (*node, handle));
        Ok(())
    }
    fn jump(&mut self, start: [i32; 3], end: [i32; 3], animation: i32, speed: i32) -> Result<()> {
        let p = self.player()?;
        let movement = self
            .live
            .force_movement_speed(&p, start, end, animation, speed)
            .map_err(fail)?;
        // setEndAnimation(null).
        movement.write().end_animation = None;
        Ok(())
    }
    fn play_audio(&mut self, id: i32, delay: i32) -> Result<()> {
        let p = self.player()?;
        self.live
            .inner
            .queue_native(&p, rs09_protocol::game::updates::synth_sound(id, 1, delay));
        Ok(())
    }
    fn teleport(&mut self, [x, y, z]: [i32; 3]) -> Result<()> {
        // properties.teleportLocation = location.
        let p = self.player()?;
        let actor = self.live.inner.state.actor(p.node()).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location = Some(Location::new(x, y, z));
        Ok(())
    }
    fn open_dialogue(&mut self, id: i32) -> Result<()> {
        // GETrapdoorDialogue (22381232) is TrapdoorTalk when the scan names it.
        let p = self.player()?;
        let interpreter = self.live.interpreter_of(&p);
        interpreter
            .open(self.live, id, &[])
            .map(|_| ())
            .map_err(|e| Error::Binding(format!("DialogueInterpreter.open({id}): {e:?}")))
    }
    fn close_interface(&mut self) -> Result<()> {
        let p = self.player()?;
        self.live
            .with_world_ui(&p, |ui, m| {
                crate::world::interfaces::close(ui, m).map(|_| ())
            })
            .map_err(fail)
    }
}

impl Access<'_> {
    fn sent<T>(&mut self, sent: crate::world::dialogue::Result<T>) -> Result<()> {
        let p = self.player()?;
        self.live.inner.drain(&p);
        sent.map(drop).map_err(fail)
    }
    fn texts(lines: &[&str]) -> crate::world::dialogue::Lines {
        super::super::talk::lines(lines)
    }
}

impl ShantayHost for Access<'_> {
    fn open_bank(&mut self) -> Result<()> {
        // player.getBank().open() (super::super::bank).
        let p = self.player()?;
        self.live.open_bank_account(&p).map_err(fail)
    }
    fn handle_door(&mut self, _: &Node) -> Result<()> {
        // ContentAPI handleDoor: DoorActionHandler.handleDoor for a player.
        let player = self.player()?.node();
        let door = self.door.clone().ok_or(Error::Null)?;
        let mut opener = Opener { live: self.live };
        doors::handle(&mut opener, player, &door).map_err(fail)
    }
    fn open_dialogue_with(&mut self, id: i32, args: DialogueArgs) -> Result<()> {
        use crate::world::dialogue::Arg;
        let p = self.player()?;
        let args = match args {
            DialogueArgs::NullTrue => vec![Arg::Null, Arg::Bool(true)],
            DialogueArgs::Npc(_) => vec![Arg::Npc(self.npc.clone().ok_or(Error::Null)?)],
            DialogueArgs::NpcTrueTrue(_) => vec![
                Arg::Npc(self.npc.clone().ok_or(Error::Null)?),
                Arg::Bool(true),
                Arg::Bool(true),
            ],
        };
        let interpreter = self.live.interpreter_of(&p);
        let opened = interpreter.open(self.live, id, &args);
        self.sent(opened)
    }
    fn send_plain_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        let p = self.player()?;
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_dialogue(self.live, Some(&Self::texts(lines)));
        self.sent(sent)
    }
    fn send_dialogues(
        &mut self,
        npc: i32,
        expression: i32,
        hide: bool,
        lines: &[&str],
    ) -> Result<()> {
        let p = self.player()?;
        let interpreter = self.live.interpreter_of(&p);
        let sent =
            interpreter.send_dialogues(self.live, npc, expression, hide, &Self::texts(lines));
        self.sent(sent)
    }
    fn send_item_message(&mut self, item: i32, lines: &[&str]) -> Result<()> {
        let p = self.player()?;
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_item_message_id(self.live, item, &Self::texts(lines));
        self.sent(sent)
    }
    fn send_npc_dialogue(
        &mut self,
        npc: i32,
        text: &str,
        expression: i32,
        hide: bool,
    ) -> Result<()> {
        use crate::world::dialogue::FacialExpression;
        let p = self.player()?;
        if expression != FacialExpression::Neutral.animation_id() {
            return Err(Error::Binding(format!(
                "sendNPCDialogue expression {expression}"
            )));
        }
        let sent =
            self.live
                .content_send_npc_dialogue(&p, npc, FacialExpression::Neutral, hide, text);
        sent.map_err(fail)
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        // ContentAPI.sendMessage: player.sendMessages(*splitLines(message, 86)).
        let p = self.player()?;
        let units: Vec<u16> = text.encode_utf16().collect();
        let lines = crate::world::plain_dialogue::split_lines(&units, 86).map_err(fail)?;
        for line in lines {
            self.live
                .inner
                .message(&p, &String::from_utf16_lossy(&line))
                .map_err(fail)?;
        }
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        // player.getInterfaceManager().open(new Component(id)).
        let p = self.player()?;
        let node = self.live.content_api_player(&p.0).map_err(fail)?;
        let opened = self
            .live
            .with_content_api(|h| crate::world::content_api::ui::open_interface(h, &node, id))
            .map_err(fail);
        self.live.inner.drain(&p);
        opened
    }
    fn inventory_contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        let p = self.player()?;
        tutors::Host::inventory_contains(self.live, &p.0, id, amount).map_err(fail)
    }
    fn inventory_contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let p = self.player()?;
        let item = tutors::Host::constant_item(self.live, id, amount).map_err(fail)?;
        tutors::Host::contains_item(self.live, &p.0, Holding::Inventory, &item).map_err(fail)
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let p = self.player()?;
        let item = tutors::Host::constant_item(self.live, id, amount).map_err(fail)?;
        let removed = tutors::Host::inventory_remove(self.live, &p.0, &item).map_err(fail);
        self.live.inner.drain(&p);
        removed
    }
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<()> {
        let p = self.player()?;
        let item = tutors::Host::constant_item(self.live, id, amount).map_err(fail)?;
        let added = tutors::Host::add_item(self.live, &p.0, Holding::Inventory, &item)
            .map(drop)
            .map_err(fail);
        self.live.inner.drain(&p);
        added
    }
    fn force_move_api(
        &mut self,
        start: [i32; 3],
        dest: [i32; 3],
        start_arrive: i32,
        dest_arrive: i32,
        animation: i32,
    ) -> Result<()> {
        let p = self.player()?;
        self.live
            .content_force_move_plain(&p, start, dest, start_arrive, dest_arrive, animation)
            .map_err(fail)
    }
}

impl Host for Access<'_> {
    type Npc = P;
    fn player_location(&mut self) -> Result<[i32; 3]> {
        let p = self.player()?;
        self.live
            .inner
            .state
            .node_location(p.node())
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn attribute_bool(&mut self, key: &str) -> Result<bool> {
        // GameAttributes reads a "/save:" key stripped.
        let p = self.player()?;
        let key = key.strip_prefix("/save:").unwrap_or(key);
        match self.live.inner.attribute(p.node(), key) {
            None => Ok(false),
            Some(Attr::Bool(v)) => Ok(v),
            Some(_) => Err(Error::Binding(format!(
                "ClassCastException: {key} is not a Boolean"
            ))),
        }
    }
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()> {
        let p = self.player()?;
        self.live
            .inner
            .set_attribute(p.node(), key, Attr::Bool(value));
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        let p = self.player()?;
        self.live.inner.remove_attribute(p.node(), key);
        self.live
            .round
            .access
            .scenery_attributes
            .remove(&(p.node(), key.to_owned()));
        Ok(())
    }
    fn message(&mut self, text: &str) -> Result<()> {
        let p = self.player()?;
        self.live.inner.message(&p, text).map_err(fail)
    }
    fn autowalk(&mut self, _: &Node) -> Result<()> {
        // ContentAPI handleAutowalkDoor: DoorActionHandler.getEndLocation,
        // then handleAutowalkDoorWithLocation; the answer is not read.
        let door = self.door.clone().ok_or(Error::Null)?;
        let player = self.player()?.node();
        let mut opener = Opener { live: self.live };
        let end = doors::end_location(&mut opener, player, &door).map_err(fail)?;
        doors::autowalk(&mut opener, player, &door, end)
            .map(|_| ())
            .map_err(fail)
    }
    fn npc_active(&mut self, npc: &P) -> Result<bool> {
        Ok(self.live.inner.node_active(npc.node()))
    }
    fn npc_create(&mut self, id: i32, [x, y, z]: [i32; 3]) -> Result<P> {
        // NPC.create(id, location): facing south; ArmourSuitNPC's
        // construct when the scan registered it (AbstractNPC's constructor:
        // setWalks(true)). The suits never respawn: once cleared and let go
        // they are reclaimed with the other transient NPCs.
        let handle = self
            .live
            .npc_construct_transient(id, Some(Location::new(x, y, z)), Some(Direction::South))
            .map_err(fail)?;
        if self.live.round.access.suit_class && id == ra::SUIT {
            let row = self
                .live
                .inner
                .npcs
                .rows
                .get(&handle.node)
                .ok_or(Error::Null)?;
            row.brain.fields.write().walks = true;
            self.live.round.access.suit_nodes.insert(handle.node);
        }
        Ok(P(handle))
    }
    fn npc_init(&mut self, npc: &P) -> Result<()> {
        if self.live.round.access.suit_nodes.contains(&npc.node()) {
            return ra::suit_init(self, npc);
        }
        self.live.npc_init(npc.node()).map_err(fail)
    }
    fn npc_init_base(&mut self, npc: &P) -> Result<()> {
        self.live.npc_init_base(npc.node()).map_err(fail)
    }
    fn npc_set_respawn(&mut self, npc: &P, value: bool) -> Result<()> {
        // NPC.setRespawn: read back by the death task's isRespawn().
        self.live
            .inner
            .set_attribute(npc.node(), "npc:no-respawn", Attr::Bool(!value));
        Ok(())
    }
    fn submit_suit_pulse(&mut self, npc: &P) -> Result<()> {
        // GameWorld.Pulser.submit(new Pulse(50, this) {...}): the core's
        // Pulse.update counts the delay and stops it once the suit is
        // inactive; the body is Live::access_pulse_body.
        let handle = Shared::new(pulses::Pulse::new(
            ra::SUIT_PULSE_DELAY,
            Some(Shared::new(vec![Some(npc.node())])),
            pulses::Class::Other,
            ra::SUIT_PULSE_CLASS.to_owned(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live
            .round
            .access
            .pulses
            .push((handle, AccessPulse::Suit(npc.clone())));
        Ok(())
    }
    fn npc_attack_player(&mut self, npc: &P) -> Result<()> {
        let p = self.player()?;
        self.live.combat_attack(npc, &p).map_err(fail)
    }
    fn npc_attacking(&mut self, npc: &P) -> Result<bool> {
        Ok(self.live.inner.combat_is_attacking(npc.node()))
    }
    fn npc_in_combat(&mut self, npc: &P) -> Result<bool> {
        crate::world::npc_behaviour::combat::in_combat(self.live, npc).map_err(fail)
    }
    fn npc_clear_base(&mut self, npc: &P) -> Result<()> {
        self.live.npc_clear_base(&npc.0).map_err(fail)
    }
    fn npc_spawn_location(&mut self, npc: &P) -> Result<[i32; 3]> {
        self.live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .and_then(|r| r.properties.spawn.clone())
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn object_at(&mut self, at: [i32; 3]) -> Result<Option<i32>> {
        Ok(self.object(at)?.map(|o| o.read().id))
    }
    fn remove_object(&mut self, at: [i32; 3]) -> Result<()> {
        let object = self.object(at)?.ok_or(Error::Null)?;
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::remove(&mut world, Some(&object))
            .map(|_| ())
            .map_err(fail)
    }
    fn add_object(&mut self, id: i32, [x, y, z]: [i32; 3], rotation: i32) -> Result<()> {
        // SceneryBuilder.add(new Scenery(id, location, rotation)): type 10.
        let walk = &mut self.live.walk;
        let object = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            Location::new(x, y, z),
            10,
            rotation,
            false,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::add(&mut world, Some(&object), -1, None)
            .map(|_| ())
            .map_err(fail)
    }
    fn charge(&mut self, _: &Node) -> Result<i32> {
        Ok(self.door.as_ref().ok_or(Error::Null)?.read().charge)
    }
    fn set_charge(&mut self, _: &Node, charge: i32) -> Result<()> {
        self.door.as_ref().ok_or(Error::Null)?.write().charge = charge;
        Ok(())
    }
    fn submit_charge_pulse(&mut self, _: &Node, class: &'static str) -> Result<()> {
        // GameWorld.Pulser.submit(new Pulse(4) {...}): no node checks.
        let door = self.door.clone().ok_or(Error::Null)?;
        let handle = Shared::new(pulses::Pulse::new(
            4,
            None,
            pulses::Class::Other,
            class.to_owned(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live
            .round
            .access
            .pulses
            .push((handle, AccessPulse::Charge(door)));
        Ok(())
    }
    fn replace_for(&mut self, _: &Node, id: i32, ticks: i32) -> Result<()> {
        // SceneryBuilder.replace(object, object.transform(id), ticks): the
        // id at the object's location, with its type and rotation.
        let object = self.door.clone().ok_or(Error::Null)?;
        let (location, shape, rotation) = {
            let o = object.read();
            (o.location.clone(), o.shape, o.rotation)
        };
        let walk = &mut self.live.walk;
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            location,
            shape,
            rotation,
            false,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(&object),
            Some(&construct),
            builder::ReplaceMode::Temporary { clip: true, ticks },
        )
        .map(|_| ())
        .map_err(fail)
    }
    fn add_for(&mut self, id: i32, [x, y, z]: [i32; 3], ticks: i32) -> Result<()> {
        // SceneryBuilder.add(new Scenery(id, location), ticks): type 10,
        // rotation 0.
        let walk = &mut self.live.walk;
        let object = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            Location::new(x, y, z),
            10,
            0,
            false,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::add(&mut world, Some(&object), ticks, None)
            .map(|_| ())
            .map_err(fail)
    }
    fn find_walk(&mut self, [x, y, z]: [i32; 3]) -> Result<()> {
        // Pathfinder.find(player, end).walk(player): SMART, near.
        let node = self.player()?.node();
        self.live
            .with_walk(|world| {
                let path = world.find_path(
                    node,
                    Location::new(x, y, z),
                    crate::world::movement::SMART,
                    true,
                )?;
                world.walk_path(node, path)
            })
            .map_err(fail)
    }
    fn agility_walk(
        &mut self,
        course_index: i32,
        start: [i32; 3],
        end: [i32; 3],
        animation: Option<i32>,
        experience: f64,
    ) -> Result<()> {
        let p = self.player()?;
        self.live
            .agility_walk(
                &p,
                crate::world::agility::Walk {
                    course_index,
                    start,
                    end,
                    animation,
                    experience,
                    message: None,
                    infinite_run: false,
                },
            )
            .map_err(fail)
    }
    fn has_level(&mut self, skill: i32, level: i32) -> Result<bool> {
        // Skills.hasLevel: the static level.
        let p = self.player()?;
        let have =
            crate::world::combat_swing::Host::static_level(self.live, &p, skill).map_err(fail)?;
        Ok(have >= level)
    }
    fn force_move_south(
        &mut self,
        start: [i32; 3],
        end: [i32; 3],
        animation: i32,
        path_speed: i32,
    ) -> Result<()> {
        use crate::world::force_movement as fm;
        let p = self.player()?;
        let movement = self
            .live
            .force_movement_anims(
                &p,
                start,
                end,
                animation,
                animation,
                fm::Direction::South,
                path_speed,
            )
            .map_err(fail)?;
        // setEndAnimation(Animation.RESET): (-1, VERY_HIGH).
        movement.write().end_animation = Some(Shared::new(fm::Animation {
            id: -1,
            priority: fm::Priority::VeryHigh,
        }));
        Ok(())
    }
}

impl Live {
    /// Each class's `newInstance(null)`, if the class scan names it: the
    /// scenery handler lines; and ArmourSuitNPC's registration
    /// (`AbstractNPC.newInstance`: the id mapping `NPC.create` reads).
    pub fn install_region_access(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        self.round.access.suit_class = scanned.contains(&ra::SUIT_CLASS);
        // WildernessDitchPlugin.newInstance: ClassScanner.definePlugin(new
        // WildernessInterfacePlugin()), whose newInstance puts it on 382.
        if scanned.contains(&ra::DITCH_CLASS) {
            self.inner
                .registry
                .for_id(ra::WARNING_COMPONENT)
                .write()
                .plugin = Some(crate::world::component_objects::Plugin::new(WarningPlugin));
        }
        // ShantayPassPlugin.newInstance: new ShantayComponentPlugin()
        // .newInstance(arg), ComponentDefinition.forId(565).setPlugin(this).
        if scanned.contains(&ra::SHANTAY_CLASS) {
            self.inner
                .registry
                .for_id(ra::SHANTAY_COMPONENT)
                .write()
                .plugin = Some(crate::world::component_objects::Plugin::new(
                ShantayComponent,
            ));
        }
        // ShantayDialogue and ShantayGuard: ClassScanner.definePlugin, init()
        // under their ids.
        for which in [dl::Which::Shantay, dl::Which::Guard] {
            if scanned.contains(&which.class_name()) {
                let registry = self.round.talk.registry.clone();
                Plugin::prototype(ShantayTalk::new(which))
                    .init(self, &registry)
                    .map_err(|e| format!("{}: {e:?}", which.class_name()))?;
            }
        }
        // RugMerchantDialogue: init() under its ids, then
        // ClassScanner.definePlugin(new RugMerchantPlugin()): "option:travel"
        // on each id's NPC definition.
        if scanned.contains(&rug::RUG_DIALOGUE_CLASS) {
            let registry = self.round.talk.registry.clone();
            Plugin::prototype(RugTalk::default())
                .init(self, &registry)
                .map_err(|e| format!("{}: {e:?}", rug::RUG_DIALOGUE_CLASS))?;
            for id in rug::ids() {
                self.put_content_npc_handler(*id, rug::TRAVEL_KEY, rug::RUG_PLUGIN_CLASS);
            }
        }
        // CartConductorDialogue: ClassScanner.definePlugin, init() under its ids.
        if scanned.contains(&kg::CONDUCTOR_DIALOGUE_CLASS) {
            let registry = self.round.talk.registry.clone();
            Plugin::prototype(ConductorTalk::default())
                .init(self, &registry)
                .map_err(|e| format!("{}: {e:?}", kg::CONDUCTOR_DIALOGUE_CLASS))?;
        }
        // DwarvenBoatmanForthDialogue and DwarvenBoatmanBackDialogue:
        // ClassScanner.definePlugin, init() under each one's id.
        for (class, back) in [(boat::BACK_CLASS, true), (boat::FORTH_CLASS, false)] {
            if scanned.contains(&class) {
                let registry = self.round.talk.registry.clone();
                Plugin::prototype(BoatTalk { back })
                    .init(self, &registry)
                    .map_err(|e| format!("{class}: {e:?}"))?;
            }
        }
        // GETrapdoorDialogue: ClassScanner.definePlugin, init() under its id.
        if scanned.contains(&kg::TRAPDOOR_DIALOGUE_CLASS) {
            let registry = self.round.talk.registry.clone();
            Plugin::prototype(TrapdoorTalk::default())
                .init(self, &registry)
                .map_err(|e| format!("{}: {e:?}", kg::TRAPDOOR_DIALOGUE_CLASS))?;
        }
        // GnomeStrongholdLadderListener: PluginInteractionManager.register(this, OBJECT).
        self.walk.gnome_ladders = scanned.contains(&ra::LADDER_CLASS);
        for class in Class::ALL {
            if !scanned.contains(&class.class()) {
                continue;
            }
            let plugin = option_handler::Handler::new(class.class(), RegionAccessPlugin(class));
            for (id, key) in class.keys() {
                let definition = self.walk.scene.definitions.for_id(*id);
                let handlers = definition.read().handlers.clone();
                handlers.write().insert(
                    (*key).to_owned(),
                    crate::definitions::property::Property::OptionHandler(plugin.clone()),
                );
            }
            // NPCDefinition.forId(id).getHandlers().put(key, this): the
            // deferred call reaches `region_access_npc_option`
            // (super::super::ported::npc_options).
            for (id, key) in class.npc_keys() {
                self.put_content_npc_handler(*id, key, class.class());
            }
        }
        Ok(())
    }

    /// The class's `handle(player, node, option)`.
    pub fn region_access_handle(
        &mut self,
        player: &P,
        class: Class,
        object: &doors::Handle,
        option: &str,
    ) -> Result<bool> {
        let node = node_of(object);
        let mut suits = std::mem::take(&mut self.round.access.suits);
        let mut host = Access {
            live: self,
            p: Some(player.clone()),
            door: Some(object.clone()),
            npc: None,
            plugin: None,
        };
        let handled = ra::handle(&mut host, class, &mut suits, &node, option);
        self.round.access.suits = suits;
        self.inner.drain(player);
        handled
    }

    /// Whether the NPC is an ArmourSuitNPC.
    pub fn access_is_suit(&self, node: usize) -> bool {
        self.round.access.suit_nodes.contains(&node)
    }

    /// ArmourSuitNPC's `clear()`: `super.clear()`, then its scenery back.
    pub fn access_suit_clear(&mut self, npc: &P) -> std::result::Result<(), String> {
        self.round.access.suit_nodes.remove(&npc.node());
        self.round
            .access
            .pulses
            .retain(|(_, owner)| !matches!(owner, AccessPulse::Suit(n) if n == npc));
        let mut host = Access {
            live: self,
            p: None,
            door: None,
            npc: None,
            plugin: None,
        };
        ra::suit_clear(&mut host, npc).map_err(|e| format!("{e:?}"))
    }

    /// The body of an ArmourSuitNPC or GnomeStrongholdPlugin pulse, by the
    /// pulse's identity.
    pub fn access_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let at = self
            .round
            .access
            .pulses
            .iter()
            .position(|(h, _)| h.same(pulse))?;
        let owner = self.round.access.pulses[at].1.clone();
        let done = match owner {
            AccessPulse::Suit(npc) => {
                let mut host = Access {
                    live: self,
                    p: None,
                    door: None,
                    npc: None,
                    plugin: None,
                };
                ra::suit_pulse(&mut host, &npc)
            }
            AccessPulse::Jail(p, plugin) => {
                if !self.inner.players.contains_key(&p.node()) {
                    Ok(true)
                } else {
                    let body = plugin.body::<ShantayTalk>().ok_or(Error::Null);
                    match body {
                        Err(e) => Err(e),
                        Ok(body) => {
                            let mut talk = body.talk.lock().map(|t| t.clone()).unwrap_or_default();
                            let mut host = Access {
                                live: self,
                                p: Some(p.clone()),
                                door: None,
                                npc: plugin.npc(),
                                plugin: Some(plugin.clone()),
                            };
                            let done = dl::jail_pulse(&mut host, &mut talk);
                            plugin.set_stage(talk.stage);
                            if let Ok(mut kept) = body.talk.lock() {
                                *kept = talk;
                            }
                            self.inner.drain(&p);
                            done
                        }
                    }
                }
            }
            AccessPulse::Pass(p, dest) => {
                if !self.inner.players.contains_key(&p.node()) {
                    Ok(true)
                } else {
                    let mut host = Access {
                        live: self,
                        p: Some(p.clone()),
                        door: None,
                        npc: None,
                        plugin: None,
                    };
                    let done = dl::pass_pulse(&mut host, dest);
                    self.inner.drain(&p);
                    done
                }
            }
            AccessPulse::Cart(p, mut ride) => {
                if !self.inner.players.contains_key(&p.node()) {
                    // The original's Pulse() has no node check and goes on
                    // with a player who left; here the ride stops, clearing
                    // a cart already put down.
                    if let Ride::To { counter, cart } = &ride
                        && *counter > 19
                    {
                        let _ = self.npc_clear_base(&cart.0);
                    }
                    Ok(true)
                } else {
                    let mut host = Access {
                        live: self,
                        p: Some(p.clone()),
                        door: None,
                        npc: None,
                        plugin: None,
                    };
                    let done = kg::ride_pulse(&mut host, &mut ride);
                    self.inner.drain(&p);
                    if let Some(entry) = self.round.access.pulses.get_mut(at) {
                        entry.1 = AccessPulse::Cart(p, ride);
                    }
                    done
                }
            }
            AccessPulse::Carpet(p, mut carpet) => {
                if !self.inner.node_active(p.node()) {
                    // Pulse(1, player): the node check (Node.isActive, false
                    // from the logout's Entity.clear on) stops it (stop():
                    // the unlock of a player who left).
                    Ok(true)
                } else {
                    let mut host = Access {
                        live: self,
                        p: Some(p.clone()),
                        door: None,
                        npc: None,
                        plugin: None,
                    };
                    let mut done = rug::carpet_pulse(&mut host, &mut carpet);
                    // Pulse.update: a true pulse() is followed by stop().
                    if matches!(done, Ok(true)) {
                        done = rug::carpet_stop(&mut host).map(|()| true);
                    }
                    self.inner.drain(&p);
                    if let Some(entry) = self.round.access.pulses.get_mut(at) {
                        entry.1 = AccessPulse::Carpet(p, carpet);
                    }
                    done
                }
            }
            AccessPulse::Boat(p, mut b) => {
                if !self.inner.players.contains_key(&p.node()) {
                    // Pulse(1) has no node check: the original runs on for
                    // a player who left (whose save is already written);
                    // here the pulse ends with them.
                    Ok(true)
                } else {
                    let mut host = Access {
                        live: self,
                        p: Some(p.clone()),
                        door: None,
                        npc: None,
                        plugin: None,
                    };
                    let done = boat::boat_pulse(&mut host, &mut b);
                    self.inner.drain(&p);
                    if let Some(entry) = self.round.access.pulses.get_mut(at) {
                        entry.1 = AccessPulse::Boat(p, b);
                    }
                    done
                }
            }
            AccessPulse::Charge(door) => {
                let node = node_of(&door);
                let mut host = Access {
                    live: self,
                    p: None,
                    door: Some(door),
                    npc: None,
                    plugin: None,
                };
                ra::charge_pulse(&mut host, &node)
            }
        };
        if !matches!(done, Ok(false)) {
            self.round.access.pulses.remove(at);
        }
        self.round.access.pulses.retain(|(h, _)| h.read().running);
        Some(done)
    }
}

/// GnomeStrongholdLadderListener's `LadderHost` over the live world.
struct Ladders<'a> {
    live: &'a mut Live,
    p: P,
}

fn lfail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl ra::LadderHost for Ladders<'_> {
    fn interaction_locked(&mut self) -> Result<bool> {
        self.live
            .locked_kind(&self.p, crate::world::action_locks::Kind::Interaction)
            .map_err(lfail)
    }
    fn movement_locked(&mut self) -> Result<bool> {
        self.live
            .locked_kind(&self.p, crate::world::action_locks::Kind::Movement)
            .map_err(lfail)
    }
    fn run_movement_pulse(
        &mut self,
        _: &Node,
        approach: [i32; 3],
        climb: ra::LadderClimb,
    ) -> Result<()> {
        // player.pulseManager.run(MovementPulse(player, node, null, { approach })):
        // a movement to the approach tile whose arrival runs `pulse()`.
        let p = self.p.clone();
        let option = Shared::new(crate::world::interaction::OptionData::new(None, -1));
        let approaches = &mut self.live.walk.approaches;
        approaches.arrivals.retain(|a| a.player != p.node());
        approaches
            .arrivals
            .push(super::super::round::PendingArrival {
                option: option.clone(),
                player: p.node(),
                pending: super::super::round::Pending::GnomeLadder(climb),
                lease: None,
            });
        let walk = crate::world::interaction::Approach {
            player: p.node(),
            target: None,
            option: Some(option),
            kind: crate::world::interaction::ApproachKind::Option,
        };
        let [x, y, z] = approach;
        let motion = self
            .live
            .with_walk(|world| world.location_motion(walk, Location::new(x, y, z)))
            .map_err(lfail)?;
        motion.base().write().class_name = format!("{}$handle$1", ra::LADDER_CLASS);
        let node = p.node();
        self.live
            .with_walk(|world| world.run_motion(node, motion))
            .map_err(lfail)
    }
    fn face_location(&mut self, [x, y, z]: [i32; 3]) -> Result<()> {
        self.live
            .inner
            .canonical(&self.p)
            .player
            .masks()
            .face_location(Some(Location::new(x, y, z)))
            .map(drop)
            .map_err(lfail)
    }
    fn climb(&mut self, animation: i32, destination: [i32; 3]) -> Result<()> {
        let p = self.p.clone();
        let climbed = crate::world::global_handlers::climb::climb(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            Some(animation),
            destination,
            &[],
        );
        self.live.inner.drain(&p);
        climbed.map_err(lfail)
    }
}

impl Live {
    /// GnomeStrongholdLadderListener.handle(player, node) for a ladder it
    /// answers (the walk's `Deferred::GnomeLadder`).
    pub fn gnome_ladder(
        &mut self,
        p: &P,
        ladder: &doors::Handle,
    ) -> std::result::Result<(), String> {
        let node = node_of(ladder);
        let handled = ra::ladder_handle(
            &mut Ladders {
                live: self,
                p: p.clone(),
            },
            &node,
        );
        self.inner.drain(p);
        handled
            .map(drop)
            .map_err(|e| format!("{}: {e:?}", ra::LADDER_CLASS))
    }

    /// Its MovementPulse arrived: `pulse()`.
    pub fn gnome_ladder_arrival(
        &mut self,
        node: usize,
        climb: ra::LadderClimb,
    ) -> std::result::Result<(), String> {
        let Some(p) = self.player_of(node) else {
            return Ok(());
        };
        let result = ra::ladder_pulse(
            &mut Ladders {
                live: self,
                p: p.clone(),
            },
            &climb,
        );
        self.inner.drain(&p);
        result
            .map(drop)
            .map_err(|e| format!("{}$handle$1: {e:?}", ra::LADDER_CLASS))
    }
}

impl Live {
    /// WildernessDitchPlugin's MovementPulse reached the ditch: `pulse()`
    /// (handleDitch, then true).
    pub fn ditch_arrival(
        &mut self,
        node: usize,
        ditch: Node,
        handle: doors::Handle,
    ) -> std::result::Result<(), String> {
        let Some(p) = self.player_of(node) else {
            return Ok(());
        };
        let mut host = Access {
            live: self,
            p: Some(p.clone()),
            door: Some(handle),
            npc: None,
            plugin: None,
        };
        let result = ra::ditch_jump(&mut host, &ditch);
        self.inner.drain(&p);
        result.map_err(|e| format!("{}$1: {e:?}", ra::DITCH_CLASS))
    }

    /// WildernessInterfacePlugin.handle(player, 382, opcode, button, ..).
    pub fn ditch_warning_button(&mut self, p: &P, button: i32) -> Result<bool> {
        let mut host = Access {
            live: self,
            p: Some(p.clone()),
            door: None,
            npc: None,
            plugin: None,
        };
        let handled = ra::warning_button(&mut host, button);
        self.inner.drain(p);
        handled
    }
}

impl Live {
    /// A region access class's NPC option handler (ShantayPassPlugin's
    /// "bribe", ShantayOptionPlugin's "buy-pass"): its `handle(player, npc,
    /// option)`.
    pub fn region_access_npc_option(
        &mut self,
        p: &P,
        npc: &P,
        class: Class,
        option: &str,
    ) -> Result<bool> {
        let id = self
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .map_or(-1, |row| row.id);
        let location = self
            .inner
            .state
            .node_location(npc.node())
            .map_err(fail)?
            .map_or([0, 0, 0], |l| l.coordinates());
        let node = Node {
            id,
            location,
            rotation: 0,
        };
        let mut suits = std::mem::take(&mut self.round.access.suits);
        let mut host = Access {
            live: self,
            p: Some(p.clone()),
            door: None,
            npc: Some(npc.clone()),
            plugin: None,
        };
        let handled = ra::handle(&mut host, class, &mut suits, &node, option);
        self.round.access.suits = suits;
        self.inner.drain(p);
        handled
    }

    /// ShantayComponentPlugin.handle(player, 565, opcode, button, ..).
    pub fn shantay_button(&mut self, p: &P, button: i32) -> Result<bool> {
        let mut host = Access {
            live: self,
            p: Some(p.clone()),
            door: None,
            npc: None,
            plugin: None,
        };
        let handled = ra::shantay_button(&mut host, button);
        self.inner.drain(p);
        handled
    }
}

impl TalkHost for Access<'_> {
    fn send_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        let p = self.player()?;
        let interpreter = self.live.interpreter_of(&p);
        let sent =
            interpreter.send_options(self.live, Some(dlg::text(title)), &Self::texts(options));
        self.sent(sent)
    }
    fn end(&mut self) -> Result<()> {
        // DialoguePlugin.end(): interpreter.close().
        let p = self.player()?;
        let ended = match self.plugin.clone() {
            Some(plugin) => plugin.end(self.live).map_err(fail),
            None => {
                let interpreter = self.live.interpreter_of(&p);
                interpreter.close(self.live).map(drop).map_err(fail)
            }
        };
        self.live.inner.drain(&p);
        ended
    }
    fn close(&mut self) -> Result<()> {
        // DialoguePlugin.close(): the chatbox closed, 137 opened, finished.
        let p = self.player()?;
        let plugin = self.plugin.clone().ok_or(Error::Null)?;
        let closed = plugin.close(self.live).map(drop).map_err(fail);
        self.live.inner.drain(&p);
        closed
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        let p = self.player()?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut crate::world::action_locks::Clock)
            .map_err(fail)
    }
    fn lock_forever(&mut self) -> Result<()> {
        let p = self.player()?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock_forever(state, &mut crate::world::action_locks::Clock)
            .map_err(fail)
    }
    fn unlock(&mut self) -> Result<()> {
        let p = self.player()?;
        let locks = self.live.inner.state.locks(&p.0).map_err(fail)?;
        locks.unlock();
        Ok(())
    }
    fn open_shop(&mut self, _: i32) -> Result<()> {
        // npc.openShop(player) of the dialogue's NPC.
        let p = self.player()?;
        let npc = self.npc.clone().ok_or(Error::Null)?;
        let opened = self.live.npc_open_shop(&npc, &p).map(drop).map_err(fail);
        self.live.inner.drain(&p);
        opened
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<i32>> {
        // Repository.findNPC(id): the first registered NPC of the id.
        Ok(self
            .live
            .inner
            .npcs
            .rows
            .values()
            .any(|row| row.id == id)
            .then_some(id))
    }
    fn submit_jail_pulse(&mut self) -> Result<()> {
        // GameWorld.getPulser().submit(new Pulse(3, player) {..}).
        let p = self.player()?;
        let plugin = self.plugin.clone().ok_or(Error::Null)?;
        self.submit_player_pulse(
            &p,
            dl::JAIL_PULSE_DELAY,
            dl::JAIL_PULSE_CLASS,
            AccessPulse::Jail(p.clone(), plugin),
        )
    }
    fn submit_pass_pulse(&mut self, dest: [i32; 3]) -> Result<()> {
        // GameWorld.getPulser().submit(new Pulse(1, player) {..}).
        let p = self.player()?;
        self.submit_player_pulse(
            &p,
            dl::PASS_PULSE_DELAY,
            dl::PASS_PULSE_CLASS,
            AccessPulse::Pass(p.clone(), dest),
        )
    }
}

impl CartHost for Access<'_> {
    fn has_requirement(&mut self, quest: &str) -> Result<bool> {
        let p = self.player()?;
        let met =
            crate::world::login::Host::has_requirement(self.live, &p, quest, true).map_err(fail);
        self.live.inner.drain(&p);
        met
    }
    fn close_component(&mut self, id: i32) -> Result<()> {
        let p = self.player()?;
        let component = self.live.inner.registry.component(id);
        self.live
            .inner
            .close_component_of(&p, &component)
            .map(drop)
            .map_err(fail)
    }
    fn ride_cart(&mut self, ride: bool) -> Result<()> {
        let p = self.player()?;
        super::super::appearance::ride_cart(&self.live.inner, &p, ride).map_err(fail)
    }
    fn walk_reset(&mut self) -> Result<()> {
        let node = self.player()?.node();
        self.live
            .with_walk(|world| crate::world::movement::Context::walk_reset(world, None, node, None))
            .map_err(fail)
    }
    fn walk_add_path(&mut self, x: i32, y: i32) -> Result<()> {
        let node = self.player()?.node();
        self.live
            .with_walk(|world| world.queue_add(node, x, y))
            .map_err(fail)
    }
    fn new_npc(&mut self, id: i32) -> Result<P> {
        // NPC(id): NPC(id, null), facing south; not in the world until init().
        self.live
            .npc_construct_transient(id, None, Some(Direction::South))
            .map(P)
            .map_err(fail)
    }
    fn npc_set_location(&mut self, npc: &P, [x, y, z]: [i32; 3]) -> Result<()> {
        self.live
            .npc_set_location_field(npc.node(), Some(Location::new(x, y, z)));
        Ok(())
    }
    fn npc_set_direction(&mut self, npc: &P, direction: &str) -> Result<()> {
        let direction = match direction {
            "WEST" => Direction::West,
            other => return Err(Error::Binding(format!("Direction.{other}"))),
        };
        let actor = self.live.inner.state.actor(npc.node()).map_err(fail)?;
        actor.queue.state.write().entity.direction = Some(direction);
        Ok(())
    }
    fn submit_cart_pulse(&mut self, ride: Ride<P>) -> Result<()> {
        // GameWorld.Pulser.submit(TravelTo/FromKeldagrimPulse(..)): Pulse(),
        // delay 1, no node check.
        let p = self.player()?;
        let class = match ride {
            Ride::To { .. } => kg::TO_PULSE_CLASS,
            Ride::From { .. } => kg::FROM_PULSE_CLASS,
        };
        let handle = Shared::new(pulses::Pulse::new(
            kg::PULSE_DELAY,
            None,
            pulses::Class::Other,
            class.to_owned(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live
            .round
            .access
            .pulses
            .push((handle, AccessPulse::Cart(p, ride)));
        Ok(())
    }
}

impl Access<'_> {
    /// A world pulse with the player as its node check.
    fn submit_player_pulse(
        &mut self,
        p: &P,
        delay: i32,
        class: &str,
        owner: AccessPulse,
    ) -> Result<()> {
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            Some(Shared::new(vec![Some(p.node())])),
            pulses::Class::Other,
            class.to_owned(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live.round.access.pulses.push((handle, owner));
        Ok(())
    }
}

/// ShantayDialogue or ShantayGuard as a native DialoguePlugin: its fields
/// between screens.
pub struct ShantayTalk {
    which: dl::Which,
    talk: Mutex<dl::Talk>,
}
impl ShantayTalk {
    fn new(which: dl::Which) -> Self {
        Self {
            which,
            talk: Mutex::new(dl::Talk::default()),
        }
    }
    fn run(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Access<'_>, &mut dl::Talk) -> Result<bool>,
    ) -> dlg::Result<bool> {
        let player = P(this.player().ok_or(dlg::Error::Null)?);
        let mut talk = self.talk.lock().map_err(|_| dlg::Error::Null)?.clone();
        let mut h = Access {
            live: host,
            p: Some(player.clone()),
            door: None,
            npc: this.npc(),
            plugin: Some(this.clone()),
        };
        let result = f(&mut h, &mut talk);
        host.inner.drain(&player);
        this.set_stage(talk.stage);
        *self.talk.lock().map_err(|_| dlg::Error::Null)? = talk;
        result.map_err(|e| match e {
            Error::Null => dlg::Error::Null,
            Error::Index => dlg::Error::Index,
            Error::Binding(t) => dlg::Error::Binding(format!("{}: {t}", self.which.class_name())),
        })
    }
}
impl PluginBody<Live> for ShantayTalk {
    fn class_name(&self) -> &str {
        self.which.class_name()
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> dlg::Result<Vec<i32>> {
        Ok(self.which.ids().to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<dlg::NodeHandle>,
    ) -> dlg::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, ShantayTalk::new(self.which)).map(Some)
    }
    fn open(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        args: &[dlg::Arg<Live>],
    ) -> dlg::Result<bool> {
        let args: Vec<dl::Arg> = args
            .iter()
            .map(|a| match a {
                dlg::Arg::Npc(n) => {
                    this.set_npc(Some(n.clone()));
                    dl::Arg::Npc(host.inner.npcs.rows.get(&n.node()).map_or(-1, |r| r.id))
                }
                dlg::Arg::Null => dl::Arg::Null,
                _ => dl::Arg::Other,
            })
            .collect();
        let which = self.which;
        self.run(host, this, |h, talk| dl::open(h, which, talk, &args))
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        _: i32,
        button: i32,
    ) -> dlg::Result<bool> {
        let which = self.which;
        self.run(host, this, |h, talk| dl::handle(h, which, talk, button))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// GETrapdoorDialogue as a native DialoguePlugin: its stage between screens.
#[derive(Default)]
pub struct TrapdoorTalk {
    stage: Mutex<i32>,
}
impl TrapdoorTalk {
    fn run(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Access<'_>, i32) -> Result<i32>,
    ) -> dlg::Result<bool> {
        let player = P(this.player().ok_or(dlg::Error::Null)?);
        let stage = *self.stage.lock().map_err(|_| dlg::Error::Null)?;
        let mut h = Access {
            live: host,
            p: Some(player.clone()),
            door: None,
            npc: None,
            plugin: Some(this.clone()),
        };
        let result = f(&mut h, stage);
        host.inner.drain(&player);
        let stage = result.map_err(|e| match e {
            Error::Null => dlg::Error::Null,
            Error::Index => dlg::Error::Index,
            Error::Binding(t) => {
                dlg::Error::Binding(format!("{}: {t}", kg::TRAPDOOR_DIALOGUE_CLASS))
            }
        })?;
        this.set_stage(stage);
        *self.stage.lock().map_err(|_| dlg::Error::Null)? = stage;
        Ok(true)
    }
}
impl PluginBody<Live> for TrapdoorTalk {
    fn class_name(&self) -> &str {
        kg::TRAPDOOR_DIALOGUE_CLASS
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> dlg::Result<Vec<i32>> {
        Ok(kg::trapdoor_ids().to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<dlg::NodeHandle>,
    ) -> dlg::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, TrapdoorTalk::default()).map(Some)
    }
    fn open(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        _: &[dlg::Arg<Live>],
    ) -> dlg::Result<bool> {
        self.run(host, this, |h, _| kg::trapdoor_open(h))
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        _: i32,
        button: i32,
    ) -> dlg::Result<bool> {
        self.run(host, this, |h, stage| {
            kg::trapdoor_handle(h, stage, button).map(|()| stage)
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// KeldagrimListeners' `defineListeners`, if the scan names the class:
    /// its two "enter" lambdas in the InteractionListeners registry.
    pub fn define_keldagrim_listeners(&mut self) -> std::result::Result<(), String> {
        use crate::world::interaction_listeners::{self as listeners, Function, FunctionKind};
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&kg::LISTENERS_CLASS) {
            return Ok(());
        }
        let registry = self.item_actions.listeners.clone();
        let enter: Vec<Vec<u16>> = vec![kg::ENTER.encode_utf16().collect()];
        for (index, (id, _)) in kg::DOORWAYS.iter().enumerate() {
            registry
                .add(
                    &super::super::global::RootCasing,
                    *id,
                    listeners::Kind::Scenery.ordinal(),
                    &enter,
                    Function::new(
                        FunctionKind::On,
                        kg::LAMBDAS[index],
                        KeldagrimDoorway(index),
                    ),
                )
                .map_err(|e| format!("{}: {e:?}", kg::LISTENERS_CLASS))?;
        }
        Ok(())
    }

    /// A KeldagrimListeners lambda: the teleport.
    pub fn keldagrim_enter(&mut self, player: &P, index: usize) -> Result<bool> {
        let mut host = Access {
            live: self,
            p: Some(player.clone()),
            door: None,
            npc: None,
            plugin: None,
        };
        let entered = kg::enter(&mut host, index);
        self.inner.drain(player);
        entered
    }
}

impl RugHost for Access<'_> {
    fn weapon_equipped(&mut self) -> Result<bool> {
        let p = self.player()?;
        Ok(self.live.equipment_slot(&p, rug::SLOT_WEAPON).is_some())
    }
    fn equipment_replace(&mut self, item: Option<i32>, slot: i32) -> Result<()> {
        // equipment.replace(new Item(id), slot): Item(id) is one, charge 1000.
        let p = self.player()?;
        crate::world::combat_pulse::Host::equipment_replace(
            self.live,
            &p,
            item.map(|id| (id, 1, 1000)),
            slot,
        )
        .map_err(fail)
    }
    fn equipment_remove(&mut self, id: i32) -> Result<bool> {
        // ContentAPI removeItem(player, id, EQUIPMENT): equipment.remove(new
        // Item(id)), fired.
        let p = self.player()?;
        let item = tutors::Host::constant_item(self.live, id, 1).map_err(fail)?;
        let removed = super::super::equipment::with(self.live, &p, |c, defs, ctx| {
            c.remove(Some(&item), None, true, defs, ctx)
        })
        .map_err(fail);
        self.live.inner.drain(&p);
        removed
    }
    fn set_varp(&mut self, index: i32, value: i32) -> Result<()> {
        let p = self.player()?;
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varp(ctx, Some(owner), index, value, false)
            })
            .map_err(fail)
    }
    fn game_ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn set_disabled_ticks(&mut self, ticks: i32) -> Result<()> {
        let p = self.player()?;
        crate::world::combat_pulse::impact::set_disabled_ticks(self.live, &p, ticks).map_err(fail)
    }
    fn remove_tabs(&mut self, tabs: &[i32]) -> Result<()> {
        let p = self.player()?;
        self.with_ui(&p, |inner, m| {
            crate::world::interfaces::remove_tabs(inner, m, tabs)
        })
    }
    fn restore_tabs(&mut self) -> Result<()> {
        let p = self.player()?;
        self.with_ui(&p, crate::world::interfaces::restore_tabs)
    }
    fn send_interface_config(&mut self, interface: i32, child: i32, hide: bool) -> Result<()> {
        let p = self.player()?;
        let counter = self
            .live
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let frame = rs09_protocol::game::updates::interface_hidden(
            hide,
            counter,
            interface.wrapping_shl(16) | child,
        );
        self.live.inner.queue_native(&p, frame);
        Ok(())
    }
    fn play_jingle(&mut self, id: i32) -> Result<()> {
        // ContentAPI.playJingle: the secondary MusicPacket.
        let p = self.player()?;
        self.live
            .inner
            .queue_native(&p, super::super::tabs::music_frame(id, true));
        Ok(())
    }
    fn register_logout_listener(&mut self, _: &str) -> Result<()> {
        let p = self.player()?;
        self.live.round.access.carpet_logout.insert(p.node());
        Ok(())
    }
    fn clear_logout_listener(&mut self, _: &str) -> Result<()> {
        let p = self.player()?;
        self.live.round.access.carpet_logout.remove(&p.node());
        Ok(())
    }
    fn agility_walk_run(&mut self, start: [i32; 3], end: [i32; 3]) -> Result<()> {
        let p = self.player()?;
        self.live
            .agility_walk(
                &p,
                crate::world::agility::Walk {
                    course_index: -1,
                    start,
                    end,
                    animation: None,
                    experience: 0.0,
                    message: None,
                    infinite_run: true,
                },
            )
            .map_err(fail)
    }
    fn animate_reset(&mut self) -> Result<()> {
        // player.animate(new Animation(-1)).
        let p = self.player()?;
        let animator = self.live.inner.canonical(&p).animator.clone();
        animator
            .animate(
                &mut self.live.walk.animations,
                Some(crate::world::animation::Animation::new(-1)),
                None,
            )
            .map(drop)
            .map_err(fail)
    }
    fn move_step(&mut self) -> Result<()> {
        let p = self.player()?;
        let at = self.player_location()?;
        self.live
            .entity_move_step(p.node(), Location::new(at[0], at[1], at[2]))
            .map_err(fail)
    }
    fn submit_carpet_pulse(&mut self, carpet: Carpet) -> Result<()> {
        // GameWorld.getPulser().submit(new Pulse(1, player) {..}).
        let p = self.player()?;
        self.submit_player_pulse(
            &p,
            rug::CARPET_PULSE_DELAY,
            rug::CARPET_PULSE_CLASS,
            AccessPulse::Carpet(p.clone(), carpet),
        )
    }
}

impl Access<'_> {
    /// An InterfaceManager call on the player's manager.
    fn with_ui<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut super::super::inner::Inner,
            &crate::world::interfaces::Manager,
        ) -> crate::world::interfaces::Result<T>,
    ) -> Result<T> {
        let manager = self.live.inner.canonical(p).player.manager();
        let previous = self.live.inner.current.replace(p.clone());
        let result = f(&mut self.live.inner, &manager);
        self.live.inner.current = previous;
        self.live.inner.drain(p);
        result.map_err(fail)
    }
}

/// RugMerchantDialogue as a native DialoguePlugin: its fields between
/// screens.
#[derive(Default)]
pub struct RugTalk {
    rug: Mutex<rug::Rug>,
}
impl RugTalk {
    fn run(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Access<'_>, &mut rug::Rug) -> Result<bool>,
    ) -> dlg::Result<bool> {
        let player = P(this.player().ok_or(dlg::Error::Null)?);
        let mut talk = self.rug.lock().map_err(|_| dlg::Error::Null)?.clone();
        let mut h = Access {
            live: host,
            p: Some(player.clone()),
            door: None,
            npc: this.npc(),
            plugin: Some(this.clone()),
        };
        let result = f(&mut h, &mut talk);
        host.inner.drain(&player);
        this.set_stage(talk.stage);
        *self.rug.lock().map_err(|_| dlg::Error::Null)? = talk;
        result.map_err(|e| match e {
            Error::Null => dlg::Error::Null,
            Error::Index => dlg::Error::Index,
            Error::Binding(t) => dlg::Error::Binding(format!("{}: {t}", rug::RUG_DIALOGUE_CLASS)),
        })
    }
}
impl PluginBody<Live> for RugTalk {
    fn class_name(&self) -> &str {
        rug::RUG_DIALOGUE_CLASS
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> dlg::Result<Vec<i32>> {
        Ok(rug::ids().to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<dlg::NodeHandle>,
    ) -> dlg::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, RugTalk::default()).map(Some)
    }
    fn open(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        args: &[dlg::Arg<Live>],
    ) -> dlg::Result<bool> {
        let args: Vec<rug::Arg> = args
            .iter()
            .map(|a| match a {
                dlg::Arg::Npc(n) => {
                    this.set_npc(Some(n.clone()));
                    rug::Arg::Npc(host.inner.npcs.rows.get(&n.node()).map_or(-1, |r| r.id))
                }
                dlg::Arg::Null => rug::Arg::Null,
                _ => rug::Arg::Other,
            })
            .collect();
        self.run(host, this, |h, talk| rug::open(h, talk, &args))
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        _: i32,
        button: i32,
    ) -> dlg::Result<bool> {
        self.run(host, this, |h, talk| rug::handle(h, talk, button))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// RugMerchantPlugin's "travel": its `handle(player, npc, option)`.
    pub fn rug_travel_option(&mut self, p: &P, npc: &P) -> Result<bool> {
        let id = self
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .map_or(-1, |row| row.id);
        let mut host = Access {
            live: self,
            p: Some(p.clone()),
            door: None,
            npc: Some(npc.clone()),
            plugin: None,
        };
        let handled = rug::travel_option(&mut host, id);
        self.inner.drain(p);
        handled
    }

    /// RugDestination.travel's "magic-carpet" logout listener: the carpet
    /// out of the equipment.
    pub fn carpet_logout_listener(&mut self, p: &P) -> std::result::Result<(), String> {
        if !self.round.access.carpet_logout.remove(&p.node()) {
            return Ok(());
        }
        let mut host = Access {
            live: self,
            p: Some(p.clone()),
            door: None,
            npc: None,
            plugin: None,
        };
        rug::logout(&mut host).map_err(|e| format!("magic-carpet: {e:?}"))
    }
}

/// CartConductorDialogue as a native DialoguePlugin: its fields between
/// screens.
#[derive(Default)]
pub struct ConductorTalk {
    talk: Mutex<kg::Conductor>,
}
impl ConductorTalk {
    fn run(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Access<'_>, &mut kg::Conductor) -> Result<bool>,
    ) -> dlg::Result<bool> {
        let player = P(this.player().ok_or(dlg::Error::Null)?);
        let mut talk = self.talk.lock().map_err(|_| dlg::Error::Null)?.clone();
        let mut h = Access {
            live: host,
            p: Some(player.clone()),
            door: None,
            npc: this.npc(),
            plugin: Some(this.clone()),
        };
        let result = f(&mut h, &mut talk);
        host.inner.drain(&player);
        this.set_stage(talk.stage);
        *self.talk.lock().map_err(|_| dlg::Error::Null)? = talk;
        result.map_err(|e| match e {
            Error::Null => dlg::Error::Null,
            Error::Index => dlg::Error::Index,
            Error::Binding(t) => {
                dlg::Error::Binding(format!("{}: {t}", kg::CONDUCTOR_DIALOGUE_CLASS))
            }
        })
    }
}
impl PluginBody<Live> for ConductorTalk {
    fn class_name(&self) -> &str {
        kg::CONDUCTOR_DIALOGUE_CLASS
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> dlg::Result<Vec<i32>> {
        Ok(kg::conductor_ids().to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<dlg::NodeHandle>,
    ) -> dlg::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, ConductorTalk::default()).map(Some)
    }
    fn open(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        args: &[dlg::Arg<Live>],
    ) -> dlg::Result<bool> {
        // `args[0] as NPC`: none is an index error, null (or anything but
        // an NPC, which the live world never passes) a null.
        let npc = args.first().map(|a| match a {
            dlg::Arg::Npc(n) => {
                this.set_npc(Some(n.clone()));
                Some(host.inner.npcs.rows.get(&n.node()).map_or(-1, |r| r.id))
            }
            _ => None,
        });
        self.run(host, this, |h, talk| kg::conductor_open(h, talk, npc))
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        _: i32,
        button: i32,
    ) -> dlg::Result<bool> {
        self.run(host, this, |h, talk| kg::conductor_handle(h, talk, button))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `FacialExpression` by the boatmen's animations.
fn boat_expression(id: i32) -> Option<dlg::FacialExpression> {
    dlg::FacialExpression::value_of(match id {
        boat::OLD_HAPPY => "OLD_HAPPY",
        boat::OLD_NORMAL => "OLD_NORMAL",
        _ => "FRIENDLY",
    })
}

impl BoatHost for Access<'_> {
    fn username(&mut self) -> Result<String> {
        let p = self.player()?;
        Ok(self.live.inner.slot(&p).name.clone())
    }
    fn npcl(&mut self, expr: i32, message: &str) -> Result<()> {
        let plugin = self.plugin.clone().ok_or(Error::Null)?;
        plugin
            .npcl(self.live, boat_expression(expr), Some(&dlg::text(message)))
            .map(|_| ())
            .map_err(fail)
    }
    fn playerl(&mut self, expr: i32, message: &str) -> Result<()> {
        let plugin = self.plugin.clone().ok_or(Error::Null)?;
        plugin
            .playerl(self.live, boat_expression(expr), Some(&dlg::text(message)))
            .map(|_| ())
            .map_err(fail)
    }
    fn show_topics(&mut self, topics: &[BoatTopic]) -> Result<()> {
        let plugin = self.plugin.clone().ok_or(Error::Null)?;
        let topics: Vec<dlg::Topic<Live>> = topics
            .iter()
            .map(|t| {
                dlg::Topic::new(dlg::TopicData {
                    expr: boat_expression(t.expr).unwrap_or(dlg::FacialExpression::Asking),
                    text: dlg::text(t.text),
                    to_stage: dlg::Target::Stage(t.to),
                    skip_player: false,
                    show_condition: None,
                })
            })
            .collect();
        plugin
            .show_topics(self.live, &topics)
            .map(|_| ())
            .map_err(fail)
    }
    fn submit_boat_pulse(&mut self, back: bool) -> Result<()> {
        // submitWorldPulse(Travel{Forth,Back}Pulse(player)): Pulse(1), no
        // node check.
        let p = self.player()?;
        let class = if back {
            boat::BACK_PULSE_CLASS
        } else {
            boat::FORTH_PULSE_CLASS
        };
        let handle = Shared::new(pulses::Pulse::new(
            boat::PULSE_DELAY,
            None,
            pulses::Class::Other,
            class.to_owned(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live.round.access.pulses.push((
            handle,
            AccessPulse::Boat(p, boat::Boat { back, counter: 0 }),
        ));
        Ok(())
    }
}

/// DwarvenBoatmanForthDialogue or DwarvenBoatmanBackDialogue as a native
/// DialoguePlugin: DialoguePlugin's own open, and its handle on the stage
/// the interpreter keeps (a topic sets it).
pub struct BoatTalk {
    back: bool,
}
impl PluginBody<Live> for BoatTalk {
    fn class_name(&self) -> &str {
        if self.back {
            boat::BACK_CLASS
        } else {
            boat::FORTH_CLASS
        }
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> dlg::Result<Vec<i32>> {
        Ok(if self.back {
            boat::back_ids()
        } else {
            boat::forth_ids()
        }
        .to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<dlg::NodeHandle>,
    ) -> dlg::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, BoatTalk { back: self.back }).map(Some)
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        _: i32,
        button: i32,
    ) -> dlg::Result<bool> {
        let player = P(this.player().ok_or(dlg::Error::Null)?);
        let mut stage = this.stage();
        let mut h = Access {
            live: host,
            p: Some(player.clone()),
            door: None,
            npc: this.npc(),
            plugin: Some(this.clone()),
        };
        let result = if self.back {
            boat::back_handle(&mut h, &mut stage, button)
        } else {
            boat::forth_handle(&mut h, &mut stage, button)
        };
        host.inner.drain(&player);
        this.set_stage(stage);
        result.map_err(|e| match e {
            Error::Null => dlg::Error::Null,
            Error::Index => dlg::Error::Index,
            Error::Binding(t) => dlg::Error::Binding(format!("{}: {t}", self.class_name())),
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
