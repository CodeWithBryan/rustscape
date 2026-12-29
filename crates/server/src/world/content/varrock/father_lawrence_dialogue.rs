//! `FatherLawrenceDialogue` (content/region/misthalin/varrock/dialogue/FatherLawrenceDialogue.java).
//! Father Lawrence (640) in Varrock's church: his song before Romeo &
//! Juliet's stage 30; at 30 the sermon interrupted and the Cadava plan (stage
//! 40); the Apothecary asked after at 40 to 70; the greeting at 100.
//!
//! Checked against fixtures/apothecary-dialogue (oracle/apothecary-dialogue),
//! which compiles the class with ApothecaryDialogue and RomeoJuliet under the
//! quest kit's overlay; docs/romeo-juliet.md has the scope. Quest calls are
//! Rune Mysteries' shared service.
use super::romeo_juliet::ROMEO_JULIET;
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Father Lawrence.
pub const FATHER_LAWRENCE: i32 = 640;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.dialogue.FatherLawrenceDialogue",
    topic: "father-lawrence-dialogue",
    live: true,
};

/// `FatherLawrenceDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(FatherLawrenceDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// `interpreter.sendDialogues(npc, expression, ...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, x: Option<F>, l: &[&str]) -> Result<()> {
    content::java_plugin::npc(host, this, x, &lines(l))
}
/// `interpreter.sendDialogues(player, null, ...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    content::java_plugin::player(host, this, None, &lines(l))
}
fn quest_stage<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<i32> {
    let p: NodeHandle = this.player().ok_or(Error::Null)?;
    quest_value(host, &p, ROMEO_JULIET, QuestCall::Stage)
}

/// `FatherLawrenceDialogue`.
pub struct FatherLawrenceDialogue;
impl<H: content::Host> PluginBody<H> for FatherLawrenceDialogue {
    fn class_name(&self) -> &str {
        "FatherLawrenceDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![FATHER_LAWRENCE])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, FatherLawrenceDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = this.player().ok_or(Error::Null)?;
        quest_value(host, &p, ROMEO_JULIET, QuestCall::Get)?;
        if quest_stage(host, this)? < 30 {
            npc(
                host,
                this,
                Some(F::HalfGuilty),
                &["Oh to be a father in the times of whiskey."],
            )?;
            this.set_stage(0);
        }
        match quest_stage(host, this)? {
            30 => {
                npc(
                    host,
                    this,
                    None,
                    &[
                        "\"...and let Saradomin light the way for you... \"",
                        "Urgh!",
                    ],
                )?;
                this.set_stage(41);
            }
            40 => {
                let l = [
                    "Ah, have you found the Apothecary yet? Remember,",
                    "Cadava potion, for Juliet.",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(30);
            }
            50 | 60 | 70 => {
                npc(host, this, None, &["Did you find the Apothecary?"])?;
                this.set_stage(820);
            }
            100 => {
                this.player_lines(host, &lines(&["Hi again!"]))?;
                this.set_stage(0);
            }
            _ => {}
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        // `final Quest quest = ...getQuest(ROMEO_JULIET)`, read at stage 55.
        let p = this.player().ok_or(Error::Null)?;
        quest_value(host, &p, ROMEO_JULIET, QuestCall::Get)?;
        let h = Some(F::HalfGuilty);
        match this.stage() {
            0 => {
                npc(
                    host,
                    this,
                    h,
                    &["I sing and I drink and I wake up in gutters."],
                )?;
                to(1);
            }
            1 => {
                npc(host, this, h, &["Top of the morning to you."])?;
                to(2);
            }
            2 | 30 | 825 => this.end(host)?,
            41 => {
                npc(
                    host,
                    this,
                    None,
                    &["Can't you see that I'm in the middle of a Sermon?!"],
                )?;
                to(42);
            }
            42 => {
                say(host, this, &["But Romeo sent me!"])?;
                to(43);
            }
            43 => {
                npc(
                    host,
                    this,
                    None,
                    &["But I'm busy delivering a sermon to my congregation!"],
                )?;
                to(44);
            }
            44 => {
                say(
                    host,
                    this,
                    &[
                        "Yes, well, it certainly seems like you have a captive",
                        "audience!",
                    ],
                )?;
                to(45);
            }
            45 => {
                let l = [
                    "Ok, ok...what do you want so I can get rid of you and",
                    "continue with my sermon?",
                ];
                npc(host, this, None, &l)?;
                to(46);
            }
            46 => {
                say(
                    host,
                    this,
                    &["Romeo sent me. He says you may be able to help."],
                )?;
                to(47);
            }
            47 => {
                npc(
                    host,
                    this,
                    None,
                    &["Ah Romeo, yes. A fine lad, but a little bit confused."],
                )?;
                to(48);
            }
            48 => {
                let l = [
                    "Yes, very confused....Anyway, Romeo wishes to be",
                    "married to Juliet! She must be rescued from her",
                    "father's control!",
                ];
                say(host, this, &l)?;
                to(49);
            }
            49 => {
                let l = [
                    "I agree, and I think I have an idea! A potion to make",
                    "her appear dead...",
                ];
                npc(host, this, None, &l)?;
                to(50);
            }
            50 => {
                say(
                    host,
                    this,
                    &["Dead! Sounds a bit creepy to me...but please, continue."],
                )?;
                to(51);
            }
            51 => {
                let l = [
                    "The potion will only make Juliet 'appear' dead...then",
                    "she'll be taken to the crypt...",
                ];
                npc(host, this, None, &l)?;
                to(52);
            }
            52 => {
                say(
                    host,
                    this,
                    &[
                        "Crypt! Again...very creepy! You must have some",
                        "strange hobbies.",
                    ],
                )?;
                to(53);
            }
            53 => {
                let l = [
                    "Then Romeo can collect her from the crypt! Go to the",
                    "Apothecary, tell him I sent you and that you'll need a",
                    "'Cadava' potion.",
                ];
                npc(host, this, None, &l)?;
                to(54);
            }
            54 => {
                let l = [
                    "Apart from the strong overtones of death, this is",
                    "turning out to be a real love story.",
                ];
                say(host, this, &l)?;
                to(55);
            }
            55 => {
                quest_value(host, &p, ROMEO_JULIET, QuestCall::SetStage(40))?;
                this.end(host)?;
            }
            820 => {
                say(
                    host,
                    this,
                    &[
                        "Yes I did. He's told me I must find some Cadava",
                        "berries.",
                    ],
                )?;
                to(821);
            }
            821 => {
                npc(
                    host,
                    this,
                    None,
                    &["Well, good luck with that...they're quite tricky to find."],
                )?;
                to(822);
            }
            822 => {
                say(host, this, &["Any clues where I can start to look?"])?;
                to(823);
            }
            823 => {
                let l = [
                    "I heard some kids saying they saw some the other day.",
                    "They were visiting the mining place to the south east",
                    "Varrock.",
                ];
                npc(host, this, None, &l)?;
                to(824);
            }
            824 => {
                say(
                    host,
                    this,
                    &["Ok, that's as good a place to start looking as any."],
                )?;
                to(825);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
