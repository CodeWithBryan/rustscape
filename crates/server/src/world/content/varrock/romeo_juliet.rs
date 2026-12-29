//! `RomeoJuliet` (content/region/misthalin/varrock/quest/romeo/RomeoJuliet.java):
//! Romeo by Varrock's fountain has lost Juliet; the player carries messages
//! between them, asks Father Lawrence and the Apothecary for help (the
//! cadava potion) and finally takes Romeo to the crypt.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters.
//! docs/romeo-juliet.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result,
    quest::{self, BLUE, RED},
    repository,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.varrock.quest.romeo.RomeoJuliet";
/// `Quests.ROMEO_JULIET`.
pub const ROMEO_JULIET: &str = "ROMEO_JULIET";
/// The cadava berries the stage-50 journal looks for.
pub const CADAVA_BERRIES: i32 = 753;
/// The reward screen's model (the cadava potion).
pub const CADAVA_POTION: i32 = 756;

/// The quest object: `Quest(Quests.ROMEO_JULIET, 26, 25, 5, 144, 0, 1,
/// 100)`; `newInstance` answers itself.
pub struct RomeoJuliet {
    definition: Definition,
}

impl Default for RomeoJuliet {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(ROMEO_JULIET).expect("a Quests constant"),
                index: 26,
                button: 25,
                points: 5,
                configs: vec![144, 0, 1, 100],
            },
        }
    }
}

/// The crossed lines the journal repeats from line 4 + 7 as the quest goes
/// on (stage 20 has its own fourth line).
const DONE: [&str; 14] = [
    "<str>I have agreed to find Juliet for Romeo and tell her how he",
    "<str>feels. For some reason he can't just do this himself.",
    "<str>I found Juliet on the Western edge of Varrock, and told",
    "<str>her about Romeo. She gave me a message to take back",
    "<str>I delivered the message to Romeo, and he was sad to hear",
    "<str>that Juliet's father opposed their marriage. However, he",
    "<str>said that Father Lawrence might be able to overcome this.",
    "<str>I found Father Lawrence and he suggested the use of a",
    "<str>potion to fool Juliet's father that she is dead so that",
    "<str>Romeo and Juliet can be together in peace.",
    "<str>I went to the Apothecary regarding making this cadava",
    "<str>potion, and he told me to bring him some cadava berries",
    "<str>After the Apothecary made me the potion, I delivered it to",
    "<str>Juliet. She asked me to tell Romeo the plan.",
];

/// Quest's `line` for each text from line `from`.
fn lines(h: &mut dyn QuestHost, player: Player, from: i32, texts: &[&str]) -> Result<()> {
    for (at, text) in (from..).zip(texts) {
        quest::line(h, player, text, at)?;
    }
    Ok(())
}

impl Quest for RomeoJuliet {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the lines of
    /// `getStage(player)` (the repository's, not the argument).
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let l = |h: &mut dyn QuestHost, text: &str, at: i32| quest::line(h, player, text, at);
        match quest::get_stage(h, &self.definition, player)? {
            0 => {
                let first = format!(
                    "{BLUE}I can start this quest by speaking to {RED}Romeo {BLUE}in {RED}Varrock"
                );
                l(h, &first, 4 + 7)?;
                l(
                    h,
                    &format!("{BLUE}central square by the {RED}fountain."),
                    5 + 7,
                )?;
            }
            10 => {
                lines(h, player, 4 + 7, &DONE[..2])?;
                let next =
                    format!("{BLUE}I should go and speak to {RED}Juliet{BLUE}, wherever she is?");
                l(h, &next, 7 + 7)?;
            }
            20 => {
                lines(h, player, 4 + 7, &DONE[..3])?;
                // The original's line as written (a misplaced edit).
                l(
                    h,
                    "<str>her about Romeo. She gave me a message + 7+ 7); take back",
                    7 + 7,
                )?;
                let next = format!(
                    "{BLUE}I should take the {RED}message {BLUE}from{RED} Juliet {BLUE}to{RED} Romeo."
                );
                l(h, &next, 8 + 7)?;
            }
            30 => {
                lines(h, player, 4 + 7, &DONE[..7])?;
                let next = format!(
                    "{BLUE}I should find{RED} Father Lawrence {BLUE}and see how we can help."
                );
                l(h, &next, 11 + 7)?;
            }
            40 => {
                lines(h, player, 4 + 7, &DONE[..10])?;
                let next = format!(
                    "{BLUE}I need to find the {RED}Apothecary {BLUE}to make a {RED}cadava potion."
                );
                l(h, &next, 14 + 7)?;
            }
            50 => {
                lines(h, player, 4 + 7, &DONE[..12])?;
                let next = if !h.inventory_contains(player, CADAVA_BERRIES, 1)? {
                    format!("{BLUE}I will have to find some {RED}Cadava berries{BLUE} somewhere!")
                } else {
                    format!(
                        "{BLUE}I should take these {RED}cadava berries{BLUE} to the {RED}Apothecary."
                    )
                };
                l(h, &next, 16 + 7)?;
            }
            60 => {
                lines(h, player, 4 + 7, &DONE[..12])?;
                let next =
                    format!("{BLUE}I should take this {RED}cadava potion {BLUE}to {RED}Juliet.");
                l(h, &next, 16 + 7)?;
            }
            70 => {
                lines(h, player, 4 + 7, &DONE)?;
                let next =
                    format!("{BLUE}I have to find {RED}Romeo{BLUE} and tell him what's happened.");
                l(h, &next, 18 + 7)?;
            }
            100 => {
                let done = [
                    "<str>Romeo and Juliet can be together in peace.",
                    "<str>I went to the Apothecary regarding making this cadava",
                    "<str>potion, and he told me to bring him some cadava berries.",
                    "<str>After the Apothecary made me the potion, I delivered it to",
                    "<str>Juliet. She asked me to tell Romeo the plan.",
                    "<str>I told Romeo what was going to happen, but I'm not exactly",
                    "<str>sure he understood what was happening. Ah well, I was",
                    "<str>rewarded for all of my help regardless.",
                ];
                lines(h, player, 4 + 7, &done)?;
                l(h, "<col=FF0000>QUEST COMPLETE!", 13 + 7)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// `finish(player)`: nothing once completed (the repository's
    /// `getQuest(ROMEO_JULIET).isCompleted`); else the base body, the points
    /// line, the potion's model and the tab synchronised.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        if quest::is_completed(h, &self.definition, player)? {
            return Ok(());
        }
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "5 Quest Points", 277, 8 + 2)?;
        h.item_zoom(player, CADAVA_POTION, 240, 277, 3 + 2)?;
        repository::syncronize_tab(h, player)
    }
}
