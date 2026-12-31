//! `CuratorHaigHalenDialogue`
//! (content/region/misthalin/varrock/quest/shieldofarrav/CuratorHaigHalenDialogue.kt).
//! Curator Haig Halen (646) of the Varrock Museum, registered by
//! ShieldofArrav's `newInstance`: his news and treasure small talk, the
//! Varrock Achievement Diary task for 50 quest points (easy, index 12), and
//! The Dig Site's letter of recommendation (stage 1: the unstamped letter
//! stamped, stage 2; stage 2: a lost sealed letter replaced), and the Shield
//! of Arrav topic at stage 70 (`CuratorHaigHalenSOADialogue`,
//! CuratorHaigHalenSOADialogue.java: a shield half held is handed over for
//! the two half certificates of its gang). The Golem topic
//! (`CuratorHaigHalenGolemDialogue`) is shown as the original shows it;
//! choosing it is refused by name (the file is not ported).
//!
//! Checked against fixtures/curator-haig-halen-dialogue
//! (oracle/curator-haig-halen-dialogue); docs/the-dig-site.md and
//! docs/shield-of-arrav.md have the scope.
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

/// The Golem's file the topic names, not ported: built for its topic as
/// the original builds it, refused when the interpreter runs it.
struct Unported(&'static str);
impl<H: content::Host> FileBody<H> for Unported {
    fn class_name(&self) -> &str {
        self.0
    }
    fn handle(&self, _: &mut H, _: &File<H>, _: i32, _: i32) -> Result<()> {
        Err(content::refused(
            "the Curator's The Golem topic (CuratorHaigHalenGolemDialogue)",
        ))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `IfTopic(text, file, showCondition, false)`: ASKING.
fn file_topic<H: content::Host>(text: &str, file: File<H>, show: bool) -> Topic<H> {
    Topic::new(TopicData {
        expr: F::Asking,
        text: d::text(text),
        to_stage: Target::File(file),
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
                            File::new(CuratorHaigHalenSOADialogue),
                            soa,
                        ),
                        file_topic(
                            "I'm looking for a statuette recovered from the city of Uzer.",
                            File::new(Unported("CuratorHaigHalenGolemDialogue")),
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

/// `CuratorHaigHalenSOADialogue`: the shield half held (either gang's), or
/// the half certificate's catch.
pub struct CuratorHaigHalenSOADialogue;

/// `ShieldofArrav.getShield(player)`: the Black Arm's half for a Black
/// Arm member, else the Phoenix's.
fn shield_of<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    use super::shield_of_arrav as soa;
    Ok(if super::arrav::is_black_arm(host, p)? {
        soa::BLACKARM_SHIELD
    } else {
        soa::PHOENIX_SHIELD
    })
}

impl<H: content::Host> FileBody<H> for CuratorHaigHalenSOADialogue {
    fn class_name(&self) -> &str {
        "CuratorHaigHalenSOADialogue"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        use super::{arrav as a, shield_of_arrav as soa};
        let p = this.player().ok_or(d::Error::Null)?;
        let say = |host: &mut H, l: &[&str], to: i32| -> Result<()> {
            this.player_lines(host, &a::lines(l))?;
            this.set_stage(host, to)
        };
        let npc = |host: &mut H, l: &[&str], to: i32| -> Result<()> {
            this.npc_lines(host, &a::lines(l))?;
            this.set_stage(host, to)
        };
        let item_message = |host: &mut H, id: i32, amount: i32, line: &str| -> Result<()> {
            let item = a::constant(host, id, amount)?;
            let interpreter = this.interpreter().ok_or(d::Error::Null)?;
            interpreter.send_item_message(host, &item, &a::lines(&[line]))?;
            Ok(())
        };
        if a::holds(host, &p, soa::PHOENIX_SHIELD, 1)?
            || a::holds(host, &p, soa::BLACKARM_SHIELD, 1)?
        {
            match this.stage(host)? {
                0 => say(
                    host,
                    &[
                        "I have half the shield of Arrav here. Can I get a",
                        "reward?",
                    ],
                    1,
                )?,
                1 => npc(
                    host,
                    &[
                        "The Shield of Arrav! Goodness, the Museum has been",
                        "searching for that for years! The late King Roald II",
                        "offered a reward for it years ago!",
                    ],
                    2,
                )?,
                2 => say(host, &["Well, I'm here to claim it."], 3)?,
                3 => npc(host, &["Let me have a look at it first."], 4)?,
                4 => {
                    let shield = shield_of(host, &p)?;
                    item_message(host, shield, 1, "The curator peers at the shield.")?;
                    this.set_stage(host, 5)?;
                }
                5 => npc(host, &["This is incredible!"], 6)?,
                6 => npc(
                    host,
                    &["That shield has been missing for over twenty-five years!"],
                    7,
                )?,
                7 => npc(
                    host,
                    &[
                        "Leave the shield here with me and I'll write you out a",
                        "certificate saying that you have returned the shield, so",
                        "that you can claim your reward from the King.",
                    ],
                    8,
                )?,
                8 => say(host, &["Can I have two certificates please?"], 9)?,
                9 => npc(host, &["Yes, certainly. Please hand over the shield."], 10)?,
                10 => {
                    let shield = shield_of(host, &p)?;
                    item_message(host, shield, 1, "You hand over the shield half.")?;
                    this.set_stage(host, 11)?;
                }
                11 => {
                    let shield = shield_of(host, &p)?;
                    let certificate = if shield == soa::BLACKARM_SHIELD {
                        soa::BLACKARM_CERTIFICATE
                    } else {
                        soa::PHOENIX_CERTIFICATE
                    };
                    if a::remove(host, &p, shield, 1)? {
                        a::add(host, &p, certificate, soa::CERTIFICATE_AMOUNT)?;
                        item_message(
                            host,
                            certificate,
                            soa::CERTIFICATE_AMOUNT,
                            "The curator writes out two half-certificates.",
                        )?;
                        this.set_stage(host, 12)?;
                    }
                }
                _ => {}
            }
            return Ok(());
        }
        match this.stage(host)? {
            0 | 12 => npc(
                host,
                &[
                    "Of course you won't actually be able to claim the",
                    "reward with only half the reward certificate...",
                ],
                13,
            )?,
            13 => say(
                host,
                &[
                    "What? I went through a lot of trouble to get that shield",
                    "piece and now you tell me it was for nothing? That's",
                    "not very fair!",
                ],
                14,
            )?,
            14 => npc(
                host,
                &[
                    "Well, if you were to get me the other half of the shield,",
                    "I could give you the other half of the reward certificate.",
                    "It's rumoured to be in the possession of the infamous",
                    "Blackarm Gang, beyond that I can't help you.",
                ],
                15,
            )?,
            15 => say(host, &["Okay, I'll see what I can do."], 16)?,
            16 => this.end(host)?,
            _ => {}
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
