//! `ThormacDialogue` (content/region/kandarin/dialogue/ThormacDialogue.kt) and the Scorpion Catcher file it opens,
//! `SCThormacDialogue` (content/region/kandarin/quest/scorpioncatcher/SCThormacDialogue.kt). Thormac the Sorcerer
//! (389), in the Sorcerer's Tower south-west of Catherby, Scorpion Catcher's giver: before the quest is complete the
//! file (the offer, the cage and `startQuest`; a lost cage replaced; the three scorpions taken back and
//! `finishQuest`); after it his thanks and the battlestaff enchanting (component 332).
//!
//! Checked against fixtures/thormac-dialogue (oracle/thormac-dialogue, over the dialogue kit with the quest kit's
//! overlay and ScorpionCatcher registered); docs/scorpion-catcher.md has the scope. The component is Elnock's
//! `open_component`; everything else is a shared service.
use super::scorpion_catcher::{
    ATTRIBUTE_BARB, ATTRIBUTE_MONK, ATTRIBUTE_TAVERLEY, SCORPION_CAGE, SCORPION_CATCHER,
};
use crate::world::{
    content::{
        self, Container,
        burthorpe::files as f,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        minigame::elnock_inquisitor_dialogue::Host as Components,
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, Error, FacialExpression as F, File, FileBody, NodeHandle,
        Plugin, PluginBody, Result, START_DIALOGUE, Target, Topic, TopicData, text,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.THORMAC_389`.
pub const THORMAC: i32 = 389;
/// `Items.SCORPION_CAGE_456` (empty) to `_462`: the cages with fewer than three scorpions.
pub const EMPTY_CAGE: i32 = 456;
pub const PARTIAL_CAGES: [i32; 7] = [456, 457, 458, 459, 460, 461, 462];
/// The enchanting interface.
pub const ENCHANT_COMPONENT: i32 = 332;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.dialogue.ThormacDialogue",
    topic: "thormac-dialogue",
    live: true,
};

/// `ThormacDialogue`, the registered prototype (ClassScanner: `ThormacDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ThormacDialogue)
}

const COMPLETED_QUEST: i32 = 1000;
const ENCHANT_DIALOGUE: i32 = 2000;

/// `Topic(expression, text, stage)`.
fn topic<H: d::Host>(expr: F, message: &str, stage: i32) -> Topic<H> {
    Topic::new(TopicData {
        expr,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player: false,
        show_condition: None,
    })
}

/// `ThormacDialogue`.
pub struct ThormacDialogue;
impl<H: content::Host> PluginBody<H> for ThormacDialogue {
    fn class_name(&self) -> &str {
        "ThormacDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![THORMAC])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        // No override: DialoguePlugin's reflective newInstance.
        content::ardougne::pc::new_instance(host, player, ThormacDialogue)
    }
    /// `npc = args[0] as NPC`; the thanks once the quest is complete, else the file with the stage.
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        }
        let p = this.player().ok_or(Error::Null)?;
        if quest_value(host, &p, SCORPION_CATCHER, QuestCall::ApiIsComplete)? != 0 {
            let l = content::java_plugin::lines(&["Thank you for rescuing my scorpions."]);
            this.npc_expr(host, Some(F::Happy), &l)?;
            this.set_stage(COMPLETED_QUEST);
        } else {
            let quest_stage = quest_value(host, &p, SCORPION_CATCHER, QuestCall::ApiStage)?;
            let file = File::new(SCThormacDialogue { quest_stage });
            let npc = this.npc().map_or(Arg::Null, Arg::Npc);
            api::open_dialogue(host, &p, &Dialogue::File(file), &[npc])?;
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        match this.stage() {
            COMPLETED_QUEST => {
                let t = [
                    topic(F::Happy, "That's okay.", END_DIALOGUE),
                    topic(
                        F::Neutral,
                        "You said you'd enchant my battlestaff for me",
                        ENCHANT_DIALOGUE,
                    ),
                ];
                this.show_topics(host, &t)?;
            }
            ENCHANT_DIALOGUE => {
                let m = text(
                    "Yes, it'll cost you 40,000 coins for the materials needed though. Which sort of staff did you want enchanting?",
                );
                this.npcl(host, Some(F::Happy), Some(&m))?;
                this.set_stage(ENCHANT_DIALOGUE + 1);
            }
            2001 => {
                this.end(host)?;
                let p = this.player().ok_or(Error::Null)?;
                Components::open_component(host, &p, ENCHANT_COMPONENT)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `SCThormacDialogue(questStage)`.
pub struct SCThormacDialogue {
    pub quest_stage: i32,
}

const ASK_FOR_HELP: i32 = 10;
const HOW_TO_CATCH: i32 = 30;
const WHY_SHOULD_I_START: i32 = 50;
const WAITING_FOR_SCORPIONS: i32 = 100;
const GIVE_ANOTHER_CAGE: i32 = 110;
const GOT_THEM_ALL: i32 = 200;
const FULL_INVENTORY: i32 = 300;

/// The three caught attributes, removed (`player.removeAttribute`).
fn forget<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    for key in [ATTRIBUTE_TAVERLEY, ATTRIBUTE_BARB, ATTRIBUTE_MONK] {
        host.remove_attribute_key(p, key)?;
    }
    Ok(())
}

impl<H: content::Host> FileBody<H> for SCThormacDialogue {
    fn class_name(&self) -> &str {
        "SCThormacDialogue"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = f::player_of(this)?;
        let nl = |host: &mut H, x: F, m: &str| f::npcl(host, this, x, m);
        let pl = |host: &mut H, x: F, m: &str| f::playerl(host, this, x, m);
        let next = |host: &mut H| f::next(host, this);
        let goto = |host: &mut H, to: i32| f::goto(host, this, to);
        match this.stage(host)? {
            START_DIALOGUE => {
                if self.quest_stage == 0 {
                    nl(
                        host,
                        F::Friendly,
                        "Hello I am Thormac the Sorcerer, I don't suppose you could be of assistance to me?",
                    )?;
                    goto(host, ASK_FOR_HELP)?;
                } else {
                    nl(host, F::Neutral, "How goes your quest?")?;
                    let all = host
                        .api_has_an_item(&p, &[SCORPION_CAGE], false, false)?
                        .is_some();
                    goto(
                        host,
                        if all {
                            GOT_THEM_ALL
                        } else {
                            WAITING_FOR_SCORPIONS
                        },
                    )?;
                }
            }
            ASK_FOR_HELP => f::topics(
                host,
                this,
                &[
                    topic(
                        F::Happy,
                        "What do you need assistance with?",
                        ASK_FOR_HELP + 1,
                    ),
                    topic(F::Neutral, "I'm a little busy.", END_DIALOGUE),
                ],
            )?,
            11 => {
                nl(
                    host,
                    F::Worried,
                    " I've lost my pet scorpions. They're lesser Kharid scorpions, a very rare breed.",
                )?;
                next(host)?;
            }
            12 => {
                nl(
                    host,
                    F::Worried,
                    "I left their cage door open, now I don't know where they've gone.",
                )?;
                next(host)?;
            }
            13 => {
                let name = String::from_utf16_lossy(&content::Services::server_name(host)?);
                let m = format!(
                    "There's three of them, and they're quick little beasties. They're all over {name}."
                );
                nl(host, F::Worried, &m)?;
                next(host)?;
            }
            14 => f::topics(
                host,
                this,
                &[
                    topic(
                        F::Asking,
                        "So how would I go about catching them then?",
                        HOW_TO_CATCH,
                    ),
                    topic(F::Asking, "What's in it for me?", WHY_SHOULD_I_START),
                    topic(F::Neutral, "I'm not interested then.", END_DIALOGUE),
                ],
            )?,
            WHY_SHOULD_I_START => {
                nl(
                    host,
                    F::Worried,
                    "Well I suppose I can aid you with my skills as a staff sorcerer. Most battlestaffs around here are a bit puny. I can beef them up for you a bit.",
                )?;
                // The quest stage read again: this talk may have started it.
                if quest_value(host, &p, SCORPION_CATCHER, QuestCall::ApiStage)? == 0 {
                    next(host)?;
                } else {
                    goto(host, END_DIALOGUE)?;
                }
            }
            51 => f::topics(
                host,
                this,
                &[
                    topic(
                        F::Asking,
                        "So how would I go about catching them then?",
                        HOW_TO_CATCH,
                    ),
                    topic(F::Neutral, "I'm not interested then.", END_DIALOGUE),
                ],
            )?,
            HOW_TO_CATCH => {
                nl(
                    host,
                    F::Worried,
                    "Well I have a scorpion cage here which you can use to catch them in.",
                )?;
                let cage = d::Host::new_item(host, EMPTY_CAGE)?;
                if host.api_has_space_for(&p, &cage)? {
                    next(host)?;
                } else {
                    goto(host, FULL_INVENTORY)?;
                }
            }
            31 => {
                f::send_item_dialogue(host, &p, EMPTY_CAGE, "Thormac gives you a cage.")?;
                next(host)?;
                quest_value(host, &p, SCORPION_CATCHER, QuestCall::ApiStart)?;
                host.api_add_item_or_drop(&p, EMPTY_CAGE, 1)?;
            }
            32 => {
                nl(
                    host,
                    F::Worried,
                    "If you go up to the village of Seers, to the North of here, one of them will be able to tell you where the scorpions are now.",
                )?;
                next(host)?;
            }
            33 => f::topics(
                host,
                this,
                &[
                    topic(F::Asking, "What's in it for me?", WHY_SHOULD_I_START),
                    topic(F::Neutral, "Ok, I will do it then.", END_DIALOGUE),
                ],
            )?,
            WAITING_FOR_SCORPIONS => {
                if host
                    .api_has_an_item(&p, &PARTIAL_CAGES, false, false)?
                    .is_none()
                {
                    pl(host, F::Sad, "I've lost my cage.")?;
                    goto(host, GIVE_ANOTHER_CAGE)?;
                } else {
                    pl(host, F::Neutral, "I've not caught all the scorpions yet.")?;
                    next(host)?;
                }
            }
            101 => {
                nl(
                    host,
                    F::Worried,
                    "Well remember to go speak to the Seers North of here, if you need any help.",
                )?;
                goto(host, END_DIALOGUE)?;
            }
            GIVE_ANOTHER_CAGE => {
                let cage = d::Host::new_item(host, EMPTY_CAGE)?;
                host.container_add(&p, Container::Inventory, &cage)?;
                forget(host, &p)?;
                nl(
                    host,
                    F::Neutral,
                    "Ok, here's another cage. You're almost as bad at losing things as me.",
                )?;
                goto(host, END_DIALOGUE)?;
            }
            GOT_THEM_ALL => {
                this.playerl_plain(host, Some(&text("I have retrieved all your scorpions.")))?;
                next(host)?;
            }
            201 => {
                nl(host, F::Happy, "Aha, my little scorpions home at last!")?;
                next(host)?;
                let cage = d::Host::new_item(host, SCORPION_CAGE)?;
                host.container_remove(&p, Container::Inventory, &cage)?;
                forget(host, &p)?;
            }
            202 => {
                this.end(host)?;
                quest_value(host, &p, SCORPION_CATCHER, QuestCall::ApiFinish)?;
            }
            FULL_INVENTORY => {
                this.npcl_plain(host, Some(&text("You don't have space to hold a cage")))?;
                goto(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
}
