//! `TheKnightsSword` (content/region/asgarnia/falador/quest/TheKnightsSword.java):
//! the Squire of Falador's castle has lost Sir Vyvin's sword; Reldo points
//! the player to the Imcando dwarf Thurgo, who after a redberry pie, the
//! portrait from Sir Vyvin's cupboard, two iron bars and blurite ore smiths
//! a replica.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters.
//! docs/the-knights-sword.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result,
    quest::{self, BLUE, RED},
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.asgarnia.falador.quest.TheKnightsSword";
/// `Quests.THE_KNIGHTS_SWORD`.
pub const THE_KNIGHTS_SWORD: &str = "THE_KNIGHTS_SWORD";
/// `PORTRAIT`.
pub const PORTRAIT: i32 = 666;
/// The blurite sword (667).
pub const BLURITE_SWORD: i32 = 667;
/// `Skills.SMITHING`.
pub const SMITHING: i32 = 13;

/// The quest object: `Quest(Quests.THE_KNIGHTS_SWORD, 22, 21, 1, 122, 0, 1,
/// 7)`; `newInstance` answers itself.
pub struct TheKnightsSword {
    definition: Definition,
}

impl Default for TheKnightsSword {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(THE_KNIGHTS_SWORD).expect("a Quests constant"),
                index: 22,
                button: 21,
                points: 1,
                configs: vec![122, 0, 1, 7],
            },
        }
    }
}

/// The crossed lines from line 4 + 7.
const DONE: [&str; 5] = [
    "<str>I told the Squire I would help him to replace the sword he",
    "<str>has lost. It could only be made by an Imcando Dwarf.",
    "<str>I found an Imcando Dwarf named Thurgo thanks to",
    "<str>information provided by Reldo. He wasn't very talkative",
    "<str>until I gave him a Redberry pie, which he gobbled up.",
];

fn lines(h: &mut dyn QuestHost, player: Player, from: i32, texts: &[&str]) -> Result<()> {
    for (at, text) in (from..).zip(texts) {
        quest::line(h, player, text, at)?;
    }
    Ok(())
}

impl Quest for TheKnightsSword {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the argument's
    /// stage; stage 0's lines are PacketDispatch strings.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let l = |h: &mut dyn QuestHost, text: &str, at: i32| quest::line(h, player, text, at);
        match stage {
            0 => {
                let texts = [
                    format!(
                        "{BLUE}I can start this quest by speaking to the {RED}Squire {BLUE}in the"
                    ),
                    format!(
                        "{BLUE}courtyard of the {RED}White Knights' Castle {BLUE}in {RED}southern Falador"
                    ),
                    format!("{BLUE}To complete this quest I need:"),
                    format!("{RED}Level 10 Mining"),
                    format!("{BLUE}and to be unafraid of {RED}Level 57 Ice Warriors."),
                ];
                for (child, text) in (4 + 7..).zip(&texts) {
                    h.send_string(player, text, 275, child)?;
                }
            }
            10 => {
                lines(h, player, 4 + 7, &DONE[..2])?;
                let a = format!(
                    "{BLUE}The Squire suggests I speak to {RED}Reldo {BLUE}in the {RED} Varrock Palace"
                );
                l(h, &a, 6 + 7)?;
                let b =
                    format!("{RED}Library {BLUE}for information about the {RED}Imcando Dwarves");
                l(h, &b, 7 + 7)?;
            }
            20 => {
                lines(h, player, 4 + 7, &DONE[..2])?;
                l(
                    h,
                    &format!("{BLUE}Reldo couldn't give me much information about the"),
                    6 + 7,
                )?;
                let b = format!(
                    "{RED}Imcando {BLUE}except a few live on the {RED}southern peninsula of"
                );
                l(h, &b, 7 + 7)?;
                let c = format!(
                    "{RED}Asgarnia, {BLUE}they dislike strangers, and LOVE {RED}redberry pies."
                );
                l(h, &c, 8 + 7)?;
            }
            30 => {
                lines(h, player, 4 + 7, &DONE)?;
                let a =
                    format!("{BLUE}He will help me now I have gained his trust through {RED}pie");
                l(h, &a, 9 + 7)?;
            }
            40 => {
                lines(h, player, 4 + 7, &DONE)?;
                let a = format!(
                    "{RED}Thurgo {BLUE}needs a {RED}picture of the sword {BLUE}before he can help."
                );
                l(h, &a, 9 + 7)?;
                let b = format!(
                    "{BLUE}I should probably ask the {RED}Squire {BLUE}about obtaining one"
                );
                l(h, &b, 10 + 7)?;
            }
            50 => {
                lines(h, player, 4 + 7, &DONE)?;
                l(
                    h,
                    "<str>Thurgo needed a picture of the sword to replace.",
                    9 + 7,
                )?;
                if !h.inventory_contains(player, PORTRAIT, 1)? {
                    l(
                        h,
                        &format!("{BLUE}The Squire told me about a {RED}portrait "),
                        10 + 7,
                    )?;
                    let b = format!(
                        "{BLUE}which has a {RED}picture of the sword {BLUE}in {RED}Sir Vyvin's room"
                    );
                    l(h, &b, 11 + 7)?;
                } else {
                    let a = format!(
                        "{BLUE}I now have a picture of the {RED}Knight's Sword {BLUE}- I should take it"
                    );
                    l(h, &a, 10 + 7)?;
                    l(
                        h,
                        &format!("{BLUE}to {RED}Thurgo {BLUE}so that he can duplicate it."),
                        11 + 7,
                    )?;
                }
            }
            60 => {
                lines(h, player, 4 + 7, &DONE)?;
                l(
                    h,
                    "<str>Thurgo needed a picture of the sword before he could",
                    9 + 7,
                )?;
                l(
                    h,
                    "<str>start work on a replacement. I took him a portrait of it.",
                    10 + 7,
                )?;
                let held = h.inventory_contains(player, BLURITE_SWORD, 1)?
                    || h.equipment_contains(player, BLURITE_SWORD, 1)?
                    || h.bank_contains(player, BLURITE_SWORD, 1)?;
                if held {
                    l(
                        h,
                        "<str>Thurgo has now smithed me a replica of Sir Vyvin's sword.",
                        11 + 7,
                    )?;
                    let b = format!(
                        "{BLUE}I should return it to the {RED}Squire {BLUE}for my {RED}reward"
                    );
                    l(h, &b, 13 + 7)?;
                } else {
                    let a = format!(
                        "{BLUE}according to {RED}Thurgo {BLUE}to make a {RED}replica sword {BLUE}he will need"
                    );
                    l(h, &a, 11 + 7)?;
                    let b = format!(
                        "{RED}two Iron Bars {BLUE}and some {RED}Blurite Ore. Blurite Ore {BLUE}can only be"
                    );
                    l(h, &b, 12 + 7)?;
                    l(
                        h,
                        &format!("{BLUE}found {RED}deep in the caves below Thurgo's house"),
                        13 + 7,
                    )?;
                }
            }
            100 => {
                let done = [
                    "<str>Thurgo needed a picture of the sword before he could",
                    "<str>start work on a replacement. I took him a portrait of it.",
                    "<str>After bringing Thurgo two iron bars and some blurite ore",
                    "<str>he made me a fine replica of Sir Vyvin's Sword, which I",
                    "<str>returned to the Squire for a reward.",
                ];
                lines(h, player, 4 + 7, &done)?;
                l(h, "<col=FF0000>QUEST COMPLETE!</col>", 10 + 7)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the reward lines, the sword's model
    /// and 12,725 Smithing experience (`getSkills().addExperience`).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "1 Quest Point", 277, 8 + 2)?;
        h.send_string(player, "12,725 Smithing XP", 277, 9 + 2)?;
        h.send_string(
            player,
            "You have completed the Knight's Sword Quest!",
            277,
            2 + 2,
        )?;
        h.item_zoom(player, BLURITE_SWORD, 230, 277, 3 + 2)?;
        h.add_experience(player, SMITHING, 12725.0)
    }
}
