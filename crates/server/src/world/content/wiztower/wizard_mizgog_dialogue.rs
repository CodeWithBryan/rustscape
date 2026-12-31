//! `WizardTowerPlugin.WizardMizgogDialogue`
//! (content/region/misthalin/wiztower/handlers/WizardTowerPlugin.java).
//! Wizard Mizgog (706), on the Wizards' Tower's top floor: Imp Catcher's
//! start (stage 0: the three demands, "I'll try" starts it), the beads
//! (stage 10: none, some, or all four handed over, then a 3-tick pulse that
//! finishes the quest) and his two answers after it (100).
//!
//! The class is not scanned: WizardTowerPlugin's `newInstance` registers it,
//! so [`DEFINED_BY`] names WizardTowerPlugin.
//!
//! Checked against fixtures/wizard-mizgog-dialogue
//! (oracle/wizard-mizgog-dialogue), which compiles WizardTowerPlugin with
//! the original Quest, QuestRepository and ImpCatcher under a copy of the
//! quest kit's overlay; docs/imp-catcher.md has the scope.
use super::imp_catcher::{BLACK_BEAD, IMP_CATCHER, RED_BEAD, WHITE_BEAD, YELLOW_BEAD};
use crate::world::{
    content::{
        self, Actor, Anim, Container,
        lumbridge::rune_mysteries::{self as rm, QuestCall, quest_value},
        pisc::mathias_flaconry_dialogue::Host as Removal,
    },
    dialogue::{self as d, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// `WizardMizgogDialogue.getIds()`: Wizard Mizgog.
pub const MIZGOG: i32 = 706;
/// `ANIMATION`: `new Animation(4285)`.
pub const ANIMATION: i32 = 4285;
/// Where he faces as he takes the beads: his table.
pub const TABLE: [i32; 3] = [3102, 3163, 2];
/// The finishing pulse's delay (`new Pulse(3, player)`).
pub const FINISH_DELAY: i32 = 3;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.wiztower.handlers.WizardTowerPlugin$WizardMizgogDialogue",
    topic: "wizard-mizgog-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class
/// (ClassScanner.definePlugin).
pub const DEFINED_BY: &str = "content.region.misthalin.wiztower.handlers.WizardTowerPlugin";

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// `npc.faceLocation(Location.create(x, y, z))`.
    fn mz_npc_face_location(&mut self, npc: &Self::Npc, at: [i32; 3]) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(3, player) { quest.finish(player);
    /// syncronizeTab; true })`: [`finish_pulse`] once, three ticks later,
    /// unless the player has left.
    fn mz_submit_finish_pulse(&mut self, player: &NodeHandle) -> Result<()>;
}

/// `WizardMizgogDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(WizardMizgogDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, IMP_CATCHER, call)
}
/// `player.getInventory().containsItem(BEAD)` of a static Item constant.
fn holds<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    let item = content::lumbridge::tutors::Host::constant_item(host, id, 1)?;
    content::Services::container_contains_item(host, p, Container::Inventory, &item)
}
/// `player.getInventory().containItems(ids...)`: `contains(id, 1)` of each.
fn contain_items<H: content::Host>(host: &mut H, p: &NodeHandle, ids: &[i32]) -> Result<bool> {
    for &id in ids {
        if !content::Services::container_contains(host, p, Container::Inventory, id, 1)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The finishing pulse's `pulse()`: `quest.finish(player)`, then
/// `syncronizeTab`; true.
pub fn finish_pulse<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    quest(host, p, QuestCall::Finish)?;
    quest(host, p, QuestCall::SyncTab)?;
    Ok(true)
}

/// `WizardMizgogDialogue`.
pub struct WizardMizgogDialogue;
impl<H: content::Host> PluginBody<H> for WizardMizgogDialogue {
    fn class_name(&self) -> &str {
        "WizardMizgogDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MIZGOG])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, WizardMizgogDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        quest(host, &p, QuestCall::Get)?;
        match quest(host, &p, QuestCall::Stage)? {
            0 => {
                say(host, this, &["Give me a quest!"])?;
                this.set_stage(0);
            }
            10 => {
                npc(host, this, &["So how are you doing finding my beads?"])?;
                this.set_stage(0);
            }
            100 => {
                let l = [
                    "Got any more quests?",
                    "Do you know any interesting spells you could teach me?",
                ];
                options(host, this, &l)?;
                this.set_stage(0);
            }
            _ => {}
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        quest(host, &p, QuestCall::Get)?;
        let to = |stage: i32| this.set_stage(stage);
        match quest(host, &p, QuestCall::Stage)? {
            0 => match this.stage() {
                0 => {
                    npc(host, this, &["Give me a quest what?"])?;
                    to(1);
                }
                1 => {
                    let l = [
                        "Give me a quest please.",
                        "Give me a quest or else!",
                        "Just stop messing around and give me a quest!",
                    ];
                    options(host, this, &l)?;
                    to(2);
                }
                2 => match button {
                    1 => {
                        say(host, this, &["Give me a quest please."])?;
                        to(10);
                    }
                    2 => {
                        say(host, this, &["Give me a quest or else!"])?;
                        to(20);
                    }
                    3 => {
                        let l = ["Just stop messing around and give me a quest!"];
                        say(host, this, &l)?;
                        to(30);
                    }
                    _ => {}
                },
                10 => {
                    let l = [
                        "Well seeing as you asked nicely... I could do with some",
                        "help.",
                    ];
                    npc(host, this, &l)?;
                    to(11);
                }
                11 => {
                    let l = [
                        "The wizard Grayzag next door decided he didn't like",
                        "me so he enlisted an army of hundreds of imps.",
                    ];
                    npc(host, this, &l)?;
                    to(12);
                }
                12 => {
                    let l = [
                        "The imps stole all sorts of my things. Most of these",
                        "things I don't really care about, just eggs and balls of",
                        "string and things.",
                    ];
                    npc(host, this, &l)?;
                    to(13);
                }
                13 => {
                    let l = [
                        "But they stole my four magical beads. There was a red",
                        "one, a yellow one, a black one, and a white one.",
                    ];
                    npc(host, this, &l)?;
                    to(14);
                }
                14 => {
                    let l = [
                        "These imps have now spread out all over the kingdom.",
                        "Could you get my beads back for me?",
                    ];
                    npc(host, this, &l)?;
                    to(15);
                }
                15 => {
                    let l = ["I'll try", "I've better things to do than chase imps."];
                    options(host, this, &l)?;
                    to(16);
                }
                16 => match button {
                    1 => {
                        say(host, this, &["I'll try."])?;
                        to(17);
                    }
                    2 => {
                        say(host, this, &["I've better things to do than chase imps."])?;
                        to(18);
                    }
                    _ => {}
                },
                17 => {
                    npc(host, this, &["That's great, thank you."])?;
                    to(19);
                }
                19 => {
                    quest(host, &p, QuestCall::Start)?;
                    quest(host, &p, QuestCall::SyncTab)?;
                    this.end(host)?;
                }
                18 | 22 | 31 => this.end(host)?,
                20 => {
                    npc(host, this, &["Or else what? You'll attack me?"])?;
                    to(21);
                }
                21 => {
                    npc(host, this, &["Hahaha!"])?;
                    to(22);
                }
                30 => {
                    npc(host, this, &["Ah now you're assuming I have one to give."])?;
                    to(31);
                }
                _ => {}
            },
            10 => match this.stage() {
                0 => {
                    let all = [BLACK_BEAD, RED_BEAD, YELLOW_BEAD, WHITE_BEAD];
                    if contain_items(host, &p, &all)? {
                        let l = ["I've got all four beads. It was hard work I can tell you."];
                        say(host, this, &l)?;
                        to(5);
                    } else if !holds(host, &p, WHITE_BEAD)?
                        && !holds(host, &p, RED_BEAD)?
                        && !holds(host, &p, YELLOW_BEAD)?
                        && !holds(host, &p, BLACK_BEAD)?
                    {
                        say(host, this, &["I've not found any yet."])?;
                        to(1);
                    } else {
                        say(host, this, &["I have found some of your beads."])?;
                        to(3);
                    }
                }
                1 => {
                    let l = [
                        "Well get on with it. I've lost a white bead, a read bead, a",
                        "black bead, and a yellow bead. Go kill some imps!",
                    ];
                    npc(host, this, &l)?;
                    to(2);
                }
                2 | 4 => this.end(host)?,
                3 => {
                    let l = [
                        "Come back when you have them all. The colour of the",
                        "four beads that I need are red, yellow, black, and white.",
                        "Go chase some imps!",
                    ];
                    npc(host, this, &l)?;
                    to(4);
                }
                5 => {
                    let l = [
                        "Give them here and I'll check that they really are MY",
                        "beads, before I give you your reward. You'll like it, it's",
                        "an amulet of accuracy.",
                    ];
                    npc(host, this, &l)?;
                    to(6);
                }
                6 => {
                    let l = lines(&["You give four coloured beads to Wizard Mizgog."]);
                    this.send_dialogue(host, Some(&l))?;
                    to(7);
                }
                7 => {
                    this.end(host)?;
                    // remove(BLACK_BEAD, WHITE_BEAD, RED_BEAD, YELLOW_BEAD): the
                    // original body of remove(Item...) over the constants.
                    let mut removed = true;
                    for id in [BLACK_BEAD, WHITE_BEAD, RED_BEAD, YELLOW_BEAD] {
                        let item = content::lumbridge::tutors::Host::constant_item(host, id, 1)?;
                        if !Removal::container_remove_fire(
                            host,
                            &p,
                            Container::Inventory,
                            &item,
                            false,
                        )? {
                            removed = false;
                        }
                    }
                    Removal::container_update(host, &p, Container::Inventory)?;
                    if removed {
                        rm::Host::lock_player(host, &p, 7)?;
                        let n = this.npc().ok_or(Error::Null)?;
                        Host::mz_npc_face_location(host, &n, TABLE)?;
                        content::Services::animate(host, Actor::Npc(&n), Anim::new(ANIMATION))?;
                        Host::mz_submit_finish_pulse(host, &p)?;
                    }
                }
                _ => {}
            },
            100 => match this.stage() {
                0 => match button {
                    1 => {
                        say(host, this, &["Got any more quests?"])?;
                        to(10);
                    }
                    2 => {
                        let l = ["Do you know any interesting spells you could teach me?"];
                        say(host, this, &l)?;
                        to(20);
                    }
                    _ => {}
                },
                10 => {
                    npc(
                        host,
                        this,
                        &["No, everything is good with the world today."],
                    )?;
                    to(11);
                }
                11 => this.end(host)?,
                20 => {
                    let l = [
                        "I don't think so, the type of magic I study involves",
                        "years of meditation and research.",
                    ];
                    npc(host, this, &l)?;
                    to(11);
                }
                _ => {}
            },
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
