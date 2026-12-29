//! `FatherUhrneyDialogue` (content/region/misthalin/lumbridge/quest/therestlessghost/FatherUhrneyDialogue.java).
//! Father Urhney (458), in his Lumbridge Swamp shack: sent by Father Aereck
//! (stage 10) he hands over the Amulet of Ghostspeak (stage 20, the saved game
//! attribute `restless-ghost:urhney`), replaces a lost one afterwards (a
//! Lumbridge diary task), and turns everyone else away.
//!
//! Checked against fixtures/father-uhrney-dialogue
//! (oracle/father-uhrney-dialogue), which compiles the class with
//! RestlessGhost under the quest kit's overlay; docs/restless-ghost.md has the
//! scope. Quest calls are Rune Mysteries' shared service; the game attribute
//! is [`restless_ghost_plugin::Host`]; the diary task the Lumbridge Guide's.
use super::{
    lumbridge_guide_dialogue::{Host as Guide, lumbridge_diary},
    restless_ghost::{AMULET, THE_RESTLESS_GHOST},
    restless_ghost_plugin::{Host as Ghost, SAVE_URHNEY_KEY, URHNEY_KEY},
};
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result, text,
    },
    dialogue_dsl as dsl,
};

/// `getIds()`: Father Urhney.
pub const FATHER_URHNEY: i32 = 458;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.quest.therestlessghost.FatherUhrneyDialogue",
    topic: "father-uhrney-dialogue",
    live: true,
};

/// `FatherUhrneyDialogue`, the registered prototype (ClassScanner: `FatherUhrneyDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(FatherUhrneyDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// DialoguePlugin's `npc(String...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `npc(FacialExpression, String...)`.
fn npc_x<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(x), &lines(l))?;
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
fn me<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn quest<H: content::Host>(host: &mut H, this: &Plugin<H>, call: QuestCall) -> Result<i32> {
    quest_value(host, &me(this)?, THE_RESTLESS_GHOST, call)
}
/// `interpreter.sendItemMessage(552, "Father Urhney hands you an amulet.")`.
fn hands_amulet<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    content::java_plugin::item(host, this, AMULET, "Father Urhney hands you an amulet.")
}
/// `interpreter.sendDialogue("Father Urhney sighs.")`.
fn sighs<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    this.send_dialogue(host, Some(&lines(&["Father Urhney sighs."])))?;
    Ok(())
}
/// `player.getInventory().add(new Item(552[, 1]))`.
fn add_amulet<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    let item = dsl::Host::new_item_amount(host, AMULET, 1)?;
    content::Services::container_add(host, p, Container::Inventory, &item)?;
    Ok(())
}

/// `FatherUhrneyDialogue`.
pub struct FatherUhrneyDialogue;
impl<H: content::Host> PluginBody<H> for FatherUhrneyDialogue {
    fn class_name(&self) -> &str {
        "FatherUhrneyDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![FATHER_URHNEY])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, FatherUhrneyDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        npc_x(host, this, F::Angry, &["Go away! I'm meditating!"])?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        const FRIENDLY: &str = "Well, that's friendly.";
        const REPOSSESS: &str = "I've come to repossess your house.";
        match this.stage() {
            0 => {
                if quest(host, this, QuestCall::Stage)? == 0 {
                    options(host, this, &[FRIENDLY, REPOSSESS])?;
                    to(1);
                } else if quest(host, this, QuestCall::Stage)? == 10 {
                    let l = [FRIENDLY, "Father Aereck sent me to talk to you.", REPOSSESS];
                    options(host, this, &l)?;
                    to(500);
                } else if Ghost::rg_game_attribute_present(host, &me(this)?, URHNEY_KEY)?
                    || quest(host, this, QuestCall::RepositoryIsComplete)? != 0
                {
                    let l = [FRIENDLY, "I've lost the Amulet of Ghostspeak.", REPOSSESS];
                    options(host, this, &l)?;
                    to(514);
                }
            }
            500 => match button {
                1 => {
                    player(host, this, &[FRIENDLY])?;
                    to(10);
                }
                2 => {
                    player(host, this, &["Father Aereck sent me to talk to you."])?;
                    to(501);
                }
                3 => {
                    player(host, this, &[REPOSSESS])?;
                    to(20);
                }
                _ => {}
            },
            501 => {
                let l = [
                    "I suppose I'd better talk to you then. What problems",
                    "has he got himself into this time?",
                ];
                npc_x(host, this, F::Angry, &l)?;
                to(502);
            }
            502 => {
                player(host, this, &["He's got a ghost haunting his graveyard."])?;
                to(503);
            }
            503 => {
                npc_x(host, this, F::Angry, &["Oh, the silly fool."])?;
                to(504);
            }
            504 => {
                let l = [
                    "I leave town for just five months, and ALREADY he",
                    "can't manage.",
                ];
                npc_x(host, this, F::Angry, &l)?;
                to(505);
            }
            505 => {
                npc_x(host, this, F::Sad, &["(sigh)"])?;
                to(506);
            }
            506 => {
                let l = [
                    "Well, I can't go back and exorcise it. I vowed not to",
                    "leave this place. Until I had done a full two years of",
                    "prayer and meditation.",
                ];
                npc_x(host, this, F::Angry, &l)?;
                to(507);
            }
            507 => {
                let l = ["Tell you what I can do though; take this amulet."];
                npc_x(host, this, F::Neutral, &l)?;
                to(508);
            }
            508 => {
                let p = me(this)?;
                if content::Services::container_free_slots(host, &p, Container::Inventory)? == 0 {
                    this.end(host)?;
                    let dispatch = d::Host::dispatch(host, &p)?;
                    let m = "You don't have enough inventory space to accept this amulet.";
                    dsl::Host::dispatch_message(host, dispatch, text(m))?;
                    return Ok(true);
                }
                hands_amulet(host, this)?;
                add_amulet(host, &p)?;
                quest(host, this, QuestCall::SetStage(20))?;
                Ghost::rg_game_set_attribute_bool(host, &p, SAVE_URHNEY_KEY, true)?;
                to(509);
            }
            509 => {
                npc_x(host, this, F::Neutral, &["It is an Amulet of Ghostspeak."])?;
                to(510);
            }
            510 => {
                let l = [
                    "So called, because when you wear it you can speak to",
                    "ghosts. A lot of ghosts are doomed to be ghosts because",
                    "they have left some important task uncompleted.",
                ];
                npc_x(host, this, F::Neutral, &l)?;
                to(511);
            }
            511 => {
                let l = [
                    "Maybe if you know what this task is, you can get rid of",
                    "the ghost. I'm not making any guarantees mind you,",
                    "but it is the best I can do right now.",
                ];
                npc_x(host, this, F::Neutral, &l)?;
                to(512);
            }
            512 => {
                player(host, this, &["Thank you. I'll give it a try!"])?;
                to(513);
            }
            513 | 518 | 523 | 12 | 105 | 201 => this.end(host)?,
            514 => match button {
                1 => {
                    player(host, this, &[FRIENDLY])?;
                    to(10);
                }
                2 => {
                    let l = ["I've lost the Amulet of Ghostspeak."];
                    this.player_expr(host, Some(F::Neutral), &lines(&l))?;
                    to(515);
                }
                3 => {
                    player(host, this, &[REPOSSESS])?;
                    to(20);
                }
                _ => {}
            },
            515 => {
                let p = me(this)?;
                let has = |host: &mut H, c: Container| {
                    content::Services::container_contains(host, &p, c, AMULET, 1)
                };
                if has(host, Container::Inventory)? || has(host, Container::Equipment)? {
                    sighs(host, this)?;
                    to(516);
                } else if has(host, Container::Bank)? {
                    sighs(host, this)?;
                    to(517);
                } else {
                    sighs(host, this)?;
                    to(519);
                }
            }
            516 => {
                let l = [
                    "What are you talking about? I can see you've got it",
                    "with you!",
                ];
                npc(host, this, &l)?;
                to(518);
            }
            517 => {
                let l = [
                    "You come here wasting my time... Has it even",
                    "occurred to you to look in your bank? Now GO",
                    "AWAY!",
                ];
                npc_x(host, this, F::Angry, &l)?;
                to(518);
            }
            519 => {
                let l = [
                    "How careless can you get? Those things aren't easy to",
                    "come by you know! It's a good job I've got a spare.",
                ];
                npc_x(host, this, F::Angry, &l)?;
                to(520);
            }
            520 => {
                let p = me(this)?;
                add_amulet(host, &p)?;
                hands_amulet(host, this)?;
                Guide::finish_diary_task(host, &p, lumbridge_diary(), 1, 12)?;
                to(521);
            }
            521 => {
                npc_x(host, this, F::Angry, &["Be more careful this time."])?;
                to(522);
            }
            522 => {
                player(host, this, &["Ok, I'll try to be."])?;
                to(523);
            }
            1 => match button {
                1 => {
                    player(host, this, &[FRIENDLY])?;
                    to(10);
                }
                2 => {
                    player(host, this, &[REPOSSESS])?;
                    to(20);
                }
                _ => {}
            },
            10 => {
                npc(host, this, &["I SAID go AWAY."])?;
                to(11);
            }
            11 => {
                player(host, this, &["Ok, ok... sheesh, what a grouch."])?;
                to(12);
            }
            20 => {
                npc(host, this, &["Under what grounds???"])?;
                to(21);
            }
            21 => {
                let l = [
                    "Repeated failure on mortgage repayments.",
                    "I don't know, I just wanted this house.",
                ];
                options(host, this, &l)?;
                to(22);
            }
            22 => match button {
                1 => {
                    player(host, this, &["Repeated failure on mortgage repayments."])?;
                    to(100);
                }
                2 => {
                    player(host, this, &["I don't know. I just wanted this house..."])?;
                    to(200);
                }
                _ => {}
            },
            100 => {
                npc(host, this, &["What?"])?;
                to(101);
            }
            101 => {
                npc(
                    host,
                    this,
                    &["I don't have a mortgage! I built this house."],
                )?;
                to(102);
            }
            102 => {
                let l = [
                    "Sorry. I must have got the wrong address. All the",
                    "houses look the same around here.",
                ];
                player(host, this, &l)?;
                to(103);
            }
            103 => {
                npc(
                    host,
                    this,
                    &["What? What houses? What ARE you talking about???"],
                )?;
                to(104);
            }
            104 => {
                player(host, this, &["Never mind."])?;
                to(105);
            }
            200 => {
                npc(host, this, &["Oh... go away and stop wasting my time!"])?;
                to(201);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
