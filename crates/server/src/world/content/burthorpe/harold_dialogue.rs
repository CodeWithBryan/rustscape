//! `HaroldDialogue` (content/region/asgarnia/burthorpe/dialogue/HaroldDialogue.kt)
//! and the file it opens, `HaroldDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/deathplateau/HaroldDialogueFile.kt).
//! Harold (1078), the guard who lost the combination, at the Toad and
//! Chicken: from Death Plateau stage 10 he will not talk (stage 11), takes
//! an Asgarnian Ale (stage 12) and, after the IOU, writes another when it
//! is lost.
//!
//! The plugin opens the file without returning (as the original does), so
//! its own talk runs after the file's first line.
//!
//! Partly ported. Each step that needs a delayed task, the wager's input
//! dialogue or the dice game refuses by name before it does anything:
//! the ale drunk (`runTask` after the ale: the plugin's stage 5, the
//! file's stage 12 line 5 and the later stages' line 32), the Blurberry
//! Special drunk (stage 13 line 24), the wager (stage 13 line 31, stage 14
//! line 23) and so the dice game, the winnings and the IOU it leads to
//! (DiceGameInterfaceListener, interface 99). docs/death-plateau.md lists
//! them.
//!
//! Checked against fixtures/harold-dialogue (oracle/harold-dialogue), whose
//! cases stop before a refused step.
use super::files::{
    self as f, HAROLD_MONEY, JUMP_STAGE, Line, Line::N, Line::P, give, held, next, player_of, say,
    send_item_dialogue, set_stage_of, stage_of, topic,
};
use crate::world::{
    content::{self, Attr},
    dialogue::{
        self as d, Arg, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Plugin,
        PluginBody, Result, START_DIALOGUE,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.HAROLD_1078`.
pub const HAROLD: i32 = 1078;
/// `Items.ASGARNIAN_ALE_1905`.
pub const ALE: i32 = 1905;
/// `Items.BLURBERRY_SPECIAL_2064`.
pub const BLURBERRY_SPECIAL: i32 = 2064;
/// `Items.PREMADE_BLURB_SP_2028`.
pub const PREMADE_BLURBERRY: i32 = 2028;
/// `Items.IOU_3103`.
pub const IOU: i32 = 3103;
/// `Items.COMBINATION_3102`.
pub const COMBINATION: i32 = 3102;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.dialogue.HaroldDialogue",
    topic: "harold-dialogue",
    live: true,
};

/// `HaroldDialogue`, the registered prototype (ClassScanner: `HaroldDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(HaroldDialogue)
}

/// A named refusal (docs/death-plateau.md "Not ported").
fn refuse<T>(what: &str) -> Result<T> {
    Err(content::refused(&format!(
        "HaroldDialogue/HaroldDialogueFile: the {what}"
    )))
}
const GIVE_ALE: &str = "You give Harold an Asgarnian Ale.";
const ALE_PLEASE: Line = N(F::Happy, "Now you're talking! An Asgarnian Ale, please!");
const GET_ONE: &str = "I'll go and get you one.";

/// `HaroldDialogue`.
pub struct HaroldDialogue;
impl<H: content::Host> PluginBody<H> for HaroldDialogue {
    fn class_name(&self) -> &str {
        "HaroldDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![HAROLD])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, HaroldDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = this.player().ok_or(d::Error::Null)?;
        if matches!(stage_of(host, &p)?, 10..=29) {
            // No return: the plugin's own talk follows.
            let npc = this.npc().ok_or(d::Error::Null)?;
            let file = File::new(HaroldDialogueFile);
            api::open_dialogue(host, &p, &Dialogue::File(file), &[Arg::Npc(npc)])?;
        }
        let lines = content::java_plugin::lines;
        let inc = |this: &Plugin<H>| this.set_stage(this.stage().wrapping_add(1));
        match this.stage() {
            START_DIALOGUE => {
                this.player_expr(host, Some(F::Friendly), &lines(&["Hello there."]))?;
                inc(this);
            }
            1 => {
                this.npc_expr(host, Some(F::Friendly), &lines(&["Hi."]))?;
                inc(this);
            }
            2 => {
                let l = lines(&["Can I buy you a drink?"]);
                this.player_expr(host, Some(F::Friendly), &l)?;
                inc(this);
            }
            3 => {
                let l = lines(&["Now you're talking! An Asgarnian Ale, please!"]);
                this.npc_expr(host, Some(F::Happy), &l)?;
                inc(this);
            }
            4 => {
                let p = this.player().ok_or(d::Error::Null)?;
                let removed = content::Services::api_remove_item(
                    host,
                    &p,
                    content::ItemArg::Id(ALE),
                    content::ApiContainer::Inventory,
                )?;
                if removed {
                    content::Services::api_send_message(host, &p, GIVE_ALE)?;
                    send_item_dialogue(host, &p, ALE, GIVE_ALE)?;
                    inc(this);
                } else {
                    this.player_expr(host, Some(F::Friendly), &lines(&[GET_ONE]))?;
                    this.set_stage(END_DIALOGUE);
                }
            }
            5 => return refuse("ale drunk (runTask)"),
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

const COMBINATION_TALK: [Line; 4] = [
    N(
        F::Friendly,
        "I honestly don't know! I've looked everywhere. I've searched the castle and my room!",
    ),
    P(
        F::Asking,
        "Have you tried looking between here and the castle?",
    ),
    N(F::Friendly, "Yeah, I tried that."),
    N(F::Friendly, "I need another beer."),
];
const IOU_GIVEN: &str = "Harold has given you an IOU scribbled on some paper.";

fn plain<H: content::Host>(
    host: &mut H,
    this: &File<H>,
    player: bool,
    x: F,
    m: &str,
) -> Result<()> {
    if player {
        f::player(host, this, x, &[m])
    } else {
        f::npc(host, this, x, &[m])
    }
}

/// `HaroldDialogueFile`.
pub struct HaroldDialogueFile;
impl HaroldDialogueFile {
    fn three_topics<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        x: F,
        gamble: i32,
        drink: i32,
    ) -> Result<()> {
        f::topics(
            host,
            this,
            &[
                topic(x, "Where were you when you last had the combination?", 10),
                topic(F::Friendly, "Would you like to gamble?", gamble),
                topic(F::Friendly, "Can I buy you a drink?", drink),
            ],
        )
    }
    /// Stages 10 to 12.
    fn early<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        quest: i32,
        stage: i32,
    ) -> Result<()> {
        match (quest, stage) {
            (10 | 11, START_DIALOGUE) => {
                plain(host, this, true, F::Friendly, "Hello there.")?;
                next(host, this)?;
            }
            (12, START_DIALOGUE) => {
                say(host, this, P(F::Friendly, "Hello there."))?;
                next(host, this)?;
            }
            (10 | 12, 1) => {
                say(host, this, N(F::Friendly, "Hi."))?;
                next(host, this)?;
            }
            (11, 1) => {
                say(host, this, N(F::Annoyed, "What?"))?;
                next(host, this)?;
            }
            (10 | 11, 2) => {
                let m = "You're the guard that was on duty last night?";
                say(host, this, P(F::Friendly, m))?;
                next(host, this)?;
            }
            (10, 3) => {
                say(host, this, N(F::Friendly, "Yeah."))?;
                next(host, this)?;
            }
            (10, 4) => {
                let m = "Denulth said that you lost the combination to the equipment room ?";
                say(host, this, P(F::Happy, m))?;
                next(host, this)?;
            }
            (10, 5) => {
                say(host, this, N(F::Friendly, "I don't want to talk about it!"))?;
                set_stage_of(host, p, 11)?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (11, 3) => {
                let m = "I said I didn't want to talk about it!";
                say(host, this, N(F::Friendly, m))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (12, 2) => {
                say(host, this, P(F::Friendly, "Can I buy you a drink?"))?;
                next(host, this)?;
            }
            (12, 3) => {
                say(host, this, ALE_PLEASE)?;
                next(host, this)?;
            }
            (12, 4) => {
                if held(host, p, ALE, 1)? {
                    content::Services::api_remove_item(
                        host,
                        p,
                        content::ItemArg::Id(ALE),
                        content::ApiContainer::Inventory,
                    )?;
                    set_stage_of(host, p, 12)?;
                    content::Services::api_send_message(host, p, GIVE_ALE)?;
                    content::Services::api_set_attribute(host, p, HAROLD_MONEY, Attr::Int(200))?;
                    send_item_dialogue(host, p, ALE, GIVE_ALE)?;
                    next(host, this)?;
                } else {
                    say(host, this, P(F::Friendly, GET_ONE))?;
                    f::goto(host, this, END_DIALOGUE)?;
                }
            }
            (12, 5) => return refuse("ale drunk (runTask)"),
            _ => {}
        }
        Ok(())
    }
    /// Stages 13 and 14, up to the wager.
    fn drinks<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        quest: i32,
        stage: i32,
    ) -> Result<()> {
        match (quest, stage) {
            (_, START_DIALOGUE) => {
                plain(host, this, true, F::Friendly, "Hello there.")?;
                next(host, this)?;
            }
            (13, 1) => {
                plain(host, this, false, F::Friendly, "Hi.")?;
                next(host, this)?;
            }
            (14, 1) => {
                plain(host, this, false, F::Drunk, "'Ello matey!'")?;
                next(host, this)?;
            }
            (13, 2) => self.three_topics(host, this, F::Asking, 30, 20)?,
            (14, 2) => self.three_topics(host, this, F::Thinking, 20, 15)?,
            (13, 10..=13) => {
                say(host, this, COMBINATION_TALK[(stage - 10) as usize])?;
                if stage == 13 {
                    f::goto(host, this, END_DIALOGUE)?;
                } else {
                    next(host, this)?;
                }
            }
            (13, 20) => {
                let m = "Sounds good! I normally drink Asgarnian Ale but you know what?";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            (13, 21) => {
                say(host, this, P(F::Asking, "What?"))?;
                next(host, this)?;
            }
            (13, 22) => {
                let m = "I really fancy one of those Blurberry Specials. I never get over to the Gnome Stronghold so I haven't had one for ages!";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            (13, 23) => {
                let removed = remove_id(host, p, BLURBERRY_SPECIAL)?
                    || remove_id(host, p, PREMADE_BLURBERRY)?;
                if removed {
                    let m = "You give Harold a Blurberry Special.";
                    content::Services::api_send_message(host, p, m)?;
                    send_item_dialogue(host, p, BLURBERRY_SPECIAL, m)?;
                    next(host, this)?;
                } else {
                    plain(host, this, true, F::Friendly, GET_ONE)?;
                    f::goto(host, this, END_DIALOGUE)?;
                }
            }
            (13, 24) => return refuse("Blurberry Special drunk (runTask)"),
            (13, 30) => {
                let m = "Good. Good. I have some dice. How much do you want to offer?";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            (13, 31..) | (14, 23..) => {
                return refuse("wager and dice game (sendInputDialogue, interface 99)");
            }
            (14, 10) => {
                plain(host, this, false, F::Drunk, "Hmm...!")?;
                next(host, this)?;
            }
            (14, 11) => {
                plain(host, this, false, F::Drunk, "Er...!")?;
                next(host, this)?;
            }
            (14, 12) => {
                plain(host, this, false, F::Drunk, "What wash the queshtion?")?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (14, 15) => {
                say(host, this, N(F::Drunk, "I fink I've had enough!"))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (14, 20..=22) => {
                let m = ["Shure!", "Place your betsh pleashe!", "*giggle*!"][(stage - 20) as usize];
                plain(host, this, false, F::Drunk, m)?;
                next(host, this)?;
            }
            _ => {}
        }
        Ok(())
    }
    /// Stages 15 to 29: the IOU (or the combination) written again.
    fn later<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        quest: i32,
        stage: i32,
    ) -> Result<()> {
        match stage {
            START_DIALOGUE => {
                say(host, this, N(F::Friendly, "Hi."))?;
                let paper = if quest == 15 {
                    held(host, p, IOU, 1)?
                } else {
                    held(host, p, COMBINATION, 1)? || held(host, p, IOU, 1)?
                };
                if paper {
                    f::goto(host, this, 5)?;
                } else {
                    next(host, this)?;
                }
            }
            1 => {
                say(host, this, P(F::Friendly, "I've lost the IOU you gave me."))?;
                next(host, this)?;
            }
            2 => {
                say(host, this, N(F::Friendly, "I'll write you another."))?;
                next(host, this)?;
            }
            3 => {
                if quest == 15 {
                    give(host, p, IOU, 1)?;
                    send_item_dialogue(host, p, IOU, IOU_GIVEN)?;
                } else {
                    give(host, p, COMBINATION, 1)?;
                    let m = "Harold has given you the IOU, which you know is the combination.";
                    send_item_dialogue(host, p, COMBINATION, m)?;
                }
                f::goto(host, this, END_DIALOGUE)?;
            }
            5 => {
                plain(host, this, false, F::Friendly, "Hi.")?;
                next(host, this)?;
            }
            6 => self.three_topics(host, this, F::Asking, 30, 20)?,
            10..=13 => {
                say(host, this, COMBINATION_TALK[(stage - 10) as usize])?;
                if stage == 13 {
                    f::goto(host, this, END_DIALOGUE)?;
                } else {
                    next(host, this)?;
                }
            }
            20 => {
                say(host, this, N(F::Friendly, "I've run out of money!"))?;
                next(host, this)?;
            }
            21 => {
                say(host, this, N(F::Friendly, "Oh dear. I need beer."))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            30 => {
                say(host, this, ALE_PLEASE)?;
                next(host, this)?;
            }
            31 => {
                if held(host, p, ALE, 1)? {
                    remove_id(host, p, ALE)?;
                    content::Services::api_send_message(host, p, GIVE_ALE)?;
                    send_item_dialogue(host, p, ALE, GIVE_ALE)?;
                    next(host, this)?;
                } else {
                    say(host, this, P(F::Friendly, GET_ONE))?;
                    f::goto(host, this, END_DIALOGUE)?;
                }
            }
            32 => return refuse("ale drunk (runTask)"),
            _ => {}
        }
        Ok(())
    }
}
/// ContentAPI `removeItem(player, id)`.
fn remove_id<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    content::Services::api_remove_item(
        host,
        p,
        content::ItemArg::Id(id),
        content::ApiContainer::Inventory,
    )
}
fn int_attribute<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: i32,
) -> Result<i32> {
    match content::Services::api_get_attribute(host, p, key, Some(Attr::Int(default)))? {
        Some(Attr::Int(v)) => Ok(v),
        _ => Err(d::Error::Cast),
    }
}
impl<H: content::Host> FileBody<H> for HaroldDialogueFile {
    fn class_name(&self) -> &str {
        "HaroldDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = player_of(this)?;
        if int_attribute(host, &p, JUMP_STAGE, 0)? != 0 {
            let jump = int_attribute(host, &p, JUMP_STAGE, 0)?;
            this.set_stage(host, jump)?;
            content::Services::api_set_attribute(host, &p, JUMP_STAGE, Attr::Int(0))?;
        }
        // `println(getAttribute(player!!, ATTRIBUTE_HAROLD_MONEY, -1))`.
        int_attribute(host, &p, HAROLD_MONEY, -1)?;
        let quest = stage_of(host, &p)?;
        if !matches!(quest, 10..=29) {
            return Ok(());
        }
        let stage = this.stage(host)?;
        match quest {
            10..=12 => self.early(host, this, &p, quest, stage),
            13 | 14 => self.drinks(host, this, &p, quest, stage),
            _ => self.later(host, this, &p, quest, stage),
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
