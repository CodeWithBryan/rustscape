//! `FatherAereckDialogue` (content/region/misthalin/lumbridge/quest/therestlessghost/FatherAereckDialogue.java).
//! Father Aereck (456), in Lumbridge's church: he starts The Restless Ghost
//! (`quest.start` and the tab synchronised), asks after it at each stage,
//! changes the gravestone (interface 652 and a Lumbridge diary task) and talks
//! about Saradomin.
//!
//! Checked against fixtures/father-aereck-dialogue
//! (oracle/father-aereck-dialogue), which compiles the class with
//! RestlessGhost under the quest kit's overlay; docs/restless-ghost.md has the
//! scope. Quest calls are Rune Mysteries' shared service
//! (`rune_mysteries::Host::rune_quest`); the game attribute read is
//! [`restless_ghost_plugin::Host`]; the gravestone's component is Elnock's
//! `open_component` and the diary task the Lumbridge Guide's.
use super::{
    lumbridge_guide_dialogue::{Host as Guide, lumbridge_diary},
    restless_ghost::THE_RESTLESS_GHOST,
    restless_ghost_plugin::{Host as Ghost, URHNEY_KEY},
};
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        minigame::elnock_inquisitor_dialogue::Host as Components,
    },
    dialogue::{self as d, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Father Aereck.
pub const FATHER_AERECK: i32 = 456;
/// The gravestone interface.
pub const GRAVESTONES: i32 = 652;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.quest.therestlessghost.FatherAereckDialogue",
    topic: "father-aereck-dialogue",
    live: true,
};

/// `FatherAereckDialogue`, the registered prototype (ClassScanner: `FatherAereckDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(FatherAereckDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// DialoguePlugin's `npc(String...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(String...)`.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `options(String...)`.
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
/// `interpreter.sendDialogues(<entity>, null, ...)`.
fn npc_null<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    content::java_plugin::npc(host, this, None, &lines(l))
}
fn player_null<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    content::java_plugin::player(host, this, None, &lines(l))
}
fn me<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `player.getQuestRepository().<call>` for The Restless Ghost.
fn quest<H: content::Host>(host: &mut H, this: &Plugin<H>, call: QuestCall) -> Result<i32> {
    quest_value(host, &me(this)?, THE_RESTLESS_GHOST, call)
}

const MENU_TITLE: &str = "What would you like to say?";
const GRAVESTONE: &str = "Can you change my gravestone now?";
const SARADOMIN: &str = "Who's Saradomin?";
const NICE_PLACE: &str = "Nice place you've got here.";

/// The three topics both menus share (buttons 1 to 3).
fn topic<H: content::Host>(host: &mut H, this: &Plugin<H>, button: i32) -> Result<()> {
    match button {
        1 => {
            npc(
                host,
                this,
                &[
                    "Certainly. All proceeds are donated to the",
                    "Varrockian Guards' Widows & Orphans Fund.",
                ],
            )?;
            this.set_stage(10);
        }
        2 => {
            npc(
                host,
                this,
                &["Surely you have heard of our god, Saradomin?"],
            )?;
            this.set_stage(20);
        }
        3 => {
            npc(
                host,
                this,
                &["It is, isn't it? It was built over two centuries ago."],
            )?;
            this.set_stage(300);
        }
        _ => {}
    }
    Ok(())
}

/// `FatherAereckDialogue`.
pub struct FatherAereckDialogue;
impl<H: content::Host> PluginBody<H> for FatherAereckDialogue {
    fn class_name(&self) -> &str {
        "FatherAereckDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![FATHER_AERECK])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, FatherAereckDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let stage = quest(host, this, QuestCall::Stage)?;
        let (l, next): (&[&str], i32) = match stage {
            10 => {
                npc(host, this, &["Have you got rid of the ghost yet?"])?;
                this.set_stage(520);
                return Ok(true);
            }
            20 => (
                &[
                    "I had a talk with Father Urhney. He has given me this",
                    "funny amulet to talk to the ghost with.",
                ],
                530,
            ),
            30 => (
                &[
                    "I've found out that the ghost's corpse has lost its skull.",
                    "If I can find the skull, the ghost should leave.",
                ],
                540,
            ),
            40 => (&["I've finally found the ghost's skull!"], 550),
            _ => {
                npc(
                    host,
                    this,
                    &[
                        "Welcome to the church of holy Saradomin, my",
                        "friend! What can I do for you today?",
                    ],
                )?;
                this.set_stage(0);
                return Ok(true);
            }
        };
        player(host, this, l)?;
        this.set_stage(next);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            0 => {
                if quest(host, this, QuestCall::RepositoryIsComplete)? != 0 {
                    let l = [GRAVESTONE, SARADOMIN, NICE_PLACE];
                    content::java_plugin::options(host, this, MENU_TITLE, &l)?;
                    to(1);
                } else {
                    let l = [
                        GRAVESTONE,
                        SARADOMIN,
                        NICE_PLACE,
                        "I'm looking for a quest.",
                    ];
                    content::java_plugin::options(host, this, MENU_TITLE, &l)?;
                    to(500);
                }
            }
            500 => {
                if button == 4 {
                    player(host, this, &["I'm looking for a quest."])?;
                    to(505);
                } else {
                    topic(host, this, button)?;
                }
            }
            505 => {
                npc(
                    host,
                    this,
                    &["That's lucky, I need someone to do a quest for me."],
                )?;
                to(506);
            }
            506 => {
                options(
                    host,
                    this,
                    &[
                        "Ok, let me help then.",
                        "Sorry, I don't have time right now.",
                    ],
                )?;
                to(507);
            }
            507 => match button {
                1 => {
                    player(host, this, &["Ok, let me help then."])?;
                    to(510);
                }
                2 => {
                    player(host, this, &["Sorry, I don't have time right now."])?;
                    to(508);
                }
                _ => {}
            },
            508 => {
                npc(
                    host,
                    this,
                    &[
                        "Oh well. If you do have some spare time on your",
                        "hands, come back and talk to me.",
                    ],
                )?;
                to(509);
            }
            509 | 518 | 523 | 531 | 545 | 201 | 254 | 292 | 300 => {
                this.end(host)?;
            }
            510 => {
                quest(host, this, QuestCall::Start)?;
                quest(host, this, QuestCall::SyncTab)?;
                npc(
                    host,
                    this,
                    &[
                        "Thank you. The problem is, there is a ghost in the",
                        "church graveyard. I would like you to get rid of it.",
                    ],
                )?;
                to(511);
            }
            511 => {
                npc(
                    host,
                    this,
                    &[
                        "If you need any help, my friend Father Urhney is an",
                        "expert on ghosts.",
                    ],
                )?;
                to(512);
            }
            512 => {
                npc(
                    host,
                    this,
                    &[
                        "I believe he is currently living as a hermit in Lumbridge",
                        "swamp. He has a little shack in the south-west of the",
                        "swamps.",
                    ],
                )?;
                to(513);
            }
            513 => {
                npc(
                    host,
                    this,
                    &[
                        "Exit the graveyard through the south gate to reach the",
                        "swamp. I'm sure if you told him that I sent you he'd",
                        "be willing to help.",
                    ],
                )?;
                to(514);
            }
            514 => {
                npc(
                    host,
                    this,
                    &[
                        "My name is Father Aereck by the way. Pleased to",
                        "meet you.",
                    ],
                )?;
                to(515);
            }
            515 => {
                player(host, this, &["Likewise."])?;
                to(516);
            }
            516 => {
                npc(
                    host,
                    this,
                    &[
                        "Take care travelling through the swamps, I have heard",
                        "they can be quite dangerous.",
                    ],
                )?;
                to(517);
            }
            517 => {
                player(host, this, &["I will, thanks."])?;
                to(518);
            }
            520 => {
                // With the attribute: an empty branch (the stage stays 520).
                if !Ghost::rg_game_attribute_present(host, &me(this)?, URHNEY_KEY)? {
                    player(host, this, &["I can't find Father Urhney at the moment."])?;
                    to(521);
                }
            }
            521 => {
                npc(
                    host,
                    this,
                    &[
                        "Well, you can get to the swamp he lives in by going",
                        "south through the cemetery.",
                    ],
                )?;
                to(522);
            }
            522 => {
                npc(
                    host,
                    this,
                    &[
                        "You'll have to go right into the western depths of the",
                        "swamp, near the coastline. That is where his house is.",
                    ],
                )?;
                to(523);
            }
            530 => {
                npc(
                    host,
                    this,
                    &[
                        "I always wondered what that amulet was... Well, I hope",
                        "it's useful. Tell me when you get rid of the ghost!",
                    ],
                )?;
                to(531);
            }
            540 => {
                npc(host, this, &["That WOULD explain it."])?;
                to(541);
            }
            541 => {
                npc(host, this, &["Hmmmmm. Well, I haven't seen any skulls."])?;
                to(542);
            }
            542 => {
                player(host, this, &["Yes, I think a warlock has stolen it."])?;
                to(543);
            }
            543 => {
                npc(host, this, &["I hate warlocks."])?;
                to(544);
            }
            544 => {
                npc(host, this, &["Ah well, good luck!"])?;
                to(545);
            }
            550 => {
                npc(
                    host,
                    this,
                    &[
                        "Great! Put it in the ghost's coffin and see what",
                        "happens!",
                    ],
                )?;
                to(545);
            }
            1 => topic(host, this, button)?,
            10 => {
                this.end(host)?;
                let p = me(this)?;
                Components::open_component(host, &p, GRAVESTONES)?;
                Guide::finish_diary_task(host, &p, lumbridge_diary(), 0, 15)?;
            }
            20 => {
                npc(
                    host,
                    this,
                    &[
                        "He who created the forces of goodness and purity in this",
                        "world? I cannot believe your ignorance!",
                    ],
                )?;
                to(21);
            }
            21 => {
                npc(
                    host,
                    this,
                    &[
                        "This is the god with more followers than any other ...at",
                        "least in this part of the world.",
                    ],
                )?;
                to(22);
            }
            22 => {
                npc(
                    host,
                    this,
                    &[
                        "He who forged the world as we know it, along with his",
                        "brothers Guthix and Zamorak?",
                    ],
                )?;
                to(23);
            }
            23 => {
                options(
                    host,
                    this,
                    &["Oh, THAT Saradomin.", "Oh, sorry, I'm not from this world."],
                )?;
                to(24);
            }
            24 => match button {
                1 => {
                    npc(host, this, &["There is only one Saradomin."])?;
                    to(200);
                }
                2 => {
                    npc(host, this, &["..."])?;
                    to(250);
                }
                _ => {}
            },
            200 => {
                player(
                    host,
                    this,
                    &["Yeah. I, uh, thought you said something else."],
                )?;
                to(201);
            }
            250 => {
                npc(host, this, &["That's...strange."])?;
                to(251);
            }
            251 => {
                npc(
                    host,
                    this,
                    &[
                        "I thought things not from this world were all, you know,",
                        "slime and tentacles.",
                    ],
                )?;
                to(270);
            }
            270 => {
                options(host, this, &["Not me.", "I am! Do you like my disguise?"])?;
                to(271);
            }
            271 => match button {
                1 => {
                    npc(
                        host,
                        this,
                        &[
                            "Well, I can see that. Still, there's something special about",
                            "you.",
                        ],
                    )?;
                    to(253);
                }
                2 => {
                    npc(
                        host,
                        this,
                        &[
                            "Argh! Avaunt, foul creature from another dimension!",
                            "Avaunt! Begone in the name of Saradomin!",
                        ],
                    )?;
                    to(291);
                }
                _ => {}
            },
            291 => {
                player(host, this, &["Okay, okay, I was only joking!"])?;
                to(292);
            }
            253 => {
                player(host, this, &["Thanks, I think."])?;
                to(254);
            }
            // Never reached: no stage leads to 570.
            570 => {
                player_null(host, this, &["Yes, I have!"])?;
                to(571);
            }
            571 => {
                npc_null(
                    host,
                    this,
                    &[
                        "Thank you for getting rid of that awful ghost for me!",
                        "May Saradomin always smile upon you!",
                    ],
                )?;
                to(572);
            }
            572 => {
                player_null(host, this, &["I'm looking for a new quest."])?;
                to(573);
            }
            573 => {
                npc_null(host, this, &["Sorry, I only had the one quest."])?;
                to(300);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
