//! Witch's House in the live world (docs/witchs-house.md, "The live binding"):
//! `WitchsHousePlugin`'s scenery options and `WitchsHouseUseWithHandler`'s two
//! use handlers (the cheese on the mouse hole, the magnet on the mouse), the
//! ball's `BallInteraction` (PluginInteractionManager's ground item plugin),
//! the three NPC classes (`MouseNPC`, `WitchsExperimentNPC`, `NoraTHaggNPC`)
//! and the diary's read (`WitchesDiaryBook`), written over the live world's
//! services with the original's messages, ids, checks and their order. No
//! corpus checks them; the scenario `tests/live_quests/witchs_house.toml`
//! walks them. Named deviations:
//!
//! - WitchsHousePlugin's definition handlers (`option:<name>` on each
//!   scenery) and the use handlers are registered as listener-registry
//!   lambdas of the same ids and options; the plugin's item handler on the
//!   diary (2408 "read", which has no case and answers true) is never reached
//!   in the original either (WitchesDiaryBook's listener runs first) and is
//!   not registered.
//! - The pulses (the shapeshifter's transform, Nora's teleport) run as this
//!   module's world tasks after the world's pulses; Nora's own tick part runs
//!   once a tick after the NPCs' ticks (the original's `tick()` after
//!   `super.tick()`).
//! - NoraTHaggNPC's `newInstance` (`configure(); init()` at the class scan)
//!   is run on the world's first tick, not at start-up (the start-up records
//!   are the original's without the content's NPCs).
//! - ExperimentType END's `npc.transform(-1)` is not made (there is no NPC
//!   type -1): the shapeshifter is cleared in its place.
//! - The diary's page turns: BookInterface's component listener on 49 runs
//!   the diary's `display` only for a player whose last opened book is the
//!   diary (the stored callback); another book on 49 (the Book on Baxtorian)
//!   keeps its first page, as before.
use super::{P, host::Live};
use crate::player::attributes::AttributeValue;
use crate::world::{
    action_locks, books, combat_pulse as cp,
    content::{
        ApiContainer, Attr, ItemArg, Services,
        burthorpe::files as f,
        everyday::{get_attribute_bool, get_attribute_int},
        listener::ListenerHost,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        taverley::witchs_house as q,
    },
    dialogue::{self as d, Error, Result},
    dialogue_dsl,
    doors::{self, Location},
    interaction_listeners::{self as listeners, Function, FunctionKind},
};
use std::collections::BTreeMap;

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
type R<T> = std::result::Result<T, String>;

/// The scanned classes this module installs.
pub const PLUGIN_CLASS: &str =
    "content.region.asgarnia.taverley.quest.witchshouse.WitchsHousePlugin";
pub const BALL_CLASS: &str = "content.region.asgarnia.taverley.quest.witchshouse.BallInteraction";
pub const NORA_CLASS: &str = "content.region.asgarnia.taverley.quest.witchshouse.NoraTHaggNPC";
pub const DIARY_CLASS: &str = "content.region.asgarnia.taverley.quest.witchshouse.WitchesDiaryBook";
const QUEST: &str = q::WITCHS_HOUSE;

// Items.
const LEATHER_GLOVES: i32 = 1059;
const KEY: i32 = 2411;
const DOOR_KEY: i32 = 2409;
const MAGNET: i32 = 2410;
const BALL: i32 = q::BALL;
const CHEESE: i32 = 1985;
const DIARY: i32 = 2408;
/// The boxes' finds, in the loop's order: the needle, the gloves, the boots,
/// the cabbage, the thread.
const BOX_ITEMS: [(i32, &str); 5] = [
    (
        1733,
        "You find a sewing needle in the bottom of one of the boxes!",
    ),
    (
        1059,
        "You find a pair of leather gloves in the bottom of one of the boxes!",
    ),
    (
        1061,
        "You find a pair of leather boots in the bottom of one of the boxes!",
    ),
    (
        1965,
        "You find an old cabbage in the bottom of one of the boxes!",
    ),
    (
        1734,
        "You find some sewing thread in the bottom of one of the boxes!",
    ),
];
// NPCs.
pub const MOUSE: i32 = 901;
pub const NORA: i32 = 896;
pub const EXPERIMENT_FORMS: [i32; 4] = [897, 898, 899, 900];
/// The mouse hole (15518, a child of the multiloc 2870).
const MOUSE_HOLE: i32 = 15518;
/// `newInstance`'s definition puts, in order.
const PUTS: [(i32, &str); 13] = [
    (2867, "look-under"),
    (2861, "open"),
    (2865, "open"),
    (2866, "open"),
    (2862, "open"),
    (24724, "wind-up"),
    (24673, "walk-down"),
    (24672, "walk-up"),
    (24721, "play"),
    (24692, "search"),
    (2869, "search"),
    (2863, "open"),
    (2864, "check"),
];
// Attributes.
const READ_BOOK: &str = "readWitchsBook";
const MAGNET_ATTACHED: &str = "attached_magnet";
const MOUSE_OUT: &str = "mouse_out";
const KILLED: &str = "witchs_house:experiment_killed";
const SPAWNED: &str = "witchs-experiment:npc_spawned";
const EXPERIMENT_ID: &str = "witchs_house:experiment_id";
/// `MapDistance.RENDERING` (`getLocalPlayers(location)`).
const RENDERING: i32 = 15;
/// Nora's sectors (`canTeleport`).
const SECTORS: [i32; 8] = [2904, 2907, 2910, 2914, 2918, 2922, 2926, 2928];
/// The diary's title and pages (`WitchesDiaryBook.CONTENTS`): the lines and
/// their children, by page set.
const DIARY_TITLE: &str = "Witches' Diary";
type DiaryPage = &'static [(&'static str, i32)];
const DIARY_PAGES: [[DiaryPage; 2]; 4] = [
    [
        &[
            ("<col=ff0000>2nd of Pentember", 55),
            ("Experiment is growing", 56),
            ("larger daily. Making", 57),
            ("excellent progress now. I", 58),
            ("am currently feeding it", 59),
            ("on a mixture of fungus,", 60),
            ("tar and clay.", 61),
            ("It seems to like this", 62),
            ("combination a lot!", 63),
        ],
        &[
            ("<col=ff0000>3rd of Pentember", 66),
            ("Experiment still going", 67),
            ("extremely well. Moved it", 68),
            ("to the wooden garden", 69),
            ("shed; it does too much", 70),
            ("damage in the house! it", 71),
            ("is getting very strong", 72),
            ("now, but unfortunately is", 73),
            ("not too intelligent yet. It", 74),
            ("has a really mean stare", 75),
            ("too!", 76),
        ],
    ],
    [
        &[
            ("<col=ff0000>4th of Pentember", 55),
            ("Sausages for dinner", 56),
            ("tonight! Lovely!", 57),
            ("<col=ff0000>5th of Pentember", 59),
            ("A guy called Professor", 60),
            ("Oddenstein installed a", 61),
            ("new security system for", 62),
            ("me in the basement. He", 63),
            ("seems to have a lot of", 64),
            ("good security ideas.", 65),
        ],
        &[
            ("<col=ff0000>6th of Pentember", 66),
            ("Don't want people getting", 67),
            ("into back garden to see", 68),
            ("the experiment. Professor", 69),
            ("Oddenstein is fitting me a", 70),
            ("new security system,", 71),
            ("after his successful", 72),
            ("installation in the cellar.", 73),
        ],
    ],
    [
        &[
            ("<col=ff0000>7th of Pentember", 55),
            ("That pesky kid keeps", 56),
            ("kicking his ball into my", 57),
            ("garden. I swear, if he", 58),
            ("does it AGAIN, I'm going", 59),
            ("to lock his ball away in", 60),
            ("the shed.", 61),
            ("<col=ff0000>8th of Pentember.", 63),
            ("The security system is", 64),
            ("done. By Zamorak! Wow,", 65),
        ],
        &[
            ("is it contrived! Now, to", 66),
            ("open my own back door,", 67),
            ("I lure a mouse out of a", 68),
            ("hole in the back porch, I", 69),
            ("fit a magic curved piece", 70),
            ("of metal to the harness", 71),
            ("on its back, the mouse", 72),
            ("goes back in the hole, and", 73),
            ("the door unlocks! The", 74),
            ("prof tells me that this is", 75),
            ("cutting edge technology!", 76),
        ],
    ],
    [
        &[
            ("As an added precaution I", 55),
            ("have hidden the key to", 56),
            ("the shed in a secret", 57),
            ("compartment of the", 58),
            ("fountain in the garden.", 59),
            ("No one will ever look", 60),
            ("there.", 61),
            ("<col=ff0000>9th of Pentember", 63),
            ("Still can't think of a good", 64),
            ("name of 'The", 65),
        ],
        &[
            ("Experiment'. Leaning", 66),
            ("Towards 'fritz'... Although", 67),
            ("am considering Lucy as", 68),
            ("it reminds me of my", 69),
            ("Mother!", 70),
        ],
    ],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WhLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for WhLambda {}

/// The handlers this module registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    /// WitchsHousePlugin.handle on a scenery.
    Scenery,
    /// WitchesDiaryBook's `on(DIARY_2408, ITEM, "read")`.
    ReadDiary,
    /// WitchsHouseUseWithHandler: the cheese on the hole.
    Cheese,
    /// Its anonymous handler: the magnet on the mouse.
    Magnet,
}

/// The diary's display callback (BookInterface's stored `::display`).
pub struct DiaryCallback;
impl crate::player::attributes::AttributeObject for DiaryCallback {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn java_string(&self) -> String {
        "content.region.asgarnia.taverley.quest.witchshouse.WitchesDiaryBook$defineListeners$1$1"
            .into()
    }
    fn function_arity(&self) -> Option<u8> {
        Some(3)
    }
}

/// BookInterface's component listener on 49 (the page turns of the diary
/// and of the Shield of Arrav book, super::shield_of_arrav: the stored
/// callback's display).
pub struct DiaryBookPlugin;
impl crate::world::component_objects::NativeObject for DiaryBookPlugin {}

/// A submitted pulse of this module.
#[derive(Clone)]
enum Task {
    /// ExperimentType.transform's `Pulse(1, npc, player)`: the next form's
    /// index (4 is END).
    Transform { npc: P, player: P, next: usize },
    /// NoraTHaggNPC.sendTeleport's `Pulse(1)`: its delay counter.
    Teleport { nora: P, player: P, delay: i32 },
}

/// A mouse: its player and `endTime`.
#[derive(Clone)]
struct Mouse {
    player: P,
    end: i32,
}

/// A shapeshifter: its player and its type (an index of the forms).
#[derive(Clone)]
struct Experiment {
    player: P,
    form: usize,
}

/// This binding's state in the live world.
#[derive(Default)]
pub struct WitchsHouseWorld {
    installed: bool,
    nora_due: bool,
    nora: Option<P>,
    /// NoraTHaggNPC's `walkdir`.
    walkdir: bool,
    mice: BTreeMap<usize, Mouse>,
    /// Each player's last cleared mouse, held: the original's cleared NPC
    /// object lives on while its player still refers to it (the face and
    /// interaction of the magnet's use), where reclaiming it would leave
    /// the player's next walk a dangling node. Dropped at the next mouse
    /// and at logout.
    cleared_mice: BTreeMap<usize, P>,
    experiments: BTreeMap<usize, Experiment>,
    tasks: Vec<(i32, Task)>,
}

/// What BallInteraction's `handleBall` does, decided when the packet asked
/// the plugin (its answer), run with the whole world right after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BallBranch {
    /// Killed, the ball held: "You already have the ball."
    Held,
    /// Killed, no ball: unhandled (the pickup follows).
    Unhandled,
    /// The experiment is out: "Finish fighting the experiment first!"
    Fighting,
    /// The experiment spawned.
    Spawn,
}

/// BallInteraction.handle(player, item, option) as the packet asks it (the
/// plugin's answer): `handled` is the plugin's one shared field (the
/// fighting branch answers it unchanged).
pub fn ball_answer(handled: &mut bool, killed: bool, held: bool, spawned: bool) -> BallBranch {
    if killed {
        *handled = held;
        if held {
            BallBranch::Held
        } else {
            BallBranch::Unhandled
        }
    } else if spawned {
        BallBranch::Fighting
    } else {
        *handled = true;
        BallBranch::Spawn
    }
}

impl Live {
    /// The scanned classes' registrations.
    pub fn install_witchs_house(&mut self) -> R<()> {
        let initializable = crate::startup::scan::section("scan.initializable");
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let opts = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        let f = |kind: FunctionKind, l: Lambda| Function::new(kind, PLUGIN_CLASS, WhLambda(l));
        let s = |e: listeners::Error| format!("{e:?}");
        if initializable.contains(&PLUGIN_CLASS) {
            let scenery = listeners::Kind::Scenery.ordinal();
            for (id, option) in PUTS {
                registry
                    .add_ids(
                        &casing,
                        &[id],
                        scenery,
                        &opts(&[option]),
                        f(FunctionKind::On, Lambda::Scenery),
                    )
                    .map_err(s)?;
            }
            registry
                .add_use_ids(
                    scenery,
                    CHEESE,
                    &[MOUSE_HOLE],
                    f(FunctionKind::UseWith, Lambda::Cheese),
                )
                .map_err(s)?;
            registry
                .add_use_ids(
                    listeners::Kind::Npc.ordinal(),
                    MAGNET,
                    &[MOUSE],
                    f(FunctionKind::UseWith, Lambda::Magnet),
                )
                .map_err(s)?;
            self.content.witchs_house.installed = true;
        }
        if interfaces.contains(&DIARY_CLASS) {
            registry
                .add_ids(
                    &casing,
                    &[DIARY],
                    listeners::Kind::Item.ordinal(),
                    &opts(&["read"]),
                    Function::new(FunctionKind::On, DIARY_CLASS, WhLambda(Lambda::ReadDiary)),
                )
                .map_err(s)?;
            self.inner
                .registry
                .for_id(books::FANCY_BOOK_3_49)
                .write()
                .plugin = Some(crate::world::component_objects::Plugin::new(
                DiaryBookPlugin,
            ));
        }
        if initializable.contains(&BALL_CLASS) {
            self.walk.witchs_ball = Some(false);
        }
        self.content.witchs_house.nora_due = initializable.contains(&NORA_CLASS);
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn witchs_house_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Witch's House: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = match lambda {
            Lambda::Scenery => match node {
                super::items::Node::Scenery(o) => self.wh_scenery(&p, o),
                _ => Err(Error::Null),
            },
            Lambda::ReadDiary => self.wh_read_diary(&p),
            _ => Err(Error::Binding(format!("{lambda:?} is not an `on` lambda"))),
        };
        self.inner.drain(&p);
        result.map_err(|e| format!("Witch's House {lambda:?}: {e:?}"))
    }

    /// An `onUseWith` lambda `(player, used, with)`.
    pub fn witchs_house_use(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        with: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Witch's House: a use by a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = match lambda {
            Lambda::Cheese => self.wh_cheese(&p),
            Lambda::Magnet => match with {
                super::items::Node::Npc(n) => self.wh_magnet(&p, &P(n.clone())),
                _ => Err(Error::Null),
            },
            _ => Err(Error::Binding(format!(
                "{lambda:?} is not a use-with lambda"
            ))),
        };
        self.inner.drain(&p);
        result.map_err(|e| format!("Witch's House {lambda:?}: {e:?}"))
    }

    /// WitchsHousePlugin.handle(player, node, option) of a scenery.
    fn wh_scenery(&mut self, p: &P, object: &doors::Handle) -> Result<bool> {
        let id = object.read().id;
        // getQuest(WITCHS_HOUSE), then the two attributes, as the original
        // reads them before its switch.
        self.wh_quest(p, QuestCall::Get)?;
        let read_book = get_attribute_bool(self, &p.0, READ_BOOK, false)?;
        let magnet_attached = get_attribute_bool(self, &p.0, MAGNET_ATTACHED, false)?;
        match id {
            24692 => {
                for (item, message) in BOX_ITEMS {
                    if !self.api_in_inventory(&p.0, item, 1)? {
                        self.wh_add(p, item)?;
                        self.wh_msg(p, message)?;
                        return Ok(true);
                    }
                }
                self.wh_msg(p, "You find nothing interesting in the boxes.")?;
            }
            2869 => {
                if self.wh_add_if_missing(p, MAGNET)? {
                    f::send_dialogue(self, &p.0, "You find a magnet in the cupboard.")?;
                } else {
                    self.wh_msg(p, "You search the cupboard but find nothing interesting.")?;
                }
            }
            2867 => {
                if self.wh_add_if_missing(p, DOOR_KEY)? {
                    f::send_dialogue(self, &p.0, "You find a key hidden under the flower pot.")?;
                } else {
                    self.wh_msg(p, "You search under the flower pot and find nothing.")?;
                }
            }
            2861 => {
                if self.wh_quest(p, QuestCall::IsCompleted)? != 0 {
                    self.wh_msg(
                        p,
                        "The lock has seemed to changed since the last time you visited.",
                    )?;
                    return Ok(true);
                }
                if self.api_in_inventory(&p.0, DOOR_KEY, 1)? || self.wh_location(p)?[0] >= 2901 {
                    ListenerHost::handle_autowalk_door(self, &p.0, Some(object))?;
                } else {
                    self.wh_msg(p, "The door is locked.")?;
                }
            }
            2862 => {
                if magnet_attached || self.wh_location(p)?[1] < 3466 {
                    ListenerHost::handle_autowalk_door(self, &p.0, Some(object))?;
                    self.api_remove_attribute(&p.0, MAGNET_ATTACHED)?;
                } else {
                    f::send_dialogue(
                        self,
                        &p.0,
                        "Strange... I can't see any kind of lock or handle to open this door.",
                    )?;
                }
            }
            2865 | 2866 => {
                if self.api_in_equipment(&p.0, LEATHER_GLOVES, 1)? {
                    ListenerHost::handle_autowalk_door(self, &p.0, Some(object))?;
                } else {
                    // RandomFunction.random(2, 3): 2 + RANDOM.nextInt(1).
                    let hit = 2 + self
                        .inner
                        .generators
                        .shared_next_int(1)
                        .ok_or(Error::Index)?;
                    cp::impact::manual_hit(self, p, Some(p), hit, Some(cp::HitsplatType::Normal))
                        .map_err(bind)?;
                    f::send_dialogue(
                        self,
                        &p.0,
                        "As your bare hands touch the gate you feel a shock.",
                    )?;
                }
            }
            24721 => {
                self.wh_msg(
                    p,
                    "You decide to not attract the attention of the witch by playing the piano.",
                )?;
            }
            2863 => {
                if self.wh_location(p)?[0] >= 2934 {
                    ListenerHost::handle_autowalk_door(self, &p.0, Some(object))?;
                    return Ok(true);
                }
                if self.api_in_inventory(&p.0, KEY, 1)? {
                    ListenerHost::handle_autowalk_door(self, &p.0, Some(object))?;
                } else {
                    self.wh_msg(p, "The door is locked.")?;
                }
            }
            2864 => {
                let text = if read_book { "true" } else { "false" };
                dialogue_dsl::Host::debug(self, &p.0, d::text(text))?;
                if read_book && self.wh_add_if_missing(p, KEY)? {
                    let lines = dialogue_dsl::lines(&dialogue_dsl::texts(&[
                        "You search for the secret compartment mentioned in the diary.",
                        "Inside it you find a small key. You take the key.",
                    ]));
                    let interpreter = d::Host::interpreter(self, &p.0)?.ok_or(Error::Null)?;
                    interpreter.send_dialogue(self, Some(&lines))?;
                } else {
                    self.wh_msg(p, "You search the fountain but find nothing.")?;
                }
            }
            24724 => self.wh_msg(p, "The gramophone doesn't have a record on it.")?,
            24672 => self.wh_tele(p, [2906, 3472, 1])?,
            24673 => self.wh_tele(p, [2906, 3468, 0])?,
            _ => {}
        }
        Ok(true)
    }

    /// WitchsHouseUseWithHandler.handle: the cheese on the hole.
    fn wh_cheese(&mut self, p: &P) -> Result<bool> {
        if self.wh_attribute_set(p, MOUSE_OUT) {
            f::send_dialogue(self, &p.0, "You can't do this right now.")?;
        }
        if !self.wh_attribute_set(p, MOUSE_OUT) {
            if self.api_remove_item(&p.0, ItemArg::Id(CHEESE), ApiContainer::Inventory)? {
                f::send_dialogue(self, &p.0, "A mouse runs out of the hole.")?;
            }
            // The original's `if` has no braces: the mouse comes either way.
            let mouse = P(self
                .npc_construct_transient(MOUSE, Some(Location::new(2903, 3466, 0)), None)
                .map_err(bind)?);
            // MouseNPC's constructor: endTime = ticks + (int) (4 / 0.6).
            let end = self.inner.ticks + 6;
            self.content.witchs_house.mice.insert(
                mouse.node(),
                Mouse {
                    player: p.clone(),
                    end,
                },
            );
            self.inner.set_attribute(
                mouse.node(),
                "npc:no-respawn",
                super::combat::Attr::Bool(true),
            );
            if let Some(row) = self.inner.npcs.rows.get(&mouse.node()) {
                row.brain.fields.write().walks = false;
            }
            self.npc_init(mouse.node()).map_err(bind)?;
            self.npc_face_location(mouse.node(), Some(Location::new(2903, 3465, 0)))
                .map_err(bind)?;
            self.api_set_attribute(&p.0, MOUSE_OUT, Attr::Bool(true))?;
        }
        Ok(true)
    }

    /// The magnet on the mouse.
    fn wh_magnet(&mut self, p: &P, npc: &P) -> Result<bool> {
        let id = self.inner.npcs.rows.get(&npc.node()).map(|r| r.id);
        if id == Some(MOUSE) && self.wh_attribute_set(p, MOUSE_OUT) {
            f::send_dialogue(self, &p.0, "You attach a magnet to the mouse's harness.")?;
            self.api_remove_attribute(&p.0, MOUSE_OUT)?;
            if self.api_remove_item(&p.0, ItemArg::Id(MAGNET), ApiContainer::Inventory)? {
                self.api_set_attribute(&p.0, MAGNET_ATTACHED, Attr::Bool(true))?;
            }
        }
        Ok(true)
    }

    /// BallInteraction.handle's side of a take the plugin answered: its
    /// debug lines, the walk to the tile south of the ball and handleBall's
    /// effects.
    pub fn witchs_house_ball(
        &mut self,
        player: &d::NodeHandle,
        item: &crate::world::ground_item::Handle,
        branch: BallBranch,
    ) -> R<()> {
        let p = P(player.clone());
        let result = self.wh_ball(&p, item, branch);
        self.inner.drain(&p);
        result.map_err(|e| format!("BallInteraction: {e:?}"))
    }
    fn wh_ball(
        &mut self,
        p: &P,
        item: &crate::world::ground_item::Handle,
        branch: BallBranch,
    ) -> Result<()> {
        let debug =
            |live: &mut Live, text: &str| dialogue_dsl::Host::debug(live, &p.0, d::text(text));
        debug(self, "Trying to handle ball...")?;
        debug(self, "Take option used...")?;
        // MovementPulse(player, item.getLocation().transform(0, -1, 0)),
        // STANDARD: its pulse() answers true on arrival. An unhandled take
        // is followed by the pickup's own walk, which replaces it.
        if branch != BallBranch::Unhandled {
            let at = item
                .read()
                .location
                .clone()
                .ok_or(Error::Null)?
                .coordinates();
            let to = Location::new(at[0], at[1] - 1, at[2]);
            let node = p.node();
            self.with_walk(|world| {
                let path = world.find_path(node, to, crate::world::movement::SMART, true)?;
                world.walk_path(node, path)
            })
            .map_err(bind)?;
        }
        match branch {
            BallBranch::Held => {
                self.wh_msg(p, "You already have the ball.")?;
                debug(self, "Handled in branch 1")?;
            }
            BallBranch::Unhandled => debug(self, "Unhandled.")?,
            BallBranch::Fighting => self.wh_msg(p, "Finish fighting the experiment first!")?,
            BallBranch::Spawn => {
                debug(self, "Handled in branch 2.")?;
                // The original's loop sets skills 0 to 4 (its indices, not
                // the array's skills): attack, defence, strength, hitpoints,
                // ranged.
                for skill in 0..5 {
                    self.with_skills(p, |skills, ctx| -> crate::player::skills::Result<()> {
                        let level = skills.level(skill, false, ctx)?;
                        let lowered = if level > 5 { level - 5 } else { 1 };
                        skills.set_level(skill, lowered, ctx)
                    })
                    .map_err(bind)?
                    .map_err(bind)?;
                }
                self.wh_msg(
                    p,
                    "<col=ff0000>The experiment glares at you, and you feel yourself weaken.</col>",
                )?;
                let id = get_attribute_int(self, &p.0, EXPERIMENT_ID, EXPERIMENT_FORMS[0])?;
                self.wh_spawn_experiment(p, id)?;
                self.api_set_attribute(&p.0, SPAWNED, Attr::Bool(true))?;
            }
        }
        Ok(())
    }

    /// `new WitchsExperimentNPC(id, Location(2936, 3463, 0), player).init()`.
    fn wh_spawn_experiment(&mut self, p: &P, id: i32) -> Result<()> {
        // ExperimentType.forId(id): a saved id of a form (END's -1 never
        // saved: the original saves the killed form's id).
        let form = EXPERIMENT_FORMS
            .iter()
            .position(|f| *f == id)
            .ok_or(Error::Binding(format!("no ExperimentType of id {id}")))?;
        let npc = P(self
            .npc_construct_transient(id, Some(Location::new(2936, 3463, 0)), None)
            .map_err(bind)?);
        self.inner.set_attribute(
            npc.node(),
            "npc:no-respawn",
            super::combat::Attr::Bool(true),
        );
        self.content.witchs_house.experiments.insert(
            npc.node(),
            Experiment {
                player: p.clone(),
                form,
            },
        );
        if let Some(row) = self.inner.npcs.rows.get(&npc.node()) {
            row.brain.fields.write().walks = true;
        }
        self.npc_init(npc.node()).map_err(bind)
    }

    /// Whether the NPC is one of this module's (a mouse or a shapeshifter).
    pub fn is_witchs_house_npc(&self, node: usize) -> bool {
        self.content.witchs_house.experiments.contains_key(&node)
            || self.content.witchs_house.mice.contains_key(&node)
    }

    /// The NPCs' `handleTickActions` own parts: the mouse's and the
    /// shapeshifter's.
    pub fn witchs_house_npc_tick(&mut self, npc: &P) -> Result<()> {
        let node = npc.node();
        if let Some(mouse) = self.content.witchs_house.mice.get(&node).cloned() {
            let here = self.inner.players.contains_key(&mouse.player.node());
            // MouseNPC.clear leaves the original's cleared NPC readable (its
            // location stays); here it is gone, and a second clear does
            // nothing, so the tick ends at the first.
            if here && !self.wh_attribute_set(&mouse.player, MOUSE_OUT) {
                return self.wh_clear_mouse(npc);
            }
            if self.inner.ticks > mouse.end {
                return self.wh_clear_mouse(npc);
            }
            let far = here && {
                let a = self.wh_location(&mouse.player)?;
                let b = self.wh_location(npc)?;
                let (dx, dy) = (f64::from(a[0] - b[0]), f64::from(a[1] - b[1]));
                (dx * dx + dy * dy).sqrt() > 8.0
            };
            if !here || far {
                self.wh_clear_mouse(npc)?;
            }
            return Ok(());
        }
        let Some(experiment) = self.content.witchs_house.experiments.get(&node).cloned() else {
            return Ok(());
        };
        let p = experiment.player;
        let here = self.inner.players.contains_key(&p.node());
        let local = here && {
            let at = self.wh_location(npc)?;
            let players = crate::world::npc_behaviour::Host::local_players(
                self,
                Location::new(at[0], at[1], at[2]),
                RENDERING,
            )
            .map_err(bind)?;
            players.iter().any(|l| l.node() == p.node())
        };
        if !local {
            if here {
                self.api_remove_attribute(&p.0, SPAWNED)?;
                self.inner.drain(&p);
            }
            self.content.witchs_house.experiments.remove(&node);
            self.npc_clear(&npc.0).map_err(bind)?;
            return Ok(());
        }
        if !self.inner.combat_is_attacking(node) {
            self.combat_attack(npc, &p).map_err(bind)?;
        }
        Ok(())
    }

    /// MouseNPC.clear: the NPC's, then `mouse_out` removed (a player still
    /// in the world).
    fn wh_clear_mouse(&mut self, npc: &P) -> Result<()> {
        let Some(mouse) = self.content.witchs_house.mice.remove(&npc.node()) else {
            return Ok(());
        };
        self.content
            .witchs_house
            .cleared_mice
            .insert(mouse.player.node(), npc.clone());
        self.npc_clear(&npc.0).map_err(bind)?;
        if self.inner.players.contains_key(&mouse.player.node()) {
            self.api_remove_attribute(&mouse.player.0, MOUSE_OUT)?;
            self.inner.drain(&mouse.player);
        }
        Ok(())
    }

    /// WitchsExperimentNPC.startDeath(killer): its player's kill transforms
    /// it; another's is the NPC's own death.
    pub fn witchs_house_start_death(
        &mut self,
        npc: &P,
        killer: Option<&P>,
    ) -> Option<crate::world::combat_swing::Result<()>> {
        let experiment = self
            .content
            .witchs_house
            .experiments
            .get(&npc.node())
            .cloned()?;
        if killer.is_none_or(|k| k.node() != experiment.player.node()) {
            return Some(super::combat::death::start_death_base(self, npc, killer));
        }
        let p = experiment.player;
        let result = self.wh_transform(npc, &p, experiment.form);
        if self.inner.players.contains_key(&p.node()) {
            self.inner.drain(&p);
        }
        Some(result.map_err(|e| {
            crate::world::combat_swing::Error::Binding(format!(
                "WitchsExperimentNPC.startDeath: {e:?}"
            ))
        }))
    }

    /// `ExperimentType.transform(npc, player)`.
    fn wh_transform(&mut self, npc: &P, p: &P, form: usize) -> Result<()> {
        let state = &mut self.inner.state;
        let locks = state.locks(&npc.0).map_err(bind)?;
        locks
            .lock_forever(state, &mut action_locks::Clock)
            .map_err(bind)?;
        cp::Host::pulse_manager_clear(self, npc).map_err(bind)?;
        let node = npc.node();
        self.with_walk(|world| {
            crate::world::movement::Context::walk_reset(world, None, node, None)
        })
        .map_err(bind)?;
        self.api_set_attribute(
            &p.0,
            &format!("/save:{EXPERIMENT_ID}"),
            Attr::Int(EXPERIMENT_FORMS[form]),
        )?;
        let due = self.inner.ticks + 1;
        self.content.witchs_house.tasks.push((
            due,
            Task::Transform {
                npc: npc.clone(),
                player: p.clone(),
                next: form + 1,
            },
        ));
        Ok(())
    }

    /// WitchsExperimentNPC's `isAttackable` and `canSelectTarget`: its
    /// player alone.
    pub fn witchs_house_target(&self, npc: &P, entity: &P) -> bool {
        self.content
            .witchs_house
            .experiments
            .get(&npc.node())
            .is_some_and(|e| e.player.node() == entity.node())
    }

    /// The tasks due this tick, then NoraTHaggNPC (made on the first tick;
    /// its own tick part after the NPCs').
    pub fn witchs_house_tick(&mut self) {
        if std::mem::take(&mut self.content.witchs_house.nora_due)
            && let Err(e) = self.wh_spawn_nora()
        {
            self.inner
                .log_line(format!("NoraTHaggNPC.newInstance failed: {e:?}"));
        }
        let now = self.inner.ticks;
        let tasks = std::mem::take(&mut self.content.witchs_house.tasks);
        for (at, task) in tasks {
            if at > now {
                self.content.witchs_house.tasks.push((at, task));
                continue;
            }
            if let Err(e) = self.wh_task(task) {
                self.inner
                    .log_line(format!("Witch's House pulse failed: {e:?}"));
            }
        }
        if let Some(nora) = self.content.witchs_house.nora.clone()
            && self.inner.node_active(nora.node())
            && let Err(e) = self.wh_nora_tick(&nora)
        {
            self.inner
                .log_line(format!("NoraTHaggNPC.tick failed: {e:?}"));
        }
    }

    fn wh_task(&mut self, task: Task) -> Result<()> {
        match task {
            Task::Transform { npc, player, next } => {
                // Pulse(1, npc, player): stopped once either is inactive.
                if !self.inner.node_active(npc.node())
                    || !self.inner.players.contains_key(&player.node())
                {
                    return Ok(());
                }
                let node = npc.node();
                self.inner.state.locks(&npc.0).map_err(bind)?.unlock();
                self.npc_animator_reset(node).map_err(bind)?;
                cp::Host::full_restore(self, &npc).map_err(bind)?;
                if next >= EXPERIMENT_FORMS.len() {
                    // END: transform(-1) is not made (see the module's notes).
                    cp::impact::set_disabled_ticks(self, &npc, 1).map_err(bind)?;
                    self.api_set_attribute(&player.0, KILLED, Attr::Bool(true))?;
                    self.content.witchs_house.experiments.remove(&node);
                    self.npc_clear(&npc.0).map_err(bind)?;
                    self.inner.drain(&player);
                    return Ok(());
                }
                if let Some(e) = self.content.witchs_house.experiments.get_mut(&node) {
                    e.form = next;
                }
                self.npc_transform(node, EXPERIMENT_FORMS[next])
                    .map_err(bind)?;
                cp::impact::set_disabled_ticks(self, &npc, 1).map_err(bind)?;
                self.combat_attack(&npc, &player).map_err(bind)?;
                let [first, second] = match next {
                    1 => [
                        "The shapeshifter's body begins to deform!",
                        "The shapeshifter turns into a spider!",
                    ],
                    2 => [
                        "The shapeshifter's body begins to twist!",
                        "The shapeshifter turns into a bear!",
                    ],
                    _ => [
                        "The shapeshifter's body pulses!",
                        "The shapeshifter turns into a wolf!",
                    ],
                };
                self.wh_msg(&player, first)?;
                self.wh_msg(&player, second)?;
                self.inner.state.locks(&player.0).map_err(bind)?.unlock();
                self.inner.drain(&player);
                Ok(())
            }
            Task::Teleport {
                nora,
                player,
                delay,
            } => {
                let here = self.inner.players.contains_key(&player.node());
                let nora_here = self.inner.node_active(nora.node());
                match delay {
                    0 if here => {
                        if nora_here {
                            cp::Host::face(self, &nora, Some(&player)).map_err(bind)?;
                        }
                        for id in [BALL, KEY, DOOR_KEY] {
                            self.api_remove_item(
                                &player.0,
                                ItemArg::Id(id),
                                ApiContainer::Inventory,
                            )?;
                        }
                        if nora_here {
                            self.npc_chat(nora.node(), "Stop! Thief!".into())
                                .map_err(bind)?;
                        }
                        self.wh_msg(&player, "You've been spotted by the witch.")?;
                        crate::world::combat_swing::Host::graphics(
                            self,
                            &player,
                            crate::world::combat_swing::Graphics {
                                id: 110,
                                height: 100,
                                delay: 0,
                            },
                        )
                        .map_err(bind)?;
                        self.wh_minimap(&player, 2)?;
                    }
                    2 if nora_here => {
                        self.npc_chat(nora.node(), "Klarata... Seppteno... Valkan!".into())
                            .map_err(bind)?;
                        cp::Host::face(self, &nora, None).map_err(bind)?;
                    }
                    4 => {
                        if here {
                            self.wh_tele(&player, [2900, 3473, 0])?;
                            self.wh_minimap(&player, 0)?;
                        }
                        if nora_here {
                            cp::Host::face(self, &nora, None).map_err(bind)?;
                        }
                        if here {
                            self.inner.state.locks(&player.0).map_err(bind)?.unlock();
                            self.inner.drain(&player);
                        }
                        return Ok(());
                    }
                    _ => {}
                }
                if here {
                    self.inner.drain(&player);
                }
                let due = self.inner.ticks + 1;
                self.content.witchs_house.tasks.push((
                    due,
                    Task::Teleport {
                        nora,
                        player,
                        delay: delay + 1,
                    },
                ));
                Ok(())
            }
        }
    }

    /// NoraTHaggNPC.newInstance: `configure()` (walks off, path-bound) and
    /// `init()` at her spawn.
    fn wh_spawn_nora(&mut self) -> Result<()> {
        let nora = P(self
            .npc_construct_transient(NORA, Some(Location::new(2904, 3463, 0)), None)
            .map_err(bind)?);
        if let Some(row) = self.inner.npcs.rows.get(&nora.node()) {
            let mut fields = row.brain.fields.write();
            fields.walks = false;
            fields.path_bound = true;
        }
        self.npc_init(nora.node()).map_err(bind)?;
        self.content.witchs_house.nora = Some(nora);
        Ok(())
    }

    /// NoraTHaggNPC.tick's own part: the players she spots, then her step
    /// along the garden.
    fn wh_nora_tick(&mut self, nora: &P) -> Result<()> {
        let at = self.wh_location(nora)?;
        let players = crate::world::npc_behaviour::Host::local_players(
            self,
            Location::new(at[0], at[1], at[2]),
            RENDERING,
        )
        .map_err(bind)?;
        if at[0] == 2930 {
            self.content.witchs_house.walkdir = false;
        } else if at[0] == 2904 {
            self.content.witchs_house.walkdir = true;
        }
        for p in players {
            if !self.inner.players.contains_key(&p.node()) || !self.inner.node_active(p.node()) {
                continue;
            }
            let state = &mut self.inner.state;
            let locks = state.locks(&p.0).map_err(bind)?;
            let locked = locks
                .is_kind_locked(
                    action_locks::Kind::Interaction,
                    state,
                    &mut action_locks::Clock,
                )
                .map_err(bind)?;
            if locked
                || crate::world::npc_death::is_dead(self, &p.0).map_err(bind)?
                || !self.wh_can_teleport(nora, &p, at[0])?
                || !cp::handler::is_projectile_clipped(self, nora, Some(&p), false).map_err(bind)?
            {
                continue;
            }
            self.entity_visualize(
                nora,
                Some(crate::world::animation::Animation::new(5803)),
                None,
            )
            .map_err(bind)?;
            // sendTeleport(player): locked, then the Pulse(1).
            let state = &mut self.inner.state;
            let locks = state.locks(&p.0).map_err(bind)?;
            locks
                .lock_forever(state, &mut action_locks::Clock)
                .map_err(bind)?;
            let due = self.inner.ticks + 1;
            self.content.witchs_house.tasks.push((
                due,
                Task::Teleport {
                    nora: nora.clone(),
                    player: p.clone(),
                    delay: 0,
                },
            ));
            let [x, y, z] = at;
            self.wh_msg(&p, &format!("[{x}, {y}, {z}] matches? {}", x == 2904))?;
            self.inner.drain(&p);
        }
        let x = if at[0] != 2930 && self.content.witchs_house.walkdir {
            Some(at[0] + 1)
        } else if at[0] != 2904 && !self.content.witchs_house.walkdir {
            Some(at[0] - 1)
        } else {
            None
        };
        if let Some(x) = x {
            let node = nora.node();
            self.with_walk(|world| {
                crate::world::movement::Context::walk_reset(world, None, node, None)
                    .map_err(crate::world::player_walk::Error::Movement)?;
                world.queue_add_run(node, x, 3463, true)
            })
            .map_err(bind)?;
        }
        Ok(())
    }

    /// `canTeleport(player)`.
    fn wh_can_teleport(&mut self, nora: &P, p: &P, npc_x: i32) -> Result<bool> {
        use rs09_game_core::direction::Direction as D;
        let player_x = self.wh_location(p)?[0];
        let direction = self
            .inner
            .state
            .actor(nora.node())
            .map_err(bind)?
            .queue
            .entity()
            .direction;
        for w in SECTORS.windows(2) {
            let (lo, hi) = (w[0], w[1]);
            if npc_x >= lo && npc_x <= hi && player_x >= lo && player_x <= hi {
                if (player_x < npc_x && direction == Some(D::West))
                    || (player_x > npc_x && direction == Some(D::East))
                {
                    return Ok(true);
                }
                if player_x == npc_x {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// WitchesDiaryBook's read: `BookInterface.openBook(player,
    /// FANCY_BOOK_3_49, ::display)` (the interface closed, the callback and
    /// page 0 stored, the book opened, then display), then
    /// `storeBookInHouse` (POH storage: false).
    fn wh_read_diary(&mut self, p: &P) -> Result<bool> {
        {
            let mut host = super::waterfall_quest::BookHost { live: self };
            books::Host::close_interface(&mut host, p).map_err(bind)?;
            books::Host::set_attribute(
                &mut host,
                p,
                books::CALLBACK_ATTRIBUTE,
                AttributeValue::Object(std::sync::Arc::new(DiaryCallback)),
            )
            .map_err(bind)?;
            books::Host::set_attribute(
                &mut host,
                p,
                books::CURRENT_PAGE_ATTRIBUTE,
                AttributeValue::Int(0),
            )
            .map_err(bind)?;
            books::Host::open_interface(&mut host, p, books::FANCY_BOOK_3_49).map_err(bind)?;
        }
        self.wh_display(p, 0)?;
        Ok(true)
    }

    /// `display(player, pageNum, buttonID)`: the page set up, and the last
    /// page sets `/save:readWitchsBook`.
    fn wh_display(&mut self, p: &P, page: i32) -> Result<()> {
        let contents: Vec<books::PageSet> = DIARY_PAGES
            .iter()
            .map(|set| {
                set.iter()
                    .map(|page| {
                        page.iter()
                            .map(|(m, child)| books::BookLine {
                                message: (*m).to_owned(),
                                child: *child,
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();
        let mut host = super::waterfall_quest::BookHost { live: self };
        books::page_setup(
            &mut host,
            p,
            books::FANCY_BOOK_3_49,
            DIARY_TITLE,
            &contents,
            true,
        )
        .map_err(bind)?;
        if books::is_last_page(page, DIARY_PAGES.len() as i32) {
            books::Host::set_attribute(
                &mut host,
                p,
                &format!("/save:{READ_BOOK}"),
                AttributeValue::Bool(true),
            )
            .map_err(bind)?;
        }
        Ok(())
    }

    /// BookInterface's listener on 49 (`changePageAndCallback`) for a
    /// player whose stored callback is the diary's; true.
    pub fn witchs_house_book_button(&mut self, p: &P, button: i32) -> R<bool> {
        let callback = self
            .inner
            .canonical(p)
            .player
            .attributes()
            .get(books::CALLBACK_ATTRIBUTE);
        let diary = matches!(
            &callback,
            Some(AttributeValue::Object(o)) if o.as_any().downcast_ref::<DiaryCallback>().is_some()
        );
        // The listener is shared with the Shield of Arrav book
        // (super::shield_of_arrav): the stored callback's display runs.
        let arrav = Live::is_arrav_book_callback(&callback);
        if !diary && !arrav {
            return Ok(true);
        }
        let [back, forward] = books::FANCY_BOOK_3_49_BUTTON_IDS;
        let increment = if button == back {
            -1
        } else if button == forward {
            1
        } else {
            0
        };
        let page = match self
            .inner
            .canonical(p)
            .player
            .attributes()
            .get(books::CURRENT_PAGE_ATTRIBUTE)
        {
            Some(AttributeValue::Int(page)) => page,
            _ => 0,
        };
        let page = page.wrapping_add(increment);
        self.inner.canonical(p).player.attributes().set_value(
            books::CURRENT_PAGE_ATTRIBUTE,
            Some(AttributeValue::Int(page)),
        );
        let shown = if diary {
            self.wh_display(p, page)
        } else {
            self.arrav_book_display(p, page)
        };
        self.inner.drain(p);
        shown.map_err(|e| {
            let book = if diary {
                "WitchesDiaryBook"
            } else {
                "ShieldofArravBook"
            };
            format!("{book}.display: {e:?}")
        })?;
        Ok(true)
    }

    /// A player left the world: its mouse and shapeshifter go, its pending
    /// pulses with them.
    pub fn witchs_house_logout(&mut self, node: usize) {
        let w = &mut self.content.witchs_house;
        let npcs: Vec<P> = w
            .mice
            .iter()
            .filter(|(_, m)| m.player.node() == node)
            .map(|(n, m)| (*n, m.player.clone()))
            .chain(
                w.experiments
                    .iter()
                    .filter(|(_, e)| e.player.node() == node)
                    .map(|(n, e)| (*n, e.player.clone())),
            )
            .filter_map(|(n, _)| self.inner.state.retain_node(n).ok().map(P))
            .collect();
        let w = &mut self.content.witchs_house;
        w.mice.retain(|_, m| m.player.node() != node);
        w.cleared_mice.remove(&node);
        w.experiments.retain(|_, e| e.player.node() != node);
        w.tasks.retain(|(_, t)| match t {
            Task::Transform { player, .. } | Task::Teleport { player, .. } => player.node() != node,
        });
        for npc in npcs {
            let _ = self.npc_clear(&npc.0);
        }
    }

    // The services, as the original names them.

    fn wh_msg(&mut self, p: &P, text: &str) -> Result<()> {
        self.inner.message(p, text).map_err(bind)
    }
    fn wh_quest(&mut self, p: &P, call: QuestCall) -> Result<i32> {
        quest_value(self, &p.0, QUEST, call)
    }
    fn wh_location(&mut self, e: &P) -> Result<[i32; 3]> {
        let at = self.inner.state.node_location(e.node()).map_err(bind)?;
        Ok(at.ok_or(Error::Null)?.coordinates())
    }
    fn wh_tele(&mut self, p: &P, at: [i32; 3]) -> Result<()> {
        self.set_teleport_location_of(p.node(), at)
            .map_err(Error::Binding)
    }
    fn wh_minimap(&mut self, p: &P, state: i32) -> Result<()> {
        let frame = crate::world::dynamic_scene::minimap_state(state);
        self.inner.queue_native(p, frame);
        Ok(())
    }
    /// `getAttribute(key) != null`.
    fn wh_attribute_set(&mut self, p: &P, key: &str) -> bool {
        self.inner
            .canonical(p)
            .player
            .attributes()
            .get(key)
            .is_some()
    }
    /// `getInventory().add(new Item(id))`.
    fn wh_add(&mut self, p: &P, id: i32) -> Result<bool> {
        self.api_add_item(&p.0, id, 1, ApiContainer::Inventory)
    }
    /// `getInventory().addIfDoesntHave(new Item(id))`.
    fn wh_add_if_missing(&mut self, p: &P, id: i32) -> Result<bool> {
        if self.api_in_inventory(&p.0, id, 1)? {
            return Ok(false);
        }
        self.wh_add(p, id)
    }
}

impl Live {
    /// Whether the NPC is a shapeshifter this module made.
    pub fn is_witchs_house_experiment(&self, node: usize) -> bool {
        self.content.witchs_house.experiments.contains_key(&node)
    }
}

/// WitchsExperimentNPC's `isAttackable` (its player alone, no message) and
/// `canSelectTarget` (a player other than its own is refused).
pub struct ExperimentClass;
impl crate::world::npc_behaviour::NpcClass<Live> for ExperimentClass {
    fn can_select_target(
        &self,
        h: &mut Live,
        npc: &P,
        target: &P,
    ) -> crate::world::npc_behaviour::Result<bool> {
        if !h.inner.is_player_node(target.node()) {
            return Ok(true);
        }
        Ok(h.witchs_house_target(npc, target))
    }
    fn is_attackable(
        &self,
        h: &mut Live,
        npc: &P,
        attacker: &P,
        _: Option<crate::world::combat_swing::CombatStyle>,
        _: bool,
    ) -> crate::world::npc_behaviour::Result<bool> {
        Ok(h.witchs_house_target(npc, attacker))
    }
}
