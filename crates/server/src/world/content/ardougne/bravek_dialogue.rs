//! `BravekDialogue` (content/region/kandarin/ardougne/quest/plaguecity/dialogue/BravekDialogue.kt).
//! Bravek (711), West Ardougne's city warder: hungover until Plague City
//! stage 14, when he hands over Trudi's cure recipe; the hangover cure
//! takes the quest to 15, and complaining about the mourners earns the
//! warrant (stage 16).
//!
//! Checked against fixtures/bravek-dialogue (oracle/bravek-dialogue), which
//! compiles the class with the original PlagueCity under the quest kit's
//! overlay; docs/plague-city.md has the scope. Quest calls go through Rune
//! Mysteries' quest service; `findLocalNPC` is this module's [`Host`]; the
//! rest is the dialogue library's and the shared services.
use super::pc::{self, BRAVEK, npc, npcl, player_of, playerl, show, topic};
use crate::world::{
    content::{self, Actor, Anim},
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// The call Bravek makes that no shared service answers.
pub trait Host: content::Services {
    /// ContentAPI `findLocalNPC(entity, id)`:
    /// `RegionManager.getLocalNPCs(entity.location).firstOrNull { it.id == id }`.
    fn find_local_npc(&mut self, entity: &NodeHandle, id: i32) -> Result<Option<Self::Npc>>;
}

/// `Items.HANGOVER_CURE_1504`.
pub const HANGOVER_CURE: i32 = 1504;
/// `Items.WARRANT_1503`.
pub const WARRANT: i32 = 1503;
/// `Items.A_SCRUFFY_NOTE_1508`.
pub const SCRUFFY_NOTE: i32 = 1508;
/// Bravek drinking the cure.
pub const DRINK_ANIMATION: i32 = 1330;

const SPEAK_ANOTHER_DAY: i32 = 10;
const WAITING_FOR_CURE: i32 = 20;
const CURED: i32 = 30;
const IMPORTANT: i32 = 50;
const DRINK_TOO_MUCH: i32 = 60;
const CURE: i32 = 70;
const WHAT_HELP: i32 = 80;
const ALL_PEOPLE_SAY: i32 = 90;
const NOT_LISTEN: i32 = 100;
const INTEREST: i32 = 110;
const WEAK_LEADER: i32 = 120;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.ardougne.quest.plaguecity.dialogue.BravekDialogue",
    topic: "bravek-dialogue",
    live: true,
};

/// `BravekDialogue`, the registered prototype (ClassScanner: `BravekDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(BravekDialogue)
}

/// `BravekDialogue`.
pub struct BravekDialogue;
impl<H: content::Host> PluginBody<H> for BravekDialogue {
    fn class_name(&self) -> &str {
        "BravekDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![BRAVEK])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        pc::new_instance(host, player, BravekDialogue)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        // `npc = if (args[0] is Int) NPC(args[0] as Int) else args[0] as NPC`.
        match args.first() {
            Some(d::Arg::Int(id)) => {
                let npc = crate::world::dialogue_dsl::Host::new_npc(host, *id)?;
                this.set_npc(Some(npc));
            }
            // Kotlin's `as NPC` of a null is a NullPointerException.
            Some(d::Arg::Null) => return Err(d::Error::Null),
            _ => content::java_plugin::npc_arg(this, args)?,
        }
        let p = player_of(this)?;
        match pc::stage(host, &p)? {
            0..=13 => {
                let l = "My head hurts! I'll speak to you another day...";
                npcl(host, this, F::Annoyed, l, Some(SPEAK_ANOTHER_DAY))?;
            }
            14 => {
                let l = " Uurgh! My head still hurts too much to think straight. Oh for one of Trudi's hangover cures!";
                // `.also { stage = ... }`: the stage is set once the condition is read.
                npcl(host, this, F::Annoyed, l, Some(this.stage()))?;
                let to = if pc::has_an_item(host, &p, HANGOVER_CURE)? {
                    WAITING_FOR_CURE
                } else {
                    END_DIALOGUE
                };
                this.set_stage(to);
            }
            15 => {
                let l = "Ah now, what was it you wanted me to do for you?";
                npcl(host, this, F::Friendly, l, Some(WHAT_HELP))?;
            }
            _ => {
                let l = "Thanks again for the hangover cure.";
                npcl(host, this, F::Friendly, l, Some(this.stage()))?;
                let cured = pc::has_an_item(host, &p, WARRANT)? || pc::stage(host, &p)? >= 99;
                this.set_stage(if cured { CURED } else { WHAT_HELP });
            }
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let end = Some(END_DIALOGUE);
        let p = player_of(this)?;
        match this.stage() {
            SPEAK_ANOTHER_DAY => show(
                host,
                this,
                &[
                    topic("This is really important though!", IMPORTANT, false),
                    topic("Ok, goodbye.", END_DIALOGUE, false),
                ],
            )?,
            IMPORTANT => {
                let l = [
                    "I can't possibly speak to you with my head spinning like",
                    "this... I went a bit heavy on the drink again last night.",
                    "Curse my herbalist, she made the best hang over cures.",
                    "Darn inconvenient of her catching the plague.",
                ];
                npc(host, this, F::Annoyed, &l, None)?;
            }
            s if s == IMPORTANT + 1 => show(
                host,
                this,
                &[
                    topic("Ok, goodbye.", END_DIALOGUE, false),
                    topic(" You shouldn't drink so much then!", DRINK_TOO_MUCH, false),
                    topic("Do you know what's in the cure?", CURE, false),
                ],
            )?,
            DRINK_TOO_MUCH => npcl(
                host,
                this,
                F::Annoyed,
                "Well positions of responsibility are hard, I need something to take my mind off things... Especially with the problems this place has.",
                None,
            )?,
            s if s == DRINK_TOO_MUCH + 1 => show(
                host,
                this,
                &[
                    topic("Ok, goodbye.", END_DIALOGUE, false),
                    topic("Do you know what's in the cure?", CURE, false),
                    topic(
                        "I don't think drink is the solution.",
                        DRINK_TOO_MUCH + 2,
                        false,
                    ),
                ],
            )?,
            s if s == DRINK_TOO_MUCH + 2 => npcl(
                host,
                this,
                F::Annoyed,
                "Uurgh! My head still hurts too much to think straight. Oh for one of Trudi's hangover cures!",
                end,
            )?,
            CURE => {
                let l = [
                    "Hmmm let me think... Ouch! Thinking isn't clever. Ah",
                    "here, she did scribble it down for me.",
                ];
                npc(host, this, F::Neutral, &l, None)?;
            }
            s if s == CURE + 1 => {
                let note =
                    crate::world::dialogue_dsl::Host::new_item_amount(host, SCRUFFY_NOTE, 1)?;
                if host.api_has_space_for(&p, &note)? {
                    let l = "Bravek hands you a tatty piece of paper.";
                    pc::item_dialogue(host, this, SCRUFFY_NOTE, l)?;
                    this.increment();
                } else {
                    let l = "Bravek waves a note in front of you but you do not have space for it";
                    pc::item_dialogue(host, this, SCRUFFY_NOTE, l)?;
                    this.set_stage(END_DIALOGUE);
                }
            }
            s if s == CURE + 2 => {
                pc::add_item(host, &p, SCRUFFY_NOTE)?;
                pc::set_stage(host, &p, 14)?;
                this.end(host)?;
            }
            WAITING_FOR_CURE => playerl(host, this, F::Neutral, "Try this.", None)?,
            s if s == WAITING_FOR_CURE + 1 => {
                let bravek = this.npc().ok_or(d::Error::Null)?;
                host.api_animate(Actor::Npc(&bravek), Anim::new(DRINK_ANIMATION), false)?;
                let local = Host::find_local_npc(host, &p, BRAVEK)?.ok_or(d::Error::Null)?;
                content::Services::send_chat(host, Actor::Npc(&local), "Grruurgh!")?;
                let l =
                    "You give Bravek the hangover cure. Bravek gulps down the foul-looking liquid.";
                pc::item_dialogue(host, this, HANGOVER_CURE, l)?;
                this.increment();
                pc::set_stage(host, &p, 15)?;
                pc::remove_item(host, &p, HANGOVER_CURE)?;
            }
            s if s == WAITING_FOR_CURE + 2 => npcl(
                host,
                this,
                F::Happy,
                "Ooh that's much better! Thanks, that's the clearest my head has felt in a month.Ah now, what was it you wanted me to do for you?",
                Some(WHAT_HELP),
            )?,
            WHAT_HELP => playerl(
                host,
                this,
                F::Asking,
                "I need to rescue a kidnap victim called Elena. She's being held in a plague house, I need permission to enter.",
                None,
            )?,
            s if s == WHAT_HELP + 1 => npcl(
                host,
                this,
                F::HalfGuilty,
                "Well the mourners deal with that sort of thing...",
                None,
            )?,
            s if s == WHAT_HELP + 2 => show(
                host,
                this,
                &[
                    topic("Ok, I'll go speak to them.", END_DIALOGUE, false),
                    topic(
                        "Is that all anyone says around here?",
                        ALL_PEOPLE_SAY,
                        false,
                    ),
                    topic("They won't listen to me!", NOT_LISTEN, true),
                ],
            )?,
            ALL_PEOPLE_SAY => npcl(
                host,
                this,
                F::HalfGuilty,
                "Well, they know best about plague issues.",
                None,
            )?,
            s if s == ALL_PEOPLE_SAY + 1 => show(
                host,
                this,
                &[
                    topic(
                        "Don't you want to take an interest in it at all?",
                        INTEREST,
                        false,
                    ),
                    topic("They won't listen to me!", NOT_LISTEN, true),
                ],
            )?,
            INTEREST => npcl(
                host,
                this,
                F::HalfGuilty,
                "Nope, I don't wish to take a deep interest in plagues. That stuff is too scary for me!",
                None,
            )?,
            s if s == INTEREST + 1 => show(
                host,
                this,
                &[
                    topic(
                        "I see why people say you're a weak leader.",
                        WEAK_LEADER,
                        false,
                    ),
                    topic("Ok, I'll talk to the mourners.", END_DIALOGUE, false),
                    topic("They won't listen to me!", NOT_LISTEN, true),
                ],
            )?,
            WEAK_LEADER => npcl(
                host,
                this,
                F::Annoyed,
                "Bah, people always criticise their leaders but delegating is the only way to lead. I delegate all plague issues to the mourners.",
                None,
            )?,
            s if s == WEAK_LEADER + 1 => playerl(
                host,
                this,
                F::Annoyed,
                "This whole city is a plague issue!",
                end,
            )?,
            NOT_LISTEN => playerl(
                host,
                this,
                F::Annoyed,
                "They won't listen to me! They say I'm not properly equipped to go in the house, though I do have a very effective gas mask.",
                None,
            )?,
            s if s == NOT_LISTEN + 1 => {
                let l = [
                    "Hmmm, well I guess they're not taking the issue of a",
                    "kidnapping seriously enough. They do go a bit far",
                    "sometimes. I've heard of Elena, she has helped us a lot...",
                    "Ok, I'll give you this warrant to enter the house.",
                ];
                npc(host, this, F::Annoyed, &l, None)?;
            }
            s if s == NOT_LISTEN + 2 => {
                if pc::free_slots(host, &p)? == 0 {
                    let l = "Bravek waves a warrant at you, but you don't have room to take it.";
                    pc::item_dialogue(host, this, WARRANT, l)?;
                    this.set_stage(END_DIALOGUE);
                } else {
                    pc::item_dialogue(host, this, WARRANT, "Bravek hands you a warrant.")?;
                    this.set_stage(END_DIALOGUE);
                    pc::add_item(host, &p, WARRANT)?;
                    pc::set_stage(host, &p, 16)?;
                }
            }
            CURED => playerl(
                host,
                this,
                F::Friendly,
                "Not a problem, happy to help out.",
                None,
            )?,
            s if s == CURED + 1 => npcl(
                host,
                this,
                F::Friendly,
                " I'm just having a little drop of whisky, then I'll feel really good.",
                end,
            )?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
