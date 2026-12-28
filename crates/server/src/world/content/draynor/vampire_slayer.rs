//! `VampireSlayer` (content/region/misthalin/draynor/quest/vampire/VampireSlayer.java):
//! Morgan's plea in Draynor Village, Dr Harlow's advice in the Blue Moon Inn
//! and Count Draynor in the manor's basement. Morgan starts it
//! (`morgan_dialogue`), Dr Harlow moves it to 20 and 30 (`dr_harlow_dialogue`)
//! and the vampire's death finishes it (`world::npc_classes`'
//! VampireSlayerNPC); the coffin, the garlic cupboard and the basement
//! stairs are VampireSlayerPlugin's (`vampire_slayer_plugin`).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by the
//! dialogue corpora under the quest kit's overlay.
//! docs/vampire-slayer.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result,
    quest::{self, BLUE, RED},
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.draynor.quest.vampire.VampireSlayer";
/// `Quests.VAMPIRE_SLAYER`.
pub const VAMPIRE_SLAYER: &str = "VAMPIRE_SLAYER";
/// `Skills.ATTACK`.
pub const ATTACK: i32 = 0;
/// The stake (1549): the reward screen's model.
pub const STAKE: i32 = 1549;

/// The quest object: `Quest(Quests.VAMPIRE_SLAYER, 30, 29, 3, 178, 0, 1, 3)`;
/// `newInstance` answers itself.
pub struct VampireSlayer {
    definition: Definition,
}

impl Default for VampireSlayer {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(VAMPIRE_SLAYER).expect("a Quests constant"),
                index: 30,
                button: 29,
                points: 3,
                configs: vec![178, 0, 1, 3],
            },
        }
    }
}

impl Quest for VampireSlayer {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body with the argument, then
    /// the lines of `getStage(player)` (the repository's stage, not the
    /// argument): 0, 10, 20, 30 and 100 exactly; any other stage draws only
    /// the base body. Lines are `n + 7`.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let line = |h: &mut dyn QuestHost, text: &str, n: i32| quest::line(h, player, text, n + 7);
        let morgan = |h: &mut dyn QuestHost| {
            line(
                h,
                "<str>I spoke to Morgan in Draynor Village. He told me that the",
                4,
            )?;
            line(
                h,
                "<str>locals are being attacked by a terrifying Vampire!",
                5,
            )
        };
        let harlow = |h: &mut dyn QuestHost| {
            line(
                h,
                "<str>I have spoken to Dr Harlow. He seemed terribly drunk, and",
                7,
            )?;
            line(h, "<str>he kept asking me to buy him drinks.", 8)
        };
        if quest::get_stage(h, &self.definition, player)? == 0 {
            line(
                h,
                &format!("{BLUE}I can start this quest by speaking to {RED}Morgan who is in"),
                4,
            )?;
            line(h, &format!("{RED}Draynor Village."), 5)?;
            line(h, &format!("{BLUE}Requirements:"), 7)?;
            line(
                h,
                &format!("{BLUE}Must be able to kill a level 34 {RED}Vampire."),
                8,
            )?;
        }
        if quest::get_stage(h, &self.definition, player)? == 10 {
            morgan(h)?;
            line(
                h,
                &format!(
                    "{BLUE}I need to speak to {RED}Dr Harlow {BLUE}who can normally be found in"
                ),
                7,
            )?;
            line(
                h,
                &format!("{BLUE}the {RED} Blue Moon Inn{BLUE} in {RED}Varrock."),
                8,
            )?;
        }
        if quest::get_stage(h, &self.definition, player)? == 20 {
            morgan(h)?;
            harlow(h)?;
            line(
                h,
                &format!(
                    "{BLUE}I should see what advice {RED}Dr Harlow{BLUE} can give me about killing"
                ),
                10,
            )?;
            line(h, &format!("{RED}Vampires."), 11)?;
            line(
                h,
                &format!("{BLUE}When I'm ready, I should go to {RED}Draynor Manor{BLUE}, north of"),
                12,
            )?;
            line(
                h,
                &format!(
                    "{BLUE}Draynor to kill the {RED}Vampire{BLUE} that's living in the basement."
                ),
                13,
            )?;
        }
        if quest::get_stage(h, &self.definition, player)? == 30 {
            morgan(h)?;
            harlow(h)?;
            line(
                h,
                "<str>Dr Harlow gave me a stake to finish off the Vampire then",
                10,
            )?;
            line(
                h,
                "<str>I'm fighting it. I've got a hammer to drive the stake deep",
                11,
            )?;
            line(
                h,
                "<str>into the Vampire's chest, and I have some garlic which",
                12,
            )?;
            line(h, "<str>should weaken the Vampire.", 13)?;
            line(
                h,
                &format!("{BLUE}When i'm ready, I should go to {RED}Draynor Manor{BLUE}, north of"),
                14,
            )?;
            line(
                h,
                &format!(
                    "{BLUE}Draynor to kill the {RED}Vampire{BLUE} that's living in the basement."
                ),
                15,
            )?;
        }
        if quest::get_stage(h, &self.definition, player)? == 100 {
            morgan(h)?;
            harlow(h)?;
            line(
                h,
                "<str>I have killed the Vampire, Count Draynor. Draynor Village is",
                10,
            )?;
            line(h, "<str>now safe!", 11)?;
            line(h, "<col=FF0000>QUEST COMPLETE!", 12)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, 4825 Attack experience
    /// (`getSkills().addExperience`), the two reward lines (PacketDispatch
    /// `sendString` at 277's children 10 and 11) and the stake's model
    /// (PacketDispatch `sendItemZoomOnInterface(1549, 260, 277, 5)`).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.add_experience(player, ATTACK, 4825.0)?;
        h.send_string(player, "3 Quest Point", 277, 10)?;
        h.send_string(player, "4825 Attack XP", 277, 11)?;
        h.item_zoom(player, STAKE, 260, 277, 5)
    }
}
