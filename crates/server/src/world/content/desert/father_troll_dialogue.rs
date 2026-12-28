//! `FatherTrollDialogue` (content/region/desert/quest/deserttreasure/FatherAndMotherTrollDialogue.kt)
//! and the files the trolls open: `ChatFatherAndMotherTrollDialogueFile`
//! (both parents freed: the talk, ice sub-stage 4, then the queued fade to
//! the troll child) and `ChatFatherAndMotherTrollAfterDialogueFile` (the
//! reunion: the Diamond of Ice given, 100). The father's base NPC (1943,
//! the varbit-controlled ice block) answers by the ice sub-stage and the
//! two frozen varbits; MotherTrollDialogue (1950) is
//! super::mother_troll_dialogue, over the same files.
//!
//! Checked against fixtures/father-troll-dialogue
//! (oracle/father-troll-dialogue), which compiles the file with the original
//! DesertTreasure, Quest and QuestRepository under the quest kit overlay;
//! docs/desert-treasure.md has the scope. The fade's queued script is the
//! live binding's (recorded here as `queueScript`, never run).
use super::{
    desert_treasure::{ATTR_ICE_STAGE as ICE, VARBIT_FROZEN_FATHER, VARBIT_FROZEN_MOTHER},
    dt,
};
use crate::world::{
    content::{self, burthorpe::files as f},
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Plugin,
        PluginBody, Result, text,
    },
};

/// The call the reunion makes that no shared service answers.
pub trait Host: content::Services {
    /// `queueScript(player, 0, QueueStrength.SOFT) { ... }`: the fade to
    /// black, the teleport to (2836, 3739, 0), the fade back and
    /// ChatFatherAndMotherTrollAfterDialogueFile.
    fn troll_reunion_queue(&mut self, player: &NodeHandle) -> Result<()>;
}

/// The father's base NPC (the source's literal 1943, `NPCs.ICE_TROLL_1943`).
pub const FATHER: i32 = 1943;
/// `NPCs.TROLL_FATHER_1948`, `NPCs.TROLL_MOTHER_1950`, `NPCs.TROLL_CHILD_1933`.
pub const TROLL_FATHER: i32 = 1948;
pub const TROLL_MOTHER: i32 = 1950;
pub const TROLL_CHILD: i32 = 1933;
/// `Items.ICE_DIAMOND_4671`.
pub const ICE_DIAMOND: i32 = 4671;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.quest.deserttreasure.FatherTrollDialogue",
    topic: "father-troll-dialogue",
    live: true,
};

/// `FatherTrollDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(FatherTrollDialogue)
}

/// The two lines a parent says, each in an anonymous file.
pub struct Lines {
    pub freed_alone: &'static str,
    pub after: &'static str,
}

/// The father's.
pub const FATHER_LINES: Lines = Lines {
    freed_alone: "Oh thank you! It was really cold in there! But please, you must free my wife as well! Our son is depending on us!",
    after: "Thanks again for freeing me from that ice block! I might be a troll, but it was real uncomfortable in there!",
};

/// `FatherTrollDialogue.handle` and `MotherTrollDialogue.handle` (the same
/// body over each parent's lines). The mother's first prints
/// `getQuestStage(player) == 9 && getSubStage(player, ice) >= 5` (its reads
/// made, the line to standard output not modelled): `println`.
pub fn handle_parent<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    lines: &Lines,
    println: bool,
) -> Result<bool> {
    let p = this.player().ok_or(d::Error::Null)?;
    if println && dt::stage(host, &p)? == 9 {
        dt::sub_stage(host, &p, ICE)?;
    }
    let sub = dt::sub_stage(host, &p, ICE)?;
    if sub == 3
        && host.get_varbit(&p, VARBIT_FROZEN_FATHER)? == 1
        && host.get_varbit(&p, VARBIT_FROZEN_MOTHER)? == 1
    {
        dt::open_file(host, this, File::new(Chat))?;
    } else if dt::sub_stage(host, &p, ICE)? == 3 {
        dt::open_file(host, this, File::new(OneLine(lines.freed_alone)))?;
    } else if dt::sub_stage(host, &p, ICE)? == 4 {
        dt::open_file(host, this, File::new(ChatAfter))?;
    } else if (dt::stage(host, &p)? == 9 && dt::sub_stage(host, &p, ICE)? >= 5)
        || dt::stage(host, &p)? >= 10
    {
        dt::open_file(host, this, File::new(OneLine(lines.after)))?;
    }
    Ok(false)
}

/// `FatherTrollDialogue`.
pub struct FatherTrollDialogue;
impl<H: content::Host> PluginBody<H> for FatherTrollDialogue {
    fn class_name(&self) -> &str {
        "FatherTrollDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![FATHER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, FatherTrollDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        handle_parent(host, this, &FATHER_LINES, false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// A parent's anonymous one-line `DialogueFile` (its simple name is empty):
/// `npcl(OLD_CALM_TALK2, …)` at stage 0, then END_DIALOGUE.
pub struct OneLine(pub &'static str);
impl<H: content::Host> FileBody<H> for OneLine {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn class_name(&self) -> &str {
        ""
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        if this.stage(host)? == 0 {
            this.npcl(host, Some(F::OldCalmTalk2), Some(&text(self.0)))?;
            this.set_stage(host, END_DIALOGUE)?;
        }
        Ok(())
    }
}

fn says<H: content::Host>(host: &mut H, this: &File<H>, id: i32, x: F, m: &str) -> Result<()> {
    this.npcl_id(host, id, Some(x), Some(&text(m)))?;
    Ok(())
}
fn me<H: content::Host>(host: &mut H, this: &File<H>, m: &str) -> Result<()> {
    this.playerl_plain(host, Some(&text(m)))?;
    Ok(())
}
fn next<H: content::Host>(host: &mut H, this: &File<H>) -> Result<()> {
    let stage = this.stage(host)?;
    this.set_stage(host, stage.wrapping_add(1))
}

/// `ChatFatherAndMotherTrollDialogueFile`.
pub struct Chat;
impl<H: content::Host> FileBody<H> for Chat {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn class_name(&self) -> &str {
        "ChatFatherAndMotherTrollDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let (fa, mo, x) = (TROLL_FATHER, TROLL_MOTHER, F::OldCalmTalk2);
        let line = match this.stage(host)? {
            0 => (
                fa,
                "Phew! Am I glad to be out of that big ice cube! Are you okay too darling?",
            ),
            1 => (
                mo,
                "Yes, I thought we were done for! Why ever did that nasty Kamil freeze us up there anyway?",
            ),
            2 => (0, "He must have been trying to protect his Diamond..."),
            3 => (
                fa,
                "You mean that diamond I found the other day belonged to him? But why didn't he just ask for it back? It's not like I really want it or anything!",
            ),
            4 => (
                fa,
                "And how did you know we had that diamond anyway, fleshy?",
            ),
            5 => (
                0,
                "Your son told me. That's why I rescued you, it is very important that I have that diamond...",
            ),
            6 => (
                mo,
                "Ooohhhhh, my poor baby! He must have been so worried about us...",
            ),
            7 => (fa, "Yes, but he certainly inherited his Dad's smarts!"),
            8 => (
                fa,
                "If he'd told this fleshy that he had the Diamond and not us, we might never have been rescued!",
            ),
            9 => (
                0,
                "Wait... what? That stupid little troll kid had the diamond all along?",
            ),
            10 => (mo, "Don't you talk about my baby like that!"),
            11 => (
                fa,
                "Now, now dear, all's well that ends well. We've been freed and this fleshy has certainly earned himself that diamond.",
            ),
            12 => {
                says(
                    host,
                    this,
                    fa,
                    x,
                    "Let's get out of this terrible place and see our son!",
                )?;
                next(host, this)?;
                let p = this.player().ok_or(d::Error::Null)?;
                if dt::sub_stage(host, &p, ICE)? == 3 {
                    dt::set_sub_stage(host, &p, ICE, 4)?;
                }
                return Ok(());
            }
            13 => {
                let p = this.player().ok_or(d::Error::Null)?;
                H::troll_reunion_queue(host, &p)?;
                return this.end(host);
            }
            _ => return Ok(()),
        };
        match line {
            (0, m) => me(host, this, m)?,
            (id, m) => says(host, this, id, x, m)?,
        }
        next(host, this)
    }
}

/// `ChatFatherAndMotherTrollAfterDialogueFile`.
pub struct ChatAfter;
impl<H: content::Host> FileBody<H> for ChatAfter {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn class_name(&self) -> &str {
        "ChatFatherAndMotherTrollAfterDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let (t1, t2) = (F::OldCalmTalk1, F::OldCalmTalk2);
        match this.stage(host)? {
            0 => says(host, this, TROLL_CHILD, t2, "Mommy! Daddy! You're free!")?,
            1 => {
                let l = [
                    "That's right son, and it's all thanks to this brave",
                    "adventurer here.",
                    "Now, make sure you hand over that diamond he was",
                    "looking for.",
                ];
                this.npc_id_expr(
                    host,
                    TROLL_FATHER,
                    Some(t1),
                    &content::java_plugin::lines(&l),
                )?;
            }
            2 => says(
                host,
                this,
                TROLL_FATHER,
                t1,
                "It has been nothing but trouble for us, let's just get back to our cave and have dinner.",
            )?,
            3 => says(
                host,
                this,
                TROLL_MOTHER,
                t2,
                "That's right son, it's your favorite tonight too! A big plate of raw mackerel!",
            )?,
            4 => says(host, this, TROLL_CHILD, t2, "RAW MACKEREL! YUMMY!")?,
            5 => {
                says(
                    host,
                    this,
                    TROLL_CHILD,
                    t1,
                    "Here ya go mister! Thanks for getting my mom and dad away from the bad man!",
                )?;
                next(host, this)?;
                let p = this.player().ok_or(d::Error::Null)?;
                if (3..=4).contains(&dt::sub_stage(host, &p, ICE)?) {
                    f::give(host, &p, ICE_DIAMOND, 1)?;
                    dt::set_sub_stage(host, &p, ICE, 100)?;
                }
                return Ok(());
            }
            6 => {
                me(
                    host,
                    this,
                    "Don't worry about it, just as long as I don't have to go back into that blizzard.",
                )?;
                return this.set_stage(host, END_DIALOGUE);
            }
            _ => return Ok(()),
        }
        next(host, this)
    }
}
