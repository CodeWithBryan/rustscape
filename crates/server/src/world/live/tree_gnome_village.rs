//! Tree Gnome Village in the live world (docs/tree-gnome-village.md, "The live binding"):
//! `TreeGnomeVillageListeners` (each NPC's talk-to opening its dialogue file, Elkoy's "follow", the ballista's
//! "fire", the loose railing, the crumbled wall with its private ClimbWall file and the guard's pulse, the stronghold's
//! chest and door, Tracker gnome 2's destination override), the dialogue files' services (world::content::kandarin::
//! tree_gnome_village_dialogues::Host: the teleport, the warlord's attack, Elkoy's escort and King Bolren's ceremony as
//! world pulses) and `KhazardWarlordNPC.finalizeDeath`. Written over the live world's services with the original's
//! messages, ids, checks and their order; the dialogue files have their corpus, the listener and the NPC class none
//! (the scenario `tests/live_quests/tree_gnome_village.toml` walks them). Named deviations:
//!
//! - King Bolren's ceremony pulse walks the player, faces and chants the four local gnomes and ends with its
//!   dialogue; the orbs' graphic (`packetDispatch.sendGraphic(79)`) and the spirit tree's player-only animation
//!   (`sendSceneryAnimation(tree, 333, false)`) are not sent (no player-only graphic or scenery animation service
//!   here).
//! - The pulses (the escort, the ceremony, the wall guard's) run as this module's world pulses each tick; a player
//!   who leaves the world drops them.
//! - KhazardWarlordNPC is matched by its id (477): every warlord is the class, as `getIds` registers it.
use super::{P, host::Live};
use crate::world::{
    activities::Host as _,
    content::{
        Actor, Anim, Services,
        ardougne::brother_omad_dialogue::Host as _,
        burthorpe::files as f,
        kandarin::{
            tree_gnome_village::{ORB_OF_PROTECTION, ORBS_OF_PROTECTION, TREE_GNOME_VILLAGE},
            tree_gnome_village_dialogues::{
                self as tgv, MAZE_ENTRANCE, MAZE_VILLAGE, Tgv, travel_cutscene,
            },
        },
        listener::ListenerHost,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Arg, Error, File, FileBody, NodeHandle, Result, START_DIALOGUE},
    dialogue_dsl::{Dialogue, api},
    doors::{self, Location},
    interaction_listeners::{self as listeners, Function, FunctionKind},
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
type R<T> = std::result::Result<T, String>;

/// The scanned classes this module installs.
pub const LISTENER_CLASS: &str = "content.region.kandarin.quest.tree.TreeGnomeVillageListeners";
pub const WARLORD_CLASS: &str = "content.region.kandarin.quest.tree.KhazardWarlordNPC";

/// The NPCs: `KING_BOLREN_469`, `ELKOY_5179`, `ELKOY_5182`, `COMMANDER_MONTAI_470`, `TRACKER_GNOME_1_481` to
/// `3_483`, `KHAZARD_WARLORD_477`, `REMSAI_472`, `LOCAL_GNOME_484`, `LIEUTENANT_SCHEPBUR_3817`,
/// `KHAZARD_COMMANDER_478`.
const TALKS: [(i32, Tgv); 10] = [
    (469, Tgv::Bolren),
    (5179, Tgv::Elkoy),
    (5182, Tgv::Elkoy),
    (470, Tgv::Montai),
    (481, Tgv::Tracker1),
    (482, Tgv::Tracker2),
    (483, Tgv::Tracker3),
    (477, Tgv::Warlord),
    (472, Tgv::Remsai),
    (484, Tgv::LocalGnome),
];
const SCHEPBUR: i32 = 3817;
const ELKOY_FOLLOWS: i32 = 5182;
const TRACKER_2: i32 = 482;
pub const WARLORD: i32 = 477;
const COMMANDER: i32 = 478;
const LOCAL_GNOME: i32 = 484;
/// The scenery: the ballista, the crumbled wall, the chest closed and opened, the loose railing, the door.
const BALLISTA: i32 = 2181;
const CRUMBLED_WALL: i32 = 12762;
const CLOSED_CHEST: i32 = 2183;
const LOOSE_RAILING: i32 = 2186;
const OPENED_CHEST: i32 = 2182;
const STRONGHOLD_DOOR: i32 = 2184;
/// Tracker gnome 2's talk-to destination.
const TRACKER_2_DEST: [i32; 3] = [2524, 3256, 0];
/// ClimbWall's `wallLoc`.
const WALL: [i32; 3] = [2509, 3253, 0];
/// `Components.FADE_TO_BLACK_120`, `FADE_FROM_BLACK_170`.
const FADE_TO_BLACK: i32 = 120;
const FADE_FROM_BLACK: i32 = 170;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TgvLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for TgvLambda {}

/// The listener's `setDest` (Tracker gnome 2's talk-to).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TgvDest(pub [i32; 3]);
impl crate::world::component_objects::NativeObject for TgvDest {}

/// The listener's lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    Talk(Tgv),
    ElkoyFollow,
    Ballista,
    Railing,
    Wall,
    ChestOpen,
    ChestSearch,
    ChestClose,
    Door,
}

/// One world pulse in progress.
enum Pulse {
    /// ElkoyDialogue.travelCutscene's `Pulse(0)`.
    Travel { to: [i32; 3] },
    /// King Bolren's ceremony `Pulse(0)`.
    Ceremony,
    /// ClimbWall's guard `Pulse(0)`.
    Guard { guard: P },
}
struct Run {
    player: P,
    pulse: Pulse,
    count: i32,
    at: i32,
}

/// This binding's state in the live world.
#[derive(Default)]
pub struct TreeGnomeWorld {
    pulses: Vec<Run>,
}

impl Live {
    /// The listeners of the scanned class.
    pub fn install_tree_gnome_village(&mut self) -> R<()> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&LISTENER_CLASS) {
            return Ok(());
        }
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let opts = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        let f = |l: Lambda| Function::new(FunctionKind::On, LISTENER_CLASS, TgvLambda(l));
        let s = |e: listeners::Error| format!("{e:?}");
        let scenery = listeners::Kind::Scenery.ordinal();
        let npc = listeners::Kind::Npc.ordinal();
        let on = |ids: &[i32], kind: i32, o: &[&str], l: Lambda| {
            registry
                .add_ids(&casing, ids, kind, &opts(o), f(l))
                .map_err(s)
        };
        // defineListeners, in the source's order (Elkoy 5182's follow after his talk-to).
        for (id, file) in TALKS {
            on(&[id], npc, &["talk-to"], Lambda::Talk(file))?;
            if id == ELKOY_FOLLOWS {
                on(&[id], npc, &["follow"], Lambda::ElkoyFollow)?;
            }
        }
        on(&[BALLISTA], scenery, &["fire"], Lambda::Ballista)?;
        on(
            &[LOOSE_RAILING],
            scenery,
            &["squeeze-through"],
            Lambda::Railing,
        )?;
        on(&[CRUMBLED_WALL], scenery, &["climb-over"], Lambda::Wall)?;
        on(&[CLOSED_CHEST], scenery, &["open"], Lambda::ChestOpen)?;
        on(&[OPENED_CHEST], scenery, &["search"], Lambda::ChestSearch)?;
        on(&[OPENED_CHEST], scenery, &["close"], Lambda::ChestClose)?;
        on(&[STRONGHOLD_DOOR], scenery, &["open"], Lambda::Door)?;
        on(&[SCHEPBUR], npc, &["talk-to"], Lambda::Talk(Tgv::Schepbur))?;
        // defineDestinationOverrides.
        let dest = Function::new(
            FunctionKind::Destination,
            LISTENER_CLASS,
            TgvDest(TRACKER_2_DEST),
        );
        registry
            .add_destinations(&casing, npc, Some(&[TRACKER_2]), &opts(&["talk-to"]), dest)
            .map_err(s)?;
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn tree_gnome_village_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Tree Gnome Village: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.tgv_on(lambda, &p, node);
        self.inner.drain(&p);
        result.map_err(|e| format!("Tree Gnome Village {lambda:?}: {e:?}"))
    }

    fn tgv_location_of(&mut self, e: &P) -> Result<[i32; 3]> {
        let at = self.inner.state.node_location(e.node()).map_err(bind)?;
        Ok(at.ok_or(Error::Null)?.coordinates())
    }

    fn tgv_on(&mut self, lambda: Lambda, p: &P, node: &super::items::Node) -> Result<bool> {
        match lambda {
            Lambda::Talk(file) => {
                let super::items::Node::Npc(npc) = node else {
                    return Err(Error::Cast);
                };
                let file =
                    tgv::file(&format!("{}{}", tgv::PACKAGE, file.class())).ok_or(Error::Null)?;
                api::open_dialogue(
                    self,
                    &p.0,
                    &Dialogue::File(file),
                    &[Arg::Npc(P(npc.clone()))],
                )?;
                Ok(true)
            }
            Lambda::ElkoyFollow => {
                let y = self.tgv_location_of(p)?[1];
                travel_cutscene(
                    self,
                    &p.0,
                    if y > 3161 {
                        MAZE_VILLAGE
                    } else {
                        MAZE_ENTRANCE
                    },
                )?;
                Ok(true)
            }
            Lambda::Ballista => {
                let file = File::new(Tgv::Ballista);
                api::open_dialogue(self, &p.0, &Dialogue::File(file), &[])?;
                Ok(true)
            }
            Lambda::Railing => {
                // squeezeThrough: forceMove(player, location, the tile south or north, 0, 80, anim = 3844).
                let at = self.tgv_location_of(p)?;
                let dest = if at[1] >= 3161 {
                    [at[0], at[1] - 1, at[2]]
                } else {
                    [at[0], at[1] + 1, at[2]]
                };
                self.plain_force_move(p, at, dest, 0, 80, None, 3844)
                    .map_err(Error::Binding)?;
                Ok(true)
            }
            Lambda::Wall => {
                let file = File::new(ClimbWall);
                api::open_dialogue(self, &p.0, &Dialogue::File(file), &[])?;
                Ok(true)
            }
            Lambda::ChestOpen => {
                let chest = scenery_of(node)?;
                ListenerHost::replace_scenery(self, &chest, OPENED_CHEST, -1, None)?;
                let at = self.tgv_location_of(p)?;
                let Some(guard) = self.monks_friend_region_npc(at, COMMANDER, 6)? else {
                    return Ok(true);
                };
                self.api_send_chat(Actor::Npc(&guard), "Oi. You! Get out of there.", -1)?;
                self.combat_attack(&guard, p).map_err(bind)?;
                Ok(true)
            }
            Lambda::ChestSearch => {
                let stage = quest_value(self, &p.0, TREE_GNOME_VILLAGE, QuestCall::ApiStage)?;
                if stage >= 31
                    && self
                        .api_has_an_item(&p.0, &[ORB_OF_PROTECTION], false, false)?
                        .is_none()
                {
                    f::send_dialogue(
                        self,
                        &p.0,
                        "You search the chest. Inside you find the gnomes' stolen orb of protection.",
                    )?;
                    self.api_add_item_or_drop(&p.0, ORB_OF_PROTECTION, 1)?;
                    return Ok(true);
                }
                self.inner
                    .message(p, "You search the chest but find nothing.")
                    .map_err(bind)?;
                Ok(false)
            }
            Lambda::ChestClose => {
                let chest = scenery_of(node)?;
                ListenerHost::replace_scenery(self, &chest, CLOSED_CHEST, -1, None)?;
                Ok(true)
            }
            Lambda::Door => {
                if self.tgv_location_of(p)?[1] >= 3251 {
                    let door = scenery_of(node)?;
                    ListenerHost::handle_autowalk_door(self, &p.0, Some(&door))?;
                }
                Ok(true)
            }
        }
    }

    /// `KhazardWarlordNPC.finalizeDeath(killer)`: `None` when the NPC is no warlord. The orbs for a killer at stage
    /// 40, then NPC's own finalizeDeath (the caller's). A killer that is no player is the original's cast failure.
    pub fn tgv_warlord_death(&mut self, npc: &P, killer: &P) -> Option<Result<()>> {
        if self.inner.npcs.rows.get(&npc.node()).map(|r| r.id) != Some(WARLORD) {
            return None;
        }
        if !self.inner.is_player_node(killer.node()) {
            return Some(Err(Error::Cast));
        }
        let result = (|| {
            if quest_value(self, &killer.0, TREE_GNOME_VILLAGE, QuestCall::ApiStage)? == 40 {
                f::send_dialogue(
                    self,
                    &killer.0,
                    "As the warlord falls to the ground, a ghostly vapour floats upwards from his battle-worn armour. You search his satchel and find the orbs of protection.",
                )?;
                self.api_add_item_or_drop(&killer.0, ORBS_OF_PROTECTION, 1)?;
            }
            Ok(())
        })();
        self.inner.drain(killer);
        Some(result)
    }

    /// Runs the pulses due this tick (each `Pulse(0)` runs again on the next tick until it answers true).
    pub fn tree_gnome_village_pulses(&mut self) {
        let now = self.inner.ticks;
        let runs = std::mem::take(&mut self.content.tree_gnome_village.pulses);
        for mut run in runs {
            if run.at > now {
                self.content.tree_gnome_village.pulses.push(run);
                continue;
            }
            if !self.inner.players.contains_key(&run.player.node()) {
                continue;
            }
            let result = self.tgv_pulse(&run);
            self.inner.drain(&run.player);
            match result {
                Ok(false) => {
                    run.count += 1;
                    run.at = now + 1;
                    self.content.tree_gnome_village.pulses.push(run);
                }
                Ok(true) => {}
                Err(e) => self
                    .inner
                    .log_line(format!("Tree Gnome Village's pulse failed: {e:?}")),
            }
        }
    }

    fn tgv_pulse(&mut self, run: &Run) -> Result<bool> {
        let p = &run.player;
        match (&run.pulse, run.count) {
            (Pulse::Travel { .. }, 0) => {
                self.close_overlay(&p.0).map_err(bind)?;
                self.open_overlay(&p.0, FADE_TO_BLACK).map_err(bind)?;
                Ok(false)
            }
            (Pulse::Travel { to }, 2) => {
                crate::world::content::entrana::cave_monk::Host::set_teleport_location(
                    self, &p.0, *to,
                )?;
                self.close_overlay(&p.0).map_err(bind)?;
                self.open_overlay(&p.0, FADE_FROM_BLACK).map_err(bind)?;
                Ok(true)
            }
            (Pulse::Ceremony, 0) => {
                // forceWalk(player, Location(2542, 3170, 0), "DUMB").
                let node = p.node();
                self.with_walk(|world| {
                    let path = world.find_path(
                        node,
                        Location::new(2542, 3170, 0),
                        crate::world::movement::DUMB,
                        true,
                    )?;
                    world.walk_path(node, path)
                })
                .map_err(bind)?;
                Ok(false)
            }
            (Pulse::Ceremony, 2) => {
                // player.faceLocation (the dialogue DSL's faceLocation is an NPC's only).
                crate::world::activities::Host::face_location(
                    self,
                    &p.0,
                    &Location::new(2543, 3170, 0),
                )
                .map_err(bind)?;
                let spots = [
                    [2542, 3172, 0],
                    [2541, 3171, 0],
                    [2542, 3167, 0],
                    [2541, 3168, 0],
                ];
                for (i, spot) in spots.into_iter().enumerate() {
                    let gnome = self
                        .monks_friend_region_npc(spot, LOCAL_GNOME, 1)?
                        .ok_or(Error::Null)?;
                    crate::world::activities::Host::face_location(
                        self,
                        &gnome.0,
                        &Location::new(2543, 3169, 0),
                    )
                    .map_err(bind)?;
                    self.api_animate(Actor::Npc(&gnome), Anim::new(197), false)?;
                    let chant = if i < 2 { "En tanai." } else { "Su tana." };
                    self.api_send_chat(Actor::Npc(&gnome), chant, -1)?;
                }
                Ok(false)
            }
            (Pulse::Ceremony, 5) => {
                f::send_dialogue(
                    self,
                    &p.0,
                    "The orbs of protection come to rest gently in the branches of the ancient spirit tree.",
                )?;
                Ok(true)
            }
            (Pulse::Guard { guard }, 0) => {
                let state = &mut self.inner.state;
                let locks = state.locks(&p.0).map_err(bind)?;
                locks
                    .lock(4, state, &mut crate::world::action_locks::Clock)
                    .map_err(bind)?;
                self.api_send_chat(
                    Actor::Npc(guard),
                    "What? How did you manage to get in here.",
                    -1,
                )?;
                Ok(false)
            }
            (Pulse::Guard { .. }, 2) => {
                self.api_send_chat(Actor::Player(&p.0), "I've come for the orb.", -1)?;
                Ok(false)
            }
            (Pulse::Guard { guard }, 3) => {
                self.api_send_chat(Actor::Npc(guard), "I'll never let you take it.", -1)?;
                self.combat_attack(guard, p).map_err(bind)?;
                self.inner.state.locks(&p.0).map_err(bind)?.unlock();
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn tgv_submit(&mut self, player: &NodeHandle, pulse: Pulse) {
        // Pulser.submit(Pulse(0)): its first run is the next tick.
        let at = self.inner.ticks + 1;
        self.content.tree_gnome_village.pulses.push(Run {
            player: P(player.clone()),
            pulse,
            count: 0,
            at,
        });
    }

    /// A departed player's pulses.
    pub fn tree_gnome_village_logout(&mut self, node: crate::world::player_walk::Node) {
        self.content
            .tree_gnome_village
            .pulses
            .retain(|r| r.player.node() != node);
    }
}

fn scenery_of(node: &super::items::Node) -> Result<doors::Handle> {
    match node {
        super::items::Node::Scenery(o) => Ok(o.clone()),
        _ => Err(Error::Null),
    }
}

impl tgv::Host for Live {
    fn tgv_teleport(&mut self, player: &NodeHandle, to: [i32; 3]) -> Result<bool> {
        crate::world::content::entrana::cave_monk::Host::set_teleport_location(self, player, to)?;
        Ok(true)
    }
    fn tgv_attack(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        self.combat_attack(npc, &P(player.clone())).map_err(bind)?;
        self.inner.drain(&P(player.clone()));
        Ok(())
    }
    fn tgv_location(&mut self, player: &NodeHandle) -> Result<[i32; 3]> {
        self.tgv_location_of(&P(player.clone()))
    }
    fn tgv_submit_travel(&mut self, player: &NodeHandle, to: [i32; 3]) -> Result<()> {
        self.tgv_submit(player, Pulse::Travel { to });
        Ok(())
    }
    fn tgv_submit_ceremony(&mut self, player: &NodeHandle) -> Result<()> {
        // The pulse's `spiritTree = getScenery(2543, 3168, 0)` is read only by the tree's animation, which this
        // world does not send (the module's deviations).
        self.tgv_submit(player, Pulse::Ceremony);
        Ok(())
    }
}

/// TreeGnomeVillageListeners' private `ClimbWall` DialogueFile.
pub struct ClimbWall;
impl FileBody<Live> for ClimbWall {
    fn class_name(&self) -> &str {
        "ClimbWall"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> Result<()> {
        let p = P(this.player().ok_or(Error::Null)?);
        if quest_value(host, &p.0, TREE_GNOME_VILLAGE, QuestCall::ApiStage)? <= 30 {
            return Ok(());
        }
        let at = host.tgv_location_of(&p)?;
        let north = at[1] <= WALL[1];
        match this.stage(host)? {
            START_DIALOGUE => {
                f::send_dialogue(
                    host,
                    &p.0,
                    "The wall has been reduced to rubble. It should be possible to climb over the remains",
                )?;
                f::next(host, this)?;
            }
            1 => {
                let to = [at[0], if north { at[1] + 2 } else { at[1] - 2 }, at[2]];
                host.plain_force_walk(&p, at, to, 839, 20)
                    .map_err(Error::Binding)?;
                this.end(host)?;
                if !north {
                    return Ok(());
                }
                let at = host.tgv_location_of(&p)?;
                let Some(guard) = host.monks_friend_region_npc(at, COMMANDER, 6)? else {
                    return Ok(());
                };
                host.tgv_submit(&p.0, Pulse::Guard { guard });
            }
            _ => {}
        }
        Ok(())
    }
}
