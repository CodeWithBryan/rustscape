//! `GrandExchangeTutor` (content/region/misthalin/varrock/dialogue/GrandExchangeTutor.java).
//! The Grand Exchange Tutor (6521) outside the Grand Exchange: three options,
//! the four-step explanation of the Grand Exchange (the server's name in
//! step 4), the pointer to Brugsen Bursen, and a goodbye. It gives nothing.
//!
//! Checked against fixtures/grand-exchange-tutor (oracle/grand-exchange-tutor); docs/grand-exchange-tutor.md has
//! the scope. Its one read outside the dialogue library, the server's name,
//! is the shared [`content::Services::settings_name`], so it has no `Host`
//! of its own.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{
        Arg, Error, FacialExpression as F, Lines, NodeHandle, Plugin, PluginBody, Result, text,
    },
};

/// `GrandExchangeTutor.getIds()`: the Grand Exchange Tutor.
pub const NPC_6521: i32 = 6521;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.dialogue.GrandExchangeTutor",
    topic: "grand-exchange-tutor",
    live: true,
};

/// `GrandExchangeTutor`, the registered prototype (ClassScanner: `GrandExchangeTutor()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GrandExchangeTutor)
}

/// `getRed()`.
const RED: &str = "<col=8A0808>";

/// `interpreter.sendDialogues(npc, expression, lines...)`.
fn npc<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    expression: Option<F>,
    lines: &[&str],
) -> Result<()> {
    j::npc(host, this, expression, &j::lines(lines))
}

/// `interpreter.sendDialogues(player, HALF_GUILTY, line)`.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, line: &str) -> Result<()> {
    j::player(host, this, Some(F::HalfGuilty), &j::lines(&[line]))
}

/// `getRed() + first`, then the other lines.
fn step(first: &str, rest: &[&str]) -> Vec<String> {
    let mut out = vec![format!("{RED}{first}")];
    out.extend(rest.iter().map(|l| l.to_string()));
    out
}

/// `GrandExchangeTutor`.
pub struct GrandExchangeTutor;
impl<H: content::Host> PluginBody<H> for GrandExchangeTutor {
    fn class_name(&self) -> &str {
        "GrandExchangeTutor"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_6521])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, GrandExchangeTutor).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        npc(host, this, Some(F::HalfGuilty), &["How can I help?"])?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let g = Some(F::HalfGuilty);
        let next = match this.stage() {
            0 => {
                let options = [
                    "Can you teach me about the Grand Exchange?",
                    "Where can I found out more info?",
                    "I'm okay thanks.",
                ];
                j::options(host, this, "Select an Option", &options)?;
                1
            }
            1 => {
                let (line, next) = match button {
                    1 => ("Can you teach me about the Grand Exchange?", 10),
                    2 => ("Where can I find more info?", 20),
                    3 => ("I'm okay thanks.", 30),
                    _ => return Ok(true),
                };
                player(host, this, line)?;
                next
            }
            10 => {
                npc(host, this, g, &["Of course."])?;
                11
            }
            11 => {
                let l = [
                    "This is the Grand Exchange. You can tell us",
                    "what you want to buy or sell, and for how much",
                    "and we'll search for another player willing to do the trade!",
                ];
                npc(host, this, g, &l)?;
                12
            }
            12 => {
                npc(
                    host,
                    this,
                    g,
                    &["Let me describe the process in four steps:"],
                )?;
                13
            }
            13 => {
                let l = step(
                    "Step 1</col>: You come here with items to sell or money to",
                    &["spend."],
                );
                npc(
                    host,
                    this,
                    g,
                    &l.iter().map(String::as_str).collect::<Vec<_>>(),
                )?;
                14
            }
            14 => {
                let l = step(
                    "Step 2</col>: Speak with one of the clerks at the desk.",
                    &["They will help you set up your bid."],
                );
                npc(
                    host,
                    this,
                    g,
                    &l.iter().map(String::as_str).collect::<Vec<_>>(),
                )?;
                15
            }
            15 => {
                let l = [
                    "When you're setting up a bid we'll show you a",
                    "guide price for each item. This is just a suggestion",
                    "though: you can offer any amount you like.",
                ];
                npc(host, this, None, &l)?;
                16
            }
            16 => {
                let l = step(
                    "Step 3</col>: The clerks will take the items or money off you",
                    &[
                        "and look for someone to complete the trade. This may be",
                        "very fast, or it could take several days.",
                    ],
                );
                npc(
                    host,
                    this,
                    g,
                    &l.iter().map(String::as_str).collect::<Vec<_>>(),
                )?;
                17
            }
            17 => {
                // GameWorld.getSettings().getName(): no settings is a
                // NullPointerException, before any line is sent.
                let name = host.settings_name()?.ok_or(Error::Null)?;
                let mut last = text("clerks or by visiting any banker in ");
                last.extend(name);
                last.extend(text("."));
                let lines: Lines = Lines::new(vec![
                    Some(text(&format!(
                        "{RED}Step 4</col>: When the trade is complete, we will send you a"
                    ))),
                    Some(text(
                        "message. You can collect your stuff by talking to the",
                    )),
                    Some(last),
                ]);
                j::npc(host, this, g, &lines)?;
                18
            }
            18 => {
                let l = [
                    "There's plenty more information about the Grand",
                    "Exchange, all of which can be found out from Brugsen",
                    "Bursen, the guy with the megaphone. I would suggest",
                    "you speak with him to fully get to grips with the Grand",
                ];
                npc(host, this, None, &l)?;
                19
            }
            19 => {
                npc(host, this, None, &["Exchange. Good luck!"])?;
                99
            }
            20 => {
                let l = [
                    "Go and speak to Brugsen who's standing over",
                    "there, closer to the building. He'll help you out.",
                ];
                npc(host, this, g, &l)?;
                31
            }
            30 => {
                npc(host, this, g, &["Fair enough."])?;
                31
            }
            99 | 31 => {
                this.end(host)?;
                return Ok(true);
            }
            _ => return Ok(true),
        };
        this.set_stage(next);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
