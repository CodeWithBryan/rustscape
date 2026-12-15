//! `BlastFurnaceForemanDialogue` (content/region/misc/keldagrim/dialogue/BlastFurnaceForemanDialogue.kt).
//! The Blast Furnace foreman (2553): what the furnace is, how to work it
//! (the plan scroll, interface 29, with its parts flashing in turn), what
//! the workers get out of it and whether the player may smelt there.
//!
//! Checked against fixtures/blast-furnace-foreman-dialogue
//! (oracle/blast-furnace-foreman-dialogue); docs/blast-furnace-foreman-dialogue.md
//! has the scope and the services. `openInterface` and `closeInterface` are
//! shared services; `setComponentVisibility` and `submitIndividualPulse`
//! (with the flashing pulse, [`flash`]) are this port's [`Host`].
use crate::world::{
    content,
    dialogue::{
        END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result, Target, Topic,
        TopicData, text,
    },
};

/// `NPCs.BLAST_FURNACE_FOREMAN_2553`.
pub const BLAST_FURNACE_FOREMAN: i32 = 2553;
/// `Components.BLAST_FURNACE_PLAN_SCROLL_29`.
pub const PLAN_SCROLL: i32 = 29;

/// The calls BlastFurnaceForemanDialogue.kt makes outside the dialogue
/// library and the shared services.
pub trait Host: content::Services {
    /// ContentAPI `setComponentVisibility(player, iface, child, hide)`.
    fn set_component_visibility(
        &mut self,
        player: &NodeHandle,
        iface: i32,
        child: i32,
        hide: bool,
    ) -> Result<()>;
    /// ContentAPI `submitIndividualPulse(player, object : Pulse() { .. })`:
    /// `player.pulseManager.run(pulse)` of the flashing pulse of the plan
    /// scroll's `child` (a `Pulse()`, delay 1), whose ticks are [`flash`].
    fn submit_flash_pulse(&mut self, player: &NodeHandle, child: i32) -> Result<()>;
}

/// One tick of the flashing pulse: `setComponentVisibility(player, 29,
/// child, flash)`, `flash = !flash`, false (it never ends by itself).
pub fn flash<H: Host>(
    host: &mut H,
    player: &NodeHandle,
    child: i32,
    flash: &mut bool,
) -> Result<bool> {
    host.set_component_visibility(player, PLAN_SCROLL, child, *flash)?;
    *flash = !*flash;
    Ok(false)
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misc.keldagrim.dialogue.BlastFurnaceForemanDialogue",
    topic: "blast-furnace-foreman-dialogue",
    live: true,
};

/// `BlastFurnaceForemanDialogue`, the registered prototype (ClassScanner: `BlastFurnaceForemanDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(BlastFurnaceForemanDialogue)
}

fn topic<H: content::Host>(message: &str, stage: i32, skip_player: bool) -> Topic<H> {
    Topic::new(TopicData {
        expr: F::Friendly,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player,
        show_condition: None,
    })
}

fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, expr: F, message: &str) -> Result<()> {
    this.npcl(host, Some(expr), Some(&text(message)))?;
    Ok(())
}

/// `stage++`.
fn increment<H: content::Host>(this: &Plugin<H>) {
    this.set_stage(this.stage().wrapping_add(1));
}

/// `npcl(OLD_DEFAULT, message).also { stage++ }`.
fn next<H: content::Host>(host: &mut H, this: &Plugin<H>, message: &str) -> Result<()> {
    npcl(host, this, F::OldDefault, message)?;
    increment(this);
    Ok(())
}

/// `npcl(expr, message).also { stage = END_DIALOGUE }`.
fn last<H: content::Host>(host: &mut H, this: &Plugin<H>, expr: F, message: &str) -> Result<()> {
    npcl(host, this, expr, message)?;
    this.set_stage(END_DIALOGUE);
    Ok(())
}

fn player<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(crate::world::dialogue::Error::Null)
}

/// Stages 11 to 14: hide the previous part (none at 11, where the scroll is
/// opened), flash `child`, then the foreman's line, `stage++`.
fn plan_part<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    previous: Option<i32>,
    child: i32,
    message: &str,
) -> Result<()> {
    match previous {
        Some(previous) => {
            let p = player(this)?;
            host.set_component_visibility(&p, PLAN_SCROLL, previous, false)?;
        }
        None => {
            let p = player(this)?;
            host.api_open_interface(&p, PLAN_SCROLL)?;
        }
    }
    let p = player(this)?;
    host.submit_flash_pulse(&p, child)?;
    npcl(host, this, F::OldDefault, message)?;
    increment(this);
    Ok(())
}

/// `BlastFurnaceForemanDialogue`.
pub struct BlastFurnaceForemanDialogue;
impl<H: content::Host> PluginBody<H> for BlastFurnaceForemanDialogue {
    fn class_name(&self) -> &str {
        "BlastFurnaceForemanDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![BLAST_FURNACE_FOREMAN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, BlastFurnaceForemanDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        const HELP: &str = "How can I help work the blast furnace?";
        const SMELT: &str = "Can I use the furnace to smelt ore?";
        const LATER: &str = "Maybe some other time.";
        const WORK: &str = "Okay I'll get to work.";
        match this.stage() {
            0 => {
                npcl(host, this, F::OldAngry1, "You! Get to work!")?;
                increment(this);
            }
            1 => {
                let topics = [
                    topic("What?", 2, false),
                    topic("Okay.", END_DIALOGUE, false),
                ];
                this.show_topics(host, &topics)?;
            }
            2 => next(
                host,
                this,
                "You are here to help work the blast furnace, aren't you?",
            )?,
            3 => {
                let topics = [
                    topic("What's the blast furnace?", 5, false),
                    topic(HELP, 10, false),
                    topic(SMELT, 40, false),
                    topic(LATER, 102, false),
                ];
                this.show_topics(host, &topics)?;
            }
            5 => next(
                host,
                this,
                "The blast furnace is the pinnacle of dwarven metal- processing! Ore goes in the top and comes out as metal bars almost at once! And it's so efficient it only takes half as much coal to purify it as a regular furnace.",
            )?,
            6 => next(
                host,
                this,
                "But we've got a bit of a labour shortage at the moment, which is why I have to rely on immigrant workers to keep the furnace going. So, are you here to start work?",
            )?,
            7 => {
                let topics = [
                    topic(HELP, 10, false),
                    topic(SMELT, 40, false),
                    topic(LATER, 102, false),
                ];
                this.show_topics(host, &topics)?;
            }
            10 => next(
                host,
                this,
                "The blast furnace will only work if there is a group of people keeping it going. Let me explain...",
            )?,
            11 => plan_part(
                host,
                this,
                None,
                2,
                "Firstly, the stove needs to be kept filled with coal. If this runs out the furnace will not work.",
            )?,
            12 => plan_part(
                host,
                this,
                Some(2),
                14,
                "Secondly, someone needs to operate the pump that keeps the hot air blast circulating through the furnace.",
            )?,
            13 => plan_part(
                host,
                this,
                Some(14),
                15,
                "Thirdly, someone needs to keep an eye on the temperature gauge. They should tell the pumper to start or stop so that the temperature stays in the right range.",
            )?,
            14 => plan_part(
                host,
                this,
                Some(15),
                13,
                "Lastly, someone needs to be on the pedals to power the conveyor belt that puts ore into the furnace.",
            )?,
            15 => next(
                host,
                this,
                "Someone will also need to be on standby with a hammer in case the machine breaks!",
            )?,
            16 => next(
                host,
                this,
                "While that's going, anyone else can put their ore on the conveyor belt to have it smelted.",
            )?,
            17 => {
                let p = player(this)?;
                host.set_component_visibility(&p, PLAN_SCROLL, 13, false)?;
                let p = player(this)?;
                host.api_close_interface(&p)?;
                let topics = [
                    topic("So what do I get out of it?", 20, false),
                    topic(WORK, 101, false),
                    topic(LATER, 102, false),
                ];
                this.show_topics(host, &topics)?;
            }
            20 => next(
                host,
                this,
                "Keeping the furnace going is valuable experience in itself!",
            )?,
            21 => next(
                host,
                this,
                "Keeping the stove alight will train your Firemaking, working the pump will train your Strength, pedalling the conveyor belt will train your Agility and repairing the furnace will train Crafting.",
            )?,
            22 => next(
                host,
                this,
                "Plus, everyone working the furnace will get a bit of experience in Smithing whenever anyone smelts ore in it.",
            )?,
            23 => {
                let topics = [
                    topic("So I don't actually get paid then?", 25, false),
                    topic(WORK, 101, false),
                    topic(LATER, 102, false),
                ];
                this.show_topics(host, &topics)?;
            }
            25 => {
                npcl(
                    host,
                    this,
                    F::OldAngry1,
                    "I offer you the privilege of working on the greatest example of dwarven engineering and you want to be PAID?",
                )?;
                increment(this);
            }
            26 => {
                npcl(
                    host,
                    this,
                    F::OldAngry2,
                    "If you co-operate with a group of people you can all get your smelting done pretty quickly. Or perhaps some humans who need to do some smelting will pay you, since you humans are all so obsessed with money.",
                )?;
                increment(this);
            }
            27 => {
                let topics = [
                    topic(WORK, 101, false),
                    topic(LATER, 102, false),
                    topic(
                        "No wonder you have a labour shortage if you don't pay your workers!",
                        30,
                        true,
                    ),
                ];
                this.show_topics(host, &topics)?;
            }
            30 => {
                this.playerl(
                    host,
                    Some(F::Friendly),
                    Some(&text(
                        "No wonder you have a labour shortage if you don't pay your workers!",
                    )),
                )?;
                increment(this);
            }
            31 => next(
                host,
                this,
                "What would be the point of making money if I gave it all away to menial workers?",
            )?,
            32 => next(
                host,
                this,
                "I mean... Money isn't important! What about the greater glory of dwarven engineering? What about the satisfaction of helping others? What about the XP?",
            )?,
            33 => {
                let topics = [topic(WORK, 101, false), topic(LATER, 102, false)];
                this.show_topics(host, &topics)?;
            }
            40 => next(
                host,
                this,
                "You can, although you'll need to find some people to work it for you as well. But the furnace is very delicate so I charge a fee for anyone who doesn't have level 60 smithing.",
            )?,
            41 => {
                let topics = [
                    topic("I have level 60!", 45, false),
                    topic("I don't have level 60.", 51, false),
                ];
                this.show_topics(host, &topics)?;
            }
            45 => next(
                host,
                this,
                "A human has level 60 smithing? How extraordinary!",
            )?,
            46 => last(
                host,
                this,
                F::OldDefault,
                "Feel free to use the furnace. Remember, you only need half as much coal as with a regular furnace.",
            )?,
            51 => last(
                host,
                this,
                F::OldDefault,
                "Hmm, well, I can't let you use the furnace. You need to have level 60 smithing.",
            )?,
            // Stages 52 to 73 are unreachable (no topic leads there); they
            // are ported as written.
            52 => next(
                host,
                this,
                "Hmm, well, I'll let you use the furnace if you want, but you must pay a fee of 2,500 coins.",
            )?,
            53 => {
                let topics = [
                    topic("Okay.", 55, true),
                    topic(LATER, 102, false),
                    topic(
                        "[Charm] How about I give you 1250 coins and I work extra hard?",
                        70,
                        true,
                    ),
                ];
                this.show_topics(host, &topics)?;
            }
            55 => {
                this.playerl(host, Some(F::Friendly), Some(&text("Okay, here you are.")))?;
                increment(this);
            }
            56 => last(
                host,
                this,
                F::OldDefault,
                "Okay, you can use the furnace for ten minutes. Remember, you only need half as much coal as with a regular furnace.",
            )?,
            70 => {
                this.playerl(
                    host,
                    Some(F::Friendly),
                    Some(&text(
                        "How about I give you 1250 coins and I work extra hard?",
                    )),
                )?;
                increment(this);
            }
            71 => next(
                host,
                this,
                "You'll have to work hard enough for two humans if I agree...",
            )?,
            72 => {
                this.playerl(
                    host,
                    Some(F::Friendly),
                    Some(&text("Oh, three humans, easily!")),
                )?;
                increment(this);
            }
            73 => next(host, this, "Well, okay then - 1250GP it is.")?,
            101 => last(host, this, F::OldDefault, "Splendid!")?,
            102 => last(
                host,
                this,
                F::OldAngry1,
                "Well if you're not here to work, go hang around somewhere else!",
            )?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
