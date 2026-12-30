//! `CharlieTheTrampDialogue` (content/region/misthalin/varrock/quest/shieldofarrav/CharlieTheTrampDialogue.kt).
//! Charlie the Tramp (641), by the Blue Moon Inn's alley: spare change (a
//! coin taken), and the Black Arm Gang down the alley, which starts Shield
//! of Arrav at stage 50 (or sets 50 for a player in neither gang).
//!
//! Checked against fixtures/charlie-the-tramp-dialogue
//! (oracle/charlie-the-tramp-dialogue); docs/shield-of-arrav.md has the
//! scope. Every call is a shared service ([`super::arrav`]). Its stages 201
//! to 221 and 291 to 320 are reached by no transition (the coin's branch
//! ends the dialogue at once), as in the original.
use super::arrav as a;
use crate::world::{
    content::{self, Container, lumbridge::rune_mysteries::QuestCall},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result, text},
    dialogue_dsl,
};

/// `getIds()`: `NPCs.CHARLIE_THE_TRAMP_641`.
pub const CHARLIE_THE_TRAMP: i32 = 641;
/// `Items.COINS_995`.
pub const COINS: i32 = 995;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.shieldofarrav.CharlieTheTrampDialogue",
    topic: "charlie-the-tramp-dialogue",
    live: true,
};

/// `CharlieTheTrampDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CharlieTheTrampDialogue)
}

/// `CharlieTheTrampDialogue`.
pub struct CharlieTheTrampDialogue;

fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(x), &a::lines(l))?;
    Ok(())
}
fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, m: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&text(m)))?;
    Ok(())
}
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.player_expr(host, Some(x), &a::lines(l))?;
    Ok(())
}

impl CharlieTheTrampDialogue {
    fn step<H: content::Host>(
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        let to = |s: i32| this.set_stage(s);
        let next = || this.set_stage(this.stage() + 1);
        match this.stage() {
            0 => {
                let l = [
                    "Who are you?",
                    "Sorry, I haven't got any.",
                    "Go get a job!",
                    "Ok. Here you go.",
                    "Is there anything down this alleyway?",
                ];
                a::options(host, this, &l)?;
                next();
            }
            1 => match button {
                1 => {
                    say(host, this, F::HalfThinking, &["Who are you?"])?;
                    to(50);
                }
                2 => {
                    say(host, this, F::Neutral, &["Sorry, I haven't got any."])?;
                    to(100);
                }
                3 => {
                    say(host, this, F::Annoyed, &["Go get a job!"])?;
                    to(150);
                }
                4 => {
                    say(host, this, F::Annoyed, &["Ok. Here you go."])?;
                    to(200);
                }
                5 => {
                    say(
                        host,
                        this,
                        F::Annoyed,
                        &["Is there anything down this alleyway?"],
                    )?;
                    to(250);
                }
                _ => {}
            },
            50 => {
                let m = "Charles. Charles E. Trampin' at your service. Now, about that change you were going to give me...";
                npcl(host, this, F::Friendly, m)?;
                to(0);
            }
            100 => {
                npc(host, this, F::Sad, &["Thanks anyways!"])?;
                to(99);
            }
            150 => {
                npc(
                    host,
                    this,
                    F::Annoyed,
                    &["You startin? I hope your nose falls off!"],
                )?;
                to(99);
            }
            200 => {
                if content::Services::container_contains(host, p, Container::Inventory, COINS, 1)? {
                    let coin = dialogue_dsl::Host::new_item_amount(host, COINS, 1)?;
                    content::Services::container_remove(host, p, Container::Inventory, &coin)?;
                    this.end(host)?;
                } else {
                    this.send_dialogue(
                        host,
                        Some(&a::lines(&["You need one coin to give away."])),
                    )?;
                    to(99);
                }
            }
            201 => {
                npc(host, this, F::Happy, &["Hey, thanks a lot!"])?;
                next();
            }
            202 => {
                let l = [
                    "No problem.",
                    "Don't I get some sort of quest hint or something now?",
                ];
                a::options(host, this, &l)?;
                next();
            }
            203 => match button {
                1 => {
                    say(host, this, F::Friendly, &["No problem."])?;
                    to(99);
                }
                2 => {
                    let l = ["So... don't I get some sort of quest hint or something now?"];
                    say(host, this, F::HalfThinking, &l)?;
                    to(220);
                }
                _ => {}
            },
            220 => {
                let m = "Huh? What do you mean? That wasn't why I asked you for money.";
                npcl(host, this, F::Annoyed, m)?;
                next();
            }
            221 => {
                npcl(host, this, F::Sad, "I just need to eat...")?;
                to(99);
            }
            250 => {
                let m = "The ruthless and notorious criminal gang known as the Black Arm Gang have their headquarters down there.";
                npcl(host, this, F::Afraid, m)?;
                next();
            }
            251 => {
                let l = [
                    "Thank you for the warning!",
                    "Do you think they would let me join?",
                ];
                a::options(host, this, &l)?;
                next();
            }
            252 => match button {
                1 => {
                    say(host, this, F::Friendly, &["Thanks for the warning!"])?;
                    to(270);
                }
                2 => {
                    say(
                        host,
                        this,
                        F::Asking,
                        &["Do you think they would let me join?"],
                    )?;
                    to(280);
                }
                _ => {}
            },
            270 => {
                npc(host, this, F::Happy, &["Don't worry about it."])?;
                to(99);
            }
            280 => {
                if !a::is_black_arm(host, p)? && !a::is_phoenix(host, p)? {
                    let m = "You never know. You'll find a lady down there called Katrine. Speak to her.";
                    npcl(host, this, F::Suspicious, m)?;
                    to(282);
                } else if a::is_black_arm(host, p)? {
                    let m = "I was under the impression you were already a member...";
                    npcl(host, this, F::Suspicious, m)?;
                    to(99);
                } else {
                    let m = "No. You're a collaborator with the Phoenix Gang. There's no way they'll let you join now.";
                    npcl(host, this, F::Annoyed, m)?;
                    next();
                }
            }
            282 => {
                npc(
                    host,
                    this,
                    F::Afraid,
                    &["But don't upset her, she's pretty dangerous."],
                )?;
                next();
            }
            283 => {
                let m =
                    "I also heard that Reldo the librarian knows more about them, go talk to him.";
                npcl(host, this, F::Friendly, m)?;
                next();
            }
            284 => {
                if a::quest(host, p, QuestCall::RepositoryHasStarted)? == 0 {
                    a::quest(host, p, QuestCall::Start)?;
                    a::quest(host, p, QuestCall::SetStage(50))?;
                } else if !a::is_black_arm(host, p)? && !a::is_phoenix(host, p)? {
                    a::quest(host, p, QuestCall::SetStage(50))?;
                }
                this.end(host)?;
            }
            291 => {
                let l = [
                    "How did you know I was in the Phoenix Gang?",
                    "Any ideas how I could get in there then?",
                ];
                a::options(host, this, &l)?;
                next();
            }
            292 => match button {
                1 => {
                    say(
                        host,
                        this,
                        F::Suspicious,
                        &["How did you know I was in the Phoenix Gang?"],
                    )?;
                    to(300);
                }
                2 => to(290),
                _ => {}
            },
            300 => {
                let m = "In my current profession I spend a lot of time on the streets and you hear these sorta things sometimes.";
                npcl(host, this, F::Neutral, m)?;
                next();
            }
            301 => {
                say(
                    host,
                    this,
                    F::Asking,
                    &["Any ideas how I could get in there then?"],
                )?;
                next();
            }
            302 => {
                npc(host, this, F::Thinking, &["Hmmm. I dunno."])?;
                next();
            }
            303 => {
                let m = "Your best bet would probably be to find someone else... Someone who ISN'T a member of the Phoenix Gang, and get them to infiltrate the ranks of the Black Arm Gang for you.";
                npcl(host, this, F::Thinking, m)?;
                next();
            }
            304 => {
                let l = ["If you find someone like that, tell 'em to come to me first."];
                npc(host, this, F::Thinking, &l)?;
                next();
            }
            305 => {
                a::options(host, this, &["Ok. Good plan!", "Like who?"])?;
                next();
            }
            306 => match button {
                1 => {
                    say(host, this, F::Friendly, &["Ok. Good plan!"])?;
                    to(310);
                }
                2 => {
                    say(host, this, F::Asking, &["Like who?"])?;
                    to(320);
                }
                _ => {}
            },
            310 => {
                npc(host, this, F::Laugh, &["I'm not just a pretty face!"])?;
                to(99);
            }
            320 => {
                let m = "There's plenty of other adventurers about besides yourself. I'm sure if you asked one of them nicely they would help you.";
                npcl(host, this, F::Neutral, m)?;
                to(99);
            }
            99 => this.end(host)?,
            _ => {}
        }
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for CharlieTheTrampDialogue {
    fn class_name(&self) -> &str {
        "CharlieTheTrampDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![CHARLIE_THE_TRAMP])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CharlieTheTrampDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        a::kotlin_npc_arg(this, args)?;
        npc(host, this, F::Friendly, &["Spare some change guv?"])?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = a::player_of(this)?;
        Self::step(host, this, &p, button)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
