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
//! The binding has no JVM corpus of its own.
use super::{super::host::Live, P, doors::Opener};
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
}

/// What a submitted pulse belongs to.
#[derive(Clone)]
pub enum AccessPulse {
    Suit(P),
    Charge(doors::Handle),
}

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
        let p = self.player()?;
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
        animation: i32,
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
                    animation: Some(animation),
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
        }
        Ok(())
    }

    /// The class's `handle(player, node, option)`.
    pub fn region_access_handle(
        &mut self,
        player: &P,
        class: Class,
        object: &doors::Handle,
        _option: &str,
    ) -> Result<bool> {
        let node = node_of(object);
        let mut suits = std::mem::take(&mut self.round.access.suits);
        let mut host = Access {
            live: self,
            p: Some(player.clone()),
            door: Some(object.clone()),
        };
        let handled = ra::handle(&mut host, class, &mut suits, &node);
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
                };
                ra::suit_pulse(&mut host, &npc)
            }
            AccessPulse::Charge(door) => {
                let node = node_of(&door);
                let mut host = Access {
                    live: self,
                    p: None,
                    door: Some(door),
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
