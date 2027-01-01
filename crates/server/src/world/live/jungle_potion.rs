//! Jungle Potion's listeners in the live world (docs/jungle-potion.md, "The live binding"):
//! `JunglePotionListeners` (content/region/karamja/quest/junglepotion/JunglePotionListeners.kt): the five herb
//! searches (the marshy jungle vine, the palm tree, the scorched earth, the rock and the fungus-covered cavern wall),
//! the rocks' cave entrance dialogue and the hand holds out of the cave. Written over the live world's services with
//! the original's messages, ids, checks and their order; no corpus checks them (the scenario
//! `tests/live_quests/jungle_potion.toml` walks them). Trufitus's handler and dialogue are a listener port with a
//! corpus (world::content::karamja::trufitus_handler).
//!
//! Named deviations:
//!
//! - The `NPC(NPCs.TRUFITUS_740)` the original makes to open the cave dialogues is a transient NPC of that id (never
//!   in the world), as the live dialogue host's `new NPC(id)` is.
use super::{P, host::Live};
use crate::scripts::Strength;
use crate::world::{
    content::{
        Actor, Anim, Services,
        burthorpe::files as f,
        karamja::jungle_potion::JUNGLE_POTION,
        listener::ListenerHost,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Arg, Error, Result},
    dialogue_dsl::{
        Dialogue, api,
        labeller::{self, Conversation, DialogueOption, Dsl},
        texts,
    },
    doors,
    interaction_listeners::{self as listeners, Function, FunctionKind},
};
use std::sync::Arc;

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn serr(e: impl std::fmt::Debug) -> crate::scripts::Error {
    crate::scripts::Error::Binding(format!("Jungle Potion: {e:?}"))
}
type R<T> = std::result::Result<T, String>;

/// The scanned class.
pub const CLASS: &str = "content.region.karamja.quest.junglepotion.JunglePotionListeners";
/// `NPCs.TRUFITUS_740`.
const TRUFITUS: i32 = 740;
/// The companion's search animations.
pub const JP_SEARCH_1: i32 = 2094;
pub const JP_SEARCH_2: i32 = 2097;
/// `Scenery.ROCKS_2584`, `HAND_HOLDS_2585`.
pub const ROCKS: i32 = 2584;
pub const HAND_HOLDS: i32 = 2585;
/// The cave's inside and the way out.
pub const CAVE: [i32; 3] = [2830, 9523, 0];
pub const OUTSIDE: [i32; 3] = [2823, 3120, 0];

/// One herb search: the scenery, the stage it needs, the grimy herb, the name in the message, and for a chance
/// search (`findHerb`) its animation, for an instant one (`instaHerb`) the stage it moves from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Search {
    pub scenery: i32,
    pub from_stage: i32,
    pub item: i32,
    pub name: &'static str,
    /// `findHerb`'s animation; `None` for `instaHerb`.
    pub anim: Option<i32>,
    /// The message when the stage is not reached.
    pub nothing: &'static str,
}

const NOTHING_OF_INTEREST: &str = "Unfortunately, you find nothing of interest.";
const NOTHING_SIGNIFICANT: &str = "You find nothing of significance.";

/// The five searches, in the source's order (`Scenery.MARSHY_JUNGLE_VINE_2575`, `PALM_TREE_2577`,
/// `SCORCHED_EARTH_2579`, `ROCK_2581`, `FUNGUS_COVERED_CAVERN_WALL_32106`; `Items.GRIMY_SNAKE_WEED_1525`, ...).
pub const SEARCHES: [Search; 5] = [
    Search {
        scenery: 2575,
        from_stage: 1,
        item: 1525,
        name: "vine",
        anim: Some(JP_SEARCH_1),
        nothing: NOTHING_OF_INTEREST,
    },
    Search {
        scenery: 2577,
        from_stage: 3,
        item: 1527,
        name: "palm",
        anim: None,
        nothing: NOTHING_SIGNIFICANT,
    },
    Search {
        scenery: 2579,
        from_stage: 5,
        item: 1529,
        name: "scorched earth",
        anim: None,
        nothing: NOTHING_SIGNIFICANT,
    },
    Search {
        scenery: 2581,
        from_stage: 7,
        item: 1531,
        name: "rock",
        anim: None,
        nothing: NOTHING_SIGNIFICANT,
    },
    Search {
        scenery: 32106,
        from_stage: 9,
        item: 1533,
        name: "wall",
        anim: Some(JP_SEARCH_2),
        nothing: NOTHING_OF_INTEREST,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    Search(usize),
    Rocks,
    HandHolds,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JpLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for JpLambda {}

/// `findHerb`'s queued script: the search and the scenery it captured.
#[derive(Clone)]
pub struct Script {
    search: usize,
    scenery: doors::Handle,
}

impl Live {
    /// `defineListeners()` of the scanned class.
    pub fn install_jungle_potion(&mut self) -> R<()> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&CLASS) {
            return Ok(());
        }
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let scenery = listeners::Kind::Scenery.ordinal();
        let s = |e: listeners::Error| format!("{e:?}");
        let on = |id: i32, option: &str, l: Lambda| {
            registry
                .add_ids(
                    &casing,
                    &[id],
                    scenery,
                    &[d::text(option)],
                    Function::new(FunctionKind::On, CLASS, JpLambda(l)),
                )
                .map_err(s)
        };
        for (i, search) in SEARCHES.iter().enumerate() {
            on(search.scenery, "search", Lambda::Search(i))?;
        }
        on(ROCKS, "search", Lambda::Rocks)?;
        on(HAND_HOLDS, "climb", Lambda::HandHolds)?;
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn jungle_potion_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Jungle Potion: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.jp_on(lambda, &p, node);
        self.inner.drain(&p);
        result.map_err(|e| format!("Jungle Potion {lambda:?}: {e:?}"))
    }

    fn jp_stage(&mut self, p: &P) -> Result<i32> {
        quest_value(self, &p.0, JUNGLE_POTION, QuestCall::ApiStage)
    }
    fn jp_set_stage(&mut self, p: &P, stage: i32) -> Result<()> {
        quest_value(self, &p.0, JUNGLE_POTION, QuestCall::ApiSetStage(stage)).map(|_| ())
    }
    fn jp_msg(&mut self, p: &P, text: &str) -> Result<()> {
        self.inner.message(p, text).map_err(bind)
    }

    fn jp_on(&mut self, lambda: Lambda, p: &P, node: &super::items::Node) -> Result<bool> {
        match lambda {
            Lambda::Search(i) => {
                let search = SEARCHES[i];
                let super::items::Node::Scenery(object) = node else {
                    return Err(Error::Null);
                };
                let stage = self.jp_stage(p)?;
                if stage >= search.from_stage {
                    if search.anim.is_some() {
                        self.jp_find_herb(p, i, object)?;
                    } else {
                        self.jp_insta_herb(p, &search, object)?;
                        if stage == search.from_stage {
                            self.jp_set_stage(p, search.from_stage + 1)?;
                        }
                    }
                } else {
                    self.jp_msg(p, search.nothing)?;
                }
                Ok(true)
            }
            Lambda::Rocks => {
                self.jp_open(p, labeller::file(CaveEntrance))?;
                Ok(true)
            }
            Lambda::HandHolds => {
                self.jp_open(p, labeller::file(CaveExit))?;
                Ok(true)
            }
        }
    }

    /// `openDialogue(player, object : DialogueLabeller() { ... }, NPC(NPCs.TRUFITUS_740))`.
    fn jp_open(&mut self, p: &P, file: d::File<Live>) -> Result<()> {
        let npc = crate::world::dialogue_dsl::Host::new_npc(self, TRUFITUS)?;
        api::open_dialogue(self, &p.0, &Dialogue::File(file), &[Arg::Npc(npc)])
    }

    /// `instaHerb(player, item, scenery, name)`.
    fn jp_insta_herb(&mut self, p: &P, search: &Search, object: &doors::Handle) -> Result<()> {
        self.jp_msg(p, &format!("You search the {}...", search.name))?;
        self.api_add_item_or_drop(&p.0, search.item, 1)?;
        f::send_item_dialogue(self, &p.0, search.item, "You find a grimy herb.")?;
        ListenerHost::replace_scenery(self, object, search.scenery + 1, 80, None)
    }

    /// `findHerb(player, item, scenery, name, anim)`: `queueScript(player, 0)` (WEAK).
    fn jp_find_herb(&mut self, p: &P, search: usize, object: &doors::Handle) -> Result<()> {
        let body = super::scripts::Queued::JunglePotion(Script {
            search,
            scenery: object.clone(),
        });
        let function = Function::new(FunctionKind::Void, CLASS, body);
        self.script_call(
            p,
            super::scripts::ScriptCall::Queue(function, 0, Strength::Weak, false),
        )
        .map(|_| ())
        .map_err(bind)
    }

    /// `findHerb`'s script by stage: the animation and the message, then a delay of the animation's duration;
    /// then `RandomFunction.roll(4)`: the grimy herb, its dialogue, the scenery replaced for 80 ticks and the stage
    /// moved on from 1 or 9; then `stopExecuting`.
    pub fn jungle_potion_queued(
        &mut self,
        p: &P,
        script: &Script,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let r = self.jp_queued(p, script, stage);
        r.map_err(serr)?
    }

    fn jp_queued(
        &mut self,
        p: &P,
        script: &Script,
        stage: i32,
    ) -> Result<crate::scripts::Result<bool>> {
        let search = SEARCHES[script.search];
        let anim = search.anim.ok_or(Error::Null)?;
        match stage {
            0 => {
                self.api_animate(Actor::Player(&p.0), Anim::new(anim), false)?;
                self.jp_msg(p, &format!("You search the {}...", search.name))?;
                let duration = crate::world::animation::Animation::new(anim)
                    .duration(&mut self.walk.animations);
                Ok(self.script_call(p, super::scripts::ScriptCall::Delay(duration)))
            }
            1 => {
                // RandomFunction.roll(4): random(4) == 1.
                if crate::world::content::random_below(self, 4)? == 1 {
                    self.api_add_item_or_drop(&p.0, search.item, 1)?;
                    f::send_item_dialogue(self, &p.0, search.item, "You find a grimy herb.")?;
                    ListenerHost::replace_scenery(
                        self,
                        &script.scenery,
                        search.scenery + 1,
                        80,
                        None,
                    )?;
                    let stage = self.jp_stage(p)?;
                    if stage == 1 {
                        self.jp_set_stage(p, 2)?;
                    }
                    if stage == 9 {
                        self.jp_set_stage(p, 10)?;
                    }
                }
                Ok(self.script_call(p, super::scripts::ScriptCall::Stop))
            }
            _ => Ok(self.script_call(p, super::scripts::ScriptCall::Stop)),
        }
    }
}

/// The rocks' anonymous DialogueLabeller.
struct CaveEntrance;
impl Conversation<Live> for CaveEntrance {
    fn class_name(&self) -> &str {
        "JunglePotionListeners$defineListeners$6$1"
    }
    fn add_conversation(&self, host: &mut Live, c: &Dsl<'_, Live>) -> Result<()> {
        let skip = |goto: &str, option: &str| {
            Arc::new(DialogueOption::new(goto, option).skip_player(true))
        };
        c.line(
            host,
            &texts(&["You search the rocks and find an entrance into some caves."]),
            false,
        )?;
        c.options(
            host,
            &[
                skip("yes", "Yes, I'll enter the cave."),
                skip("no", "No thanks, I'll give it a miss."),
            ],
            "Would you like to enter the caves?",
            false,
        )?;
        c.label(&["yes"]);
        c.line(
            host,
            &texts(&[
                "You decide to enter the caves. You climb down several steep rock",
                "faces into the cavern below.",
            ]),
            false,
        )?;
        c.exec(host, |host, p, _| {
            host.set_teleport_location_of(p.node, CAVE).map_err(bind)
        })?;
        c.goto("end");
        c.label(&["no"]);
        c.line(host, &texts(&["You decide to stay where you are!"]), false)?;
        c.goto("end");
        Ok(())
    }
}

/// The hand holds' anonymous DialogueLabeller.
struct CaveExit;
impl Conversation<Live> for CaveExit {
    fn class_name(&self) -> &str {
        "JunglePotionListeners$defineListeners$7$1"
    }
    fn add_conversation(&self, host: &mut Live, c: &Dsl<'_, Live>) -> Result<()> {
        c.line(
            host,
            &texts(&["You climb the rocks and get back out."]),
            false,
        )?;
        c.exec(host, |host, p, _| {
            host.set_teleport_location_of(p.node, OUTSIDE).map_err(bind)
        })?;
        Ok(())
    }
}
