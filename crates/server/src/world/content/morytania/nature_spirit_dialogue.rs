//! `NatureSpiritDialogue` (content/region/morytania/quest/naturespirit/NatureSpiritDialogue.kt): the Nature Spirit
//! (1051) in his grotto after the transformation. At 60 he asks for a silver sickle (65), at 65 he blesses it (the
//! `SickleBlessPulse`: 70, then he talks again), at 70 he gives the druid pouch (75), at 75 he asks after the three
//! ghasts and finishes the quest.
//!
//! The plugin reads the quest stage when it is made (`newInstance(player)`), as the original's field does. Checked
//! against fixtures/nature-spirit-dialogue (oracle/nature-spirit-dialogue); docs/nature-spirit.md has the scope.
use super::nature_spirit::{self as ns, GHASTS_KILLED, NATURE_SPIRIT, NsPulse};
use crate::world::{
    content::{
        self,
        burthorpe::files as f,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        Arg, END_DIALOGUE, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
        text,
    },
};

/// `NPCs.NATURE_SPIRIT_1051`.
pub const NATURE_SPIRIT_NPC: i32 = 1051;
/// `Items.SILVER_SICKLE_2961`, `Items.DRUID_POUCH_2957`.
pub const SILVER_SICKLE: i32 = 2961;
pub const DRUID_POUCH_EMPTY: i32 = 2957;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.morytania.quest.naturespirit.NatureSpiritDialogue",
    topic: "nature-spirit-dialogue",
    live: true,
};

/// `NatureSpiritDialogue()`, the registered prototype (no player: its stage field is 0).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(NatureSpiritDialogue { quest_stage: 0 })
}

/// `NatureSpiritDialogue(player)`: `questStage` is read once, when it is made.
pub struct NatureSpiritDialogue {
    quest_stage: i32,
}

fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, m: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&text(m)))?;
    Ok(())
}
fn playerl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, m: &str) -> Result<()> {
    this.playerl(host, Some(x), Some(&text(m)))?;
    Ok(())
}
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &content::java_plugin::lines(l))?;
    Ok(())
}
/// `setQuest(stage)`: `getQuest(NATURE_SPIRIT).setStage(player, stage)`.
fn set_quest<H: content::Host>(host: &mut H, p: &NodeHandle, stage: i32) -> Result<()> {
    quest_value(host, p, NATURE_SPIRIT, QuestCall::SetStage(stage)).map(drop)
}

impl<H: content::Host> PluginBody<H> for NatureSpiritDialogue {
    fn class_name(&self) -> &str {
        "NatureSpiritDialogue"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NATURE_SPIRIT_NPC])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        // `player?.questRepository?.getStage(Quests.NATURE_SPIRIT) ?: 0`.
        let quest_stage = match &player {
            Some(p) => quest_value(host, p, NATURE_SPIRIT, QuestCall::RepositoryStage)?,
            None => 0,
        };
        Plugin::new(host, player, NatureSpiritDialogue { quest_stage }).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        }
        match self.quest_stage {
            60 => npcl(
                host,
                this,
                F::Neutral,
                "Hmm, good, the transformation is complete. Now, my friend, in return for your assistance, I will help you to kill the Ghasts. First bring to me a silver sickle so that I can bless it for you.",
            )?,
            65 => {
                npcl(
                    host,
                    this,
                    F::Neutral,
                    "Have you brought me a silver sickle?",
                )?;
                this.set_stage(100);
            }
            70 => {
                npcl(
                    host,
                    this,
                    F::Neutral,
                    "Now you can go forth and make the swamp bloom. Collect nature's bounty to fill a druids pouch. So armed will the Ghasts be bound to you until, you flee or they are defeated.",
                )?;
                this.set_stage(200);
            }
            75 => {
                npcl(
                    host,
                    this,
                    F::Neutral,
                    "Hello again, my friend. Have you defeated three ghasts as I asked you?",
                )?;
                this.set_stage(300);
            }
            _ => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Welcome to my grotto, friend. Enjoy your visit.",
                )?;
                this.set_stage(END_DIALOGUE);
            }
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = this.player().ok_or(Error::Null)?;
        let n = |host: &mut H, m: &str, to: i32| -> Result<()> {
            npcl(host, this, F::Neutral, m)?;
            this.set_stage(to);
            Ok(())
        };
        let pl = |host: &mut H, m: &str, to: i32| -> Result<()> {
            playerl(host, this, F::Neutral, m)?;
            this.set_stage(to);
            Ok(())
        };
        match this.stage() {
            0 => pl(host, "A silver sickle? What's that?", 1)?,
            1 => {
                n(
                    host,
                    "The sickle is the symbol and weapon of the Druid, you need to construct one of silver so that I can bless it, with its powers you will be able to defeat the Ghasts of Mort Myre.",
                    2,
                )?;
                set_quest(host, &p, 65)?;
            }
            2 => {
                options(
                    host,
                    this,
                    &[
                        "Where would I get a silver sickle?",
                        "What will you do to the silver sickle?",
                        "How can a blessed sickle help me to defeat the Ghasts?",
                        "Ok, thanks.",
                    ],
                )?;
                this.set_stage(3);
            }
            3 => match button {
                1 => pl(host, "Where would I get a silver sickle?", 10)?,
                2 => pl(host, "What will you do to the silver sickle?", 20)?,
                3 => pl(
                    host,
                    "How can a blessed sickle help me to defeat the Ghasts?",
                    30,
                )?,
                4 => pl(host, "Ok, thanks.", END_DIALOGUE)?,
                _ => {}
            },
            10 => n(
                host,
                "You could make one yourself if you're artisan enough. I've heard of a distant sandy place where you can buy the mould that you require, it's similar in many respects to the creating of a holy symbol.",
                2,
            )?,
            20 => n(
                host,
                "Why, I will give it my blessings so that the very swamp in which you stand will blossom and bloom!",
                2,
            )?,
            30 => n(
                host,
                "My blessings will entice nature to bloom in Mort Myre! And then with nature's harvest you can fill a druids pouch and release the Ghasts from their torment.",
                2,
            )?,
            100 => {
                if f::held(host, &p, SILVER_SICKLE, 1)? {
                    playerl(
                        host,
                        this,
                        F::Friendly,
                        "Yes, here it is. What are you going to do with it?",
                    )?;
                    this.set_stage(110);
                } else {
                    pl(host, "No sorry, not yet!", 101)?;
                }
            }
            101 => n(host, "Well, come to me when you have it.", 2)?,
            110 => n(
                host,
                "My friend, I will bless it for you and you will then be able to accomplish great things. Now then, I must cast the enchantment. You can bless a new sickle by dipping it in the holy water of the grotto.",
                111,
            )?,
            111 => {
                this.send_dialogue(
                    host,
                    Some(&content::java_plugin::lines(&[
                        "- The Nature Spirit casts a spell on the player. -",
                    ])),
                )?;
                this.set_stage(112);
            }
            112 => {
                this.end(host)?;
                ns::Host::ns_lock(host, &p, 10)?;
                let spirit = this.npc().ok_or(Error::Null)?;
                ns::Host::ns_submit(host, &p, NsPulse::SickleBless { spirit })?;
            }
            200 => n(
                host,
                "Go forth into Mort Myre and slay three Ghasts. You'll be releasing their souls from Mort Myre.",
                201,
            )?,
            201 => {
                f::send_item_dialogue(
                    host,
                    &p,
                    DRUID_POUCH_EMPTY,
                    "The nature spirit gives you an empty pouch.",
                )?;
                this.set_stage(202);
                set_quest(host, &p, 75)?;
            }
            202 => n(
                host,
                "You'll need this in order to collect together nature's bounty. It will bind the Ghast to you until you flee or it is defeated.",
                END_DIALOGUE,
            )?,
            300 => {
                if ghast_kc(host, &p)? >= 3 {
                    pl(
                        host,
                        "Yes, I've killed all three and their spirits have been released!",
                        350,
                    )?;
                } else {
                    pl(host, "Not yet.", 301)?;
                }
            }
            301 => n(
                host,
                "Well, when you do, please come to me and I'll reward you!",
                302,
            )?,
            302 => {
                options(
                    host,
                    this,
                    &[
                        "How do I get to attack the Ghasts?",
                        "What's this pouch for?",
                        "What can I do with this sickle?",
                        "I've lost my sickle.",
                        "Ok, thanks.",
                    ],
                )?;
                this.set_stage(303);
            }
            303 => match button {
                1 => pl(host, "How do I get to attack the Ghasts?", 310)?,
                2 => pl(host, "What's this pouch for?", 320)?,
                3 => pl(host, "What can I do with this sickle?", 330)?,
                4 => pl(host, "I've lost my sickle.", 340)?,
                5 => pl(host, "Ok, thanks.", END_DIALOGUE)?,
                _ => {}
            },
            310 => n(
                host,
                "Go forth and with the sickle make the swamp bloom. Collect natures bounty to fill a druids pouch. So armed will the Ghasts be bound to you until, you flee or they are defeated.",
                302,
            )?,
            320 => n(
                host,
                "It is for collecting natures bounty, once it contains the blossomed items of the swamp, it will make the Ghasts appear and you can then attack them.",
                302,
            )?,
            330 => n(
                host,
                "You may use it wisely within the area of Mort Myre to affect natures balance and bring forth a bounty of natures harvest. Once collected into the druid pouch will the Ghast be apparent.",
                302,
            )?,
            340 => n(
                host,
                "If you should lose the blessed sickle, simply bring another to my altar of nature and refresh it in the grotto waters.",
                302,
            )?,
            350 => n(
                host,
                "Many thanks my friend, you have completed your quest!",
                351,
            )?,
            351 => {
                this.end(host)?;
                quest_value(host, &p, NATURE_SPIRIT, QuestCall::Finish)?;
            }
            _ => {}
        }
        Ok(true)
    }
}

/// `NSUtils.getGhastKC(player)`: `getAttribute(player, "ns:ghasts_killed", 0) as Int`.
pub fn ghast_kc<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    content::everyday::get_attribute_int(host, p, GHASTS_KILLED, 0)
}
