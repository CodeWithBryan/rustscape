//! Walking and `Player.tick`'s entity part on the canonical actor state.
//!
//! The walk packets reach `world::walk_request` through
//! [`player_walk::World::process`]; the movement pulse it starts runs in the
//! canonical state's runner; `Entity.tick` is
//! [`player_walk::World::entity_before_masks`] (scripts, the walking queue,
//! timers; a player's runs with [`super::scripts::ScriptHost`], which puts
//! the whole world behind its script bodies) and the masks are the canonical player's
//! [`crate::world::prepared_masks::PreparedMasks`]. Collision is the cache
//! scene ([`crate::world::scene`]), loaded region by region as players
//! reach them.
//!
//! Answers here that are not a native library are named
//! ([`super::not_ported`]) and listed in docs/live-world.md.
use super::{inner::Slot, not_ported::NotPorted};
use crate::{
    pulses,
    world::{
        action_locks,
        doors::{self, Location},
        interfaces,
        player_walk::{self, Event, Node, NodeHandle, Query, State},
        prepared_masks::FaceTarget,
        scene::{self, CacheAssets, Scene},
        script_runtime,
        walk_request::Interfaces,
    },
};
use rs09_protocol::{
    buffer::Writer,
    game::{Frame, updates},
};
use std::collections::{BTreeMap, BTreeSet};

pub type Map = Scene<CacheAssets>;

/// The cache scene and the regions loaded in it.
pub struct Walk {
    pub scene: Map,
    /// Animation definitions and the animators' tick.
    pub animations:
        crate::world::prepared_animation::World<crate::definitions::animation::CacheSource>,
    pub maps: Maps,
    pub active: BTreeSet<i32>,
    /// Ground items ([`super::ground_items`]): with the scene they live in.
    pub ground: super::ground_items::Grounds,
    /// Scenery's InteractPlugin tables and option handler arena
    /// (`world::scenery_options`), with the global handlers' defaults.
    pub scenery: crate::world::scenery_options::Registry,
    /// A scenery action is being dispatched (its handler ids are the
    /// scenery arena's).
    pub scenery_dispatch: bool,
    /// `InteractionListeners` (the item packets' registry), for the scenery
    /// listener lookup.
    pub interactions: Option<crate::world::interaction_listeners::Registry>,
    /// The content listeners' movement pulses and destination overrides
    /// (super::round::Approaches, super::talk).
    pub approaches: super::round::Approaches,
    /// The player option handlers (`Option._P_ATTACK`/`_P_FOLLOW`'s),
    /// by handler id (super::follow).
    pub player_handlers: Vec<crate::world::global_handlers::registry::OptionPlugin>,
    /// A player InteractPlugin is being handled or has arrived (the legacy
    /// runtime's handler ids are the player handler arena's).
    pub player_dispatch: bool,
    /// The follow pulses' option handles with their mover (super::follow).
    pub follows: Vec<(crate::world::interaction::OptionHandle, Node)>,
    /// The content pulses running in a pulse manager (super::items::everyday):
    /// base `Pulse`s, whose `stop()` only clears `running`.
    pub content_pulses: Vec<crate::pulses::Handle>,
    /// The content pulses whose class overrides `stop()` (the milking
    /// pulse, super::items::milking).
    pub stopping_pulses: Vec<crate::pulses::Handle>,
    /// The BarbFishingSpot NPCs (super::items::barbarian): their class
    /// overrides `handleTickActions`.
    pub barbarian_spots: Vec<Node>,
    /// Pyramid Plunder's attackers (super::items::plunder_npc): their
    /// handleTickActions replaces NPC's.
    pub plunder_attackers: Vec<Node>,
    /// The familiars' follow pulses' option handles with their NPC
    /// (super::familiars): their `pulse()` answers false.
    pub familiar_follows: Vec<(crate::world::interaction::OptionHandle, Node)>,
    /// `SpellListeners.run`'s movement pulses to a spell's target node
    /// (super::modern_spells): their `update()` override and `pulse()`.
    pub spell_motions: Vec<super::modern_spells::SpellMotion>,
    /// FogInteractionHandler is registered with PluginInteractionManager
    /// (super::items::fist_of_guthix).
    pub fog_ladders: bool,
    /// Its ClimbPulses on their way to a ladder.
    pub fog_climbs: Vec<super::items::fist_of_guthix::FogClimb>,
    /// GnomeStrongholdLadderListener is registered with
    /// PluginInteractionManager (super::items::region_access).
    pub gnome_ladders: bool,
    /// BallInteraction is installed (super::witchs_house): its shared
    /// `handled` field.
    pub witchs_ball: Option<bool>,
    /// `NPCDefinition.setOptionHandler`'s global handlers by option name
    /// (FamiliarNPCOptionPlugin's five, super::familiars).
    pub npc_option_handlers: BTreeMap<String, crate::definitions::option_handler::Handle>,
    /// The NPC definitions' own handlers (`NPCDefinition.getHandlers()`,
    /// "option:<name>" by NPC id): what ported content plugins put there
    /// (super::ported, GameInstructorPlugin's Claim).
    pub npc_definition_handlers:
        BTreeMap<(i32, String), crate::definitions::option_handler::Handle>,
    /// An NPC InteractPlugin is being handled or has arrived (the legacy
    /// runtime's handler ids are the ground option registry's).
    pub npc_dispatch: bool,
    /// The movement pulses queued when `GameWorld.Pulser.updateAll` took
    /// its size this tick: the canonical state's runner is the rest of that
    /// one queue, so a movement a world pulse submits waits a tick.
    pub pulses_queued: Option<usize>,
    /// AgilityPyramidZone.LOCATION_TRAPS' moving block entries and whether
    /// the zone is configured (super::items::agility): the zone's `move`
    /// is asked from the walking queue.
    pub pyramid: super::items::agility::PyramidTraps,
    /// BrimhavenArena.LOCATION_TRAPS and `sawBladeActive`
    /// (super::items::agility): the zone's `move` is asked from the
    /// walking queue too.
    pub brim: super::items::agility::BrimTraps,
    /// Hunter's trap framework (super::items::hunter): with the scene, so
    /// the NPC movement hooks reach it.
    pub hunter: super::items::hunter::HunterState,
    /// The Vinesweeper binding's statics (super::items::vinesweeper).
    pub vinesweeper: super::items::vinesweeper::VsWorld,
    /// MageTrainingArenaPlugin is installed (super::items::mta): the
    /// recorded arena rooms' `interact` runs (super::content_zones).
    pub mta_installed: bool,
    /// The region ids of the Telekinetic Theatres' copies of 13463
    /// (super::items::mta): MTAZone's `interact` takes their exit portal.
    pub mta_theatres: std::collections::HashSet<i32>,
}

/// `scene::Services` for collision queries. The scenery services (doors,
/// audio, scripts of scenery pulses) are not bound in the live world: they
/// fail by name if reached.
#[derive(Default)]
pub struct Maps {
    pub players: BTreeSet<Node>,
    /// The ground item tokens the scenery pulses handed back (a fire's
    /// ashes, super::items::firemaking).
    pub ash_due: Vec<usize>,
}
macro_rules! unbound {
    ($name:ident($($arg:ident:$ty:ty),* $(,)?) -> $ret:ty) => {
        fn $name(&mut self, $($arg: $ty),*) -> scene::Result<$ret> {
            Err(scene::Error(concat!("not ported in the live world: scene service ", stringify!($name)).into()))
        }
    };
}
impl scene::Services<CacheAssets> for Maps {
    fn is_player(&self, n: usize) -> bool {
        self.players.contains(&n)
    }
    unbound!(location(_scene: &mut Map, _entity: usize) -> Location);
    unbound!(lock(_scene: &mut Map, _entity: usize, _ticks: i32) -> ());
    unbound!(audio(_scene: &mut Map, _entity: usize, _id: i32, _delay: Option<i32>) -> ());
    unbound!(message(_scene: &mut Map, _entity: usize, _text: &str) -> ());
    unbound!(logout_listener(_scene: &mut Map, _entity: usize, _location: Option<Location>) -> ());
    unbound!(reset_path(_scene: &mut Map, _entity: usize) -> ());
    unbound!(add_path(_scene: &mut Map, _entity: usize, _x: i32, _y: i32) -> ());
    unbound!(move_near(_scene: &mut Map, _entity: usize, _location: Location) -> bool);
    unbound!(
        diary(
            _scene: &mut Map,
            _entity: usize,
            _diary: doors::Diary,
            _level: i32,
            _task: i32,
        ) -> ()
    );
    fn ground_create(&mut self, _scene: &mut Map, item: Option<usize>) -> scene::Result<()> {
        // The expiring scenery's ground items are tokens of the binding
        // that added it (super::items::firemaking creates them).
        self.ash_due.extend(item);
        Ok(())
    }
    unbound!(pulse(_scene: &mut Map, _pulse: &pulses::Handle) -> bool);
    unbound!(stop(_scene: &mut Map, _pulse: &pulses::Handle) -> ());
    fn now_millis(&mut self) -> i64 {
        super::now_millis()
    }
}

/// The region id of a location (`Location.getRegionId`).
pub fn region_id(l: &Location) -> i32 {
    let [x, y, _] = l.coordinates();
    ((x >> 6) << 8) | (y >> 6)
}

impl Walk {
    /// Loads the region of a location, and the regions around it a viewport
    /// reaches (the original loads regions as the viewport touches them).
    pub fn activate(&mut self, l: &Location) -> Result<(), String> {
        let [x, y, _] = l.coordinates();
        for dx in [-64, 0, 64] {
            for dy in [-64, 0, 64] {
                let (rx, ry) = (x + dx, y + dy);
                if !(0..16384).contains(&rx) || !(0..16384).contains(&ry) {
                    continue;
                }
                let id = ((rx >> 6) << 8) | (ry >> 6);
                if self.active.contains(&id) {
                    continue;
                }
                self.scene
                    .context(&mut self.maps)
                    .load(id, None)
                    .map_err(|e| e.0)?;
                self.active.insert(id);
            }
        }
        Ok(())
    }
}

/// What the walk services ask of the rest of the world after the call
/// returns: these need the interface context, which the state's call holds.
pub enum Deferred {
    /// PyramidPlunderNPC.onRegionInactivity's `clear()` after NPC's
    /// (super::items::plunder_npc).
    PlunderInactive(Node),
    CloseInterfaces(Node),
    CloseChatbox(Node),
    RunToggled(Node, bool),
    /// `RegionManager.move(entity, from, to)` from the walking queue.
    RegionMove(NodeHandle, Option<Location>, Location),
    /// `Repository.removeRenderableNPC(npc)` from `onRegionInactivity`.
    RemoveRenderable(NodeHandle),
    /// A global handler's OptionHandler reached by an interaction
    /// (`InteractPlugin.handle`), run with the whole world.
    Handler(super::global::HandlerCall),
    /// `AggressiveHandler.selectTarget()` of an NPC's tick, run with the
    /// whole world right after the tick's kernel returns.
    SelectTarget(Node),
    /// `Entity.face(target)` of an NPC mover's movement pulse.
    NpcFace(Node, Option<Node>),
    /// `ImpactHandler.setDisabledTicks(ticks)` from an NPC's tick.
    ImpactDisabled(Node, i32),
    /// `CombatPulse.stop()` from a pulse manager or an NPC's tick.
    CombatStop(Node),
    /// A content listener's movement pulse arrived (`InteractionListeners`'
    /// arrival body), run with the whole world (super::talk).
    Listener(crate::world::interaction::OptionHandle),
    /// `DialogueInterpreter.close()` asked by a walk request.
    CloseDialogue(Node),
    /// A player option handler reached by the legacy arrival (super::follow).
    PlayerHandler(super::follow::PlayerHandlerCall),
    /// FamiliarNPCOptionPlugin reached by the legacy arrival
    /// (super::familiars).
    NpcHandler(super::familiars::NpcHandlerCall),
    /// PhasmatysZone's ghost branch reached by the legacy NPC arrival (a
    /// ghost, no amulet of ghostspeak): `getDialogueInterpreter().open(
    /// target.getId(), target)`, run with the whole world (the dialogue
    /// registry); a key without a dialogue plugin is refused by name.
    PhasmatysGhost {
        player: Node,
        npc: NodeHandle,
        id: i32,
        refusal: String,
    },
    /// A ported content NPC option handler (its scanned class) reached by
    /// the legacy arrival (super::ported).
    ContentNpcHandler(super::familiars::NpcHandlerCall, &'static str),
    /// MageTrainingArenaPlugin's option on a ground item (the theatre's
    /// statue, super::items::mta).
    MtaGround {
        player: Node,
        item: crate::world::ground_item::Handle,
        option: String,
    },
    /// HunterPlugin's option on a ground item (a trap's "lay"), run with
    /// the whole world (super::items::hunter).
    HunterGround {
        player: Node,
        item: crate::world::ground_item::Handle,
        option: String,
    },
    /// MageArenaPlugin's option on a ground item (a god cape's "take"), run
    /// with the whole world (super::items::mage_arena).
    MageArenaGround {
        player: Node,
        item: crate::world::ground_item::Handle,
        option: String,
    },
    /// ShieldArravPlugin's "take" of a Phoenix crossbow on the ground, run
    /// with the whole world (super::shield_of_arrav).
    ArravCrossbow {
        player: Node,
        item: crate::world::ground_item::Handle,
        option: String,
    },
    /// A follow pulse's `pulse()` (super::follow).
    Follow(crate::world::interaction::OptionHandle),
    /// `SpellListeners.run`'s movement pulse reached its node
    /// (super::modern_spells): `true` for the `update()` override's step
    /// (face, walk reset, `pulse()`), `false` for the base arrival's
    /// `pulse()`. Run with the whole world right after the runner's call.
    SpellMotion(crate::world::interaction::OptionHandle, bool),
    /// FogInteractionHandler.handle(player, ladder), run with the whole
    /// world (super::items::fist_of_guthix).
    FogLadder(Node, crate::world::doors::Handle),
    /// A Fist of Guthix ClimbPulse reached its ladder: `pulse()`.
    FogClimb(crate::world::interaction::OptionHandle),
    /// GnomeStrongholdLadderListener.handle(player, ladder) for a ladder it
    /// answers, run with the whole world (super::items::region_access).
    GnomeLadder(Node, crate::world::doors::Handle),
    /// An NPC's `Entity.tick` reached `timers.processTimers()`: run by
    /// `Live::npc_tick_of` right after the walking call returns.
    NpcTimers(Node),
    /// HunterManager's tick hook (`process(entity, TickEvent)`) of a
    /// player's `Entity.tick`, run with the whole world right after the
    /// walking call returns (super::items::hunter).
    HunterTick(Node),
    /// `Entity.fullRestore()`'s `timers.removeTimer("poison")` and
    /// `("poison:immunity")` of an NPC.
    NpcRestoreTimers(Node),
    /// ImplingBehavior's or ImplingSpawnerBehavior's onRespawn.
    ImplingRespawn(Node),
    /// The `stop()` override of a content pulse a pulse manager stopped
    /// (super::items::milking).
    ContentStop(crate::pulses::Handle),
    /// `InteractionListeners.run(id, SCENERY, option, player, node)` of an
    /// `on` listener reached by a scenery option packet (super::scenery).
    SceneryListener {
        player: NodeHandle,
        id: i32,
        option: Vec<u16>,
        object: crate::world::doors::Handle,
    },
    /// `InteractionListeners.run(id, GROUNDITEM, option, player, node)` of
    /// an `on` listener reached by a ground item option packet
    /// (super::ground_items).
    /// BallInteraction's take answered by the packet (super::witchs_house):
    /// its effects, run with the whole world.
    WitchsBall {
        player: NodeHandle,
        item: crate::world::ground_item::Handle,
        branch: super::witchs_house::BallBranch,
    },
    GroundListener {
        player: NodeHandle,
        id: i32,
        option: Vec<u16>,
        item: crate::world::ground_item::Handle,
    },
    /// AgilityPyramidZone.move reached a RollingBlock: the hook's `handle`
    /// with the whole world, right after the walking call (its answer,
    /// false, was given to the queue).
    PyramidTrap(NodeHandle, Location, Location),
    /// BrimhavenArena.move reached one of its traps: `setDirection` and the
    /// trap's `handle` with the whole world, right after the walking call
    /// (its answer, false, was given to the queue).
    BrimTrap(NodeHandle, Location, Location),
    /// BrimhavenArena.interact took a scenery option (it answered true):
    /// its body with the whole world.
    BrimInteract(NodeHandle, crate::world::doors::Handle),
    /// AncientCavern.interact took the scenery (the log or a skeleton
    /// pile): run with the whole world (super::items::agility).
    CavernInteract(NodeHandle, crate::world::doors::Handle),
    /// PuroPuroPlugin.interact's `pushThrough` (super::items::puro).
    PuroPush(NodeHandle, crate::world::doors::Handle),
    /// PhasmatysZone's worship of the Ectofuntus (super::items::skill_items).
    EctoWorship(NodeHandle),
    /// An arena room's `interact` took a scenery option (it answered
    /// true): its body with the whole world (super::items::mta).
    MtaInteract(
        NodeHandle,
        crate::world::doors::Handle,
        String,
        crate::world::mta::Room,
    ),
}

/// `player_walk::Services` and `script_runtime::Bindings` over disjoint parts
/// of the live world.
pub struct WalkHost<'a> {
    pub walk: &'a mut Walk,
    pub frames: &'a mut BTreeMap<Node, Vec<Frame>>,
    pub players: &'a BTreeMap<Node, Slot>,
    pub not_ported: &'a mut NotPorted,
    pub deferred: &'a mut Vec<Deferred>,
    pub log: &'a mut Vec<String>,
    /// The start-up's NPC store (rows, AI, behaviours).
    pub npcs: &'a mut crate::startup::npcs::Npcs,
    /// The world's generators (`RandomFunction.RANDOM` is `shared`).
    pub random: &'a mut crate::startup::generators::WorldGenerators,
    /// The NPC renderer's views (facing an NPC), when the caller holds them.
    pub npc_views: Option<&'a std::collections::HashMap<Node, crate::world::npc_render::Handle>>,
    /// The combat state (combat pulses, attributes) the NPC tick queries.
    pub combat: &'a mut super::combat::CombatWorld,
    /// `Entity.hooks` of every entity ([`super::events`]).
    pub entity_hooks: &'a mut super::events::EntityHooks,
    /// The cache's varbit definitions (a morphing scenery's child).
    pub varbits: &'a std::sync::Arc<rs09_cache::archive::Archive>,
}

impl WalkHost<'_> {
    fn send(&mut self, n: Node, frame: Frame) {
        self.frames.entry(n).or_default().push(frame);
    }
    fn masks(&self, n: Node) -> player_walk::Result<crate::world::prepared_masks::PreparedMasks> {
        self.players
            .get(&n)
            .map(|s| s.canonical.player.masks())
            .ok_or(player_walk::Error::Binding(format!(
                "masks of node {n}: not a live player (NPC masks are not joined)"
            )))
    }
    /// An NPC's update masks, made as the combat host makes them.
    fn npc_face_masks(&mut self, n: Node) -> super::combat::masks::NpcMasks {
        self.combat
            .npc_masks
            .entry(n)
            .or_insert_with(|| {
                crate::world::update_masks::Masks::new(n, crate::world::update_masks::Kind::Npc)
            })
            .clone()
    }
    fn manager(&self, n: Node) -> player_walk::Result<interfaces::Manager> {
        self.players
            .get(&n)
            .map(|s| s.canonical.player.manager())
            .ok_or(player_walk::Error::Null)
    }
}

/// `Services::metrics_enabled` of the live world.
pub const METRICS_ENABLED: bool = false;

/// `Services::interfaces` over the live players.
pub fn interfaces_of(players: &BTreeMap<Node, Slot>, n: Node) -> player_walk::Result<Interfaces> {
    let m = players
        .get(&n)
        .map(|s| s.canonical.player.manager())
        .ok_or(player_walk::Error::Null)?;
    let chatbox = interfaces::has_chatbox(&m);
    Ok(Interfaces {
        opened: interfaces::is_opened(&m),
        // `interfaceManager.opened.definition.isWalkable`
        // (PacketProcessor.processWalkPacket), not
        // InterfaceManager.isWalkable(); a missing definition is null.
        opened_walkable: m
            .fields
            .read()
            .opened
            .as_ref()
            .and_then(|c| c.read().definition.clone())
            .map(|d| d.read().walkable),
        chatbox,
        // `interfaceManager.chatbox.definition.isWalkable`, read only
        // when hasChatbox() (a chatbox other than 137, such as the
        // dialogue's options 228); a missing definition is the
        // original's null (walk_request fails with Null).
        chatbox_walkable: if chatbox {
            m.fields
                .read()
                .chatbox
                .as_ref()
                .and_then(|c| c.read().definition.clone())
                .map(|d| d.read().walkable)
        } else {
            None
        },
    })
}

/// An actor of the canonical state as a projectile path's source.
struct ActorFootprint<'a>(&'a State, Node);
impl crate::world::pathfinding::projectile::Footprint for ActorFootprint<'_> {
    fn size(&self) -> crate::world::pathfinding::Result<i32> {
        self.0
            .node_size(self.1)
            .map_err(|e| crate::world::pathfinding::Error::Binding(e.to_string()))
    }
    fn location(&self) -> crate::world::pathfinding::Result<Option<Location>> {
        self.0
            .node_location(self.1)
            .map_err(|e| crate::world::pathfinding::Error::Binding(e.to_string()))
    }
}

fn binding(e: impl std::fmt::Display) -> player_walk::Error {
    player_walk::Error::Binding(e.to_string())
}
fn binding_debug(e: impl std::fmt::Debug) -> player_walk::Error {
    player_walk::Error::Binding(format!("{e:?}"))
}

impl player_walk::Services for WalkHost<'_> {
    fn movement_update(
        &mut self,
        state: &mut State,
        approach: &crate::world::interaction::Approach,
    ) -> player_walk::Result<bool> {
        // SpellListeners.run's `update()`: `player.location
        // .withinMaxnormDistance(node.centerLocation, range) &&
        // hasLineOfSight(player, node)`; the step itself runs with the whole
        // world (Deferred::SpellMotion).
        let Some(option) = approach.option.as_ref() else {
            return Ok(false);
        };
        let Some(motion) = self
            .walk
            .spell_motions
            .iter()
            .find(|m| m.option.same(option))
        else {
            return Ok(false);
        };
        let (target, range) = (motion.target.clone(), motion.pulse.range);
        let Some(here) = state.node_location(approach.player)? else {
            return Err(player_walk::Error::Null);
        };
        let centre = script_runtime::center_location(state, &target).map_err(binding_debug)?;
        let [x, y, z] = here.coordinates();
        let [cx, cy, cz] = centre.coordinates();
        let near = z == cz && (cx - x).abs().max((cy - y).abs()) <= range;
        if !near {
            return Ok(false);
        }
        let sight = crate::world::pathfinding::projectile::can_reach(
            &mut self.walk.scene.context(&mut self.walk.maps),
            &ActorFootprint(state, approach.player),
            Some(&ActorFootprint(state, target.node)),
            false,
        )
        .map_err(binding_debug)?;
        if sight {
            self.deferred
                .push(Deferred::SpellMotion(option.clone(), true));
        }
        Ok(sight)
    }
    fn external_stop(
        &mut self,
        _: &mut State,
        pulse: &crate::pulses::Handle,
    ) -> crate::pulses::Result<()> {
        // A combat pulse current in a pulse manager: its base stops now,
        // CombatPulse.stop() runs right after this walk call returns.
        let (class, node) = {
            let p = pulse.read();
            (p.class.clone(), p.node(0).ok().flatten())
        };
        match (class, node) {
            (crate::pulses::Class::Combat, Some(node)) => {
                crate::pulses::stop_base(pulse);
                self.deferred.push(Deferred::CombatStop(node));
                Ok(())
            }
            _ if self.walk.content_pulses.iter().any(|h| h.same(pulse)) => {
                // A content listener's base Pulse: Pulse.stop(); a `stop()`
                // override runs right after this walk call returns.
                crate::pulses::stop_base(pulse);
                self.walk
                    .stopping_pulses
                    .retain(|h| h.read().running || h.same(pulse));
                if self.walk.stopping_pulses.iter().any(|h| h.same(pulse)) {
                    self.deferred.push(Deferred::ContentStop(pulse.clone()));
                }
                Ok(())
            }
            // A finished content pulse still current in its player's
            // manager after another player's `run_content_pulse` pruned it
            // from `content_pulses`: Pulse.stop() again (a `stop()`
            // override runs again, as on the JVM).
            _ if !pulse.read().running => {
                crate::pulses::stop_base(pulse);
                if self.walk.stopping_pulses.iter().any(|h| h.same(pulse)) {
                    self.deferred.push(Deferred::ContentStop(pulse.clone()));
                }
                Ok(())
            }
            _ => Err(crate::pulses::Error::Binding(
                "unregistered external stop".into(),
            )),
        }
    }
    fn external_inactive(
        &mut self,
        _: &mut State,
        pulse: &crate::pulses::Handle,
    ) -> crate::pulses::Result<bool> {
        let (class, node) = {
            let p = pulse.read();
            (p.class.clone(), p.node(0).ok().flatten())
        };
        match (class, node) {
            (crate::pulses::Class::Combat, Some(node)) => Ok(!self
                .players
                .get(&node)
                .map(|s| s.active)
                .or_else(|| self.npcs.rows.get(&node).map(|r| r.active))
                .unwrap_or(false)),
            // A content listener's base Pulse checks no node.
            _ if self.walk.content_pulses.iter().any(|h| h.same(pulse)) => Ok(false),
            _ => Err(crate::pulses::Error::Binding(
                "unregistered external checks".into(),
            )),
        }
    }
    fn query(&mut self, state: &mut State, query: Query<'_>) -> player_walk::Result<bool> {
        Ok(match query {
            Query::Locked(n) => {
                let owner = state.retain_node(n)?;
                state
                    .locks(&owner)?
                    .is_kind_locked(
                        action_locks::Kind::Movement,
                        state,
                        &mut action_locks::Clock,
                    )
                    .map_err(binding)?
            }
            Query::Timer(n, name) => {
                // timers.getTimer(name) != null over the player's or the
                // NPC's timer manager (super::timers).
                let Some(slot) = self.players.get(&n) else {
                    let row = self.npcs.rows.get(&n).ok_or_else(|| {
                        player_walk::Error::Binding(format!(
                            "timer query of node {n}: neither a player nor an NPC"
                        ))
                    })?;
                    return crate::timers::content::has_identifier(&row.timers, name)
                        .map_err(binding_debug);
                };
                slot.canonical
                    .player
                    .with_profile(|profile| {
                        crate::timers::content::has_identifier(&profile.timers, name)
                    })
                    .map_err(binding_debug)?
                    .map_err(binding_debug)?
            }
            Query::Marathon(n) => {
                // SkillcapePerks.isActive(MARATHON_RUNNER, player)
                // (super::skillcapes): only a player's run energy drains.
                let slot = self.players.get(&n).ok_or_else(|| {
                    player_walk::Error::Binding(format!("marathon query of node {n}: not a player"))
                })?;
                slot.canonical
                    .player
                    .attributes()
                    .boolean(
                        crate::world::skillcapes::Perk::MarathonRunner.attribute(),
                        false,
                    )
                    .map_err(binding_debug)?
            }
            Query::CloseDialogue(n) => {
                // DialogueInterpreter.close() runs right after the walk
                // request returns (it needs the whole world), answered true
                // meanwhile (super::talk).
                self.deferred.push(Deferred::CloseDialogue(n));
                true
            }
            Query::ZoneMove(n, from, to)
                if self.players.contains_key(&n)
                    && self.walk.pyramid.inside(&from.coordinates()) =>
            {
                // AgilityPyramidZone.move: `!isMovementLocked() && player`,
                // then LOCATION_TRAPS.get(loc).
                let owner = state.retain_node(n)?;
                let locked = state
                    .locks(&owner)?
                    .is_kind_locked(
                        action_locks::Kind::Movement,
                        state,
                        &mut action_locks::Clock,
                    )
                    .map_err(binding)?;
                let at = from.coordinates();
                if locked {
                    true
                } else if let Some(block) = self.walk.pyramid.moving.get(&at).cloned() {
                    // MovingBlockTrap: setDirection, then `!moving`.
                    let d = crate::world::agility_pyramid::logical_direction(at, to.coordinates());
                    state.actor(n)?.queue.state.write().entity.direction =
                        rs09_game_core::direction::Direction::from_code(d.to_integer());
                    !block.read().moving
                } else if crate::world::agility_pyramid::BLOCK_SETS
                    .iter()
                    .any(|(_, tiles)| tiles.contains(&at))
                {
                    // RollingBlock.handle needs the whole world; it answers
                    // false.
                    self.deferred.push(Deferred::PyramidTrap(owner, from, to));
                    false
                } else {
                    true
                }
            }
            Query::ZoneMove(n, from, to)
                if self.players.contains_key(&n) && self.walk.brim.inside(&from.coordinates()) =>
            {
                // BrimhavenArena.move: `!isMovementLocked() && player`, then
                // LOCATION_TRAPS.get(loc); BladeTrap answers true while the
                // saw is still, every other trap false after its handle.
                let owner = state.retain_node(n)?;
                let locked = state
                    .locks(&owner)?
                    .is_kind_locked(
                        action_locks::Kind::Movement,
                        state,
                        &mut action_locks::Clock,
                    )
                    .map_err(binding)?;
                let at = from.coordinates();
                match self.walk.brim.traps.get(&at) {
                    _ if locked => true,
                    None => true,
                    Some(crate::world::agility_brimhaven::Trap::BladeTrap)
                        if !self.walk.brim.saw =>
                    {
                        // setDirection, then BladeTrap.handle's `true`.
                        let d =
                            crate::world::agility_pyramid::logical_direction(at, to.coordinates());
                        state.actor(n)?.queue.state.write().entity.direction =
                            rs09_game_core::direction::Direction::from_code(d.to_integer());
                        true
                    }
                    Some(_) => {
                        self.deferred.push(Deferred::BrimTrap(owner, from, to));
                        false
                    }
                }
            }
            Query::ZoneMove(_, _, _) => {
                // ZoneMonitor.move: true unless a zone the entity is in
                // refuses; none of the installed zones (ZoneBuilder.startup's
                // six) overrides move.
                self.not_ported.default_answer(
                    "ZoneMonitor.move (no installed region zone overrides move: true)",
                );
                true
            }
            Query::CloseInterface(n) => {
                self.deferred.push(Deferred::CloseInterfaces(n));
                true
            }
        })
    }
    fn event(&mut self, state: &mut State, event: Event<'_>) -> player_walk::Result<()> {
        match event {
            Event::Minimap(n) => self.send(
                n,
                Frame {
                    opcode: 153,
                    payload: vec![],
                },
            ),
            Event::Energy(n, _) => {
                let energy = state.actor(n)?.queue.entity().energy;
                if let Some(slot) = self.players.get(&n) {
                    slot.canonical.player.settings().fields.write().run_energy = energy;
                }
                self.send(n, updates::run_energy(energy));
            }
            Event::RunToggled(n, value) => self.deferred.push(Deferred::RunToggled(n, value)),
            Event::Message(n, text) => {
                let mut w = Writer::new();
                w.pjstr(text.as_bytes()).map_err(binding)?;
                self.send(
                    n,
                    Frame {
                        opcode: 70,
                        payload: w.into_vec(),
                    },
                );
            }
            Event::RegionMove(n, from, Some(l)) => {
                // RegionManager.move needs the whole world (zones, the
                // repository): it runs right after this walking call returns.
                self.walk
                    .activate(&l)
                    .map_err(player_walk::Error::Binding)?;
                let owner = state.retain_node(n)?;
                self.deferred.push(Deferred::RegionMove(owner, from, l));
            }
            Event::RegionMove(_, _, None) => return Err(player_walk::Error::Null),
            Event::Exception(text) => self.log.push(format!("walk exception: {text}")),
            Event::Log(level, text) => self.log.push(format!("walk {level:?}: {text}")),
            Event::Debug(_, text) => self.log.push(format!("walk debug: {text}")),
            Event::Scripts(n, phase) => {
                let owner = state.retain_node(n)?;
                // A Desert Treasure NPC's queued script needs the whole
                // world: its preMovement runs from Live::npc_tick_of
                // (super::desert_treasure) instead of this walk host.
                if matches!(phase, player_walk::Scripts::Pre)
                    && super::desert_treasure::holds_npc_script(state, &owner)
                {
                    return Ok(());
                }
                script_runtime::phase(state, self, &owner, phase)
                    .map_err(|e| player_walk::Error::Binding(format!("{e:?}")))?;
            }
            Event::TickEvent(n, ticks) => {
                // Entity.tick: dispatch(TickEvent(GameWorld.getTicks())).
                super::events::dispatch_hooks(
                    self.entity_hooks,
                    self.frames,
                    n,
                    crate::world::entity_events::EventClass::Tick,
                    || super::events::LiveEvent::Tick { ticks },
                )
                .map_err(binding)?;
                // HunterManager's hook (super::items::hunter).
                if self
                    .walk
                    .hunter
                    .hunting
                    .tick_hooks
                    .iter()
                    .any(|(q, _)| *q == n)
                {
                    self.deferred.push(Deferred::HunterTick(n));
                }
            }
            Event::Skills(n) => {
                // Skills.pulse(): returns at once (restoration is the
                // SkillRestore timer's).
                if let Some(slot) = self.players.get(&n) {
                    slot.canonical
                        .player
                        .with_profile(|profile| profile.skills.pulse())
                        .map_err(binding_debug)?;
                }
            }
            Event::Timers(n) => {
                // timers.processTimers() runs right after this call returns:
                // a player's in Live::player_tick, an NPC's in
                // Live::npc_tick_of (super::timers; it needs the whole world).
                if !self.players.contains_key(&n) {
                    self.deferred.push(Deferred::NpcTimers(n));
                }
            }
            Event::PulseLength(_, _)
            | Event::CountPulse(_)
            | Event::BotTotal(_)
            | Event::OtherTotal(_) => {}
            Event::Masks(n) => {
                if self.players.contains_key(&n) {
                    self.masks(n)?.prepare().map_err(binding)?;
                }
            }
            Event::FaceLocationNone(n) => {
                if self.players.contains_key(&n) {
                    self.masks(n)?.face_location(None).map_err(binding)?;
                }
            }
            // An NPC mover (a familiar's follow pulse, super::familiars):
            // `Entity.face` on its NPC masks, right after this call.
            Event::Face(n, target) if self.npcs.rows.contains_key(&n) => {
                self.deferred.push(Deferred::NpcFace(n, target));
            }
            Event::Face(n, None) => {
                if self.players.contains_key(&n) {
                    self.masks(n)?.clear_face_entity().map_err(binding)?;
                } else if self.npcs.rows.contains_key(&n) {
                    // Entity.face(null) of an NPC (the combat chase's mover).
                    super::combat::masks::npc_face_on(&self.npc_face_masks(n), None)
                        .map_err(binding_debug)?;
                }
            }
            Event::Face(n, Some(target)) if self.npcs.rows.contains_key(&n) => {
                // Entity.face(entity) of an NPC: the combat chase faces its
                // victim on every step, as the combat host's face does.
                let handle = state.retain_node(target)?;
                let face = if self.npcs.rows.contains_key(&target) {
                    super::combat::masks::FaceTarget::Npc(handle)
                } else {
                    super::combat::masks::FaceTarget::Player(handle)
                };
                super::combat::masks::npc_face_on(&self.npc_face_masks(n), Some(face))
                    .map_err(binding_debug)?;
            }
            Event::Face(n, Some(target)) => {
                let masks = self.masks(n)?;
                let face = match self.players.get(&target) {
                    Some(slot) => {
                        let render = slot.canonical.render.clone();
                        FaceTarget::Player(state.retain_node(target)?, render)
                    }
                    None => {
                        let view = self
                            .npc_views
                            .and_then(|views| views.get(&target))
                            .cloned()
                            .ok_or(player_walk::Error::Binding(
                                "facing an NPC without an NPC render view".into(),
                            ))?;
                        FaceTarget::Npc(state.retain_node(target)?, view)
                    }
                };
                masks.face_entity(Some(face)).map_err(binding)?;
            }
            Event::CloseChatbox(n) => self.deferred.push(Deferred::CloseChatbox(n)),
        }
        Ok(())
    }
    fn interfaces(&self, _: &State, n: Node) -> player_walk::Result<Interfaces> {
        interfaces_of(self.players, n)
    }
    fn region(&mut self, _: &mut State, l: &Location) -> player_walk::Result<Option<bool>> {
        let id = region_id(l);
        self.walk.scene.region(id);
        Ok(Some(self.walk.active.contains(&id)))
    }
    fn clipping(&mut self, _: &mut State, z: i32, x: i32, y: i32) -> player_walk::Result<i32> {
        self.walk
            .scene
            .context(&mut self.walk.maps)
            .clipping(Location::new(x, y, z), false)
            .map_err(|e| player_walk::Error::Binding(e.0))
    }
    fn water_clipping(
        &mut self,
        _: &mut State,
        z: i32,
        x: i32,
        y: i32,
    ) -> player_walk::Result<i32> {
        self.walk
            .scene
            .context(&mut self.walk.maps)
            .water_clipping(Some(&Location::new(x, y, z)))
            .map_err(|e| player_walk::Error::Binding(e.0))
    }
    fn npc_finder(&mut self, _: &mut State, node: Node) -> player_walk::Result<Option<usize>> {
        // behavior.getPathfinderOverride(npc), through npc_behaviour.
        use crate::world::npc_behaviour::{self as nb, Finder};
        let behaviour = nb::behaviour(&mut *self.npcs, &node).map_err(binding_debug)?;
        let finder = behaviour
            .pathfinder_override(&mut *self.npcs, &node)
            .map_err(binding_debug)?;
        Ok(finder.map(|f| match f {
            Finder::Smart => crate::world::movement::SMART,
            Finder::Dumb => crate::world::movement::DUMB,
        }))
    }
    fn npc_supplier(
        &mut self,
        _: &mut State,
        node: Node,
    ) -> player_walk::Result<Option<crate::world::pathfinding::dispatch::Supplier>> {
        // behavior.getClippingSupplier(npc), through npc_behaviour; the
        // impling classes' ImplingClipper (super::items::implings).
        use crate::world::npc_behaviour::{self as nb, ClipSupplier};
        if self
            .npcs
            .rows
            .get(&node)
            .is_some_and(|row| super::items::implings::owns(row.id))
        {
            return Ok(Some(crate::world::pathfinding::dispatch::Supplier::Custom(
                crate::world::pathfinding::dispatch::IMPLING_CLIPPER,
            )));
        }
        let behaviour = nb::behaviour(&mut *self.npcs, &node).map_err(binding_debug)?;
        let supplier = behaviour
            .clipping_supplier(&mut *self.npcs, &node)
            .map_err(binding_debug)?;
        match supplier {
            None => Ok(None),
            Some(ClipSupplier::Standard) => {
                Ok(Some(crate::world::pathfinding::dispatch::Supplier::World))
            }
            Some(ClipSupplier::Other(_)) => Err(player_walk::Error::Binding(
                "not ported in the live world: a content clipping supplier".into(),
            )),
        }
    }
    fn npc_arrival(&mut self, state: &mut State, node: Node) -> player_walk::Result<bool> {
        // The return-to-spawn pulse's arrival body (npc_walk::arrive).
        crate::world::npc_walk::arrive(state, self, node).map_err(binding_debug)
    }
    fn now_millis(&mut self) -> i64 {
        super::now_millis()
    }
    fn metrics_enabled(&self) -> bool {
        METRICS_ENABLED
    }
    fn interaction_arrival(
        &mut self,
        state: &mut State,
        approach: &crate::world::interaction::Approach,
    ) -> player_walk::Result<bool> {
        // A content listener's movement pulse (InteractionListeners.run):
        // its arrival runs with the whole world right after this call.
        if let Some(option) = approach.option.as_ref() {
            if self
                .walk
                .approaches
                .arrivals
                .iter()
                .any(|a| a.option.same(option))
            {
                self.deferred.push(Deferred::Listener(option.clone()));
                return Ok(true);
            }
            // SpellListeners.run's movement pulse: `pulse()` runs the body
            // with the whole world and answers true (super::modern_spells).
            if self
                .walk
                .spell_motions
                .iter()
                .any(|m| m.option.same(option))
            {
                self.deferred
                    .push(Deferred::SpellMotion(option.clone(), false));
                return Ok(true);
            }
            // FogInteractionHandler's ClimbPulse: `pulse()` climbs and
            // answers true (super::items::fist_of_guthix).
            if self.walk.fog_climbs.iter().any(|c| c.option.same(option)) {
                self.deferred.push(Deferred::FogClimb(option.clone()));
                return Ok(true);
            }
            // A familiar's startFollowing pulse: `pulse()` answers false
            // (super::familiars).
            if super::familiars::is_familiar_follow(&self.walk.familiar_follows, option) {
                return Ok(false);
            }
            // FollowOptionPlugin's pulse: face the target, never finish.
            if self.walk.follows.iter().any(|(o, _)| o.same(option)) {
                self.deferred.push(Deferred::Follow(option.clone()));
                return Ok(false);
            }
        }
        // A player option's InteractPlugin arrival (super::follow).
        if approach
            .target
            .is_some_and(|t| self.players.contains_key(&t))
        {
            self.walk.player_dispatch = true;
            let result = super::ground_items::arrival(state, self, approach);
            self.walk.player_dispatch = false;
            return result;
        }
        // An NPC InteractPlugin's arrival: its option handlers are the NPC
        // definitions' (FamiliarNPCOptionPlugin, super::familiars).
        if approach
            .target
            .is_some_and(|t| self.npcs.rows.contains_key(&t))
        {
            self.walk.npc_dispatch = true;
            let result = super::ground_items::arrival(state, self, approach);
            self.walk.npc_dispatch = false;
            return result;
        }
        // InteractPlugin's movement pulse arrived: the legacy arrival body
        // (the only installed option handler is PickupPlugin).
        super::ground_items::arrival(state, self, approach)
    }
    fn delayed_interaction(
        &mut self,
        state: &mut State,
        task: &crate::world::legacy_interaction::Task,
    ) -> player_walk::Result<bool> {
        let player_target = task.target.is_some_and(|t| self.players.contains_key(&t));
        let npc_target = task.target.is_some_and(|t| self.npcs.rows.contains_key(&t));
        if player_target {
            self.walk.player_dispatch = true;
        }
        if npc_target {
            self.walk.npc_dispatch = true;
        }
        let result = crate::world::legacy_runtime::arrival(state, self, task)
            .map_err(|e| player_walk::Error::Binding(e.to_string()));
        if player_target {
            self.walk.player_dispatch = false;
        }
        if npc_target {
            self.walk.npc_dispatch = false;
        }
        result
    }
    fn destination(
        &mut self,
        state: &mut State,
        mover: Option<Node>,
        target: Option<Node>,
        service: crate::world::movement::DestinationService,
    ) -> player_walk::Result<Option<Location>> {
        // OptionHandler.getDestination of a scenery option: the global
        // handlers' (LadderManagingPlugin computes the climbing side over the
        // scene, super::destination).
        if let (crate::world::movement::DestinationService::Option(id), Some(target)) =
            (&service, target)
            && let Ok(object) = state.scenery(target)
        {
            let plugin = match self
                .scenery_handler(*id)
                .map_err(|e| player_walk::Error::Binding(format!("{e:?}")))?
            {
                super::scenery::SceneryPlugin::Global(plugin) => plugin,
                // A content plugin without a getDestination override:
                // OptionHandler's null.
                // A ported content option handler without a getDestination
                // override (PriestInPerilOptionPlugin): OptionHandler's null.
                // WydinDoorPlugin.getDestination: DoorActionHandler's side.
                super::scenery::SceneryPlugin::Content(
                    crate::world::content::portsarim::wydin_dialogue::DOOR_CLASS,
                ) => {
                    let Some(mover) = mover else {
                        return Err(player_walk::Error::Binding(
                            "WydinDoorPlugin.getDestination without an entity".into(),
                        ));
                    };
                    let mut side = super::items::doors::Side { state, host: self };
                    return doors::destination(&mut side, mover, &object)
                        .map(Some)
                        .map_err(|e| player_walk::Error::Binding(format!("{e:?}")));
                }
                // DraynorManorPlugin.getDestination: the bookcases' and the
                // lever's tiles (content::draynor::draynor_manor_plugin).
                super::scenery::SceneryPlugin::Content(
                    crate::world::content::draynor::draynor_manor_plugin::CLASS,
                ) => {
                    let id = object.read().id;
                    return Ok(
                        crate::world::content::draynor::draynor_manor_plugin::destination(id)
                            .map(|[x, y, z]| Location::new(x, y, z)),
                    );
                }
                // ErnestTheChickenPlugin.getDestination: the basement doors'
                // sides by the player's tile.
                super::scenery::SceneryPlugin::Content(
                    crate::world::content::draynor::draynor_manor_plugin::LEVER_CLASS,
                ) => {
                    let Some(mover) = mover else {
                        return Err(player_walk::Error::Binding(
                            "ErnestTheChickenPlugin.getDestination without a player".into(),
                        ));
                    };
                    let from = state
                        .node_location(mover)?
                        .map(|l| l.coordinates())
                        .ok_or_else(|| {
                            player_walk::Error::Binding(
                                "NullPointerException: player.getLocation()".into(),
                            )
                        })?;
                    let at = object.read().location.coordinates();
                    return Ok(
                        crate::world::content::draynor::draynor_manor_plugin::lever_destination(
                            at, from,
                        )
                        .map(|[x, y, z]| Location::new(x, y, z)),
                    );
                }
                // FaladorNodePlugin.getDestination: the estate door's tile
                // for a player on it (content::falador::falador_node_plugin).
                super::scenery::SceneryPlugin::Content(
                    crate::world::content::falador::falador_node_plugin::CLASS,
                ) => {
                    let id = object.read().id;
                    let from = match mover {
                        Some(m) => state.node_location(m)?.map(|l| l.coordinates()),
                        None => None,
                    };
                    let Some(from) = from else {
                        return Err(player_walk::Error::Binding(
                            "NullPointerException: FaladorNodePlugin.getDestination's node.getLocation()".into(),
                        ));
                    };
                    return Ok(
                        crate::world::content::falador::falador_node_plugin::scenery_destination(
                            id, from,
                        )
                        .map(|[x, y, z]| Location::new(x, y, z)),
                    );
                }
                // DemonSlayerPlugin.getDestination: the castle drain's tile
                // (content::varrock::demon_slayer_plugin), null otherwise.
                super::scenery::SceneryPlugin::Content(
                    crate::world::content::varrock::demon_slayer_plugin::CLASS,
                ) => {
                    let id = object.read().id;
                    return Ok(
                        crate::world::content::varrock::demon_slayer_plugin::scenery_destination(
                            id,
                        )
                        .map(|[x, y, z]| Location::new(x, y, z)),
                    );
                }
                super::scenery::SceneryPlugin::Content(_) => return Ok(None),
                super::scenery::SceneryPlugin::CowMilking => return Ok(None),
                // PCObjectHandler has no getDestination override.
                super::scenery::SceneryPlugin::PestControl => return Ok(None),
                // FurnaceOptionPlugin.getDestination answers a tile only
                // inside the "Donator Zone", a zone no class of the pinned
                // source registers: null (docs/smelting.md).
                super::scenery::SceneryPlugin::Furnace => return Ok(None),
                super::scenery::SceneryPlugin::Anvil => return Ok(None),
                // SpinSpinningWheelPlugin.getDestination: null.
                super::scenery::SceneryPlugin::Wheel => return Ok(None),
                // FireOvenPlugin has no getDestination override.
                super::scenery::SceneryPlugin::Oven => return Ok(None),
                // StarChartOptions has no getDestination override.
                super::scenery::SceneryPlugin::StarChart => return Ok(None),
                // ShotPutRoom's handler's getDestination; DummyRoom and
                // CyclopesRoom's handler have none.
                super::scenery::SceneryPlugin::WarriorsGuild(room) => {
                    return Ok(room.destination(&object.read()));
                }
                // DairyChurnOptionPlugin has no getDestination override.
                super::scenery::SceneryPlugin::Churn => return Ok(None),
                // WeaveOptionPlugin has no getDestination override.
                super::scenery::SceneryPlugin::Loom => return Ok(None),
                // ObeliskOptionPlugin has no getDestination override.
                super::scenery::SceneryPlugin::Obelisk => return Ok(None),
                // SummoningTrainingRoom has no getDestination override.
                super::scenery::SceneryPlugin::TrainingRoom => return Ok(None),
                // SpiritKyattOptionPlugin has no getDestination override.
                super::scenery::SceneryPlugin::KyattOption => return Ok(None),
                // BarbarianOutpostCourse.getDestination(node, n).
                super::scenery::SceneryPlugin::Agility(
                    super::items::agility::CoursePlugin::Barbarian,
                ) => {
                    let scenery = {
                        let o = object.read();
                        crate::world::agility::Scenery {
                            id: o.id,
                            location: o.location.coordinates(),
                        }
                    };
                    let target = crate::world::agility::Target::Scenery(scenery);
                    return Ok(crate::world::agility::barbarian_destination(target)
                        .map(|[x, y, z]| Location::new(x, y, z)));
                }
                // BrimhavenCourse.getDestination(node, n).
                super::scenery::SceneryPlugin::Agility(
                    super::items::agility::CoursePlugin::Brimhaven,
                ) => {
                    let object = {
                        let o = object.read();
                        crate::world::agility_brimhaven::Object {
                            id: o.id,
                            location: o.location.coordinates(),
                            rotation: o.rotation,
                        }
                    };
                    return crate::world::agility_brimhaven::course_destination(object)
                        .map(|at| at.map(|[x, y, z]| Location::new(x, y, z)))
                        .map_err(|e| player_walk::Error::Binding(format!("{e:?}")));
                }
                // AgilityPyramidCourse.getDestination(node, n).
                super::scenery::SceneryPlugin::Agility(
                    super::items::agility::CoursePlugin::Pyramid,
                ) => {
                    let object = {
                        let o = object.read();
                        crate::world::agility_pyramid::Object {
                            id: o.id,
                            location: o.location.coordinates(),
                            rotation: o.rotation,
                        }
                    };
                    let player = || {
                        let Some(mover) = mover else {
                            return Err(crate::world::agility::Error::Binding(
                                "AgilityPyramidCourse.getDestination without a player".into(),
                            ));
                        };
                        state
                            .node_location(mover)
                            .map_err(|e| crate::world::agility::Error::Binding(format!("{e:?}")))?
                            .map(|l| l.coordinates())
                            .ok_or(crate::world::agility::Error::Null)
                    };
                    return crate::world::agility_pyramid::destination_with(player, object)
                        .map(|at| at.map(|[x, y, z]| Location::new(x, y, z)))
                        .map_err(|e| player_walk::Error::Binding(format!("{e:?}")));
                }
                // WildernessCourse.getDestination(node, n).
                super::scenery::SceneryPlugin::Agility(
                    super::items::agility::CoursePlugin::Wilderness,
                ) => {
                    let scenery = {
                        let o = object.read();
                        crate::world::agility::Scenery {
                            id: o.id,
                            location: o.location.coordinates(),
                        }
                    };
                    return Ok(crate::world::agility::wild_destination(scenery)
                        .map(|[x, y, z]| Location::new(x, y, z)));
                }
                // GnomeStrongholdCourse.getDestination(player, node).
                super::scenery::SceneryPlugin::Agility(
                    super::items::agility::CoursePlugin::Gnome,
                ) => {
                    let Some(mover) = mover else {
                        return Err(player_walk::Error::Binding(
                            "GnomeStrongholdCourse.getDestination without a player".into(),
                        ));
                    };
                    let scenery = {
                        let o = object.read();
                        crate::world::agility::Scenery {
                            id: o.id,
                            location: o.location.coordinates(),
                        }
                    };
                    let player = || {
                        state
                            .node_location(mover)
                            .map_err(|e| crate::world::agility::Error::Binding(format!("{e:?}")))?
                            .map(|l| l.coordinates())
                            .ok_or(crate::world::agility::Error::Null)
                    };
                    return crate::world::agility::gnome_destination_with(player, scenery)
                        .map(|at| at.map(|[x, y, z]| Location::new(x, y, z)))
                        .map_err(|e| player_walk::Error::Binding(format!("{e:?}")));
                }
                // The shortcut's getDestination(node, n).
                super::scenery::SceneryPlugin::Agility(
                    super::items::agility::CoursePlugin::Shortcut(shortcut),
                ) => {
                    let scenery = {
                        let o = object.read();
                        crate::world::agility::Scenery {
                            id: o.id,
                            location: o.location.coordinates(),
                        }
                    };
                    let player = || {
                        let Some(mover) = mover else {
                            return Err(crate::world::agility::Error::Binding(
                                "a shortcut's getDestination without a player".into(),
                            ));
                        };
                        state
                            .node_location(mover)
                            .map_err(|e| crate::world::agility::Error::Binding(format!("{e:?}")))?
                            .map(|l| l.coordinates())
                            .ok_or(crate::world::agility::Error::Null)
                    };
                    let rotation = object.read().rotation;
                    return crate::world::agility_shortcuts::destination_with(
                        player, shortcut, scenery, rotation,
                    )
                    .map(|at| at.map(|[x, y, z]| Location::new(x, y, z)))
                    .map_err(|e| player_walk::Error::Binding(format!("{e:?}")));
                }
                super::scenery::SceneryPlugin::Stall => return Ok(None),
                // FieldPickingPlugin has no getDestination.
                super::scenery::SceneryPlugin::Picking => return Ok(None),
                super::scenery::SceneryPlugin::Patch(_) => return Ok(None),
                // HunterPlugin.getDestination(node, n): from a bird snare's
                // own tile, the tile one step the player's way.
                super::scenery::SceneryPlugin::Hunter => {
                    let (name, at) = {
                        let o = object.read();
                        (o.name.clone().unwrap_or_default(), o.location.clone())
                    };
                    let Some(mover) = mover else {
                        return Err(player_walk::Error::Binding(
                            "HunterPlugin.getDestination without an entity".into(),
                        ));
                    };
                    if !name.starts_with("Bird")
                        || state.node_location(mover)?.map(|l| l.coordinates())
                            != Some(at.coordinates())
                    {
                        return Ok(None);
                    }
                    let actor = state.actor(mover)?;
                    let direction = actor.queue.state.read().entity.direction;
                    let (dx, dy) = direction.ok_or(player_walk::Error::Null)?.step();
                    let [x, y, z] = at.coordinates();
                    return Ok(Some(Location::new(x + dx, y + dy, z)));
                }
                // RunecraftingPlugin has no getDestination override.
                super::scenery::SceneryPlugin::Runecrafting => return Ok(None),
                // MageTrainingArenaPlugin.getDestination: null but for the
                // maze guardian (an NPC).
                super::scenery::SceneryPlugin::Mta => return Ok(None),
                // PortsObjectPlugin has no getDestination override.
                super::scenery::SceneryPlugin::Ports => return Ok(None),
                // GrandExchangePlugin.getDestination(node, n) of the booth:
                // the player's own tile when it is within distance 2 of the
                // booth, else null.
                super::scenery::SceneryPlugin::GrandExchange => {
                    let Some(mover) = mover else {
                        return Ok(None);
                    };
                    let Some(here) = state.node_location(mover)? else {
                        return Ok(None);
                    };
                    let [x, y, _] = here.coordinates();
                    let [bx, by, _] = object.read().location.coordinates();
                    let (dx, dy) = (f64::from(x - bx), f64::from(y - by));
                    return Ok(((dx * dx + dy * dy).sqrt() < 2.0).then_some(here));
                }
                // PortalOptionPlugin has no getDestination override.
                super::scenery::SceneryPlugin::HousePortal => return Ok(None),
                // HunterTracking has no getDestination override.
                super::scenery::SceneryPlugin::Tracking(_) => return Ok(None),
                // BuildOptionPlugin has no getDestination override.
                super::scenery::SceneryPlugin::HouseBuild => return Ok(None),
                // ConstructionDoorPlugin has no getDestination override.
                super::scenery::SceneryPlugin::HouseDoor => return Ok(None),
                // LecternPlugin and TelescopePlugin have no getDestination override.
                super::scenery::SceneryPlugin::HouseLectern
                | super::scenery::SceneryPlugin::HouseTelescope => return Ok(None),
                // PortalChamberPlugin has no getDestination override.
                super::scenery::SceneryPlugin::HousePortalChamber => return Ok(None),
                // StaircasePlugin has no getDestination override.
                super::scenery::SceneryPlugin::HouseStairs => return Ok(None),
                // ChairBenchPlugin and FireplacePlugin have no getDestination override.
                super::scenery::SceneryPlugin::HouseSeats => return Ok(None),
                // The bedroom's plugins and CombatRing have no getDestination override.
                super::scenery::SceneryPlugin::HouseBedroom => return Ok(None),
                // StorageOptionPlugin has no getDestination override.
                super::scenery::SceneryPlugin::HouseStorage => return Ok(None),
                // ToolsPlugin and ClockmakersBenchPlugin have no getDestination override.
                super::scenery::SceneryPlugin::HouseBenches => return Ok(None),
                super::scenery::SceneryPlugin::Chest => return Ok(None),
                // ThievingGuidePlugin has no getDestination override.
                super::scenery::SceneryPlugin::RoguesDen => return Ok(None),
                // AncientCavern's handler getDestination(mover, destination):
                // the whirlpool's bank tile on the mover's side.
                super::scenery::SceneryPlugin::AncientCavern => {
                    let Some(mover) = mover else {
                        return Err(player_walk::Error::Binding(
                            "AncientCavern getDestination without a mover".into(),
                        ));
                    };
                    let [x, ..] = state
                        .node_location(mover)?
                        .ok_or(player_walk::Error::Null)?
                        .coordinates();
                    let [dx, dy, dz] = crate::world::ancient_cavern::destination(x);
                    return Ok(Some(Location::new(dx, dy, dz)));
                }
                // SorceressGardenObject and SorceressApprenticePlugin have no
                // getDestination override.
                super::scenery::SceneryPlugin::Garden(_) => return Ok(None),
                // TollGateOptionPlugin has no getDestination override;
                // PrinceAliRescuePlugin's answers null for a scenery.
                super::scenery::SceneryPlugin::PrinceAli(_) => return Ok(None),
                // CaveRockHandler.getDestination: the tile beside the marker
                // its direction names; the other two have none.
                super::scenery::SceneryPlugin::LostTribe(class) => {
                    return Ok(match class {
                        super::lost_tribe::Class::Rocks => {
                            Some(super::host::Live::tlt_rock_destination(&object))
                        }
                        _ => None,
                    });
                }
                // LumberYardCratePlugin has no getDestination override.
                super::scenery::SceneryPlugin::GertrudesCat => return Ok(None),
                // RomeoQuestPlugin has no getDestination override.
                super::scenery::SceneryPlugin::RomeoJuliet => return Ok(None),
                // GoblinDiplomacyPlugin has no getDestination override.
                super::scenery::SceneryPlugin::GoblinDiplomacy => return Ok(None),
                // DragonSlayerPlugin.getDestination(node, n) of a scenery
                // (super::items::dragon_slayer): the magic door's side by the
                // mover's x, the Dwarven Mine chest's tile, null otherwise.
                super::scenery::SceneryPlugin::DragonSlayer => {
                    let id = object.read().id;
                    return Ok(match id {
                        crate::world::dragon_slayer::MAGIC_DOOR => {
                            let Some(mover) = mover else {
                                return Err(player_walk::Error::Null);
                            };
                            let [x, _, _] = state
                                .node_location(mover)?
                                .ok_or(player_walk::Error::Null)?
                                .coordinates();
                            Some(if x <= 3049 {
                                Location::new(3049, 9840, 0)
                            } else {
                                Location::new(3051, 9840, 0)
                            })
                        }
                        crate::world::dragon_slayer::DWARF_CHEST => {
                            Some(Location::new(3056, 9841, 0))
                        }
                        _ => None,
                    });
                }
                // PickableDoorHandler.getDestination: DoorActionHandler's
                // side of a scenery whose definition has "pick-lock",
                // null for any other.
                super::scenery::SceneryPlugin::PickDoor => {
                    let Some(mover) = mover else {
                        return Err(player_walk::Error::Binding(
                            "PickableDoorHandler.getDestination without an entity".into(),
                        ));
                    };
                    if !super::items::pick_doors::has_action(&object, "pick-lock") {
                        return Ok(None);
                    }
                    let mut side = super::items::doors::Side { state, host: self };
                    return doors::destination(&mut side, mover, &object)
                        .map(Some)
                        .map_err(|e| player_walk::Error::Binding(format!("{e:?}")));
                }
                // The guild classes' getDestination: ChefGuildDoorPlugin's
                // and RangingGuildPlugin's overrides, OptionHandler's null
                // for the others (world::guild_doors::destination).
                super::scenery::SceneryPlugin::GuildDoor(guild) => {
                    let Some(mover) = mover else {
                        return Err(player_walk::Error::Binding(
                            "a guild door's getDestination without a player".into(),
                        ));
                    };
                    let side = super::items::doors::Side { state, host: self };
                    return super::items::guild_doors::destination(side, guild, mover, &object);
                }
                // MageArenaPlugin.getDestination: a statue's tile two south,
                // the pool 2878's tile by the player's side.
                super::scenery::SceneryPlugin::MageArena => {
                    let player = match mover {
                        Some(mover) => {
                            match (self.players.get(&mover), state.node_location(mover)?) {
                                (Some(slot), Some(at)) => {
                                    Some((&slot.canonical.player, at.coordinates()))
                                }
                                _ => None,
                            }
                        }
                        None => None,
                    };
                    return Ok(super::items::mage_arena::destination(&object, player));
                }
                // SlayerPlugin.getDestination (the brine rat cave's exits);
                // SlayerTowerPlugin has none (world::slayer_entrances).
                super::scenery::SceneryPlugin::SlayerEntrance(class) => {
                    let node = super::items::slayer_entrances::node_of(&object);
                    return Ok(crate::world::slayer_entrances::destination(class, &node)
                        .map(|[x, y, z]| doors::Location::new(x, y, z)));
                }
                // EdgevilleNodePlugin has none (world::dungeon_entrances).
                super::scenery::SceneryPlugin::DungeonEntrance(class) => {
                    let node = super::items::dungeon_entrances::node_of(&object);
                    return Ok(crate::world::dungeon_entrances::destination(class, &node)
                        .map(|[x, y, z]| doors::Location::new(x, y, z)));
                }
                // WildernessLeverPlugin and KBDPlugin have none
                // (world::wilderness_levers).
                super::scenery::SceneryPlugin::WildernessLever(class) => {
                    let node = super::items::wilderness_levers::node_of(&object);
                    return Ok(crate::world::wilderness_levers::destination(class, &node)
                        .map(|[x, y, z]| doors::Location::new(x, y, z)));
                }
                // The region access classes' getDestination
                // (world::region_access::destination).
                super::scenery::SceneryPlugin::RegionAccess(class) => {
                    let node = super::items::region_access::node_of(&object);
                    let from = match mover {
                        Some(m) => state
                            .node_location(m)
                            .map_err(|e| player_walk::Error::Binding(format!("{e:?}")))?,
                        None => None,
                    };
                    return Ok(crate::world::region_access::destination(
                        class,
                        &node,
                        from.map(|l| l.coordinates()),
                    )
                    .map(|[x, y, z]| doors::Location::new(x, y, z)));
                }
                // DoorManagingPlugin.getDestination: DoorActionHandler's
                // side of a wall-shaped scenery, null for any other.
                super::scenery::SceneryPlugin::Door => {
                    let shape = object.read().shape;
                    let Some(mover) = mover else {
                        return Err(player_walk::Error::Binding(
                            "DoorManagingPlugin.getDestination without a player".into(),
                        ));
                    };
                    if shape >= 4 && shape != 9 {
                        return Ok(None);
                    }
                    let mut side = super::items::doors::Side { state, host: self };
                    return doors::destination(&mut side, mover, &object)
                        .map(Some)
                        .map_err(|e| player_walk::Error::Binding(format!("{e:?}")));
                }
            };
            let mut geometry = super::destination::Geometry {
                walk: &mut *self.walk,
                failures: Vec::new(),
            };
            let at = crate::world::global_handlers::registry::handler_destination(
                &mut geometry,
                plugin,
                Some(&super::destination::SceneNode(object)),
            )
            .map_err(|e| player_walk::Error::Binding(format!("{e:?}")))?;
            if !geometry.failures.is_empty() {
                return Err(player_walk::Error::Binding(format!(
                    "getDestination reached {:?}",
                    geometry.failures
                )));
            }
            return Ok(at.map(|[x, y, z]| Location::new(x, y, z)));
        }
        // A content listener's destination override (setDest), evaluated
        // when its movement pulse was made (super::talk).
        if let crate::world::movement::DestinationService::Override(token) = &service
            && let Some((_, at)) = self.walk.approaches.destinations.get(token)
        {
            return Ok(at.clone());
        }
        // A player option handler's getDestination: OptionHandler's null.
        if let (crate::world::movement::DestinationService::Option(_), Some(target)) =
            (&service, target)
            && self.players.contains_key(&target)
        {
            return Ok(None);
        }
        // PrinceAliRescuePlugin.getDestination of an NPC (the border guard's
        // "talk-to", super::items::prince_ali_rescue): the gate-side tile of
        // the guard's own tile, null on any other tile.
        if let (crate::world::movement::DestinationService::Option(id), Some(target)) =
            (&service, target)
            && self.npcs.rows.contains_key(&target)
            && let Ok(handler) = self.walk.ground.options.handler(*id)
            && super::host::Live::content_npc_handler_class(&handler)
                == Some(crate::world::prince_ali_rescue::PLUGIN_CLASS)
        {
            let at = state
                .node_location(target)?
                .ok_or(player_walk::Error::Null)?
                .coordinates();
            return Ok(crate::world::prince_ali_rescue::GUARD_DESTINATIONS
                .iter()
                .find(|(guard, _)| *guard == at)
                .map(|(_, [x, y, z])| Location::new(*x, *y, *z)));
        }
        // DragonSlayerPlugin.getDestination of an NPC (Wormbrain's
        // (3012, 3188), null for any other; super::items::dragon_slayer).
        if let (crate::world::movement::DestinationService::Option(id), Some(target)) =
            (&service, target)
            && let Some(row) = self.npcs.rows.get(&target)
            && let Ok(handler) = self.walk.ground.options.handler(*id)
            && super::host::Live::content_npc_handler_class(&handler)
                == Some(crate::world::dragon_slayer::PLUGIN_CLASS)
        {
            return Ok((row.id == crate::world::dragon_slayer::WORMBRAIN)
                .then(|| Location::new(3012, 3188, 0)));
        }
        // GrandExchangePlugin.getDestination and GENPCPlugin.getDestination
        // of an NPC (super::ge): the tile beside the NPC by its direction.
        if let (crate::world::movement::DestinationService::Option(id), Some(target)) =
            (&service, target)
            && self.npcs.rows.contains_key(&target)
            && let Ok(handler) = self.walk.ground.options.handler(*id)
            && let Some(class) = super::host::Live::content_npc_handler_class(&handler)
            && (class == super::ge::PLUGIN_CLASS || class == super::ge::NPC_PLUGIN_CLASS)
        {
            use rs09_game_core::direction::Direction as D;
            let actor = state.actor(target)?;
            let (direction, at) = {
                let entity = actor.queue.state.read().entity.clone();
                (entity.direction, entity.location)
            };
            let Some(at) = at else {
                return Err(player_walk::Error::Null);
            };
            let clerk = class == super::ge::PLUGIN_CLASS;
            let step = match direction {
                Some(D::East) => Some(if clerk { (-1, 0) } else { (1, 0) }),
                Some(D::North) => Some((0, 1)),
                Some(D::South) => Some((0, -1)),
                Some(D::West) => Some(if clerk { (1, 0) } else { (-1, 0) }),
                _ => None,
            };
            let [x, y, z] = at.coordinates();
            return Ok(step.map(|(dx, dy)| Location::new(x + dx, y + dy, z)));
        }
        // FaladorNodePlugin.getDestination of an NPC: the park NPC's tile
        // (content::falador::falador_node_plugin).
        if let (crate::world::movement::DestinationService::Option(id), Some(target)) =
            (&service, target)
            && let Some(row) = self.npcs.rows.get(&target)
            && let Ok(handler) = self.walk.ground.options.handler(*id)
            && super::host::Live::content_npc_handler_class(&handler)
                == Some(crate::world::content::falador::falador_node_plugin::CLASS)
        {
            return Ok(
                crate::world::content::falador::falador_node_plugin::npc_destination(row.id)
                    .map(|[x, y, z]| Location::new(x, y, z)),
            );
        }
        // DemonSlayerPlugin.getDestination of an NPC: two tiles east of it
        // (content::varrock::demon_slayer_plugin).
        if let (crate::world::movement::DestinationService::Option(id), Some(target)) =
            (&service, target)
            && self.npcs.rows.contains_key(&target)
            && let Ok(handler) = self.walk.ground.options.handler(*id)
            && super::host::Live::content_npc_handler_class(&handler)
                == Some(crate::world::content::varrock::demon_slayer_plugin::CLASS)
        {
            let at = state
                .node_location(target)?
                .ok_or(player_walk::Error::Null)?
                .coordinates();
            let [x, y, z] =
                crate::world::content::varrock::demon_slayer_plugin::npc_destination(at);
            return Ok(Some(Location::new(x, y, z)));
        }
        // An NPC option handler's getDestination: OptionHandler's null.
        // FamiliarNPCOptionPlugin (super::familiars) and the ported content
        // handlers (super::ported, GameInstructorPlugin) and RunecraftingPlugin
        // (Aubury's and Cromperty's Teleport) do not override it.
        if let (crate::world::movement::DestinationService::Option(id), Some(target)) =
            (&service, target)
            && self.npcs.rows.contains_key(&target)
            && let Ok(handler) = self.walk.ground.options.handler(*id)
            && (super::host::Live::is_familiar_npc_plugin(&handler)
                || super::host::Live::content_npc_handler_class(&handler).is_some()
                || super::host::Live::is_runecrafting_plugin(&handler))
        {
            return Ok(None);
        }
        // HunterPlugin.getDestination(node, n) of a ground trap: from a bird
        // snare's own tile, the tile one step the player's way.
        if let (crate::world::movement::DestinationService::Option(id), Some(target)) =
            (&service, target)
            && let Ok(item) = state.ground(target)
            && let Ok(handler) = self.walk.ground.options.handler(*id)
            && super::host::Live::is_hunter_plugin(&handler)
        {
            let (name, at) = {
                let g = item.read();
                let id = g.item.read().id();
                let name = self.walk.ground.definitions.for_id(id).read().name.clone();
                let name = name.unwrap_or_else(|| "null".into());
                (name, g.location.clone().ok_or(player_walk::Error::Null)?)
            };
            let Some(mover) = mover else {
                return Err(player_walk::Error::Binding(
                    "HunterPlugin.getDestination without an entity".into(),
                ));
            };
            if !name.starts_with("Bird")
                || state.node_location(mover)?.map(|l| l.coordinates()) != Some(at.coordinates())
            {
                return Ok(None);
            }
            let actor = state.actor(mover)?;
            let direction = actor.queue.state.read().entity.direction;
            let (dx, dy) = direction.ok_or(player_walk::Error::Null)?.step();
            let [x, y, z] = at.coordinates();
            return Ok(Some(Location::new(x + dx, y + dy, z)));
        }
        // OptionHandler.getDestination: PickupPlugin's is null (the default
        // destination), and MageArenaPlugin's for a cape; no other handler
        // is installed.
        match service {
            crate::world::movement::DestinationService::Option(id)
                if self.walk.ground.program(id).is_some() =>
            {
                Ok(None)
            }
            crate::world::movement::DestinationService::Option(id)
                if self
                    .walk
                    .ground
                    .options
                    .handler(id)
                    .is_ok_and(|h| super::host::Live::is_mage_arena_plugin(&h)) =>
            {
                Ok(None)
            }
            // ShieldArravPlugin.getDestination of a ground item: null.
            crate::world::movement::DestinationService::Option(id)
                if self.walk.ground.options.handler(id).is_ok_and(|h| {
                    h.read()
                        .value::<super::pirates_treasure::ContentItemOption>()
                        .is_some_and(|c| {
                            c.0 == crate::world::content::varrock::shield_arrav_plugin::CLASS
                        })
                }) =>
            {
                Ok(None)
            }
            _ => Err(player_walk::Error::Binding(
                "not ported in the live world: content destinations".into(),
            )),
        }
    }
    fn teleport_permitted(
        &mut self,
        _: &mut State,
        location: Option<Location>,
    ) -> player_walk::Result<bool> {
        self.walk
            .scene
            .context(&mut self.walk.maps)
            .teleport_permitted(location.as_ref())
            .map_err(|e| player_walk::Error::Binding(e.0))
    }
    fn door_destination(
        &mut self,
        state: &mut State,
        mover: Option<Node>,
        target: Option<Node>,
    ) -> player_walk::Result<Option<Location>> {
        // DestinationFlag.OBJECT of a wall-shaped scenery (shape below 4, or
        // 9): DoorActionHandler.getDestination((Entity) mover, (Scenery)
        // node), the walk an item used on a door takes (Priest in Peril's
        // iron key on the cell door).
        let (Some(mover), Some(target)) = (mover, target) else {
            return Err(player_walk::Error::Binding(
                "DoorActionHandler.getDestination without an entity or a door".into(),
            ));
        };
        let object = state.scenery(target)?;
        let mut side = super::items::doors::Side { state, host: self };
        doors::destination(&mut side, mover, &object)
            .map(Some)
            .map_err(|e| player_walk::Error::Binding(format!("{e:?}")))
    }
}

fn script_error(what: &str) -> crate::scripts::Error {
    crate::scripts::Error::Binding(format!("not ported in the live world: {what}"))
}

impl script_runtime::Bindings for WalkHost<'_> {
    fn modal_open(&mut self, _: &mut State, owner: &NodeHandle) -> crate::scripts::Result<bool> {
        let m = self
            .manager(owner.node)
            .map_err(|e| crate::scripts::Error::Binding(format!("{e:?}")))?;
        Ok(interfaces::is_opened(&m))
    }
    fn interface_open(
        &mut self,
        _: &mut State,
        owner: &NodeHandle,
    ) -> crate::scripts::Result<bool> {
        let m = self
            .manager(owner.node)
            .map_err(|e| crate::scripts::Error::Binding(format!("{e:?}")))?;
        Ok(interfaces::is_opened(&m))
    }
    fn chatbox_open(&mut self, _: &mut State, owner: &NodeHandle) -> crate::scripts::Result<bool> {
        let m = self
            .manager(owner.node)
            .map_err(|e| crate::scripts::Error::Binding(format!("{e:?}")))?;
        Ok(interfaces::has_chatbox(&m))
    }
    fn close_interfaces(
        &mut self,
        _: &mut State,
        owner: &NodeHandle,
    ) -> crate::scripts::Result<()> {
        self.deferred.push(Deferred::CloseInterfaces(owner.node));
        Ok(())
    }
    fn reset_animator(&mut self, _: &mut State, owner: &NodeHandle) -> crate::scripts::Result<()> {
        let animator = self
            .players
            .get(&owner.node)
            .map(|s| s.canonical.animator.clone())
            .ok_or_else(|| script_error("an NPC animator"))?;
        animator
            .reset(&mut self.walk.animations)
            .map_err(|e| crate::scripts::Error::Binding(format!("{e:?}")))
    }
    fn node_description(
        &mut self,
        state: &mut State,
        node: Option<NodeHandle>,
    ) -> crate::scripts::Result<String> {
        // The target's toString() in the processor's cancel line.
        let Some(node) = node else {
            return Ok("null".into());
        };
        let location = |l: Option<Location>| match l {
            Some(l) => {
                let [x, y, z] = l.coordinates();
                format!("[{x}, {y}, {z}]")
            }
            None => "null".into(),
        };
        if let Ok(object) = state.scenery(node.node) {
            // Scenery.toString().
            let object = object.read();
            return Ok(format!(
                "[Scenery {}, {}, type={}, rot={}]",
                object.id,
                location(Some(object.location.clone())),
                object.shape,
                object.rotation
            ));
        }
        if let Some(row) = self.npcs.rows.get(&node.node) {
            // NPC.toString().
            let at = state
                .node_location(node.node)
                .map_err(script_runtime::error)?;
            let index = state
                .actor(node.node)
                .map_err(script_runtime::error)?
                .wire_index;
            return Ok(format!("NPC {}, {}, {index}", row.id, location(at)));
        }
        Err(script_error(
            "the description of a script target that is neither scenery nor an NPC",
        ))
    }
    fn face_location(
        &mut self,
        state: &mut State,
        target: NodeHandle,
        from: Option<Location>,
    ) -> crate::scripts::Result<Option<Location>> {
        // Node.getFaceLocation(entity.location).
        let location = state
            .node_location(target.node)
            .map_err(script_runtime::error)?
            .ok_or(crate::scripts::Error::Null)?;
        let size = state
            .node_size(target.node)
            .map_err(script_runtime::error)?;
        Ok(Some(crate::world::legacy_interaction::node_face_location(
            &location,
            size,
            &from.ok_or(crate::scripts::Error::Null)?,
        )))
    }
    fn center_location(
        &mut self,
        state: &mut State,
        target: NodeHandle,
    ) -> crate::scripts::Result<Option<Location>> {
        Ok(Some(script_runtime::center_location(state, &target)?))
    }
    fn line_of_sight(
        &mut self,
        state: &mut State,
        owner: &NodeHandle,
        destination: &Location,
    ) -> crate::scripts::Result<bool> {
        // hasLineOfSight(entity, destination): the projectile path over
        // the cache scene.
        crate::world::pathfinding::projectile::can_reach(
            &mut self.walk.scene.context(&mut self.walk.maps),
            &ActorFootprint(state, owner.node),
            Some(destination),
            false,
        )
        .map_err(script_runtime::error)
    }
    fn face(
        &mut self,
        _: &mut State,
        owner: &NodeHandle,
        location: Location,
    ) -> crate::scripts::Result<()> {
        // entity.faceLocation(location): a player's mask (an NPC's script
        // interaction is refused where it would execute).
        self.masks(owner.node)
            .map_err(script_runtime::error)?
            .face_location(Some(location))
            .map_err(script_runtime::error)?;
        Ok(())
    }
    fn execution_equals(
        &mut self,
        _: &mut State,
        left: Option<crate::world::interaction_listeners::Function>,
        right: Option<crate::world::interaction_listeners::Function>,
    ) -> crate::scripts::Result<bool> {
        // `==` of the two lambdas: identity.
        Ok(match (left, right) {
            (Some(a), Some(b)) => a.same(&b),
            (None, None) => true,
            _ => false,
        })
    }
    fn invoke(
        &mut self,
        _: &mut State,
        _: &NodeHandle,
        _: Option<crate::world::interaction_listeners::Function>,
        _: crate::scripts::Arguments<NodeHandle>,
    ) -> crate::scripts::Result<bool> {
        // A player's tick runs its scripts with the whole world
        // (super::scripts); nothing queues a script anywhere else.
        Err(script_error(
            "content scripts outside a player's tick (an NPC's script queue)",
        ))
    }
    fn exception_text(
        &mut self,
        _: &mut State,
        error: &crate::scripts::Error,
    ) -> crate::scripts::Result<String> {
        Ok(format!("{error:?}\n"))
    }
    fn log(
        &mut self,
        _: &mut State,
        owner: &str,
        level: crate::scripts::Level,
        text: String,
    ) -> crate::scripts::Result<()> {
        self.log.push(format!("scripts {owner} {level:?} {text}"));
        Ok(())
    }
    fn lock_entity(
        &mut self,
        state: &mut State,
        owner: &NodeHandle,
        ticks: i32,
    ) -> crate::scripts::Result<()> {
        // delayEntity's entity.lock(ticks).
        state
            .locks(owner)
            .map_err(script_runtime::error)?
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(script_runtime::error)
    }
}

/// Copies the walking queue's entity into the render view and the slot:
/// location, scene flag, teleport, direction and this tick's steps.
pub fn project(state: &State, node: Node, slot: &mut Slot) -> player_walk::Result<()> {
    let queue = &state.actor(node)?.queue;
    let entity = queue.entity();
    let mut render = slot.canonical.render.write();
    render.location = entity.location.clone();
    render.update_scene = render.update_scene || entity.update_scene;
    render.teleporting = entity.teleporting;
    render.direction = entity.direction.map_or(6, |d| d.code());
    render.walk_dir = queue.walk_dir();
    render.run_dir = queue.run_dir();
    if let Some(location) = entity.location {
        slot.location = location;
    }
    Ok(())
}

/// Moves a player's walking entity, render view and slot to a location
/// (login's parsed location; `Entity.location` is the actor's).
pub fn place(
    state: &State,
    node: Node,
    slot: &mut Slot,
    location: &Location,
) -> player_walk::Result<()> {
    let actor = state.actor(node)?;
    actor.queue.state.write().entity.location = Some(location.clone());
    slot.canonical.render.write().location = Some(location.clone());
    slot.location = location.clone();
    Ok(())
}

/// `Player.updateSceneGraph`'s flag on both the render view and the
/// walking entity.
pub fn set_scene_flag(
    state: &State,
    node: Node,
    slot: &Slot,
    value: bool,
) -> player_walk::Result<()> {
    state.actor(node)?.queue.state.write().entity.update_scene = value;
    slot.canonical.render.write().update_scene = value;
    Ok(())
}
