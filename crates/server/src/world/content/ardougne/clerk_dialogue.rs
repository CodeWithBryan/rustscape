//! `ClerkDialogue` (content/region/kandarin/ardougne/quest/plaguecity/dialogue/ClerkDialogue.kt).
//! The clerk (713) of West Ardougne's Civic Office: who is through the door,
//! permission for a plague house (shown past Plague City stage 11), and the
//! urgent plea that gets Bravek to see the player (stage 13).
//!
//! Checked against fixtures/clerk-dialogue (oracle/clerk-dialogue), which
//! compiles the class with the original PlagueCity under the quest kit's
//! overlay; docs/plague-city.md has the scope. Quest calls go through Rune
//! Mysteries' quest service; the rest is the dialogue library's.
use super::pc::{self, BRAVEK, if_topic, npc, npcl, player_of, playerl, show, topic};
use crate::world::{
    content,
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `NPCs.CLERK_713`.
pub const CLERK: i32 = 713;

const TALK_AGAIN: i32 = 10;
const THROUGH_DOOR: i32 = 20;
const PERMISSION: i32 = 30;
const QUESTIONS: i32 = 40;
const URGENT: i32 = 60;
const RUN_EVERYTHING: i32 = 70;
const WHEN_AVAILABLE: i32 = 80;
const DISTURBED: i32 = 90;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.ardougne.quest.plaguecity.dialogue.ClerkDialogue",
    topic: "clerk-dialogue",
    live: true,
};

/// `ClerkDialogue`, the registered prototype (ClassScanner: `ClerkDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ClerkDialogue)
}

/// `ClerkDialogue`.
pub struct ClerkDialogue;
impl<H: content::Host> PluginBody<H> for ClerkDialogue {
    fn class_name(&self) -> &str {
        "ClerkDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![CLERK])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        pc::new_instance(host, player, ClerkDialogue)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if pc::stage(host, &p)? < 13 {
            let l = "Hello, welcome to the Civic Office of West Ardougne. How can I help you?";
            npcl(host, this, F::Neutral, l, Some(QUESTIONS))?;
        } else {
            let l = "Bravek will see you now but keep it short!";
            npcl(host, this, F::Friendly, l, Some(TALK_AGAIN))?;
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = player_of(this)?;
        let end = Some(END_DIALOGUE);
        match this.stage() {
            QUESTIONS => {
                let shown = pc::stage(host, &p)? > 11;
                let topics = [
                    if_topic(
                        "I need permission to enter a plague house.",
                        PERMISSION,
                        shown,
                        false,
                    ),
                    topic("Who is through that door?", THROUGH_DOOR, false),
                    topic("I'm just looking thanks.", END_DIALOGUE, false),
                ];
                show(host, this, &topics)?;
            }
            PERMISSION => {
                let l = [
                    "Rather you than me! The mourners normally deal with",
                    "that stuff, you should speak to them. Their headquarters",
                    "are right near the city gate.",
                ];
                npc(host, this, F::Neutral, &l, None)?;
            }
            s if s == PERMISSION + 1 => {
                let topics = [
                    topic("I'll try asking them then.", END_DIALOGUE, false),
                    topic(
                        "Surely you don't let them run everything for you?",
                        RUN_EVERYTHING,
                        false,
                    ),
                    topic("This is urgent though!", URGENT, true),
                ];
                show(host, this, &topics)?;
            }
            RUN_EVERYTHING => {
                let l = " Well, they do know what they're doing here. If they did start doing something badly Bravek, the city warder, would have the power to override them. I can't see that happening though.";
                npcl(host, this, F::Neutral, l, None)?;
            }
            s if s == RUN_EVERYTHING + 1 => {
                let topics = [
                    topic("I'll try asking them then.", END_DIALOGUE, false),
                    topic("Can I speak to Bravek anyway?", DISTURBED, false),
                ];
                show(host, this, &topics)?;
            }
            URGENT => {
                let l = " This is urgent though! Someone's been kidnapped and is being held in a plague house!";
                playerl(host, this, F::Panicked, l, None)?;
            }
            s if s == URGENT + 1 => {
                let l = "I'll see what I can do I suppose.";
                npcl(host, this, F::Neutral, l, None)?;
            }
            s if s == URGENT + 2 => {
                let who = if host.is_male(&p)? { "man" } else { "lady" };
                let l =
                    format!(" Mr Bravek, there's a {who} here who really needs to speak to you.");
                npcl(host, this, F::Neutral, &l, None)?;
                // `npc = NPC(NPCs.BRAVEK_711)`.
                let bravek = crate::world::dialogue_dsl::Host::new_npc(host, BRAVEK)?;
                this.set_npc(Some(bravek));
            }
            s if s == URGENT + 3 => {
                let l = [" I suppose they can come in then. If they keep it short."];
                npc(host, this, F::Annoyed, &l, end)?;
                pc::set_stage(host, &p, 13)?;
            }
            THROUGH_DOOR => {
                let l = "The city warder Bravek is in there.";
                npcl(host, this, F::Neutral, l, None)?;
            }
            s if s == THROUGH_DOOR + 1 => {
                playerl(host, this, F::Asking, " Can I go in?", Some(DISTURBED))?;
            }
            DISTURBED => {
                let l = " He has asked not to be disturbed.";
                npcl(host, this, F::Neutral, l, None)?;
            }
            s if s == DISTURBED + 1 => {
                let shown = pc::stage(host, &p)? > 11;
                let topics = [
                    if_topic("This is urgent though!", URGENT, shown, true),
                    topic("Ok, I'll leave him alone.", END_DIALOGUE, false),
                    topic(
                        "Do you know when he will be available?",
                        WHEN_AVAILABLE,
                        false,
                    ),
                ];
                show(host, this, &topics)?;
            }
            WHEN_AVAILABLE => {
                let l = " Oh I don't know, an hour or so maybe.";
                npcl(host, this, F::Neutral, l, end)?;
            }
            TALK_AGAIN => {
                let l = "Thanks, I won't take much of his time.";
                playerl(host, this, F::Friendly, l, end)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
