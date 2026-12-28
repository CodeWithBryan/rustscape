//! Horror from the Deep in the live world (docs/horror-from-the-deep.md, "The
//! live binding"): the quest's InteractionListener lambdas
//! (`HorrorFromTheDeepListeners`), the strange wall's interface
//! (`StrangeWallInterface`) and dialogue (`StrangeWallDialogue`), the
//! bookcase (`BookcaseDialogue`), the two Dagannoth cutscenes
//! (`DagannothCutscene`, `DagannothBossCutscene`) on the Kotlin Cutscene
//! utility (world::activities::cutscene) and the two fights
//! (`DagonnothBabyNPC`, `DagannothMotherNPC`), written over the live world's
//! services with the original's messages, ids, checks and their order. No
//! corpus checks them; the scenario `tests/live_quests/horror_from_the_deep.toml`
//! walks them. Named deviations:
//!
//! - StrangeWallInterface's `onOpen(142)` runs right after the study
//!   lambda's `openInterface` returns (its only opener).
//! - The cutscenes' `transformNpc(npc, id, 10)` restores are not submitted:
//!   each cutscene clears its NPCs before ten ticks pass.
//! - The `NPC(1334)` and `NPC(1335)` the original makes (never initialised)
//!   to open BookcaseDialogue and JossikLighthouseDialogueFile are the
//!   world's Jossik of that id (`findNPC`): the same id, name and head.
//! - The fights' NPCs are made per player (`NPC.create`, no respawn) and
//!   kept in [`HftdWorld::bosses`] in place of their `target` attribute; a
//!   logout clears its player's NPC (the original's `poofClear` on the
//!   NPC's next tick, which finds its target gone). `finalizeDeath` runs as
//!   the behaviour's `onDeathFinished`.
//! - `DagannothMotherNPC.isSpawned` is never set by the original, so its
//!   re-attack branch never runs; kept.
//!
//! Not ported (refused by name): the three books' "read"
//! (`JossikJournal`, `AncientDiary`, `LighthouseManual`) and
//! `GodBookPlugin`/`GodBookListeners` (pages into the damaged books).
use super::{P, host::Live};
use crate::scripts::Strength;
use crate::world::{
    activities::{self as act, cutscene},
    combat_swing::{self as cs, BattleState, CombatStyle},
    content::{
        self, Actor, ApiContainer, ItemArg, Services,
        lighthouse::{
            horror_from_the_deep as q, jossik_dialogue, jossik_lighthouse_dialogue,
            jossik_lighthouse_dialogue::JossikLighthouseDialogueFile, larrissa_dialogue,
        },
        listener::ListenerHost,
    },
    dialogue::{self as d, Error, FacialExpression as F, File, FileBody, NodeHandle, Result},
    dialogue_dsl::{
        self, Dialogue, api,
        labeller::{self, Conversation, DialogueOption, Dsl},
        texts,
    },
    doors::Location,
    force_movement::Direction,
    interaction_listeners::{self as listeners, Function, FunctionKind},
    npc_behaviour as nb,
};
use std::{collections::BTreeMap, sync::Arc};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn serr(e: impl std::fmt::Debug) -> crate::scripts::Error {
    crate::scripts::Error::Binding(format!("Horror from the Deep: {e:?}"))
}
fn cerr(e: Error) -> cs::Error {
    match e {
        Error::Null => cs::Error::Null,
        other => cs::Error::Binding(format!("Horror from the Deep: {other:?}")),
    }
}
type R<T> = std::result::Result<T, String>;

/// The scanned classes this module installs.
pub const LISTENERS_CLASS: &str =
    "content.region.fremennik.lighthouse.quest.horror.handlers.HorrorFromTheDeepListeners";
pub const WALL_INTERFACE_CLASS: &str =
    "content.region.fremennik.lighthouse.quest.horror.handlers.StrangeWallInterface";
const BOOK_CLASSES: [&str; 3] = [
    "content.region.fremennik.lighthouse.quest.horror.handlers.bookcase.JossikJournal",
    "content.region.fremennik.lighthouse.quest.horror.handlers.bookcase.AncientDiary",
    "content.region.fremennik.lighthouse.quest.horror.handlers.bookcase.LighthouseManual",
];
const CUTSCENE_CLASS: &str =
    "content.region.fremennik.lighthouse.quest.horror.handlers.DagannothCutscene";
const BOSS_CUTSCENE_CLASS: &str =
    "content.region.fremennik.lighthouse.quest.horror.handlers.DagannothBossCutscene";

// Scenery.
const BOOKCASE: i32 = 4617;
const LADDER_DOWN: i32 = 4383;
const LADDER_UP: i32 = 4412;
const LADDER_DKS: i32 = 10194;
const DOORWAY: i32 = 4577;
const MECHANISM: i32 = 4588;
const MECHANISM_LIT: i32 = 4587;
const STRANGE_WALLS: [i32; 2] = [4544, 4543];
const STRANGE_DOORS: [i32; 2] = [4545, 4546];
const BRIDGE_WEST: i32 = 4615;
const BRIDGE_EAST: i32 = 4616;
// Items.
const SWAMP_TAR: i32 = 1939;
const TINDERBOX: i32 = 590;
const MOLTEN_GLASS: i32 = 1775;
const PLANK: i32 = 960;
const HAMMER: i32 = 2347;
const STEEL_NAILS: i32 = 1539;
const MANUAL: i32 = 3847;
const DIARY: i32 = 3846;
const JOURNAL: i32 = 3845;
// NPCs.
const LARRISSA: i32 = 1336;
const JOSSIK: i32 = 1334;
const JOSSIK_CAVERN: i32 = 1335;
const BABY: i32 = 1347;
const BABY_FORMS: [i32; 4] = [1344, 1345, 1346, 1347];
const MOTHER_FORMS: [i32; 6] = [1351, 1352, 1353, 1354, 1355, 1356];
/// `Components.HORROR_METALDOOR_142`.
const METAL_DOOR: i32 = 142;

/// The runes, arrows and swords the wall takes (`requiredItems`; the wall
/// dialogue's `itemVarbits`, `arrowIds`, `swordIds`).
const RUNES: [(i32, i32); 4] = [
    (556, q::HFTD_WALL_AIR),
    (554, q::HFTD_WALL_FIRE),
    (557, q::HFTD_WALL_EARTH),
    (555, q::HFTD_WALL_WATER),
];
const ARROWS: [i32; 28] = [
    882, 883, 5616, 5622, 884, 885, 5617, 5623, 886, 887, 5618, 5624, 888, 889, 5619, 5625, 890,
    891, 5620, 5626, 892, 893, 5621, 5627, 11212, 11227, 11228, 11229,
];
const SWORDS: [i32; 6] = [1277, 1279, 1281, 1285, 1287, 1289];

/// A HorrorFromTheDeepListeners lambda.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    Bookcase,
    LadderDown,
    LadderUp,
    LadderDks,
    Doorway,
    Tar,
    Tinderbox,
    Glass,
    Study,
    WallItem,
    StrangeDoor,
    Plank,
    Cross,
    /// A book's "read" (not ported: refused by name).
    Book(usize),
}

/// A registered lambda (the registry's value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HftdLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for HftdLambda {}

/// A Horror from the Deep script on a player's queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Script {
    /// The ladders' one-tick SOFT teleport.
    Teleport([i32; 3]),
    /// The doorway's two-stage script: (the door's location, the destination).
    Door([i32; 3], [i32; 3]),
    /// A bridge half fixed: its varbit and the dialogue.
    Bridge(i32, &'static str),
    /// The bridge's crossing (from the west half).
    Cross(bool),
    /// StrangeWallDialogue: all six placed.
    WallMoved,
    /// DagonnothBabyNPC.finalizeDeath: Jossik's file.
    BabyDead,
    /// DagannothMotherNPC.finalizeDeath: Jossik's file after closing.
    MotherDead,
}

const LABEL: &str = "content.region.fremennik.lighthouse.quest.horror.handlers";

/// A fight's NPC and its player.
#[derive(Clone)]
pub struct Boss {
    pub npc: P,
    pub target: P,
    pub mother: bool,
}

/// This binding's state in the live world.
#[derive(Default)]
pub struct HftdWorld {
    /// The fights' NPCs by node.
    pub bosses: BTreeMap<usize, Boss>,
}

fn within(a: [i32; 3], b: [i32; 3], dist: i32) -> bool {
    a[2] == b[2] && (a[0] - b[0]).abs() <= dist && (a[1] - b[1]).abs() <= dist
}

impl jossik_lighthouse_dialogue::Host for Live {
    /// `player.inCombat()`: its "combat-time" attribute still ahead.
    fn jossik_in_combat(&mut self, player: &NodeHandle) -> Result<bool> {
        crate::world::npc_behaviour::combat::in_combat(self, &P(player.clone())).map_err(bind)
    }
    fn dagannoth_cutscene(&mut self, player: &NodeHandle, boss: bool) -> Result<()> {
        let p = self.hftd_player(player)?;
        let script: Box<dyn cutscene::Script<Live>> = Box::new(HftdCutscene(boss));
        let c = cutscene::new(self, &p.0, script).map_err(bind)?;
        cutscene::start(self, &c, true).map_err(bind)
    }
}

/// Jossik's god books: the saved GlobalData's `godBook` and `godBooks`.
impl jossik_dialogue::Host for Live {
    fn jossik_god_book(&mut self, player: &NodeHandle) -> Result<i32> {
        let p = self.hftd_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.saved.global.god_book)
            .map_err(bind)
    }
    fn jossik_set_god_book(&mut self, player: &NodeHandle, value: i32) -> Result<()> {
        let p = self.hftd_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.saved.global.god_book = value)
            .map_err(bind)
    }
    fn jossik_completed_god_book(&mut self, player: &NodeHandle, ordinal: usize) -> Result<bool> {
        let p = self.hftd_player(player)?;
        let done = self
            .inner
            .with_profile(&p, |profile| {
                profile.saved.global.god_books.get(ordinal).copied()
            })
            .map_err(bind)?;
        done.ok_or(Error::Index)
    }
    /// The completed book's item definition name (`Item.getName`).
    fn jossik_book_name(&mut self, ordinal: usize) -> Result<crate::world::dialogue::Text> {
        let id = jossik_dialogue::GOD_BOOKS[ordinal].book;
        Ok(crate::world::dialogue::text(&self.hftd_item_name(id)))
    }
}

impl Live {
    fn hftd_player(&self, player: &NodeHandle) -> Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(Error::Cast)
        }
    }
    fn hftd_item_name(&self, id: i32) -> String {
        self.inner
            .items
            .for_id(id)
            .read()
            .name
            .clone()
            .unwrap_or_else(|| "null".into())
    }

    /// The listeners of the scanned classes.
    pub fn install_horror_from_the_deep(&mut self) -> R<()> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let opts = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        let f = |kind: FunctionKind, l: Lambda| Function::new(kind, LISTENERS_CLASS, HftdLambda(l));
        let s = |e: listeners::Error| format!("{e:?}");
        let scenery = listeners::Kind::Scenery.ordinal();
        let item = listeners::Kind::Item.ordinal();
        let on = |ids: &[i32], kind: i32, o: &[&str], l: Lambda| {
            registry
                .add_ids(&casing, ids, kind, &opts(o), f(FunctionKind::On, l))
                .map_err(s)
        };
        let use_with = |used: i32, with: &[i32], l: Lambda| {
            registry
                .add_use_ids(scenery, used, with, f(FunctionKind::UseWith, l))
                .map_err(s)
        };
        if scanned.contains(&LISTENERS_CLASS) {
            on(&[BOOKCASE], scenery, &["search"], Lambda::Bookcase)?;
            on(&[LADDER_DOWN], scenery, &["climb"], Lambda::LadderDown)?;
            on(&[LADDER_UP], scenery, &["climb"], Lambda::LadderUp)?;
            on(&[LADDER_DKS], scenery, &["climb-up"], Lambda::LadderDks)?;
            on(&[DOORWAY], scenery, &["walk-through"], Lambda::Doorway)?;
            use_with(SWAMP_TAR, &[MECHANISM], Lambda::Tar)?;
            use_with(TINDERBOX, &[MECHANISM], Lambda::Tinderbox)?;
            use_with(MOLTEN_GLASS, &[MECHANISM], Lambda::Glass)?;
            on(&STRANGE_WALLS, scenery, &["study"], Lambda::Study)?;
            let required = RUNES.iter().map(|(id, _)| *id).chain(ARROWS).chain(SWORDS);
            for used in required {
                use_with(used, &STRANGE_WALLS, Lambda::WallItem)?;
            }
            on(&STRANGE_DOORS, scenery, &["open"], Lambda::StrangeDoor)?;
            use_with(PLANK, &[BRIDGE_WEST, BRIDGE_EAST], Lambda::Plank)?;
            on(
                &[BRIDGE_WEST, BRIDGE_EAST],
                scenery,
                &["Cross"],
                Lambda::Cross,
            )?;
        }
        for (i, (class, id)) in BOOK_CLASSES
            .iter()
            .zip([JOURNAL, DIARY, MANUAL])
            .enumerate()
        {
            if scanned.contains(class) {
                on(&[id], item, &["read"], Lambda::Book(i))?;
            }
        }
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn horror_from_the_deep_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Horror from the Deep: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.hftd_on(lambda, &p, node);
        self.inner.drain(&p);
        result.map_err(|e| format!("Horror from the Deep {lambda:?}: {e:?}"))
    }

    /// An `onUseWith` lambda `(player, used, with)`.
    pub fn horror_from_the_deep_use(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Horror from the Deep: a use by a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.hftd_use(lambda, &p, used, with);
        self.inner.drain(&p);
        result.map_err(|e| format!("Horror from the Deep {lambda:?}: {e:?}"))
    }

    fn hftd_msg(&mut self, p: &P, text: &str) -> Result<()> {
        self.inner.message(p, text).map_err(bind)
    }
    fn hftd_stage(&mut self, p: &P) -> Result<i32> {
        larrissa_dialogue::stage(self, &p.0)
    }
    fn hftd_complete(&mut self, p: &P) -> Result<bool> {
        use content::lumbridge::rune_mysteries::{QuestCall, quest_value};
        Ok(quest_value(self, &p.0, "HORROR_FROM_THE_DEEP", QuestCall::ApiIsComplete)? != 0)
    }
    fn hftd_set_stage(&mut self, p: &P, stage: i32) -> Result<()> {
        larrissa_dialogue::set_stage(self, &p.0, stage)
    }
    fn hftd_varbit(&mut self, p: &P, id: i32) -> Result<i32> {
        self.get_varbit(&p.0, id)
    }
    fn hftd_set_varbit(&mut self, p: &P, id: i32, value: i32) -> Result<()> {
        self.set_varbit(&p.0, id, value, true)
    }
    fn hftd_location(&mut self, e: &P) -> Result<[i32; 3]> {
        let at = self.inner.state.node_location(e.node()).map_err(bind)?;
        Ok(at.ok_or(Error::Null)?.coordinates())
    }
    fn hftd_animate(&mut self, p: &P, animation: i32) -> Result<()> {
        let animator = self.inner.canonical(p).animator.clone();
        animator
            .animate(
                &mut self.walk.animations,
                Some(crate::world::animation::Animation::new(animation)),
                None,
            )
            .map(|_| ())
            .map_err(bind)
    }
    fn hftd_lock(&mut self, p: &P, ticks: i32) -> Result<()> {
        let state = &mut self.inner.state;
        let locks = state.locks(&p.0).map_err(bind)?;
        locks
            .lock(ticks, state, &mut crate::world::action_locks::Clock)
            .map(|_| ())
            .map_err(bind)
    }
    fn hftd_lock_interactions(&mut self, p: &P, ticks: i32) -> Result<()> {
        // lockInteractions(entity, duration): `entity.locks.lockInteraction(duration)`
        // (the native action locks: ActionLocks.lockInteractions is not bound in the
        // live ContentAPI binding).
        let state = &mut self.inner.state;
        let locks = state.locks(&p.0).map_err(bind)?;
        locks
            .lock_kind(
                crate::world::action_locks::Kind::Interaction,
                ticks,
                state,
                &mut crate::world::action_locks::Clock,
            )
            .map_err(bind)
    }
    fn hftd_tele(&mut self, p: &P, at: [i32; 3]) -> Result<()> {
        self.set_teleport_location_of(p.node(), at).map_err(bind)
    }
    fn hftd_audio(&mut self, p: &P, id: i32, delay: i32) {
        self.inner
            .queue_native(p, rs09_protocol::game::updates::synth_sound(id, 1, delay));
    }
    /// `sendPlayerDialogue(player, msg, expr)`.
    fn hftd_player_says(&mut self, p: &P, message: &str, expr: F) -> Result<()> {
        let interpreter = self.interpreter_of(p);
        let split = crate::world::content_api::ui::split_lines(message, 54).map_err(bind)?;
        let lines = d::Lines::new(split.iter().map(|l| Some(d::text(l))).collect());
        interpreter
            .send_dialogues_for(
                self,
                Some(&d::Entity::Player(p.0.clone())),
                d::FacialExpression::or_unset(Some(expr)),
                &lines,
            )
            .map(|_| ())
    }
    /// `queueScript(player, delay, strength) { ... }`.
    fn hftd_queue(&mut self, p: &P, script: Script, delay: i32, strength: Strength) -> Result<()> {
        let body = super::scripts::Queued::HorrorFromTheDeep(script);
        let function = Function::new(FunctionKind::Void, LABEL, body);
        self.script_call(
            p,
            super::scripts::ScriptCall::Queue(function, delay, strength, false),
        )
        .map(|_| ())
        .map_err(bind)
    }
    fn hftd_stop(&mut self, p: &P) -> crate::scripts::Result<bool> {
        self.script_call(p, super::scripts::ScriptCall::Stop)
    }
    fn hftd_delay(&mut self, p: &P, ticks: i32) -> crate::scripts::Result<bool> {
        self.script_call(p, super::scripts::ScriptCall::Delay(ticks))
    }
    /// `Repository.findNPC(id)`: the first active NPC of the id.
    fn hftd_find_npc(&mut self, id: i32) -> Result<Option<P>> {
        let node = self
            .inner
            .npcs
            .rows
            .iter()
            .find(|(_, row)| row.id == id && row.active)
            .map(|(node, _)| *node);
        match node {
            None => Ok(None),
            Some(node) => self
                .inner
                .state
                .retain_node(node)
                .map(|h| Some(P(h)))
                .map_err(bind),
        }
    }
    /// `openDialogue(player, file, NPC(id))` with the world's NPC of the id.
    fn hftd_open_file(&mut self, p: &P, dialogue: Dialogue<Live>, npc: i32) -> Result<()> {
        let npc = self.hftd_find_npc(npc)?.ok_or_else(|| {
            content::refused(&format!(
                "opening the dialogue with NPC {npc}: no such NPC is in the world"
            ))
        })?;
        api::open_dialogue(self, &p.0, &dialogue, &[d::Arg::Npc(npc)])
    }
    fn hftd_scenery_of(node: &super::items::Node) -> Result<crate::world::doors::Handle> {
        match node {
            super::items::Node::Scenery(o) => Ok(o.clone()),
            _ => Err(Error::Null),
        }
    }

    fn hftd_on(&mut self, lambda: Lambda, p: &P, node: &super::items::Node) -> Result<bool> {
        match lambda {
            Lambda::Bookcase => {
                if !self.hftd_complete(p)? {
                    let file = labeller::file(BookcaseDialogue);
                    self.hftd_open_file(p, Dialogue::File(file), JOSSIK)?;
                } else {
                    self.hftd_msg(p, "You search the bookcase but find nothing of interest.")?;
                }
                Ok(true)
            }
            Lambda::LadderDown => {
                let stage = self.hftd_stage(p)?;
                let to = if self.hftd_complete(p)? {
                    Some([2519, 9994, 1])
                } else if stage >= 4 {
                    Some([2519, 4618, 1])
                } else {
                    None
                };
                match to {
                    Some(to) => {
                        self.hftd_animate(p, 827)?;
                        self.hftd_queue(p, Script::Teleport(to), 1, Strength::Soft)?;
                    }
                    None => self.hftd_player_says(
                        p,
                        "I have no reason to go down there.",
                        F::HalfThinking,
                    )?,
                }
                Ok(true)
            }
            Lambda::LadderUp => {
                let stage = self.hftd_stage(p)?;
                let to = if self.hftd_complete(p)? {
                    Some([2510, 3644, 0])
                } else if stage <= 5 {
                    Some([2446, 4604, 0])
                } else {
                    None
                };
                match to {
                    Some(to) => {
                        self.hftd_animate(p, 828)?;
                        self.hftd_queue(p, Script::Teleport(to), 1, Strength::Soft)?;
                    }
                    None => self.hftd_player_says(
                        p,
                        "I have no reason to go up there.",
                        F::HalfThinking,
                    )?,
                }
                Ok(true)
            }
            Lambda::LadderDks => {
                if self.hftd_complete(p)? {
                    self.hftd_animate(p, 828)?;
                    self.hftd_queue(p, Script::Teleport([2510, 10019, 0]), 1, Strength::Soft)?;
                } else {
                    self.hftd_msg(
                        p,
                        "You need to have completed Horror from the Deep in order to do this.",
                    )?;
                }
                Ok(true)
            }
            Lambda::Doorway => self.doorway(p, node),
            Lambda::Study => {
                let [_, y, _] = self.hftd_location(p)?;
                match y {
                    4626 => {
                        let stage = self.hftd_stage(p)?;
                        self.api_open_interface(&p.0, METAL_DOOR)?;
                        self.strange_wall_open(p)?;
                        if stage < 5 {
                            self.hftd_set_varbit(p, q::HFTD_DOOR, 1)?;
                        }
                    }
                    10002 => {
                        self.api_open_interface(&p.0, METAL_DOOR)?;
                        self.strange_wall_open(p)?;
                    }
                    4627 | 10003 => self.hftd_msg(
                        p,
                        "You cannot see anything unusual about the wall from this side.",
                    )?,
                    _ => {}
                }
                Ok(true)
            }
            Lambda::StrangeDoor => {
                let door = Self::hftd_scenery_of(node)?;
                let id = door.read().id;
                let [_, y, _] = self.hftd_location(p)?;
                if self.hftd_stage(p)? >= 5 {
                    let wrong = match y {
                        4626 | 10002 => id == 4546,
                        4627 | 10003 => id == 4545,
                        _ => false,
                    };
                    if wrong {
                        self.hftd_msg(p, "This door cannot be opened from this side.")?;
                        return Ok(false);
                    }
                    ListenerHost::handle_autowalk_door(self, &p.0, Some(&door))?;
                    self.hftd_audio(p, 1626, 0);
                    self.hftd_audio(p, 1625, 2);
                    return Ok(true);
                }
                match y {
                    4626 | 10002 => self.hftd_msg(
                        p,
                        "You cannot see any way to move this part of the wall....",
                    )?,
                    4627 | 10003 => self.hftd_msg(
                        p,
                        "You cannot see anything unusual about the wall from this side.",
                    )?,
                    _ => {}
                }
                Ok(true)
            }
            Lambda::Cross => {
                let from_west = Self::hftd_scenery_of(node)?.read().id == BRIDGE_WEST;
                self.hftd_queue(p, Script::Cross(from_west), 0, Strength::Soft)?;
                Ok(true)
            }
            Lambda::Book(i) => Err(content::refused(&format!(
                "{}'s \"read\" (the book's pages)",
                BOOK_CLASSES[i]
            ))),
            other => Err(bind(format!("{other:?} is a use-with lambda"))),
        }
    }

    /// The doorway 4577's "walk-through".
    fn doorway(&mut self, p: &P, node: &super::items::Node) -> Result<bool> {
        let door = Self::hftd_scenery_of(node)?;
        let stage = self.hftd_stage(p)?;
        let bridge = self.hftd_varbit(p, q::HFTD_BRIDGE_E)? == 1
            && self.hftd_varbit(p, q::HFTD_BRIDGE_W)? == 1;
        let key = self.hftd_varbit(p, q::HFTD_LIGHTHOUSE_KEY)? == 1;
        if self.hftd_complete(p)? {
            ListenerHost::handle_autowalk_door(self, &p.0, Some(&door))?;
        } else if stage >= 2 {
            let [x, y, z] = self.hftd_location(p)?;
            let inside = (2508..=2510).contains(&x) && (3634..=3635).contains(&y) && z >= 0;
            let to = if inside {
                [2445, 4596, 0]
            } else {
                [2509, 3635, 0]
            };
            if self.hftd_varbit(p, q::HFTD_LIGHTHOUSE_DOOR)? == 0 {
                self.hftd_set_varbit(p, q::HFTD_LIGHTHOUSE_DOOR, 1)?;
            }
            self.hftd_lock(p, 5)?;
            let at = door.read().location.coordinates();
            self.hftd_queue(p, Script::Door(at, to), 2, Strength::Weak)?;
        } else if stage == 1 {
            if bridge && key {
                self.content_send_dialogue(p, "I should talk to Larrissa first.")?;
            } else {
                self.content_send_npc_dialogue(
                    p,
                    LARRISSA,
                    F::Neutral,
                    false,
                    "Please adventurer... We are both curious as to what has happened in that lighthouse, but you need to fix the bridge for me!",
                )?;
            }
        } else {
            self.content_send_dialogue(p, "You can't see any way to open the door.")?;
        }
        Ok(true)
    }

    fn hftd_use(
        &mut self,
        lambda: Lambda,
        p: &P,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> Result<bool> {
        match lambda {
            Lambda::Tar => {
                if self.hftd_varbit(p, q::HFTD_LIGHT_TAR)? == 0
                    && self.api_remove_item(
                        &p.0,
                        ItemArg::Id(SWAMP_TAR),
                        ApiContainer::Inventory,
                    )?
                {
                    self.hftd_msg(
                        p,
                        "You use the swamp tar to make the torch flammable again.",
                    )?;
                    self.hftd_set_varbit(p, q::HFTD_LIGHT_TAR, 1)?;
                    self.check_light(p, with)?;
                } else {
                    self.hftd_msg(p, "Nothing interesting happens.")?;
                }
                Ok(true)
            }
            Lambda::Tinderbox => {
                if self.hftd_varbit(p, q::HFTD_LIGHT_LIT)? == 0
                    && self.hftd_varbit(p, q::HFTD_LIGHT_TAR)? == 1
                {
                    self.hftd_msg(p, "You light the torch with your tinderbox.")?;
                    self.hftd_set_varbit(p, q::HFTD_LIGHT_LIT, 1)?;
                    self.check_light(p, with)?;
                } else {
                    self.hftd_msg(p, "Nothing interesting happens.")?;
                }
                Ok(true)
            }
            Lambda::Glass => {
                let item = match used {
                    super::items::Node::Item(i) => i.clone(),
                    _ => return Err(Error::Cast),
                };
                if self.hftd_varbit(p, q::HFTD_LIGHT_LENS)? == 0
                    && self.api_remove_item(&p.0, ItemArg::Item(&item), ApiContainer::Inventory)?
                {
                    self.hftd_set_varbit(p, q::HFTD_LIGHT_LENS, 1)?;
                    self.hftd_msg(p, "You use the molten glass to repair the lens.")?;
                    self.check_light(p, with)?;
                } else {
                    self.hftd_msg(p, "Nothing interesting happens.")?;
                }
                Ok(true)
            }
            Lambda::WallItem => {
                let id = match used {
                    super::items::Node::Item(i) => i.read().id(),
                    _ => return Err(Error::Cast),
                };
                let file = File::new(StrangeWallDialogue(id));
                api::open_dialogue(self, &p.0, &Dialogue::File(file), &[])?;
                Ok(true)
            }
            Lambda::Plank => self.plank(p, with),
            other => Err(bind(format!("{other:?} is an option lambda"))),
        }
    }

    /// `checkLight(player)`, then the mechanism lit for 200 ticks.
    fn check_light(&mut self, p: &P, mechanism: &super::items::Node) -> Result<()> {
        if self.hftd_varbit(p, q::HFTD_LIGHT_TAR)? == 1
            && self.hftd_varbit(p, q::HFTD_LIGHT_LIT)? == 1
            && self.hftd_varbit(p, q::HFTD_LIGHT_LENS)? == 1
        {
            self.hftd_set_stage(p, 4)?;
            self.hftd_msg(p, "You have managed to repair the lighthouse torch!")?;
            let scenery = Self::hftd_scenery_of(mechanism)?;
            ListenerHost::replace_scenery(self, &scenery, MECHANISM_LIT, 200, None)?;
        }
        Ok(())
    }

    /// The plank on a broken bridge half.
    fn plank(&mut self, p: &P, with: &super::items::Node) -> Result<bool> {
        let stage = self.hftd_stage(p)?;
        let bridge = Self::hftd_scenery_of(with)?.read().id;
        let east_fixed = self.hftd_varbit(p, q::HFTD_BRIDGE_E)? == 1;
        let west_fixed = self.hftd_varbit(p, q::HFTD_BRIDGE_W)? == 1;
        match stage {
            0 => self.content_send_dialogue(p, "That won't help fix the bridge.")?,
            1 => {
                if !self.api_in_inventory(&p.0, HAMMER, 1)? {
                    self.content_send_dialogue(p, "You need a hammer to force the nails in with.")?;
                    return Ok(false);
                }
                if self.api_amount_in_inventory(&p.0, STEEL_NAILS)? < 30 {
                    self.content_send_dialogue(
                        p,
                        "You need 30 steel nails to attach the plank with.",
                    )?;
                    return Ok(false);
                }
                let (fixed, other, varbit) = match bridge {
                    BRIDGE_EAST => (east_fixed, west_fixed, q::HFTD_BRIDGE_E),
                    BRIDGE_WEST => (west_fixed, east_fixed, q::HFTD_BRIDGE_W),
                    _ => return Ok(true),
                };
                if fixed {
                    self.content_send_dialogue(
                        p,
                        "You have already fixed this half of the bridge.",
                    )?;
                } else {
                    let message = if !other {
                        "You create half a makeshift walkway out of the plank."
                    } else {
                        "You have now made a makeshift walkway over the bridge."
                    };
                    if self.api_remove_item(&p.0, ItemArg::Id(PLANK), ApiContainer::Inventory)? && {
                        let nails = dialogue_dsl::Host::new_item_amount(self, STEEL_NAILS, 30)?;
                        self.api_remove_item(&p.0, ItemArg::Item(&nails), ApiContainer::Inventory)?
                    } {
                        self.hftd_lock(p, 1)?;
                        self.hftd_animate(p, 898)?;
                        self.hftd_queue(p, Script::Bridge(varbit, message), 3, Strength::Soft)?;
                    }
                }
            }
            _ => {
                self.content_send_dialogue(p, "You have already fixed this half of the bridge.")?
            }
        }
        Ok(true)
    }

    /// StrangeWallInterface's `onOpen(142)`: each slot's model, filled when
    /// its varbit is set or the quest is complete.
    fn strange_wall_open(&mut self, p: &P) -> Result<()> {
        let complete = self.hftd_complete(p)?;
        for (varbit, child, default, filled) in [
            (q::HFTD_WALL_FIRE, 2, 4513, 4514),
            (q::HFTD_WALL_AIR, 3, 4509, 4510),
            (q::HFTD_WALL_EARTH, 4, 4511, 4512),
            (q::HFTD_WALL_WATER, 5, 4520, 4521),
            (q::HFTD_WALL_ARROW, 6, 4518, 4519),
            (q::HFTD_WALL_SWORD, 7, 4516, 4517),
        ] {
            let placed = self.hftd_varbit(p, varbit)? == 1 || complete;
            let show = if placed { filled } else { default };
            // packetDispatch.sendModelOnInterface(show, 142, child, 0).
            let counter = self.inner.canonical(p).player.manager().packet_count(1);
            let frame = rs09_protocol::game::updates::interface_model(
                METAL_DOOR.wrapping_shl(16) | child,
                show,
                counter,
            );
            self.inner.queue_native(p, frame);
        }
        Ok(())
    }

    /// One stage of a queued [`Script`].
    pub fn horror_from_the_deep_queued(
        &mut self,
        p: &P,
        script: Script,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        match script {
            Script::Teleport(to) => {
                self.hftd_tele(p, to).map_err(serr)?;
                self.hftd_stop(p)
            }
            Script::Door(at, to) => match stage {
                0 => {
                    self.hftd_msg(p, "You unlock the Lighthouse front door.")
                        .map_err(serr)?;
                    let door = ListenerHost::get_scenery(self, at).map_err(serr)?;
                    ListenerHost::handle_autowalk_door(self, &p.0, door.as_ref()).map_err(serr)?;
                    self.hftd_delay(p, 2)
                }
                1 => {
                    self.hftd_tele(p, to).map_err(serr)?;
                    self.hftd_stop(p)
                }
                _ => self.hftd_stop(p),
            },
            Script::Bridge(varbit, message) => {
                self.hftd_animate(p, 898).map_err(serr)?;
                self.hftd_set_varbit(p, varbit, 1).map_err(serr)?;
                self.content_send_dialogue(p, message).map_err(serr)?;
                self.hftd_stop(p)
            }
            Script::Cross(from_west) => {
                if (0..=2).contains(&stage) {
                    let base = if from_west { 2595 } else { 2598 };
                    let step = if from_west { 1 } else { -1 };
                    let at = |i: i32| [base + i * step, 3608, 0];
                    let anims = if from_west {
                        [753, 756, 757, 759]
                    } else {
                        [752, 754, 755, 758]
                    };
                    let direction = if from_west {
                        Direction::East
                    } else {
                        Direction::West
                    };
                    let i = stage as usize;
                    self.force_movement_direction(
                        p,
                        at(stage),
                        at(stage + 1),
                        anims[i],
                        anims[i + 1],
                        direction,
                    )
                    .map_err(serr)?;
                    self.hftd_delay(p, 0)?;
                    return Ok(false);
                }
                self.hftd_stop(p)?;
                Ok(true)
            }
            Script::WallMoved => {
                self.hftd_msg(p, "You hear the sound of something moving within the wall.")
                    .map_err(serr)?;
                self.hftd_audio(p, 1627, 0);
                self.hftd_set_stage(p, 5).map_err(serr)?;
                self.hftd_stop(p)
            }
            Script::BabyDead => {
                // face(findNPC(JOSSIK_1335)): the player faces him.
                if let Some(jossik) = self.hftd_find_npc(JOSSIK_CAVERN).map_err(serr)? {
                    // face(entity, toFace, -1): `entity.face(toFace)` (Entity.face is not
                    // bound in the live ContentAPI binding).
                    self.face_entity(p, Some(&jossik)).map_err(serr)?;
                }
                let file = labeller::file(JossikLighthouseDialogueFile);
                self.hftd_open_file(p, Dialogue::File(file), JOSSIK_CAVERN)
                    .map_err(serr)?;
                self.hftd_stop(p)
            }
            Script::MotherDead => {
                self.api_close_interface(&p.0).map_err(serr)?;
                let file = labeller::file(JossikLighthouseDialogueFile);
                self.hftd_open_file(p, Dialogue::File(file), JOSSIK_CAVERN)
                    .map_err(serr)?;
                Ok(true)
            }
        }
    }

    /// `startBabyBossFight(player)` or `startBossFight(player)`.
    fn start_fight(&mut self, p: &P, mother: bool) -> Result<()> {
        self.api_set_attribute(&p.0, q::HFTD_COMBAT, content::Attr::Bool(true))?;
        let (id, at) = if mother {
            (MOTHER_FORMS[0], [2520, 4645, 0])
        } else {
            (BABY, [2512, 4636, 0])
        };
        let [x, y, z] = at;
        let npc = P(self
            .npc_construct_transient(id, Some(Location::new(x, y, z)), None)
            .map_err(bind)?);
        self.inner.set_attribute(
            npc.node(),
            "npc:no-respawn",
            super::combat::Attr::Bool(true),
        );
        self.content.horror_from_the_deep.bosses.insert(
            npc.node(),
            Boss {
                npc: npc.clone(),
                target: p.clone(),
                mother,
            },
        );
        self.npc_init(npc.node()).map_err(bind)?;
        if let Some(row) = self.inner.npcs.rows.get(&npc.node()) {
            row.brain.fields.write().walks = true;
        }
        self.combat_attack(&npc, p).map_err(bind)?;
        self.register_hint_icon(p, &npc.0).map_err(bind)?;
        if mother {
            self.hftd_msg(p, "A horror from the ocean depths...")?;
        }
        Ok(())
    }

    /// The fights' `handleTickActions` own part: gone when the target is
    /// (or more than 25 away); the baby attacks every tick, the mother
    /// changes colour every thirtieth world tick.
    pub fn horror_from_the_deep_boss_tick(&mut self, npc: &P) -> Result<bool> {
        let Some(boss) = self
            .content
            .horror_from_the_deep
            .bosses
            .get(&npc.node())
            .cloned()
        else {
            return Ok(true);
        };
        let here = self.inner.players.contains_key(&boss.target.node());
        let near = here && {
            let a = self.hftd_location(npc)?;
            let b = self.hftd_location(&boss.target)?;
            within(a, b, 25)
        };
        if !near {
            if here {
                self.api_remove_attribute(&boss.target.0, q::HFTD_COMBAT)?;
                self.clear_hint_icon(&boss.target).map_err(bind)?;
                self.inner.drain(&boss.target);
            }
            self.content.horror_from_the_deep.bosses.remove(&npc.node());
            self.npc_clear(&npc.0).map_err(bind)?;
            return Ok(true);
        }
        if !boss.mother {
            self.combat_attack(npc, &boss.target).map_err(bind)?;
        } else if self.inner.ticks % 30 == 0 {
            self.mother_transform(npc, &boss.target)?;
            self.hftd_audio(&boss.target, 1617, 0);
            self.inner.drain(&boss.target);
        }
        Ok(true)
    }

    /// `DagannothType.transform(dagannoth, player)`: a random form (any of
    /// the six, the same one included), its lifepoints kept. `next()` is
    /// Kotlin's `values().random()`: `Random.Default.nextInt(6)`, which on
    /// the JVM is the world thread's `ThreadLocalRandom.nextInt(6)` (not
    /// `RandomFunction.RANDOM`).
    fn mother_transform(&mut self, npc: &P, player: &P) -> Result<()> {
        let pick = self
            .inner
            .generators
            .thread_local_next_int(MOTHER_FORMS.len() as i32)
            .ok_or(Error::Null)? as usize;
        let id = MOTHER_FORMS[pick];
        let old = self.inner.npcs.rows.get(&npc.node()).map(|r| r.lifepoints);
        self.npc_transform(npc.node(), id).map_err(bind)?;
        // The hint icon: registerHintIcon keeps the one already set.
        self.register_hint_icon(player, &npc.0).map_err(bind)?;
        let (chat, message) = MOTHER_CHAT[pick];
        if let Some(message) = message {
            self.hftd_msg(player, message)?;
        }
        self.combat_attack(npc, player).map_err(bind)?;
        self.api_send_chat(Actor::Npc(npc), chat, -1)?;
        if let (Some(old), Some(row)) = (old, self.inner.npcs.rows.get_mut(&npc.node())) {
            row.lifepoints = old;
        }
        Ok(())
    }

    fn hftd_boss_attackable(&mut self, npc: &P, attacker: &P) -> Result<bool> {
        if !self.inner.is_player_node(attacker.node()) {
            return Ok(false);
        }
        let target = self
            .content
            .horror_from_the_deep
            .bosses
            .get(&npc.node())
            .map(|b| b.target.clone());
        if target.as_ref().is_some_and(|t| t.node() == attacker.node()) {
            return Ok(true);
        }
        self.hftd_msg(attacker, "It's not after you...")?;
        self.inner.drain(attacker);
        Ok(false)
    }

    /// `DagannothMotherNPC.checkImpact`: only the current form's weakness
    /// hits (at its maximum); anything else is neutralised.
    pub fn horror_from_the_deep_check_impact(
        &mut self,
        npc: &P,
        state: &mut BattleState<Live>,
    ) -> cs::Result<()> {
        if !self
            .content
            .horror_from_the_deep
            .bosses
            .get(&npc.node())
            .is_some_and(|b| b.mother)
        {
            return Ok(());
        }
        let Some(attacker) = state.entity.clone() else {
            return Ok(());
        };
        if !self.inner.is_player_node(attacker.node()) {
            return Ok(());
        }
        let style = match state.style {
            Some(style) => Some(style),
            None => Some(crate::world::combat_pulse::Host::combat_pulse(self, &attacker).style),
        };
        let spell = match state.spell {
            Some(spell) => Some(crate::world::combat_pulse::Host::spell_id(self, &spell)?),
            None => None,
        };
        let id = self.inner.npcs.rows.get(&npc.node()).map(|r| r.id);
        let magic = |spells: &[i32]| {
            style == Some(CombatStyle::Magic) && spell.is_some_and(|s| spells.contains(&s))
        };
        let weak = match id {
            Some(1351) => magic(&[1, 10, 24, 45]),
            Some(1352) => magic(&[4, 14, 27, 48]),
            Some(1353) => magic(&[8, 20, 38, 55]),
            Some(1354) => magic(&[6, 17, 33, 52]),
            Some(1355) => style == Some(CombatStyle::Range),
            Some(1356) => style == Some(CombatStyle::Melee),
            _ => false,
        };
        if weak {
            state.estimated_hit = state.maximum_hit;
        } else {
            state.neutralize_hits();
        }
        Ok(())
    }

    /// The fights' `finalizeDeath` for a player killer.
    fn hftd_boss_death(&mut self, npc: &P, killer: &P) -> Result<()> {
        let boss = self.content.horror_from_the_deep.bosses.remove(&npc.node());
        if !self.inner.is_player_node(killer.node()) {
            return Ok(());
        }
        let p = killer;
        let mother = match boss {
            Some(b) => b.mother,
            None => {
                let id = self.inner.npcs.rows.get(&npc.node()).map(|r| r.id);
                id.is_some_and(|id| MOTHER_FORMS.contains(&id))
            }
        };
        if mother {
            self.clear_hint_icon(p).map_err(bind)?;
            self.api_remove_attribute(&p.0, q::HFTD_COMBAT)?;
            self.hftd_tele(p, [2515, 4625, 1])?;
            use content::lumbridge::rune_mysteries::{QuestCall, quest_value};
            quest_value(self, &p.0, "HORROR_FROM_THE_DEEP", QuestCall::Finish)?;
            self.hftd_lock(p, 10)?;
            self.hftd_lock_interactions(p, 10)?;
            if self.api_free_slots(&p.0)? == 0 {
                self.api_set_attribute(&p.0, q::HFTD_NEEDS_CASKET, content::Attr::Bool(true))?;
            } else {
                self.api_add_item(&p.0, q::RUSTY_CASKET, 1, ApiContainer::Inventory)?;
            }
            self.hftd_queue(p, Script::MotherDead, 5, Strength::Weak)?;
        } else {
            self.hftd_lock(p, 2)?;
            self.api_set_attribute(&p.0, q::HFTD_BABY_DEAD, content::Attr::Bool(true))?;
            self.clear_hint_icon(p).map_err(bind)?;
            self.api_remove_attribute(&p.0, q::HFTD_COMBAT)?;
            self.hftd_queue(p, Script::BabyDead, 1, Strength::Soft)?;
        }
        self.inner.drain(p);
        Ok(())
    }

    /// A player left: its fight's NPC goes.
    pub fn horror_from_the_deep_logout(&mut self, node: usize) {
        let gone: Vec<P> = self
            .content
            .horror_from_the_deep
            .bosses
            .values()
            .filter(|b| b.target.node() == node)
            .map(|b| b.npc.clone())
            .collect();
        for npc in gone {
            self.content.horror_from_the_deep.bosses.remove(&npc.node());
            let _ = self.npc_clear(&npc.0);
        }
    }

    /// Whether the NPC is one of the fights'.
    pub fn is_horror_from_the_deep_boss(&self, node: usize) -> bool {
        self.content.horror_from_the_deep.bosses.contains_key(&node)
    }
}

/// `DagannothType`'s chat and message, by form.
const MOTHER_CHAT: [(&str, Option<&str>); 6] = [
    ("Tktktktktktkt", None),
    ("Krrrrrrk", Some("the dagannoth changes to blue...")),
    ("Sssssrrrkkkkk", Some("the dagannoth changes to red...")),
    ("Krrrrrrssssssss", Some("the dagannoth changes to brown...")),
    (
        "Krkrkrkrkrkrkrkr",
        Some("the dagannoth changes to green..."),
    ),
    ("Chkhkhkhkhk", Some("the dagannoth changes to orange...")),
];

/// The fights' `isAttackable` and `canSelectTarget`.
pub struct HftdClass;
impl nb::NpcClass<Live> for HftdClass {
    fn can_select_target(&self, h: &mut Live, npc: &P, target: &P) -> nb::Result<bool> {
        Ok(h.content
            .horror_from_the_deep
            .bosses
            .get(&npc.node())
            .is_some_and(|b| b.target.node() == target.node()))
    }
    fn is_attackable(
        &self,
        h: &mut Live,
        npc: &P,
        attacker: &P,
        _: Option<CombatStyle>,
        _: bool,
    ) -> nb::Result<bool> {
        h.hftd_boss_attackable(npc, attacker)
            .map_err(|e| nb::Error::Binding(format!("{e:?}")))
    }
}

/// The fights' deaths.
pub struct HftdBoss;
impl nb::Behaviour<Live> for HftdBoss {
    fn on_death_finished(&self, h: &mut Live, npc: &P, killer: &P) -> cs::Result<()> {
        h.hftd_boss_death(npc, killer).map_err(cerr)
    }
}

/// The behaviour for the fights' ids (the cutscene forms 1344-1346 and the
/// mother's 1348-1350 are only ever the cutscenes').
pub fn behaviour_for(id: i32) -> Option<Arc<dyn nb::Behaviour<Live>>> {
    (BABY_FORMS[3] == id || MOTHER_FORMS.contains(&id))
        .then(|| Arc::new(HftdBoss) as Arc<dyn nb::Behaviour<Live>>)
}

/// `DagannothCutscene` (false) or `DagannothBossCutscene` (true).
pub struct HftdCutscene(pub bool);
const END: u32 = 0;
impl cutscene::Script<Live> for HftdCutscene {
    fn setup(&self, host: &mut Live, c: &cutscene::Cutscene<Live>) -> act::Result<()> {
        let p = c.player().clone();
        let here = host
            .inner
            .state
            .node_location(p.node)
            .map_err(|e| act::Error::Binding(format!("{e:?}")))?
            .ok_or(act::Error::Null)?;
        cutscene::set_exit(c, &here);
        cutscene::add_npc(host, c, JOSSIK_CAVERN, 22, 25, Direction::NorthWest, 0)?;
        if self.0 {
            cutscene::add_npc(host, c, 1348, 13, 34, Direction::East, 0)
        } else {
            cutscene::add_npc(host, c, 1344, 15, 28, Direction::SouthEast, 0)
        }
    }
    fn run_stage(
        &self,
        host: &mut Live,
        c: &cutscene::Cutscene<Live>,
        stage: i32,
    ) -> act::Result<()> {
        let p = P(c.player().clone());
        if !host.inner.players.contains_key(&p.node()) {
            // A timed update after its player logged out (the "cutscene" logout
            // listener has ended the cutscene, whose end pulse clears its NPCs):
            // the original runs the stage on a Player object whose session is
            // closed, and its END starts a fight whose NPC poofClears at once;
            // nothing of it is observable.
            return Ok(());
        }
        let creature = cutscene::get_npc(c, if self.0 { 1348 } else { 1344 });
        let creature = || creature.clone().ok_or(act::Error::Null);
        let aerr = |e: Error| act::Error::Binding(format!("{e:?}"));
        let transform = |host: &mut Live, id: i32| -> act::Result<()> {
            // transformNpc(npc, id, 10): its restore is not submitted (see the module's notes).
            host.npc_transform(creature()?.node, id)
                .map_err(|e| act::Error::Binding(format!("{e:?}")))
        };
        let result = if !self.0 {
            match stage {
                0 => {
                    host.register_hint_icon(&p, &creature()?)
                        .map_err(|e| act::Error::Binding(format!("{e:?}")))?;
                    cutscene::move_camera(host, c, 25, 23, 500, 100)?;
                    cutscene::rotate_camera(host, c, 21, 26, 300, 100)?;
                    cutscene::timed_update(host, c, 1, -1)
                }
                1 => {
                    transform(host, 1345)?;
                    cutscene::timed_update(host, c, 1, -1)
                }
                2 => {
                    transform(host, 1346)?;
                    cutscene::timed_update(host, c, 2, -1)
                }
                3 => {
                    transform(host, 1347)?;
                    cutscene::timed_update(host, c, 2, -1)
                }
                4 => {
                    cutscene::move_entity(host, c, &creature()?, 19, 27)?;
                    cutscene::timed_update(host, c, 3, -1)
                }
                5 => cutscene::end_without_fade(host, c, Some(END)),
                _ => Ok(()),
            }
        } else {
            match stage {
                0 => {
                    host.register_hint_icon(&p, &creature()?)
                        .map_err(|e| act::Error::Binding(format!("{e:?}")))?;
                    cutscene::move_camera(host, c, 22, 42, 400, 100)?;
                    cutscene::rotate_camera(host, c, 5, 30, 300, 100)?;
                    cutscene::timed_update(host, c, 1, -1)
                }
                1 => {
                    cutscene::move_entity(host, c, &creature()?, 17, 37)?;
                    transform(host, 1349)?;
                    cutscene::timed_update(host, c, 1, -1)
                }
                2 => {
                    transform(host, 1350)?;
                    cutscene::timed_update(host, c, 2, -1)
                }
                3 => {
                    transform(host, 1351)?;
                    cutscene::timed_update(host, c, 2, -1)
                }
                4 => cutscene::end_without_fade(host, c, Some(END)),
                _ => Ok(()),
            }
        };
        let _ = aerr;
        host.inner.drain(&p);
        result
    }
    fn callback(&self, host: &mut Live, c: &cutscene::Cutscene<Live>, id: u32) -> act::Result<()> {
        if id != END {
            return Err(act::Error::Binding(format!(
                "{} lambda {id}",
                self.class_name()
            )));
        }
        let p = P(c.player().clone());
        cutscene::clear_npcs(host, c)?;
        if !host.inner.players.contains_key(&p.node()) {
            // The END pulse's stop() after its player logged out: the original
            // resets the camera and clears the hint icon of a Player object
            // whose session is closed (nothing is sent) and starts the fight,
            // whose NPC poofClears at its first tick (the target is not
            // active); none of it is observable, so nothing more runs here.
            return Ok(());
        }
        cutscene::reset_camera(host, c)?;
        host.clear_hint_icon(&p)
            .map_err(|e| act::Error::Binding(format!("{e:?}")))?;
        let result = host.start_fight(&p, self.0);
        host.inner.drain(&p);
        result.map_err(|e| act::Error::Binding(format!("{}: {e:?}", self.class_name())))
    }
    fn class_name(&self) -> &str {
        if self.0 {
            BOSS_CUTSCENE_CLASS
        } else {
            CUTSCENE_CLASS
        }
    }
}

/// `StrangeWallDialogue(items)`.
pub struct StrangeWallDialogue(pub i32);
impl StrangeWallDialogue {
    /// `getVarbitNameForId(id)`.
    fn varbit(&self) -> Option<i32> {
        if let Some((_, v)) = RUNES.iter().find(|(id, _)| *id == self.0) {
            return Some(*v);
        }
        if ARROWS.contains(&self.0) {
            Some(q::HFTD_WALL_ARROW)
        } else if SWORDS.contains(&self.0) {
            Some(q::HFTD_WALL_SWORD)
        } else {
            None
        }
    }
    /// `getItemCategory(id)`.
    fn category(&self) -> &'static str {
        if RUNES.iter().any(|(id, _)| *id == self.0) {
            "rune"
        } else if ARROWS.contains(&self.0) {
            "arrow"
        } else if SWORDS.contains(&self.0) {
            "sword"
        } else {
            "item"
        }
    }
    /// `handleItemAction()`.
    fn place(&self, host: &mut Live, this: &File<Live>) -> Result<()> {
        let p = P(this.player().ok_or(Error::Null)?);
        let varbit = self.varbit();
        let set = match varbit {
            Some(v) => host.hftd_varbit(&p, v)? == 1,
            None => true,
        };
        if set {
            this.end(host)?;
            host.hftd_msg(&p, "Nothing interesting happens.")?;
            return Ok(());
        }
        let varbit = varbit.ok_or(Error::Null)?;
        this.end(host)?;
        let item = dialogue_dsl::Host::new_item_amount(host, self.0, 1)?;
        if host.api_remove_item(&p.0, ItemArg::Item(&item), ApiContainer::Inventory)? {
            let name = host.hftd_item_name(self.0).to_lowercase();
            host.hftd_msg(
                &p,
                &format!("You place a {name} into the slot in the wall."),
            )?;
            host.hftd_set_varbit(&p, varbit, 1)?;
            let mut all = true;
            for v in [
                q::HFTD_WALL_ARROW,
                q::HFTD_WALL_SWORD,
                q::HFTD_WALL_AIR,
                q::HFTD_WALL_FIRE,
                q::HFTD_WALL_WATER,
                q::HFTD_WALL_EARTH,
            ] {
                if host.hftd_varbit(&p, v)? != 1 {
                    all = false;
                    break;
                }
            }
            if all {
                host.hftd_queue(&p, Script::WallMoved, 1, Strength::Soft)?;
            }
        }
        Ok(())
    }
}
impl FileBody<Live> for StrangeWallDialogue {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn class_name(&self) -> &str {
        "content.region.fremennik.lighthouse.quest.horror.handlers.StrangeWallDialogue"
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, button: i32) -> Result<()> {
        let Some(player) = this.player() else {
            return Ok(());
        };
        let p = P(player);
        match this.stage(host)? {
            0 => {
                host.hftd_player_says(
                    &p,
                    "I don't think I'll get that back if I put it in there.",
                    F::Neutral,
                )?;
                let stage = this.stage(host)?;
                this.set_stage(host, stage + 1)
            }
            1 => {
                let node = host.content_api_player(&p.0)?;
                host.with_content_api(|h| crate::world::content_api::ui::set_title(h, &node, 2))?;
                let title = format!("Really place the {} into the door?", self.category());
                // sendDialogueOptions: `player.dialogueInterpreter.sendOptions(title, *options)`.
                let options = crate::world::content::java_plugin::lines(&["Yes", "No"]);
                host.interpreter_of(&p)
                    .send_options(host, Some(d::text(&title)), &options)?;
                let stage = this.stage(host)?;
                this.set_stage(host, stage + 1)
            }
            2 => match button {
                1 => self.place(host, this),
                2 => this.end(host),
                _ => Ok(()),
            },
            _ => Ok(()),
        }
    }
}

/// `BookcaseDialogue`.
pub struct BookcaseDialogue;
impl Conversation<Live> for BookcaseDialogue {
    fn class_name(&self) -> &str {
        "BookcaseDialogue"
    }
    fn add_conversation(&self, host: &mut Live, c: &Dsl<'_, Live>) -> Result<()> {
        let skip = |goto: &str, option: &str| {
            Arc::new(DialogueOption::new(goto, option).skip_player(true))
        };
        c.line(
            host,
            &texts(&[
                "There are three books here that look important...",
                "What would you like to do?",
            ]),
            false,
        )?;
        c.options(
            host,
            &[
                skip("manual", "Take the Lighthouse Manual"),
                skip("diary", "Take the ancient Diary"),
                skip("journal", "Take Jossik's Journal"),
                skip("all", "Take all three books"),
            ],
            "Select an Option",
            false,
        )?;
        for (label, books) in [
            ("manual", &[MANUAL][..]),
            ("diary", &[DIARY][..]),
            ("journal", &[JOURNAL][..]),
            ("all", &[MANUAL, DIARY, JOURNAL][..]),
        ] {
            c.label(&[label]);
            c.exec(host, |host, p, _| {
                for id in books {
                    host.api_add_item_or_drop(p, *id, 1)?;
                }
                c.file().end(host)
            })?;
        }
        Ok(())
    }
}
