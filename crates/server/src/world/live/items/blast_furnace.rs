//! The Blast Furnace in the live world (`world::blast_furnace`, corpus
//! `fixtures/blast-furnace`; docs/blast-furnace.md).
//!
//! Installed when the class scan names the classes: `BlastFurnace` (its
//! MapArea zone over `bfArea`, its tick as a tick listener in the scan's
//! order, its PersistPlayer hook `bf-state`), `BlastFurnaceListeners` (the
//! scenery and item `on` listeners, the two `onUseWith`, the pump's and
//! pedals' destinations) and `BlastFurnaceInterfaceListener` (onOpen of the
//! bar stock 28 and the gauge 30, onClose of 30, the bar stock's buttons);
//! `BFTempEntranceTimer` is `timers::content::Kind::BlastEntrance`.
//!
//! [`Blaster`] is the library's `Host` (and `Chat`, for the belt's
//! DialogueFile and KeldagrimPlugin's `BlastFurnaceDoorDialogue`, native
//! DialogueFiles of the player's interpreter) over the live world. The
//! companion's statics ([`BlastWorld::furnace`]) are taken out for each
//! call; a stop, zone change or onOpen that a call sets off while they are
//! out runs right after it ([`Queued`]).
//!
//! Deviations, by name: `BFBeltOre`'s `queueScript(npc, 1, STRONG)` (the
//! deposit animation) runs on the furnace's tick one tick later, not in the
//! NPC's script queue; the listeners' `PUMP_SCENERY`/`PEDAL_SCENERY` are
//! looked up at their first use, not at class load; `onClose(30)`'s
//! `pulseManager.clear()` stops the gauge's own pulse (the pulse its open
//! ran); an onOpen of 28 or 30 runs right after `openInterface` returns.
use super::super::{P, host::Live};
use super::{Ctx, Node};
use crate::{
    definitions::item::Shared,
    player::variables,
    pulses,
    world::{
        action_locks,
        animation::{Animation, Priority},
        blast_furnace::{self as bf, Chat, Dialogue, Error, Furnace, Loc, PulseKind, Result},
        dialogue::{self as d, FacialExpression, File, FileBody, Target, Topic, TopicData},
        doors::{Handle as Scenery, Location},
        drop_tables::random as rf,
        interaction_listeners::{self as listeners, Function, FunctionKind},
        interface_listeners::Callback,
        packet_handlers::Container as Held,
        player_walk::NodeHandle,
        scenery::{self as builder, ReplaceMode},
        zones::{self, Borders, EntityKind, Zone},
    },
};
use std::collections::BTreeMap;

/// The classes this binding installs.
pub const CLASS: &str = "content.minigame.blastfurnace.BlastFurnace";
pub const LISTENERS_CLASS: &str = "content.minigame.blastfurnace.BlastFurnaceListeners";
pub const INTERFACE_CLASS: &str = "content.minigame.blastfurnace.BlastFurnaceInterfaceListener";
/// `BlastFurnaceDoorDialogue` and the belt's anonymous DialogueFile.
pub const DOOR_CLASS: &str = "content.region.misc.keldagrim.handlers.BlastFurnaceDoorDialogue";
/// `BlastFurnaceForemanNPC` (an AbstractNPC of 2553).
pub const FOREMAN_CLASS: &str = "content.region.misc.keldagrim.dialogue.BlastFurnaceForemanNPC";
pub const BELT_CLASS: &str =
    "content.minigame.blastfurnace.BlastFurnaceListeners$defineListeners$11$1";

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// A listener's `on` lambda: the library's handler.
#[derive(Clone, Copy, Debug)]
pub struct BlastOn(pub bf::Option_);
impl crate::world::component_objects::NativeObject for BlastOn {}

/// The two `onUseWith` lambdas: ore on the belt, water on the dispenser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlastUse {
    Ore,
    Water,
}
impl crate::world::component_objects::NativeObject for BlastUse {}

/// A `setDest` override: its location.
#[derive(Clone, Copy, Debug)]
pub struct BlastDest(pub Loc);
impl crate::world::component_objects::NativeObject for BlastDest {}

/// BlastFurnaceInterfaceListener's callbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlastIface {
    OpenBarStock,
    OpenGauge,
    CloseGauge,
    Button,
}
impl crate::world::component_objects::NativeObject for BlastIface {}

/// What a call sets off while the statics are out: run right after it.
#[derive(Clone, Debug)]
pub enum Queued {
    /// A pulse's `stop()` override (the pump's, the pedals').
    Stop(usize, PulseKind),
    /// The zone's `areaEnter`/`areaLeave` of a player.
    Enter(usize),
    Leave(usize),
    /// onOpen of 28 or 30, right after `openInterface` returned.
    Open(usize, i32),
}

/// The furnace's statics and this binding's state.
#[derive(Default)]
pub struct BlastWorld {
    /// `BlastFurnace` (zone, tick, save hook), the listeners and the
    /// interface listener are installed.
    pub installed: bool,
    pub listeners: bool,
    /// `BlastFurnaceForemanNPC` is the class of the foreman NPCs (2553).
    pub foreman: bool,
    pub interfaces: bool,
    /// The companion's statics, players and NPCs by node.
    pub furnace: Furnace<usize, Npc>,
    /// The statics are out for a call.
    pub busy: bool,
    pub queued: Vec<Queued>,
    /// The pulses run in a pulse manager, with their player.
    pub pulses: Vec<(pulses::Handle, usize, PulseKind)>,
    /// `PUMP_SCENERY`/`PEDAL_SCENERY`, by location.
    pub cached: BTreeMap<Loc, Scenery>,
    /// The belt ores' deposit scripts: the NPC and the tick it runs at.
    pub deposits: Vec<(NodeHandle, i32)>,
    /// An `openInterface` of this binding is opening (its onOpen is
    /// recorded, then run with the world).
    pub opening: bool,
    /// BlastFurnaceForemanDialogue's flashing pulses
    /// (live/ported/blast_furnace_foreman_dialogue.rs).
    pub flashes: Vec<super::super::ported::blast_furnace_foreman_dialogue::Flash>,
}

/// A belt ore's NPC (compared by node).
#[derive(Clone)]
pub struct Npc(pub NodeHandle);
impl PartialEq for Npc {
    fn eq(&self, other: &Self) -> bool {
        self.0.node == other.0.node
    }
}
impl std::fmt::Debug for Npc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Npc({})", self.0.node)
    }
}

/// `world::blast_furnace::Host` over the live world.
pub struct Blaster<'a> {
    pub live: &'a mut Live,
    /// The DialogueFile being handled (`Chat`).
    file: Option<File<Live>>,
}

impl Blaster<'_> {
    fn p(&mut self, node: usize) -> Result<P> {
        self.live.inner.state.retain_node(node).map(P).map_err(fail)
    }
    fn api<T>(
        &mut self,
        node: usize,
        f: impl FnOnce(
            &mut super::super::ported::content_api::LiveApi<'_>,
            &super::super::ported::content_api::Node,
        ) -> crate::world::content_api::Result<T>,
    ) -> Result<T> {
        let p = self.p(node)?;
        let api_node = self.live.content_api_player(&p.0).map_err(fail)?;
        let result = self
            .live
            .with_content_api(|h| f(h, &api_node))
            .map_err(fail);
        self.live.inner.drain(&p);
        result
    }
    fn object(&mut self, [x, y, z]: Loc) -> Result<Option<Scenery>> {
        // RegionManager.getObject(location).
        let walk = &mut self.live.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(fail)
    }
    fn file(&self) -> Result<File<Live>> {
        self.file
            .clone()
            .ok_or_else(|| Error::Binding("a dialogue call outside the dialogue".into()))
    }
}

impl bf::Random for Blaster<'_> {
    fn random(&mut self, bound: i32) -> Result<i32> {
        Ok(rf::random(&mut self.live.inner.generators, bound))
    }
    fn next_bool(&mut self) -> Result<bool> {
        Ok(rf::Source::next_boolean(&mut self.live.inner.generators))
    }
}

impl bf::Host for Blaster<'_> {
    type P = usize;
    type N = Npc;

    fn uid(&mut self, p: &usize) -> Result<i32> {
        let p = self.p(*p)?;
        Ok(self.live.inner.slot(&p).uid)
    }
    fn location(&mut self, p: &usize) -> Result<Loc> {
        let at = self.live.inner.state.node_location(*p).map_err(fail)?;
        at.map(|l| l.coordinates()).ok_or(Error::Null)
    }
    fn varbit(&mut self, p: &usize, id: i32) -> Result<i32> {
        let p = self.p(*p)?;
        self.live
            .inner
            .variables(&p, |ctx, owner| variables::get_varbit(ctx, Some(owner), id))
            .map_err(fail)
    }
    fn set_varbit(&mut self, p: &usize, id: i32, value: i32, save: bool) -> Result<()> {
        let p = self.p(*p)?;
        let set = self
            .live
            .inner
            .variables(&p, |ctx, owner| {
                variables::set_varbit(ctx, Some(owner), id, value, save)
            })
            .map_err(fail);
        self.live.inner.drain(&p);
        set
    }
    fn static_level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        let p = self.p(*p)?;
        crate::world::combat_swing::Host::static_level(self.live, &p, skill).map_err(fail)
    }
    fn level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        let p = self.p(*p)?;
        crate::world::combat_swing::Host::level(self.live, &p, skill).map_err(fail)
    }
    fn reward_xp(&mut self, p: &usize, skill: i32, amount: f64) -> Result<()> {
        // rewardXP: `skills.addExperience(skill, amount)` (playerMod false).
        let p = self.p(*p)?;
        let added =
            crate::world::combat_pulse::Host::add_experience(self.live, &p, skill, amount, false)
                .map_err(fail);
        self.live.inner.drain(&p);
        added
    }
    fn free_slots(&mut self, p: &usize) -> Result<i32> {
        let p = self.p(*p)?;
        let node = Node::Player(p.0.clone());
        let container = Ctx(self.live)
            .container(&node, Held::Inventory)
            .map_err(fail)?;
        Ok(container.free_slots())
    }
    fn inventory(&mut self, p: &usize) -> Result<Vec<Option<(i32, i32)>>> {
        let p = self.p(*p)?;
        let node = Node::Player(p.0.clone());
        let container = Ctx(self.live)
            .container(&node, Held::Inventory)
            .map_err(fail)?;
        let items = container.items();
        let items = items.read();
        Ok(items
            .iter()
            .map(|slot| {
                slot.as_ref().map(|item| {
                    let item = item.read();
                    (item.id(), item.amount())
                })
            })
            .collect())
    }
    fn in_inventory(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        use crate::world::content_api as api;
        self.api(*p, |h, n| api::items::in_inventory(h, n, id, amount))
    }
    fn in_equipment(&mut self, p: &usize, id: i32) -> Result<bool> {
        use crate::world::content_api as api;
        self.api(*p, |h, n| api::items::in_equipment(h, n, id, 1))
    }
    fn remove_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        use crate::world::content_api as api;
        self.api(*p, |h, n| {
            let item = api::new_item(h, id, amount, 1000)?;
            api::items::remove_item(h, n, &api::Value::Node(item), api::Container::Inventory)
        })
    }
    fn add_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        use crate::world::content_api as api;
        self.api(*p, |h, n| {
            api::items::add_item(h, n, id, amount, api::Container::Inventory)
        })
    }
    fn add_item_or_drop(&mut self, p: &usize, id: i32) -> Result<()> {
        use crate::world::content_api as api;
        self.api(*p, |h, n| api::items::add_item_or_drop(h, n, id, 1))
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(*p)?;
        self.live.inner.message(&p, text).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn send_dialogue(&mut self, p: &usize, text: &str) -> Result<()> {
        // ContentAPI sendDialogue: splitLines, the interpreter's
        // sendDialogue.
        let p = self.p(*p)?;
        self.live.content_send_dialogue(&p, text).map_err(fail)
    }
    fn teleport(&mut self, p: &usize, [x, y, z]: Loc) -> Result<()> {
        // ContentAPI teleport(entity, loc) INSTANT:
        // `properties.teleportLocation = loc`.
        let actor = self.live.inner.state.actor(*p).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location = Some(Location::new(x, y, z));
        Ok(())
    }
    fn animate(&mut self, p: &usize, anim: i32) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .entity_visualize(&p, Some(Animation::new(anim)), None)
            .map_err(fail)
    }
    fn reset_animator(&mut self, p: &usize) -> Result<()> {
        // Animation(-1, Priority.VERY_HIGH).
        let p = self.p(*p)?;
        self.live
            .entity_visualize(
                &p,
                Some(Animation::with(-1, 0, Some(Priority::VeryHigh))),
                None,
            )
            .map_err(fail)
    }
    fn face(&mut self, p: &usize, at: Loc) -> Result<()> {
        // face(player, location): `entity.faceLocation(location)`.
        let p = self.p(*p)?;
        self.live.content_face_location(&p, at).map_err(fail)
    }
    fn lock(&mut self, p: &usize, ticks: i32) -> Result<()> {
        let p = self.p(*p)?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn lock_interactions(&mut self, p: &usize, ticks: i32) -> Result<()> {
        let p = self.p(*p)?;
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
    fn clear_pulses(&mut self, p: &usize) -> Result<()> {
        // player.pulseManager.clear(): a stop() override set off runs after
        // this call (Queued::Stop).
        let node = *p;
        self.live
            .with_walk(|world| world.clear_pulses(node))
            .map_err(fail)
    }
    fn impact(&mut self, p: &usize, amount: i32) -> Result<()> {
        // `impactHandler.manualHit(entity, amount, NORMAL)`, then
        // `playHurtAudio(entity)`.
        let p = self.p(*p)?;
        let hit = Some(crate::world::combat_pulse::HitsplatType::Normal);
        crate::world::combat_pulse::impact::manual_hit(self.live, &p, Some(&p), amount, hit)
            .map_err(fail)?;
        self.live.content_hurt_audio(&p, 0);
        Ok(())
    }
    fn max_lifepoints(&mut self, p: &usize) -> Result<i32> {
        let p = self.p(*p)?;
        crate::world::combat_swing::Host::maximum_lifepoints(self.live, &p).map_err(fail)
    }
    fn run_energy(&mut self, p: &usize) -> Result<f64> {
        let p = self.p(*p)?;
        let settings = self.live.inner.canonical(&p).player.settings();
        let energy = settings.fields.read().run_energy;
        Ok(energy)
    }
    fn set_run_energy(&mut self, p: &usize, energy: f64) -> Result<()> {
        // Settings.setRunEnergy: the field only (and the walking queue's
        // copy of it).
        let p = self.p(*p)?;
        let actor = self.live.inner.state.actor(p.node()).map_err(fail)?;
        actor.queue.state.write().entity.energy = energy;
        let settings = self.live.inner.canonical(&p).player.settings();
        settings.fields.write().run_energy = energy;
        Ok(())
    }
    fn world_ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn open_interface(&mut self, p: &usize, id: i32) -> Result<()> {
        // openInterface: `interfaceManager.open(Component(id))`; the onOpen
        // is recorded by the interface context and run right after
        // (Queued::Open).
        let player = self.p(*p)?;
        self.live.inner.blast.opening = true;
        let opened = crate::world::player_death::Host::open_component(self.live, &player.0, id)
            .map_err(fail);
        self.live.inner.blast.opening = false;
        self.live.inner.drain(&player);
        opened?;
        if (id == bf::BAR_STOCK || id == bf::TEMP_GAUGE_IFACE) && self.live.inner.blast.interfaces {
            self.live.inner.blast.queued.push(Queued::Open(*p, id));
        }
        Ok(())
    }
    fn animate_interface(&mut self, p: &usize, iface: i32, child: i32, anim: i32) -> Result<()> {
        // sendAnimationInterface(anim, iface, child).
        let p = self.p(*p)?;
        let counter = self
            .live
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let frame = rs09_protocol::game::updates::interface_animation(
            iface.wrapping_shl(16) | child,
            anim,
            counter,
        );
        self.live.inner.queue_native(&p, frame);
        Ok(())
    }
    fn open_dialogue(&mut self, p: &usize, dialogue: Dialogue) -> Result<()> {
        // openDialogue(player, file): the native DialogueFile.
        let player = self.p(*p)?;
        let file = match dialogue {
            Dialogue::Door(fee) => File::new(DoorFile { fee }),
            Dialogue::Belt => File::new(BeltFile),
        };
        let dialogue = crate::world::dialogue_dsl::Dialogue::File(file);
        let opened =
            crate::world::dialogue_dsl::api::open_dialogue(self.live, &player.0, &dialogue, &[]);
        self.live.inner.drain(&player);
        opened.map_err(fail)
    }
    fn submit_pulse(&mut self, p: &usize, kind: PulseKind) -> Result<()> {
        // submitIndividualPulse(player, pulse) (and the sink's
        // `pulseManager.run(Pulse(1))`): a STANDARD pulse of the player's
        // pulse manager.
        let player = self.p(*p)?;
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            pulse_class(kind).into(),
        ));
        let submitted = self
            .live
            .run_standard_pulse(&player, handle.clone())
            .map_err(Error::Binding)?;
        if submitted {
            if matches!(kind, PulseKind::Pump | PulseKind::Pedal) {
                self.live.walk.stopping_pulses.push(handle.clone());
            }
            let world = &mut self.live.inner.blast;
            world.pulses.retain(|(h, _, _)| h.read().running);
            world.pulses.push((handle, *p, kind));
        }
        Ok(())
    }
    fn force_move(&mut self, p: &usize, to: Loc, then: PulseKind) -> Result<()> {
        // forceMove(player, player.location, to, 0, 30) { callback }: the
        // direction from the delta's larger axis, animation 819.
        use crate::world::force_movement::Direction as D;
        let player = self.p(*p)?;
        let start = bf::Host::location(self, p)?;
        let (dx, dy) = (to[0] - start[0], to[1] - start[1]);
        let (x, y) = if dx.wrapping_abs() > dy.wrapping_abs() {
            (dx, 0)
        } else {
            (0, dy)
        };
        let dir = match (x.signum(), y.signum()) {
            (-1, -1) => D::SouthWest,
            (-1, 1) => D::NorthWest,
            (-1, _) => D::West,
            (1, -1) => D::SouthEast,
            (1, 1) => D::NorthEast,
            (1, _) => D::East,
            (_, -1) => D::South,
            _ => D::North,
        };
        self.live
            .content_force_move(
                &player,
                start,
                to,
                0,
                30,
                dir,
                819,
                super::agility::ForceThen::Blast(then),
            )
            .map_err(fail)
    }
    fn timer_active(&mut self, p: &usize) -> Result<bool> {
        self.live.has_timer_of(*p, bf::TIMER).map_err(fail)
    }
    fn register_timer(&mut self, p: &usize) -> Result<()> {
        // registerTimer(player, BFTempEntranceTimer()).
        use crate::timers::content::Kind;
        let player = self.p(*p)?;
        let registered = self
            .live
            .with_timers(&player, |natives, manager| {
                let timer = Kind::BlastEntrance.instance();
                manager.register_optional(Some(&timer), &mut (), natives)
            })
            .map_err(fail);
        self.live.inner.drain(&player);
        registered
    }
    fn scenery_id(&mut self, at: Loc) -> Result<Option<i32>> {
        Ok(self.object(at)?.map(|o| o.read().id))
    }
    fn replace_scenery(&mut self, at: Loc, id: i32) -> Result<()> {
        // replaceScenery(getScenery(at)!!, id, -1):
        // `SceneryBuilder.replace(object, object.transform(id, rotation))`.
        let object = self.object(at)?.ok_or(Error::Null)?;
        let walk = &mut self.live.walk;
        let construct = crate::world::scenery_node::transform(
            &mut walk.scene.definitions,
            &object,
            id,
            None,
            None,
            None,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(&object),
            Some(&construct),
            ReplaceMode::default(),
        )
        .map(|_| ())
        .map_err(fail)
    }
    fn animate_scenery(&mut self, at: Loc, anim: i32) -> Result<()> {
        // animateScenery(getScenery(at)!!, anim): an AnimateObjectUpdateFlag
        // on the object's chunk.
        let object = self.object(at)?.ok_or(Error::Null)?;
        let animated = {
            let o = object.read();
            crate::world::command_packets::AnimatedObject {
                location: o.location.coordinates(),
                kind: o.shape,
                rotation: o.rotation,
            }
        };
        self.live
            .flag_scenery_animation(animated, anim)
            .map_err(Error::Binding)
    }
    fn remove_scenery(&mut self, at: Loc) -> Result<()> {
        // removeScenery(PUMP_SCENERY / PEDAL_SCENERY): the object the
        // listener holds (looked up at its first use).
        let object = match self.live.inner.blast.cached.get(&at) {
            Some(o) => o.clone(),
            None => {
                let o = self.object(at)?.ok_or(Error::Null)?;
                self.live.inner.blast.cached.insert(at, o.clone());
                o
            }
        };
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::remove(&mut world, Some(&object))
            .map(|_| ())
            .map_err(fail)
    }
    fn add_scenery(&mut self, at: Loc) -> Result<()> {
        let object = match self.live.inner.blast.cached.get(&at) {
            Some(o) => o.clone(),
            None => self.object(at)?.ok_or(Error::Null)?,
        };
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::add(&mut world, Some(&object), -1, None)
            .map(|_| ())
            .map_err(fail)
    }
    fn npc_create(&mut self, id: i32, [x, y, z]: Loc) -> Result<Npc> {
        // NPC.create(id, location), `isWalks = false`, init().
        let npc = self
            .live
            .npc_construct_transient(id, Some(Location::new(x, y, z)), None)
            .map_err(fail)?;
        if let Some(row) = self.live.inner.npcs.rows.get(&npc.node) {
            row.brain.fields.write().walks = false;
        }
        self.live.npc_init(npc.node).map_err(fail)?;
        Ok(Npc(npc))
    }
    fn npc_clear(&mut self, n: &Npc) -> Result<()> {
        self.live.npc_clear(&n.0).map_err(fail)
    }
    fn npc_teleport(&mut self, n: &Npc, [x, y, z]: Loc) -> Result<()> {
        // ContentAPI teleport(npc, location) INSTANT.
        let actor = self.live.inner.state.actor(n.0.node).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location = Some(Location::new(x, y, z));
        Ok(())
    }
    fn npc_queue_deposit(&mut self, n: &Npc) -> Result<()> {
        // queueScript(npc, 1, STRONG) { animate(npc, ORE_DEPOSIT_ANIM) }: on
        // the furnace's tick a tick later.
        let due = self.live.inner.ticks.wrapping_add(1);
        self.live.inner.blast.deposits.push((n.0.clone(), due));
        Ok(())
    }
}

impl Chat for Blaster<'_> {
    fn chat_topics(&mut self, _: &usize, topics: &[(&str, i32)]) -> Result<()> {
        // showTopics(Topic(text, stage, skipPlayer = true)..).
        let file = self.file()?;
        let topics: Vec<Topic<Live>> = topics
            .iter()
            .map(|(text, stage)| {
                Topic::new(TopicData {
                    expr: FacialExpression::Asking,
                    text: d::text(text),
                    to_stage: Target::Stage(*stage),
                    skip_player: true,
                    show_condition: None,
                })
            })
            .collect();
        file.show_topics(self.live, &topics, Some(&d::text("Select an Option")))
            .map(|_| ())
            .map_err(fail)
    }
    fn chat_options(&mut self, _: &usize, texts: &[&str]) -> Result<()> {
        // options(texts..): the title "Select an Option".
        let file = self.file()?;
        let lines = crate::world::content::java_plugin::lines(texts);
        file.options(self.live, &lines, None).map_err(fail)
    }
    fn chat_end(&mut self, _: &usize) -> Result<()> {
        let file = self.file()?;
        file.end(self.live).map_err(fail)
    }
}

/// `world::blast_furnace::ForemanHost` over the live world.
struct Foreman<'a> {
    live: &'a mut Live,
}

impl bf::Random for Foreman<'_> {
    fn random(&mut self, bound: i32) -> Result<i32> {
        Ok(rf::random(&mut self.live.inner.generators, bound))
    }
    fn next_bool(&mut self) -> Result<bool> {
        Ok(rf::Source::next_boolean(&mut self.live.inner.generators))
    }
}

impl bf::ForemanHost for Foreman<'_> {
    type N = P;
    fn npc_base_tick(&mut self, _: &P) -> Result<()> {
        // NPC.handleTickActions: run by the NPC tick kernel right before.
        Ok(())
    }
    fn foreman_message(&mut self) -> Result<usize> {
        // MESSAGES.random(): Kotlin's Random.Default is the world thread's
        // ThreadLocalRandom.
        let size = bf::FOREMAN_MESSAGES.len() as i32;
        let index = self
            .live
            .inner
            .generators
            .thread_local_next_int(size)
            .ok_or(Error::Null)?;
        usize::try_from(index).map_err(|_| Error::Index)
    }
    fn send_chat(&mut self, npc: &P, message: &str, delay: i32) -> Result<()> {
        use crate::world::content::{Actor, Services};
        Services::api_send_chat(self.live, Actor::Npc(npc), message, delay).map_err(fail)
    }
}

fn pulse_class(kind: PulseKind) -> &'static str {
    match kind {
        PulseKind::Pump => {
            "content.minigame.blastfurnace.BlastFurnaceListeners$defineListeners$3$1$1"
        }
        PulseKind::Pedal => {
            "content.minigame.blastfurnace.BlastFurnaceListeners$defineListeners$5$1$1"
        }
        PulseKind::Refuel => {
            "content.minigame.blastfurnace.BlastFurnaceListeners$defineListeners$8$1"
        }
        PulseKind::Sink => {
            "content.minigame.blastfurnace.BlastFurnaceListeners$defineListeners$20$1"
        }
        PulseKind::Gauge => {
            "content.minigame.blastfurnace.BlastFurnaceInterfaceListener$defineInterfaceListeners$2$1"
        }
    }
}

fn dialogue_error(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        other => d::Error::Binding(format!("{other:?}")),
    }
}

/// KeldagrimPlugin's `BlastFurnaceDoorDialogue(fee)`.
pub struct DoorFile {
    fee: i32,
}
impl FileBody<Live> for DoorFile {
    fn class_name(&self) -> &str {
        DOOR_CLASS
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, button: i32) -> d::Result<()> {
        let p = this.player().ok_or(d::Error::Null)?;
        let fee = self.fee;
        let stage = this.stage(host)?;
        let file = this.clone();
        // The door dialogue never touches the statics: its opening stage runs
        // inside the stairs' listener, which holds them.
        let next = host
            .with_blast_chat(file, |h| bf::door_dialogue(h, &p.node, fee, stage, button))
            .map_err(dialogue_error)?;
        if next != stage {
            this.set_stage(host, next)?;
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The belt's "put-ore-on" DialogueFile.
pub struct BeltFile;
impl FileBody<Live> for BeltFile {
    fn class_name(&self) -> &str {
        BELT_CLASS
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> d::Result<()> {
        let p = this.player().ok_or(d::Error::Null)?;
        let stage = this.stage(host)?;
        let file = this.clone();
        // Stage 0 (the dialogue's opening, inside the belt's listener, which
        // holds the statics) never touches them.
        let next = if stage == 0 {
            host.with_blast_chat(file, |h| {
                bf::belt_dialogue(h, &mut Furnace::default(), &p.node, stage)
            })
        } else {
            host.with_blast(Some(file), |h, f| bf::belt_dialogue(h, f, &p.node, stage))
        }
        .map_err(dialogue_error)?;
        if next != stage {
            this.set_stage(host, next)?;
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The MapZone ClassScanner makes for the MapArea.
pub struct BlastArea;
impl zones::Behavior<Live> for BlastArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(
        &self,
        zone: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
    ) -> zones::Result<bool> {
        // `clazz.areaEnter(e)`, then `super.enter(e)`.
        if matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            host.blast_queue(Queued::Enter(entity.node))
                .map_err(|e| zones::Error::Binding(format!("{e:?}")))?;
        }
        zones::base_enter(zone, host, entity)
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        _: bool,
    ) -> zones::Result<bool> {
        // `clazz.areaLeave(e, logout)`, then `super.leave` (true).
        if matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            host.blast_queue(Queued::Leave(entity.node))
                .map_err(|e| zones::Error::Binding(format!("{e:?}")))?;
        }
        Ok(true)
    }
}

/// The furnace's PersistPlayer hook index in the scan.
pub fn hook_index() -> Option<usize> {
    crate::startup::scan::section("listeners.persistPlayer")
        .iter()
        .position(|class| *class == CLASS)
}

/// serde JSON to JSON-simple's DOM (the save file's).
pub fn to_java(value: &serde_json::Value) -> rs09_game_core::java_json::Json {
    use rs09_game_core::java_json::Json;
    match value {
        serde_json::Value::Null => Json::Null,
        serde_json::Value::Bool(b) => Json::Bool(*b),
        serde_json::Value::Number(n) => match n.as_i64() {
            Some(i) => Json::Int(i),
            None => Json::Double(n.as_f64().unwrap_or(0.0)),
        },
        serde_json::Value::String(s) => Json::Text(s.clone()),
        serde_json::Value::Array(a) => Json::Array(a.iter().map(to_java).collect()),
        serde_json::Value::Object(o) => {
            Json::Object(o.iter().map(|(k, v)| (k.clone(), to_java(v))).collect())
        }
    }
}

/// JSON-simple's DOM to serde JSON.
pub fn from_java(value: &rs09_game_core::java_json::Json) -> serde_json::Value {
    use rs09_game_core::java_json::Json;
    match value {
        Json::Null => serde_json::Value::Null,
        Json::Bool(b) => serde_json::Value::Bool(*b),
        Json::Int(i) => serde_json::Value::from(*i),
        Json::Double(d) => serde_json::Value::from(*d),
        Json::Text(s) => serde_json::Value::String(s.clone()),
        Json::Array(a) => serde_json::Value::Array(a.iter().map(from_java).collect()),
        Json::Object(o) => {
            serde_json::Value::Object(o.iter().map(|(k, v)| (k.clone(), from_java(v))).collect())
        }
    }
}

/// The lambda names of `defineListeners`, in registration order.
fn lambda(n: usize) -> String {
    format!("{LISTENERS_CLASS}$defineListeners${n}")
}

impl Live {
    /// Runs `f` with the furnace's statics out of the world, then what it
    /// set off ([`Queued`]).
    pub fn with_blast<T>(
        &mut self,
        file: Option<File<Live>>,
        f: impl FnOnce(&mut Blaster<'_>, &mut Furnace<usize, Npc>) -> Result<T>,
    ) -> Result<T> {
        if self.inner.blast.busy {
            return Err(Error::Binding(
                "the Blast Furnace's statics re-entered".into(),
            ));
        }
        self.inner.blast.busy = true;
        let mut furnace = std::mem::take(&mut self.inner.blast.furnace);
        let out = f(&mut Blaster { live: self, file }, &mut furnace);
        self.inner.blast.furnace = furnace;
        self.inner.blast.busy = false;
        let after = self.blast_run_queued();
        let out = out?;
        after?;
        Ok(out)
    }

    /// Runs a dialogue stage that never touches the statics, inside a call
    /// that holds them or not.
    pub fn with_blast_chat<T>(
        &mut self,
        file: File<Live>,
        f: impl FnOnce(&mut Blaster<'_>) -> Result<T>,
    ) -> Result<T> {
        let out = f(&mut Blaster {
            live: self,
            file: Some(file),
        });
        if !self.inner.blast.busy {
            self.blast_run_queued()?;
        }
        out
    }

    /// A stop, zone change or onOpen: now, or after the running call.
    fn blast_queue(&mut self, q: Queued) -> Result<()> {
        self.inner.blast.queued.push(q);
        if self.inner.blast.busy {
            return Ok(());
        }
        self.blast_run_queued()
    }

    fn blast_run_queued(&mut self) -> Result<()> {
        while !self.inner.blast.queued.is_empty() {
            let q = self.inner.blast.queued.remove(0);
            match q {
                Queued::Stop(owner, kind) => {
                    if self.inner.players.contains_key(&owner) {
                        self.with_blast(None, |h, f| bf::pulse_stop(h, f, &owner, kind))?;
                    }
                }
                Queued::Enter(p) => self.with_blast(None, |h, f| bf::area_enter(h, f, &p))?,
                Queued::Leave(p) => self.with_blast(None, |h, f| bf::area_leave(h, f, &p))?,
                Queued::Open(p, id) => {
                    if !self.inner.players.contains_key(&p) {
                        continue;
                    }
                    if id == bf::BAR_STOCK {
                        self.with_blast(None, |h, f| bf::open_bar_stock(h, f, &p))?;
                    } else {
                        self.with_blast(None, |h, _| bf::open_gauge(h, &p))?;
                    }
                }
            }
        }
        Ok(())
    }

    /// BlastFurnace's MapArea, tick and save hook; BlastFurnaceListeners;
    /// BlastFurnaceInterfaceListener: each if the class scan names it.
    pub fn install_blast_furnace(&mut self) -> std::result::Result<(), String> {
        let content = crate::startup::scan::section("scan.contentInterfaces");
        if content.contains(&CLASS) {
            let name = "BlastFurnaceMapArea";
            let map_zone = Zone::new(Some(name), true, &[], BlastArea);
            let [x1, y1, x2, y2] = bf::AREA;
            map_zone
                .register(self, &Borders::new(x1, y1, x2, y2))
                .map_err(|e| format!("{name}: {e:?}"))?;
            map_zone
                .configure(self)
                .map_err(|e| format!("{name}: {e:?}"))?;
            self.inner.blast.installed = true;
        }
        if crate::startup::scan::section("scan.initializable").contains(&FOREMAN_CLASS) {
            self.inner.blast.foreman = true;
        }
        if content.contains(&INTERFACE_CLASS) {
            let err = |e| format!("{INTERFACE_CLASS}: {e:?}");
            self.listeners
                .add_open(bf::BAR_STOCK, Callback::open(BlastIface::OpenBarStock))
                .map_err(err)?;
            self.listeners
                .add_open(bf::TEMP_GAUGE_IFACE, Callback::open(BlastIface::OpenGauge))
                .map_err(err)?;
            self.listeners
                .add_close(bf::TEMP_GAUGE_IFACE, Callback::open(BlastIface::CloseGauge))
                .map_err(err)?;
            self.listeners
                .add(bf::BAR_STOCK, None, Callback::button(BlastIface::Button))
                .map_err(err)?;
            self.inner.blast.interfaces = true;
        }
        if content.contains(&LISTENERS_CLASS) {
            let casing = super::super::global::RootCasing;
            let registry = self.item_actions.listeners.clone();
            let scenery = listeners::Kind::Scenery.ordinal();
            let item = listeners::Kind::Item.ordinal();
            let err = |e: listeners::Error| format!("{LISTENERS_CLASS}: {e:?}");
            let mut n = 0;
            for r in bf::registrations() {
                n += 1;
                match r {
                    bf::Registration::On(id, is_scenery, option, handler) => {
                        let f = Function::new(FunctionKind::On, lambda(n), BlastOn(handler));
                        let kind = if is_scenery { scenery } else { item };
                        registry
                            .add_ids(&casing, &[id], kind, &[option.encode_utf16().collect()], f)
                            .map_err(err)?;
                    }
                    bf::Registration::UseWith(used, with) => {
                        let which = if used == bf::BUCKET_OF_WATER {
                            BlastUse::Water
                        } else {
                            BlastUse::Ore
                        };
                        let f = Function::new(FunctionKind::UseWith, lambda(n), which);
                        registry.add_use(used, with, scenery, f).map_err(err)?;
                    }
                    bf::Registration::Dest(id, at) => {
                        let f = Function::new(FunctionKind::Destination, lambda(n), BlastDest(at));
                        registry.add_destination(scenery, id, f).map_err(err)?;
                    }
                    _ => {}
                }
            }
            self.inner.blast.listeners = true;
        }
        Ok(())
    }

    /// `BlastFurnaceForemanNPC.handleTickActions()` of an NPC, if it is a
    /// foreman: after the NPC tick kernel, whose own handleTickActions is
    /// the `super` call (so the base tick is not run again here).
    pub fn blast_foreman_tick(&mut self, node: usize) -> Option<std::result::Result<(), String>> {
        if !self.inner.blast.foreman
            || self
                .inner
                .npcs
                .rows
                .get(&node)
                .is_none_or(|row| row.id != bf::FOREMAN)
        {
            return None;
        }
        let npc = match self.inner.state.retain_node(node) {
            Ok(npc) => npc,
            Err(e) => return Some(Err(format!("BlastFurnaceForemanNPC: {e:?}"))),
        };
        let mut host = Foreman { live: self };
        Some(
            bf::foreman_tick(&mut host, &P(npc))
                .map_err(|e| format!("BlastFurnaceForemanNPC.handleTickActions: {e:?}")),
        )
    }

    /// BlastFurnace.tick() (a tick listener in the scan's order), after the
    /// belt ores' deposit scripts that are due.
    pub fn blast_tick(&mut self) -> std::result::Result<(), String> {
        if !self.inner.blast.installed {
            return Ok(());
        }
        let now = self.inner.ticks;
        let (due, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.inner.blast.deposits)
            .into_iter()
            .partition(|(_, at)| *at <= now);
        self.inner.blast.deposits = kept;
        for (npc, _) in due {
            if self
                .inner
                .npcs
                .rows
                .get(&npc.node)
                .is_some_and(|r| r.active)
            {
                self.npc_animate(npc.node, Some(Animation::new(bf::ORE_DEPOSIT_ANIM)), None)
                    .map_err(|e| format!("BFBeltOre's deposit: {e:?}"))?;
            }
        }
        self.with_blast(None, |h, f| bf::tick(h, f))
            .map_err(|e| format!("{CLASS}.tick: {e:?}"))
    }

    /// A listener's `on` lambda at its arrival.
    pub fn blast_on(&mut self, on: bf::Option_, p: &Node, _: &Node) -> Result<bool> {
        let Node::Player(player) = p else {
            return Err(Error::Cast);
        };
        let node = player.node;
        let out = self.with_blast(None, |h, f| bf::handle(h, f, &node, on));
        self.inner.drain(&P(player.clone()));
        out
    }

    /// An `onUseWith` lambda at its arrival.
    pub fn blast_use(&mut self, which: BlastUse, p: &Node, used: &Node) -> Result<bool> {
        let (Node::Player(player), Node::Item(item)) = (p, used) else {
            return Err(Error::Cast);
        };
        let node = player.node;
        let id = item.read().id();
        let out = match which {
            BlastUse::Ore => self.with_blast(None, |h, f| bf::ore_on_belt(h, f, &node, id)),
            BlastUse::Water => self.with_blast(None, |h, f| bf::water_on_dispenser(h, f, &node)),
        };
        self.inner.drain(&P(player.clone()));
        out
    }

    /// The bar stock's buttons (`on(28)`), if the callback is this
    /// binding's.
    pub fn blast_button(
        &mut self,
        callback: &Callback,
        owner: &NodeHandle,
        button: i32,
    ) -> Option<Result<bool>> {
        let listener = *callback.value::<BlastIface>()?;
        if listener != BlastIface::Button {
            return Some(Err(Error::Binding(
                "a Blast Furnace open listener as a button".into(),
            )));
        }
        let node = owner.node;
        let out = self.with_blast(None, |h, f| bf::bar_stock_button(h, f, &node, button));
        self.inner.drain(&P(owner.clone()));
        Some(out)
    }

    /// forceMove's callback of the pump or the pedals.
    pub fn blast_force_arrived(&mut self, p: &P, kind: PulseKind) -> Result<()> {
        let node = p.node();
        let out = self.with_blast(None, |h, _| bf::force_move_arrived(h, &node, kind));
        self.inner.drain(p);
        out
    }

    /// BFTempEntranceTimer.run of a player.
    pub fn blast_timer_run(&mut self, p: &P) -> Result<()> {
        let node = p.node();
        let out = self.with_blast(None, |h, _| bf::timer_run(h, &node).map(|_| ()));
        self.inner.drain(p);
        out
    }

    /// A pulse of this binding by identity: `Some` with whether it ended
    /// (a finished pulse runs its `stop()`).
    pub fn blast_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.inner.blast.pulses;
        let at = pulses.iter().position(|(h, _, _)| h.same(pulse))?;
        let (handle, owner, kind) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            pulses::stop_base(&handle);
            return Some(Ok(true));
        }
        let result = self.with_blast(None, |h, f| {
            let done = bf::pulse(h, f, &owner, kind)?;
            if done {
                bf::pulse_stop(h, f, &owner, kind)?;
            }
            Ok(done)
        });
        if let Ok(p) = self.inner.state.retain_node(owner) {
            self.inner.drain(&P(p));
        }
        match result {
            Ok(false) => self.inner.blast.pulses.push((handle, owner, kind)),
            _ => {
                self.walk.stopping_pulses.retain(|h| !h.same(&handle));
                pulses::stop_base(&handle);
            }
        }
        Some(result)
    }

    /// A pulse a pulse manager stopped: its `stop()` override.
    pub fn blast_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Option<Result<()>> {
        let pulses = &mut self.inner.blast.pulses;
        let at = pulses.iter().position(|(h, _, _)| h.same(pulse))?;
        let (_, owner, kind) = pulses.remove(at);
        Some(self.blast_queue(Queued::Stop(owner, kind)))
    }
}

impl super::super::inner::Inner {
    /// `onClose(30)`: `pulseManager.clear()`, here the gauge's pulse.
    pub fn blast_close_gauge(&mut self, owner: usize) {
        for (handle, p, kind) in &self.blast.pulses {
            if *p == owner && *kind == PulseKind::Gauge {
                pulses::stop_base(handle);
            }
        }
        self.blast.pulses.retain(|(h, _, _)| h.read().running);
    }
}
