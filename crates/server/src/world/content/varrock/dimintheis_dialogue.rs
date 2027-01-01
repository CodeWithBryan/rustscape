//! `DimintheisDialogue` (content/region/misthalin/varrock/quest/familycrest/DimintheisDialogue.kt). Dimintheis
//! (8171) in east Varrock: the family's story and the quest started (stage 10, once `startQuest` allows it); where
//! Caleb is (10, 11); the crest asked after (12 to 19); the whole crest handed over at 20 (`finishQuest` once it is
//! removed); afterwards thanks, or the gauntlets given back (the one the attribute names) with the Varrock diary's
//! task.
//!
//! Checked against fixtures/dimintheis-dialogue (oracle/dimintheis-dialogue), which compiles the class with the
//! original FamilyCrest, Quest and QuestRepository under the quest kit's overlay; docs/family-crest.md has the scope.
use super::family_crest::FAMILY_GAUNTLETS;
use super::fc::{
    self, CHAOS_GAUNTLETS, COOKING_GAUNTLETS, CREST, GOLDSMITH_GAUNTLETS, inc, me, npc, options,
    player,
};
use crate::world::{
    content::{
        self, ApiContainer, ItemArg,
        global::estate_agent_dialogue::varrock_diary,
        lumbridge::{lumbridge_guide_dialogue::Host as Guide, rune_mysteries::QuestCall},
    },
    dialogue::{self as d, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Dimintheis.
pub const DIMINTHEIS: i32 = 8171;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.familycrest.DimintheisDialogue",
    topic: "dimintheis-dialogue",
    live: true,
};

/// `DimintheisDialogue`, the registered prototype (ClassScanner: `DimintheisDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DimintheisDialogue)
}

const NOT_INTERESTED: &str = "I realise it was a lot to ask of a stranger.";
const CHIVALRY: [&str; 2] = [
    "Well, there is a long standing rule of chivalry ",
    "amongst the Varrockian aristocracy,",
];
const SONS: [&str; 2] = [
    "Well, my three sons took it with them ",
    "many years ago when they rode ",
];

/// `DimintheisDialogue`.
pub struct DimintheisDialogue;
impl<H: content::Host> PluginBody<H> for DimintheisDialogue {
    fn class_name(&self) -> &str {
        "DimintheisDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![DIMINTHEIS])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, DimintheisDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = me(this)?;
        let stage = fc::quest(host, &p, QuestCall::ApiStage)?;
        let complete = fc::quest(host, &p, QuestCall::ApiIsComplete)? != 0;
        if stage == 20 && content::Services::api_in_inventory(host, &p, CREST, 1)? {
            player(host, this, &["I have retrieved your crest."])?;
            this.set_stage(5000);
            return Ok(true);
        }
        let held = [
            COOKING_GAUNTLETS,
            GOLDSMITH_GAUNTLETS,
            CHAOS_GAUNTLETS,
            FAMILY_GAUNTLETS,
        ];
        let gauntlets = content::Services::api_has_an_item(host, &p, &held, true, false)?.is_some();
        if complete && gauntlets {
            npc(
                host,
                this,
                &[
                    "Thank you for saving our family honour,  ",
                    "We will never forget you",
                ],
            )?;
            this.set_stage(1000);
            return Ok(true);
        }
        if complete && !gauntlets {
            player(host, this, &["I've lost the gauntlets you gave me"])?;
            this.set_stage(6000);
            return Ok(true);
        }
        match stage {
            0 => {
                npc(
                    host,
                    this,
                    &[
                        "Hello. My name is Dimintheis, ",
                        "of the noble family Fitzharmon.",
                    ],
                )?;
                this.set_stage(1);
            }
            10 | 11 => {
                player(
                    host,
                    this,
                    &["Where did you say I could find your son Caleb again?"],
                )?;
                this.set_stage(3000);
            }
            12..=19 => {
                npc(host, this, &["Have you found my crest yet?"])?;
                this.set_stage(4000);
            }
            _ => {}
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            1 => {
                options(
                    host,
                    this,
                    &[
                        "Why would a nobleman live in a dump like this?",
                        "You're rich then? Can i have some money?",
                        "Hi, i am a bold adventurer.",
                    ],
                )?;
                inc(this);
            }
            2 => match button {
                1 => {
                    npc(
                        host,
                        this,
                        &[
                            "The King has taken my estate from me ",
                            "until such time as I can show my family crest to him.",
                        ],
                    )?;
                    to(3);
                }
                2 => {
                    npc(
                        host,
                        this,
                        &[
                            "Gah! Lousy beggar! ",
                            "Your sort is what's ruining this great land! ",
                            "Why don't you just go and get a ",
                            "job if you need money so badly?",
                        ],
                    )?;
                    to(1000);
                }
                3 => {
                    npc(
                        host,
                        this,
                        &[
                            "An adventurer hmmm? How lucky. I may have an adventure for you. ",
                            "I desperately need my family crest returning to me. ",
                            "It is of utmost importance.",
                        ],
                    )?;
                    to(4);
                }
                _ => {}
            },
            3 => {
                options(
                    host,
                    this,
                    &["Why would he do that?", "So where is this crest?"],
                )?;
                to(5);
            }
            4 => {
                options(
                    host,
                    this,
                    &[
                        "Why are you so desperate for it?",
                        "So where is this crest?",
                        "I'm not interested in that adventure right now",
                    ],
                )?;
                to(6);
            }
            s @ (5 | 6) => match button {
                1 => {
                    npc(host, this, &CHIVALRY)?;
                    to(2000);
                }
                2 => {
                    npc(host, this, &SONS)?;
                    to(2007);
                }
                3 if s == 6 => {
                    npc(host, this, &[NOT_INTERESTED])?;
                    to(1000);
                }
                _ => {}
            },
            2000 => {
                npc(
                    host,
                    this,
                    &[
                        "where each noble family is in possession of a unique crest, ",
                        "which signifies the honour and lineage of the family. ",
                    ],
                )?;
                inc(this);
            }
            2001 => {
                npc(
                    host,
                    this,
                    &[
                        "More than this however, it also represents the ",
                        "lawful rights of each family  to prove their ownership of ",
                        "their wealth and lands. If the family crest is lost,",
                    ],
                )?;
                inc(this);
            }
            2002 => {
                npc(
                    host,
                    this,
                    &[
                        "then the family's estate is handed over to the ",
                        "current monarch until the crest is restored.",
                    ],
                )?;
                inc(this);
            }
            2003 => {
                npc(
                    host,
                    this,
                    &[
                        "This dates back to the times when there was much in-fighting ",
                        "amongst the noble families and their clans, and ",
                        "was introduced as a way of reducing the bloodshed that was ",
                        "devastating the ranks of the ruling classes at that time.",
                    ],
                )?;
                inc(this);
            }
            2004 => {
                npc(
                    host,
                    this,
                    &[
                        "When you captured a rival family's clan, ",
                        "you also captured their lands and wealth.",
                    ],
                )?;
                inc(this);
            }
            2005 => {
                options(
                    host,
                    this,
                    &[
                        "So where is this crest?",
                        "I'm not interested in an adventure right now",
                    ],
                )?;
                inc(this);
            }
            2006 => match button {
                1 => {
                    npc(
                        host,
                        this,
                        &[
                            "Well, my three sons took it ",
                            "with them many years ago when they rode out ",
                        ],
                    )?;
                    inc(this);
                }
                2 => {
                    npc(host, this, &[NOT_INTERESTED])?;
                    to(1000);
                }
                _ => {}
            },
            2007 => {
                npc(
                    host,
                    this,
                    &[
                        "to fight in the war against the undead necromancer ",
                        "and his army in the battle to save Varrock.",
                    ],
                )?;
                inc(this);
            }
            2008 => {
                npc(
                    host,
                    this,
                    &[
                        "For many years I had assumed them all dead, ",
                        "as I had heard no word from them.",
                    ],
                )?;
                inc(this);
            }
            2009 => {
                npc(
                    host,
                    this,
                    &[
                        "Recently I heard that my son Caleb is alive and well, ",
                        "trying to earn his fortune as a great fish chef in Catherby.",
                    ],
                )?;
                inc(this);
            }
            2010 => {
                options(
                    host,
                    this,
                    &[
                        "Ok, I will help you",
                        "I'm not interested in an adventure right now",
                    ],
                )?;
                inc(this);
            }
            2011 => match button {
                1 => {
                    npc(host, this, &["I thank you greatly adventurer!"])?;
                    inc(this);
                }
                2 => {
                    npc(host, this, &[NOT_INTERESTED])?;
                    to(1000);
                }
                _ => {}
            },
            2012 => {
                let p = me(this)?;
                if fc::quest(host, &p, QuestCall::ApiStart)? != 0 {
                    npc(
                        host,
                        this,
                        &[
                            "If you find Caleb, or my other sons... please... ",
                            "let them know their father still loves them...",
                        ],
                    )?;
                } else {
                    npc(
                        host,
                        this,
                        &["But im sorry, but you cannot help me right now"],
                    )?;
                }
                to(1000);
            }
            3000 => {
                npc(
                    host,
                    this,
                    &[
                        "The only thing I have heard of my son Caleb ",
                        "is that he is trying to earn his fortune as a great fish chef.",
                    ],
                )?;
                inc(this);
            }
            3001 => {
                npc(
                    host,
                    this,
                    &[
                        "I believe he is staying with a friend ",
                        "who lives just outside the west gates of Varrock.",
                    ],
                )?;
                to(1000);
            }
            4000 => {
                player(host, this, &["I'm still looking for it"])?;
                to(1000);
            }
            5000 => {
                npc(
                    host,
                    this,
                    &[
                        "Adventurer... I can only thank you for your kindness, ",
                        "although the words are insufficient ",
                        "to express the gratitude I feel!",
                    ],
                )?;
                inc(this);
            }
            5001 => {
                npc(
                    host,
                    this,
                    &[
                        "You are truly a hero in every sense, ",
                        "and perhaps your efforts can begin to ",
                        "patch the wounds that have torn this family apart...",
                    ],
                )?;
                inc(this);
            }
            5002 => {
                npc(
                    host,
                    this,
                    &[
                        "I know not how I can adequately reward you for your efforts... ",
                        "although I do have these mystical gauntlets, ",
                        "a family heirloom that through some power unknown to me, ",
                        "have always returned to the head of the family whenever lost,",
                    ],
                )?;
                inc(this);
            }
            5003 => {
                npc(
                    host,
                    this,
                    &[
                        " or if the owner has died. ",
                        "I will pledge these to you, ",
                        "and if you should lose them return to me, ",
                        "and they will be here.",
                    ],
                )?;
                inc(this);
            }
            5004 => {
                npc(
                    host,
                    this,
                    &[
                        "They can also be granted extra powers. ",
                        "Take them to one of my sons, ",
                        "they should be able to imbue them with a skill for you.",
                    ],
                )?;
                to(1000);
                let p = me(this)?;
                if content::Services::api_remove_item(
                    host,
                    &p,
                    ItemArg::Id(CREST),
                    ApiContainer::Inventory,
                )? {
                    fc::quest(host, &p, QuestCall::ApiFinish)?;
                }
            }
            6000 => {
                npc(host, this, &["Not to worry, here they are"])?;
                to(1000);
                let p = me(this)?;
                let id = fc::gauntlets(host, &p)?;
                content::Services::api_add_item(host, &p, id, 1, ApiContainer::Inventory)?;
                Guide::finish_diary_task(host, &p, varrock_diary(), 2, 9)?;
            }
            1000 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
