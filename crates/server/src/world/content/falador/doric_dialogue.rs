//! `DoricDialogue` (content/region/asgarnia/falador/dialogue/DoricDialogue.kt)
//! and the Doric's Quest file it opens, `DoricDoricsQuestDialogue`
//! (content/region/asgarnia/falador/quest/doricsquest/DoricDoricsQuestDialogue.kt).
//! Doric (284), in his smithy north of Falador: he starts Doric's Quest for
//! his anvils or his whetstone (`startQuest`, a bronze pickaxe unless one
//! is held), takes the six clay, four copper ore and two iron ore and
//! finishes it (`finishQuest`); before the quest a rude player is answered
//! nine times, then the tenth starts the `PDC` cutscene (a host service).
//!
//! Checked against fixtures/doric-dialogue (oracle/doric-dialogue), which
//! compiles both classes with the original DoricsQuest, Quest and
//! QuestRepository under the quest kit's overlay; docs/dorics-quest.md has
//! the scope. Quest calls are Rune Mysteries' shared service.
use super::dorics_quest::{BRONZE_PICKAXE, CLAY, COPPER_ORE, DORICS_QUEST, IRON_ORE, MINING};
use crate::world::{
    content::{
        self, Attr,
        burthorpe::files as f,
        everyday,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, Error, FacialExpression as F, File, FileBody, NodeHandle,
        Plugin, PluginBody, Result, Target, Topic, TopicData, text,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.DORIC_284`.
pub const DORIC: i32 = 284;
/// The saved attributes the greeting's topics read and write.
pub const CALM: &str = "pre-dq:doric-calm";
pub const ANGRY: &str = "pre-dq:doric-angy-count";
pub const SAID_HI: &str = "pre-dq:said-hi";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.falador.dialogue.DoricDialogue",
    topic: "doric-dialogue",
    live: true,
};

/// What DoricDialogue reaches that no shared service answers.
pub trait Host: content::Services {
    /// `PDC(player).start()`: the cutscene of Doric teaching the player
    /// manners (the Kotlin Cutscene utility; its setup and stages are not
    /// ported).
    fn doric_cutscene_start(&mut self, player: &NodeHandle) -> Result<()>;
}

/// `DoricDialogue`, the registered prototype (ClassScanner: `DoricDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DoricDialogue)
}

/// `getQuestStage(player, Quests.DORICS_QUEST)`.
fn stage_of<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, DORICS_QUEST, QuestCall::ApiStage)
}

/// `openDialogue(player, DoricDoricsQuestDialogue(d_stage), npc)`.
fn open_file<H: content::Host>(host: &mut H, this: &Plugin<H>, d_stage: i32) -> Result<()> {
    let p = this.player().ok_or(Error::Null)?;
    let npc = this.npc().ok_or(Error::Null)?;
    let file = File::new(DoricDoricsQuestDialogue { d_stage });
    api::open_dialogue(host, &p, &Dialogue::File(file), &[Arg::Npc(npc)])?;
    Ok(())
}

/// `Topic(expr, text, stage)`, or `IfTopic(expr, text, stage, show, skipPlayer)`.
fn topic<H: d::Host>(
    expr: F,
    message: &str,
    stage: i32,
    show: Option<bool>,
    skip: bool,
) -> Topic<H> {
    Topic::new(TopicData {
        expr,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player: skip,
        show_condition: show,
    })
}

/// `npcl(expr, msg)` of the plugin.
fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, m: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&text(m)))?;
    Ok(())
}
/// `playerl(expr, msg)` of the plugin.
fn playerl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, m: &str) -> Result<()> {
    this.playerl(host, Some(x), Some(&text(m)))?;
    Ok(())
}

/// `DoricDialogue`.
pub struct DoricDialogue;
impl<H: content::Host> PluginBody<H> for DoricDialogue {
    fn class_name(&self) -> &str {
        "DoricDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![DORIC])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        // No override: DialoguePlugin's reflective newInstance.
        content::ardougne::pc::new_instance(host, player, DoricDialogue)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC`: a null argument fails the Kotlin cast.
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        }
        let p = this.player().ok_or(Error::Null)?;
        let q_stage = stage_of(host, &p)?;
        if q_stage == 0 {
            let m = "Hello traveller, what brings you to my humble smithy?";
            npcl(host, this, F::OldNormal, m)?;
            this.set_stage(0);
        } else if (1..=99).contains(&q_stage) {
            open_file(host, this, 30)?;
        } else {
            let m = "Hello traveller, how is your metalworking coming along?";
            npcl(host, this, F::OldHappy, m)?;
            this.set_stage(60);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = this.player().ok_or(Error::Null)?;
        let npc = |host: &mut H, x: F, m: &str, to: i32| -> Result<()> {
            npcl(host, this, x, m)?;
            this.set_stage(to);
            Ok(())
        };
        let player = |host: &mut H, x: F, m: &str, to: i32| -> Result<()> {
            playerl(host, this, x, m)?;
            this.set_stage(to);
            Ok(())
        };
        let stage = this.stage();
        match stage {
            0 => {
                let rude = !everyday::get_attribute_bool(host, &p, CALM, false)?;
                let t = [
                    topic(F::Friendly, "I wanted to use your anvils.", 10, None, false),
                    topic(
                        F::Friendly,
                        "I wanted to use your whetstone.",
                        20,
                        None,
                        false,
                    ),
                    topic(
                        F::Annoyed,
                        "Mind your own business, shortstuff!",
                        30,
                        Some(rude),
                        true,
                    ),
                    topic(
                        F::Friendly,
                        "I was just checking out the landscape.",
                        40,
                        None,
                        false,
                    ),
                    topic(F::Asking, "What do you make here?", 50, None, false),
                ];
                this.show_topics(host, &t)?;
            }
            10 => open_file(host, this, 10)?,
            20 => open_file(host, this, 20)?,
            30 => {
                if everyday::get_attribute_int(host, &p, ANGRY, 0)? == 10 {
                    this.end(host)?;
                    host.doric_cutscene_start(&p)?;
                } else {
                    let count = everyday::get_attribute_int(host, &p, ANGRY, 0)?.wrapping_add(1);
                    let key = format!("/save:{ANGRY}");
                    content::Services::api_set_attribute(host, &p, &key, Attr::Int(count))?;
                    let m = "How nice to meet someone with such pleasant manners. Do come again when you need to shout at someone smaller than you!";
                    npc(host, F::OldAngry1, m, END_DIALOGUE)?;
                }
            }
            40 => {
                let m = "Hope you like it. I do enjoy the solitude of my little home. If you get time, please say hi to my friends in the Dwarven Mine.";
                npcl(host, this, F::OldHappy, m)?;
                let key = format!("/save:{SAID_HI}");
                content::Services::api_set_attribute(host, &p, &key, Attr::Bool(false))?;
                this.set_stage(END_DIALOGUE);
            }
            50 => {
                // `settings!!.name`: no settings fails the `!!`.
                let name = content::Services::settings_name(host)?.ok_or(Error::Null)?;
                let name = String::from_utf16_lossy(&name);
                let m = format!(
                    "I make pickaxes. I am the best maker of pickaxes in the whole of {name}."
                );
                npc(host, F::OldNormal, &m, 51)?;
            }
            51 => player(host, F::HalfAsking, "Do you have any to sell?", 52)?,
            52 => npc(
                host,
                F::OldNotInterested,
                "Sorry, but I've got a running order with Nurmof.",
                53,
            )?,
            53 => player(host, F::Friendly, "Ah, fair enough.", END_DIALOGUE)?,
            60 => player(host, F::Friendly, "Not too bad, Doric.", 61)?,
            61 => npc(
                host,
                F::OldHappy,
                "Good, the love of metal is a thing close to my heart.",
                62,
            )?,
            62 => {
                if everyday::get_attribute_bool(host, &p, SAID_HI, false)? {
                    playerl(
                        host,
                        this,
                        F::Friendly,
                        "By the way, I told Nurmof you said hello.",
                    )?;
                    this.set_stage(63);
                } else {
                    this.end(host)?;
                }
            }
            63 => {
                let m = "Thank you traveller! You'll always be welcome in my home.";
                npcl(host, this, F::OldHappy, m)?;
                content::Services::api_remove_attribute(host, &p, SAID_HI)?;
                content::Services::api_reward_xp(host, &p, MINING, 5.0)?;
                this.set_stage(END_DIALOGUE);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `DoricDoricsQuestDialogue(dStage)`.
pub struct DoricDoricsQuestDialogue {
    pub d_stage: i32,
}

impl DoricDoricsQuestDialogue {
    /// `handleQuestStartDialogue(player, isWhetstone)`.
    fn start<H: content::Host>(&self, host: &mut H, this: &File<H>, whetstone: bool) -> Result<()> {
        // `player ?: return`.
        let Some(p) = this.player() else {
            return Ok(());
        };
        match this.stage(host)? {
            0 => {
                let m = if whetstone {
                    "The whetstone is for more advanced smithing, but I could let you use it as well as my anvils if you could get me some more materials."
                } else {
                    "My anvils get enough work with my own use. I make pickaxes, and it takes a lot of hard work. If you could get me some more materials, then I could let you use them."
                };
                f::npcl(host, this, F::OldNormal, m)?;
                f::goto(host, this, 30)?;
            }
            30 => {
                let t = [
                    f::topic(F::Friendly, "Yes I will get you the materials.", 40),
                    f::topic(
                        F::HalfGuilty,
                        "No, hitting rocks is for the boring people, sorry.",
                        100,
                    ),
                ];
                f::topics(host, this, &t)?;
            }
            40 => {
                // "Yes, this has to be npc, not npcl".
                let l = [
                    "Clay is what I use more than anything, to make casts.",
                    "Could you get me 6 clay, 4 copper ore, and 2 iron ore,",
                    "please? I could pay a little, and let you use my anvils.",
                    "Take this pickaxe with you just in case you need it.",
                ];
                f::npc(host, this, F::OldNormal, &l)?;
                f::next(host, this)?;
            }
            41 => {
                f::playerl(host, this, F::Friendly, "Certainly, I'll be right back!")?;
                quest_value(host, &p, DORICS_QUEST, QuestCall::ApiStart)?;
                if !f::held(host, &p, BRONZE_PICKAXE, 1)? {
                    f::give(host, &p, BRONZE_PICKAXE, 1)?;
                }
                f::goto(host, this, END_DIALOGUE)?;
            }
            100 => {
                let m = "That is your choice. Nice to meet you anyway.";
                f::npcl(host, this, F::OldNormal, m)?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// `handleGiveDoricItemsDialogue(player)`.
    fn give<H: content::Host>(&self, host: &mut H, this: &File<H>) -> Result<()> {
        // `player ?: return`.
        let Some(p) = this.player() else {
            return Ok(());
        };
        match this.stage(host)? {
            0 => {
                f::npcl(
                    host,
                    this,
                    F::OldNormal,
                    "Have you got my materials yet, traveller?",
                )?;
                f::next(host, this)?;
            }
            1 => {
                let all = f::held(host, &p, CLAY, 6)?
                    && f::held(host, &p, COPPER_ORE, 4)?
                    && f::held(host, &p, IRON_ORE, 2)?;
                if all {
                    f::playerl(host, this, F::Happy, "I have everything you need.")?;
                    f::next(host, this)?;
                } else {
                    f::playerl(
                        host,
                        this,
                        F::HalfGuilty,
                        "Sorry, I don't have them all yet.",
                    )?;
                    f::goto(host, this, 50)?;
                }
            }
            2 => {
                let m = "Many thanks. Pass them here, please. I can spare you some coins for your trouble, and please use my anvils any time you want.";
                this.npcl_plain(host, Some(&text(m)))?;
                f::next(host, this)?;
            }
            3 => {
                let removed = f::take(host, &p, CLAY, Some(6))?
                    && f::take(host, &p, COPPER_ORE, Some(4))?
                    && f::take(host, &p, IRON_ORE, Some(2))?;
                if removed {
                    let m = "You hand the clay, copper, and iron to Doric.";
                    f::send_item_dialogue(host, &p, COPPER_ORE, m)?;
                    quest_value(host, &p, DORICS_QUEST, QuestCall::ApiFinish)?;
                    f::goto(host, this, END_DIALOGUE)?;
                }
            }
            50 => {
                let m = "Not to worry, stick at it. Remember, I need 6 clay, 4 copper ore, and 2 iron ore.";
                f::npcl(host, this, F::OldNormal, m)?;
                f::next(host, this)?;
            }
            51 => {
                let t = [
                    f::topic(F::HalfAsking, "Where can I find those?", 52),
                    f::topic(F::Happy, "Certainly, I'll be right back.", END_DIALOGUE),
                ];
                f::topics(host, this, &t)?;
            }
            52 => {
                let m = "You'll be able to find all those ores in the rocks just inside the Dwarven Mine. Head east from here and you'll find the entrance in the side of Ice Mountain.";
                f::npcl(host, this, F::OldNormal, m)?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
}

impl<H: content::Host> FileBody<H> for DoricDoricsQuestDialogue {
    fn class_name(&self) -> &str {
        "DoricDoricsQuestDialogue"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        match self.d_stage {
            10 => self.start(host, this, false),
            20 => self.start(host, this, true),
            30 => self.give(host, this),
            _ => Ok(()),
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
