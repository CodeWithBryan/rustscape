//! `WarriorDialogue` (content/region/misthalin/lumbridge/quest/lostcity/WarriorDialogue.kt).
//! The warrior (650) of the adventurers camped in the Lumbridge Swamp: the
//! conversation that lets slip the leprechaun in the trees and starts Lost
//! City (`startQuest(player, Quests.LOST_CITY)` at its end), and his lines at
//! quest stages 10, 20/21 and 100.
//!
//! Checked against fixtures/warrior-dialogue (oracle/warrior-dialogue);
//! docs/lost-city.md has the scope. Its quest calls are ContentAPI
//! `getQuestStage`/`startQuest` through Rune Mysteries' quest service
//! (`rune_mysteries::Host::rune_quest`).
use crate::world::{
    content::{
        self,
        global::tool_leprechaun_dialogue::{increment, npcl, playerl, topic},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
        Topic,
    },
};

/// `NPCs.WARRIOR_650`.
pub const WARRIOR: i32 = 650;
/// `Quests.LOST_CITY`.
const LOST_CITY: &str = "LOST_CITY";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.quest.lostcity.WarriorDialogue",
    topic: "warrior-dialogue",
    live: true,
};

/// `WarriorDialogue`, the registered prototype (ClassScanner: `WarriorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(WarriorDialogue)
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}

/// `WarriorDialogue`.
pub struct WarriorDialogue;
impl<H: content::Host> PluginBody<H> for WarriorDialogue {
    fn class_name(&self) -> &str {
        "WarriorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![WARRIOR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, WarriorDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[d::Arg<H>]) -> Result<bool> {
        let p = player_of(this)?;
        match quest_value(host, &p, LOST_CITY, QuestCall::ApiStage)? {
            10 => {
                playerl(
                    host,
                    this,
                    F::Thinking,
                    "So let me get this straight: I need to search the trees around here for a leprechaun; and then when I find him, he will tell me where this 'Zanaris' is?",
                )?;
                this.set_stage(1000);
            }
            20 | 21 => {
                playerl(host, this, F::Happy, "Have you found anything yet?")?;
                this.set_stage(2000);
            }
            100 => {
                playerl(
                    host,
                    this,
                    F::Happy,
                    "Hey, thanks for all the information. It REALLY helped me out in finding the lost city of Zanaris and all.",
                )?;
                this.set_stage(3000);
            }
            _ => {
                npcl(host, this, F::Neutral, "Hello there traveller.")?;
                this.set_stage(1);
            }
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button_id: i32) -> Result<bool> {
        let show = |host: &mut H, topics: &[Topic<H>]| this.show_topics(host, topics).map(|_| ());
        // `npcl(...).also { stage = to }`; `None` is `stage++`.
        let n = |host: &mut H, x: F, m: &str, to: Option<i32>| -> Result<()> {
            npcl(host, this, x, m)?;
            to.map_or_else(|| increment(this), |s| this.set_stage(s));
            Ok(())
        };
        let p = |host: &mut H, x: F, m: &str, to: Option<i32>| -> Result<()> {
            playerl(host, this, x, m)?;
            to.map_or_else(|| increment(this), |s| this.set_stage(s));
            Ok(())
        };
        match this.stage() {
            1 => show(
                host,
                &[
                    topic(F::Thinking, "What are you camped out here for?", 100, false),
                    topic(
                        F::HalfThinking,
                        "Do you know any good adventures I can go on?",
                        101,
                        false,
                    ),
                ],
            )?,
            2 => show(
                host,
                &[
                    topic(F::Asking, "Please tell me.", 200, false),
                    topic(
                        F::Angry,
                        "I don't think you've found a good adventure at all!",
                        250,
                        false,
                    ),
                ],
            )?,
            3 => show(
                host,
                &[
                    topic(F::Asking, "Who's Zanaris?", 301, false),
                    topic(F::Asking, "What's Zanaris?", 302, false),
                    topic(F::Asking, "What makes you think it's out here?", 300, false),
                ],
            )?,
            4 => show(
                host,
                &[
                    topic(
                        F::Asking,
                        "If it's hidden how are you planning to find it?",
                        400,
                        false,
                    ),
                    topic(F::Laugh, "There's no such thing!", 450, false),
                ],
            )?,
            5 => {
                let lines = content::java_plugin::lines(&[
                    "Please tell me.",
                    "Looks like you don't know either.",
                ]);
                this.options(host, &lines)?;
                this.set_stage(500);
            }
            6 => p(
                host,
                F::Happy,
                "So a leprechaun knows where Zanaris is eh?",
                Some(600),
            )?,
            7 => p(host, F::Happy, "Thanks for the help!", Some(700))?,
            8 => {
                this.end(host)?;
                let me = player_of(this)?;
                quest_value(host, &me, LOST_CITY, QuestCall::ApiStart)?;
            }
            100 => n(
                host,
                F::Happy,
                "We're looking for Zanaris...GAH! I mean we're not here for any particular reason at all.",
                Some(3),
            )?,
            101 => n(
                host,
                F::Neutral,
                "Well we're on an adventure right now. Mind you, this is OUR adventure and we don't want to share it - find your own!",
                Some(2),
            )?,
            200 => n(host, F::Neutral, "No.", None)?,
            201 => p(host, F::Sad, "Please?", None)?,
            202 => n(host, F::Annoyed, "No!", None)?,
            203 => p(host, F::Sad, "PLEEEEEEEEEEEEEEEEEEEEEEEEASE???", None)?,
            204 => n(host, F::Angry, "NO!", Some(END_DIALOGUE))?,
            250 => n(
                host,
                F::Angry,
                "Hah! Adventurers of our calibre don't just hang around in forests for fun, whelp!",
                None,
            )?,
            251 => p(host, F::Thinking, "Oh Really?", None)?,
            252 => p(
                host,
                F::Thinking,
                "What are you camped out here for?",
                Some(100),
            )?,
            300 => n(
                host,
                F::Happy,
                "Don't you know of the legends that tell of the magical city, hidden in the swamp... Uh, no, you're right, we're wasting our time here.",
                Some(4),
            )?,
            301 => n(
                host,
                F::Neutral,
                "Ahahahaha! Zanaris isn't a person! It's a magical hidden city filled with treasure and rich... uh, nothing. It's nothing.",
                Some(4),
            )?,
            302 => n(
                host,
                F::HalfThinking,
                "I don't think we want other people competing with us to find it. Forget I said anything.",
                Some(5),
            )?,
            400 => n(
                host,
                F::Neutral,
                "Well, we don't want to tell anyone else about that, because we don't want anyone else sharing in all that glory and treasure.",
                Some(5),
            )?,
            450 => n(
                host,
                F::Neutral,
                "When we've found Zanaris you'll... GAH! I mean, we're not here for any particular reason at all.",
                Some(3),
            )?,
            500 => match button_id {
                1 => p(host, F::Asking, "Please tell me.", Some(200))?,
                2 => p(
                    host,
                    F::Thinking,
                    "Well, it looks to ME like YOU don't know EITHER, seeing as you're all just sat around here.",
                    None,
                )?,
                _ => {}
            },
            501 => n(
                host,
                F::Angry,
                "Of course we know! We just haven't found which tree the stupid leprechaun's hiding in yet!",
                None,
            )?,
            502 => n(
                host,
                F::Neutral,
                "GAH! I didn't mean to tell you that! Look, just forget I said anything okay?",
                Some(6),
            )?,
            600 => n(
                host,
                F::Neutral,
                "Ye.. uh, no. No, not at all. And even if he did - which he doesn't - he DEFINITELY ISN'T hiding in some tree around here. Nope, definitely not. Honestly.",
                Some(7),
            )?,
            700 => n(
                host,
                F::Worried,
                "Help? What help? I didn't help! Please don't say I did, I'll get in trouble!",
                Some(8),
            )?,
            1000 => n(
                host,
                F::Worried,
                "What? How did you know that? Uh... I mean, no, no you're very wrong. Very wrong, and not right at all, and I definitely didn't tell you about that at all.",
                Some(END_DIALOGUE),
            )?,
            2000 => n(
                host,
                F::Sad,
                "We're still searching for Zanaris...GAH! I mean we're not doing anything here at all.",
                None,
            )?,
            2001 => p(
                host,
                F::Sad,
                "I haven't found it yet either.",
                Some(END_DIALOGUE),
            )?,
            3000 => n(
                host,
                F::Sad,
                "Oh please don't say that anymore! If the rest of my party knew I'd helped you they'd probably throw me out and make me walk home by myself!",
                None,
            )?,
            3001 => n(
                host,
                F::Asking,
                "So anyway, what have you found out? Where is the fabled Zanaris? Is it all the legends say it is?",
                None,
            )?,
            3002 => p(
                host,
                F::Happy,
                "You know.... I think I'll keep that to myself.",
                Some(END_DIALOGUE),
            )?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
