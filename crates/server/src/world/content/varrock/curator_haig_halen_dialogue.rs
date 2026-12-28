//! `CuratorHaigHalenDialogue`
//! (content/region/misthalin/varrock/quest/shieldofarrav/CuratorHaigHalenDialogue.kt).
//! Curator Haig Halen (646) of the Varrock Museum, registered by
//! ShieldofArrav's `newInstance`: his news and treasure small talk, the
//! Varrock Achievement Diary task for 50 quest points (easy, index 12), and
//! The Dig Site's letter of recommendation (stage 1: the unstamped letter
//! stamped, stage 2; stage 2: a lost sealed letter replaced). The Shield of
//! Arrav and The Golem topics (`CuratorHaigHalenSOADialogue`,
//! `CuratorHaigHalenGolemDialogue`) are shown as the original shows them;
//! choosing either is refused by name (neither file is ported).
//!
//! Checked against fixtures/curator-haig-halen-dialogue
//! (oracle/curator-haig-halen-dialogue); docs/the-dig-site.md has the scope.
use crate::world::{
    content::{
        self,
        digsite::{ds, the_dig_site::THE_DIG_SITE},
        global::{
            estate_agent_dialogue::varrock_diary,
            tool_leprechaun_dialogue::{increment, npc, npcl, playerl, topic},
        },
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Plugin,
        PluginBody, Result, Target, Topic, TopicData,
    },
};

/// `NPCs.CURATOR_HAIG_HALEN_646`.
pub const CURATOR: i32 = 646;
/// `Items.UNSTAMPED_LETTER_682`, `SEALED_LETTER_683`.
pub const UNSTAMPED_LETTER: i32 = 682;
pub const SEALED_LETTER: i32 = 683;
/// `Quests.SHIELD_OF_ARRAV`, `Quests.THE_GOLEM`.
pub const SHIELD_OF_ARRAV: &str = "SHIELD_OF_ARRAV";
pub const THE_GOLEM: &str = "THE_GOLEM";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.shieldofarrav.CuratorHaigHalenDialogue",
    topic: "curator-haig-halen-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class
/// (ClassScanner.definePlugin): ShieldofArrav's `definePlugins(...)`.
pub const DEFINED_BY: &str = "content.region.misthalin.varrock.quest.shieldofarrav.ShieldofArrav";

/// `CuratorHaigHalenDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CuratorHaigHalenDialogue)
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}

/// One of the two quest files the topics name, not ported: built for its
/// topic as the original builds it, refused when the interpreter runs it.
struct Unported(&'static str);
impl<H: content::Host> FileBody<H> for Unported {
    fn class_name(&self) -> &str {
        self.0
    }
    fn handle(&self, _: &mut H, _: &File<H>, _: i32, _: i32) -> Result<()> {
        Err(content::refused(match self.0 {
            "CuratorHaigHalenSOADialogue" => {
                "the Curator's Shield of Arrav topic (CuratorHaigHalenSOADialogue)"
            }
            _ => "the Curator's The Golem topic (CuratorHaigHalenGolemDialogue)",
        }))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `IfTopic(text, file, showCondition, false)`: ASKING.
fn file_topic<H: content::Host>(text: &str, file: &'static str, show: bool) -> Topic<H> {
    Topic::new(TopicData {
        expr: F::Asking,
        text: d::text(text),
        to_stage: Target::File(File::new(Unported(file))),
        skip_player: false,
        show_condition: Some(show),
    })
}

fn stage_of<H: content::Host>(host: &mut H, p: &NodeHandle, quest: &str) -> Result<i32> {
    quest_value(host, p, quest, QuestCall::ApiStage)
}

/// `player.username` in a string template (null reads "null").
fn username<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<String> {
    Ok(d::Host::username(host, p)?
        .map_or_else(|| "null".to_string(), |u| String::from_utf16_lossy(&u)))
}

/// `CuratorHaigHalenDialogue`.
pub struct CuratorHaigHalenDialogue;
impl<H: content::Host> PluginBody<H> for CuratorHaigHalenDialogue {
    fn class_name(&self) -> &str {
        "CuratorHaigHalenDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![CURATOR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CuratorHaigHalenDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let n = |host: &mut H, m: &str, to: Option<i32>| -> Result<()> {
            npcl(host, this, F::Friendly, m)?;
            to.map_or_else(|| increment(this), |s| this.set_stage(s));
            Ok(())
        };
        let p = |host: &mut H, m: &str, to: Option<i32>| -> Result<()> {
            playerl(host, this, F::Friendly, m)?;
            to.map_or_else(|| increment(this), |s| this.set_stage(s));
            Ok(())
        };
        match this.stage() {
            0 => {
                npcl(host, this, F::Neutral, "Welcome to Varrock Museum!")?;
                let me = player_of(this)?;
                let points = quest_value(host, &me, THE_DIG_SITE, QuestCall::RepositoryPoints)?;
                if points >= 50 && !host.diary_is_complete(&me, "VARROCK", 0, 12)? {
                    host.finish_diary_task(&me, varrock_diary(), 0, 12)?;
                }
                if stage_of(host, &me, THE_DIG_SITE)? == 1 && ds::held(host, &me, UNSTAMPED_LETTER)?
                {
                    this.set_stage(11);
                }
                increment(this);
            }
            1 => {
                let me = player_of(this)?;
                let lost =
                    stage_of(host, &me, THE_DIG_SITE)? == 2 && !ds::held(host, &me, SEALED_LETTER)?;
                let soa = stage_of(host, &me, SHIELD_OF_ARRAV)? == 70;
                let golem = stage_of(host, &me, THE_GOLEM)? == 3;
                let lost_topic = Topic::new(TopicData {
                    expr: F::Friendly,
                    text: d::text("I've lost the letter of recommendation."),
                    to_stage: Target::Stage(18),
                    skip_player: false,
                    show_condition: Some(lost),
                });
                this.show_topics(
                    host,
                    &[
                        topic(F::Friendly, "Have you any interesting news?", 2, false),
                        topic(
                            F::Friendly,
                            "Do you know where I could find any treasure?",
                            8,
                            false,
                        ),
                        lost_topic,
                        file_topic(
                            "I have the Shield of Arrav",
                            "CuratorHaigHalenSOADialogue",
                            soa,
                        ),
                        file_topic(
                            "I'm looking for a statuette recovered from the city of Uzer.",
                            "CuratorHaigHalenGolemDialogue",
                            golem,
                        ),
                    ],
                )?;
            }
            2 => n(
                host,
                "Yes, we found a rather interesting island to the north of Morytania. We believe that it may be of archaeological significance.",
                None,
            )?,
            3 => p(host, "Oh? That sounds interesting.", None)?,
            4 => n(
                host,
                "Indeed. I suspect we'll be looking for qualified archaeologists once we have constructed our canal and barge.",
                None,
            )?,
            5 => p(host, "Would I qualify then?", None)?,
            6 => n(
                host,
                "You've certainly done a lot to help out Varrock Museum, so we'd be silly not to ask for your expertise.",
                None,
            )?,
            7 => p(
                host,
                "Thank you. I'll look forward to it!",
                Some(END_DIALOGUE),
            )?,
            8 => n(
                host,
                "Look around you! This museum is full of treasures!",
                None,
            )?,
            9 => p(host, "No, I meant treasures for ME.", None)?,
            10 => n(
                host,
                "Any treasures this museum knows about it goes to great lengths to acquire.",
                Some(END_DIALOGUE),
            )?,
            11 => {
                let lines = content::java_plugin::lines(&[
                    "I've been given this letter by an examiner at the Dig",
                    "Site. Can you stamp this for me?",
                ]);
                this.player_expr(host, Some(F::Friendly), &lines)?;
                increment(this);
            }
            12 => {
                npc(
                    host,
                    this,
                    F::Friendly,
                    &["What have we here? A letter of recommendation", "indeed..."],
                )?;
                increment(this);
            }
            13 => {
                let me = player_of(this)?;
                let first = username(host, &me)?;
                let second = username(host, &me)?;
                let line = format!(
                    "The letter here says you name is {first}. Well {second}, I wouldn't normally do this for just anyone, but as you did us such a great service with the Shield of Arrav I don't see why not."
                );
                n(host, &line, None)?;
            }
            14 => n(
                host,
                "Run this letter back to the Examiner to begin your adventure into the world of Earth Sciences. Enjoy your studies, Student!",
                None,
            )?,
            15 => {
                npc(
                    host,
                    this,
                    F::Friendly,
                    &[
                        "There you go, good luck student... Be sure to come",
                        "back and show me your certificates. I would like to see",
                        "how you get on.",
                    ],
                )?;
                let me = player_of(this)?;
                if ds::take(host, &me, UNSTAMPED_LETTER)? {
                    ds::give(host, &me, SEALED_LETTER)?;
                }
                increment(this);
            }
            16 => {
                playerl(
                    host,
                    this,
                    F::Friendly,
                    "Ok, I will. Thanks, see you later.",
                )?;
                let me = player_of(this)?;
                ds::advance(host, &me, 1, 2)?;
                this.set_stage(1);
            }
            18 => {
                npc(
                    host,
                    this,
                    F::Friendly,
                    &["Yes, I saw you drop it as you walked off last time. Here it is."],
                )?;
                let me = player_of(this)?;
                ds::give(host, &me, SEALED_LETTER)?;
                this.set_stage(1);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
