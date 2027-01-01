//! `DemonSlayer` (content/region/misthalin/varrock/quest/demonslayer/DemonSlayer.java):
//! Gypsy Aris's vision, Silverlight behind Sir Prysin's three keys and
//! Delrith banished at the stone circle. Its `newInstance` defines the
//! quest's seven plugins and its nested `CaptainRovinDialogue`
//! ([`super::captain_rovin_dialogue`]); the incantation helpers are
//! [`get_incantation`] and [`generate_incantation`].
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters.
//! docs/demon-slayer.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result,
    quest::{self, BLUE, RED},
    repository,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.varrock.quest.demonslayer.DemonSlayer";
/// `Quests.DEMON_SLAYER`.
pub const DEMON_SLAYER: &str = "DEMON_SLAYER";
/// What `newInstance` defines, in order.
pub const PLUGINS: [&str; 8] = [
    "content.region.misthalin.varrock.quest.demonslayer.DemonSlayerPlugin",
    "content.region.misthalin.varrock.quest.demonslayer.DSlayerDrainPlugin",
    "content.region.misthalin.varrock.quest.demonslayer.DemonSlayerCutscene",
    "content.region.misthalin.varrock.quest.demonslayer.WallyCutscenePlugin",
    "content.region.misthalin.varrock.quest.demonslayer.GypsyArisDialogue",
    "content.region.misthalin.varrock.quest.demonslayer.SirPyrsinDialogue",
    "content.region.misthalin.varrock.quest.demonslayer.TraibornDialogue",
    "content.region.misthalin.varrock.quest.demonslayer.DemonSlayer$CaptainRovinDialogue",
];
/// The class's Item constants.
pub const SILVERLIGHT: i32 = 2402;
pub const FIRST_KEY: i32 = 2401;
pub const SECOND_KEY: i32 = 2400;
pub const THIRD_KEY: i32 = 2399;
/// `INCANTATIONS`, the words the incantation is shuffled from.
pub const INCANTATIONS: [&str; 5] = ["Carlem", "Aber", "Purchai", "Camerinthum", "Gabindo"];
/// The attributes `finish` removes.
pub const TRAIBORN: &str = "demon-slayer:traiborn";
pub const INCANTATION: &str = "demon-slayer:incantation";
pub const POURED: &str = "demon-slayer:poured";
pub const RECEIVED: &str = "demon-slayer:received";

/// The quest object: `Quest(Quests.DEMON_SLAYER, 16, 15, 3, 222, 0, 1, 3)`;
/// `newInstance` answers itself.
pub struct DemonSlayer {
    definition: Definition,
}

impl Default for DemonSlayer {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(DEMON_SLAYER).expect("a Quests constant"),
                index: 16,
                button: 15,
                points: 3,
                configs: vec![222, 0, 1, 3],
            },
        }
    }
}

/// `player.hasItem(item)`: the inventory's, the bank's, then the
/// equipment's `containsItem` (`contains(id, amount)`), short-circuiting.
fn has_item(h: &mut dyn QuestHost, player: Player, id: i32) -> Result<bool> {
    Ok(h.inventory_contains(player, id, 1)?
        || h.bank_contains(player, id, 1)?
        || h.equipment_contains(player, id, 1)?)
}

/// The private `generateIncantation()`: the five words in a list,
/// `Collections.shuffle` (`shuffle_int(bound)` is `nextInt(bound)` of the
/// shuffle's generator), joined by `"... "`.
pub fn shuffled_incantation(shuffle_int: &mut dyn FnMut(i32) -> i32) -> String {
    let mut words = INCANTATIONS.to_vec();
    for i in (2..=words.len()).rev() {
        let other = shuffle_int(i as i32) as usize;
        words.swap(i - 1, other);
    }
    words.join("... ")
}

impl Quest for DemonSlayer {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    fn new_instance(&self, h: &mut dyn QuestHost) -> Result<()> {
        for plugin in PLUGINS {
            h.define_plugin(plugin)?;
        }
        Ok(())
    }

    /// `drawJournal(player, stage)`: the base body with the argument, then
    /// the lines of `getStage(player)`. Stage 0's are PacketDispatch
    /// strings; the line numbers are the original's sums.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let l = |h: &mut dyn QuestHost, text: &str, n: i32| quest::line(h, player, text, n);
        let gypsy = |h: &mut dyn QuestHost, third: i32| -> Result<()> {
            l(
                h,
                "<str>I spoke to the Gypsy in Varrock Square who saw my future.",
                4 + 8,
            )?;
            l(
                h,
                "<str>Unfortunately it involved killing a demon who nearly",
                5 + 8,
            )?;
            l(h, "<str>destroyed Varrock over 150 years ago.", third)
        };
        match quest::get_stage(h, &self.definition, player)? {
            0 => {
                let s = format!(
                    "{BLUE}I can start this quest by speaking to the {RED}Gypsy {BLUE}in the {RED}tent"
                );
                h.send_string(player, &s, 275, 4 + 8)?;
                h.send_string(
                    player,
                    &format!("{BLUE}in {RED}Varrock's main square"),
                    275,
                    5 + 8,
                )?;
                let s = format!(
                    "{BLUE}I must be able to defeat a level 27 {RED}apocalyptic demon{BLUE}!"
                );
                h.send_string(player, &s, 275, 7 + 8)?;
            }
            10 => {
                gypsy(h, 6 + 7)?;
                let s = format!(
                    "{BLUE}To defeat the {RED}demon {BLUE}I need the magical sword {RED}Silverlight."
                );
                l(h, &s, 8 + 8)?;
                let s = format!(
                    "{BLUE}I should ask {RED}Sir Prysin {BLUE}in {RED}Varrock Palace {BLUE}where it is."
                );
                l(h, &s, 9 + 8)?;
            }
            20 => {
                gypsy(h, 6 + 8)?;
                let s = format!(
                    "{BLUE}To defeat the {RED}demon {BLUE}I need the magical sword {RED}Silverlight."
                );
                l(h, &s, 8 + 8)?;
                let s = format!(
                    "{RED}Sir Prysin {BLUE}needs {RED}3 keys {BLUE}before he can give me {RED}Silverlight."
                );
                l(h, &s, 9 + 8)?;
                if h.inventory_contains(player, FIRST_KEY, 1)?
                    && h.inventory_contains(player, SECOND_KEY, 1)?
                    && h.inventory_contains(player, THIRD_KEY, 1)?
                {
                    let s = format!(
                        "{BLUE}Now I have {RED}all 3 keys {BLUE}I should go and speak to {RED}Sir Prysin"
                    );
                    l(h, &s, 9 + 8)?;
                    let s = format!(
                        "{BLUE}and collect the magical sword {RED}Silverlight {BLUE}from him."
                    );
                    l(h, &s, 10 + 8)?;
                } else {
                    let s = if has_item(h, player, FIRST_KEY)? {
                        "<str>I have the 1st Key with me.".to_string()
                    } else {
                        format!(
                            "{BLUE}The {RED}1st Key {BLUE}was dropped down the palace kitchen drains."
                        )
                    };
                    l(h, &s, 11 + 8)?;
                    let s = if has_item(h, player, SECOND_KEY)? {
                        "<str>I have the 2nd Key with me.".to_string()
                    } else {
                        format!(
                            "{BLUE}The {RED}2nd Key {BLUE}is with Captain Rovin in Varrock Palace."
                        )
                    };
                    l(h, &s, 12 + 8)?;
                    let s = if has_item(h, player, THIRD_KEY)? {
                        "<str>I Have the 3rd key with me.".to_string()
                    } else {
                        format!(
                            "{BLUE}The {RED}3rd Key {BLUE}is with the Wizard Traiborn at the Wizards' Tower."
                        )
                    };
                    l(h, &s, 13 + 8)?;
                    if h.attribute_bool(player, TRAIBORN, false)? {
                        let s = format!(
                            "{BLUE}The {RED}3rd Key {BLUE}is with Wizard Traiborn at the Wizards' Tower."
                        );
                        l(h, &s, 13)?;
                        l(
                            h,
                            &format!("{RED}Traiborn {BLUE}needs {RED}25  {BLUE}more {RED}bones."),
                            14,
                        )?;
                    }
                }
            }
            30 => {
                gypsy(h, 6 + 8)?;
                l(
                    h,
                    "<str>I reclaimed the magical sword Silverlight from Sir Prysin.",
                    8 + 8,
                )?;
                l(
                    h,
                    &format!("{BLUE}Now I should go to the stone circle south of the city and"),
                    9 + 8,
                )?;
                l(
                    h,
                    &format!("{BLUE}destroy {RED}Delrith {BLUE}using {RED}Silverlight{BLUE}!"),
                    10 + 8,
                )?;
            }
            100 => {
                gypsy(h, 6 + 7)?;
                l(
                    h,
                    "<str>I reclaimed the magical sword Silverlight from Sir Prysin.",
                    8 + 8,
                )?;
                l(
                    h,
                    "<str>Using its power I managed to destroy the demon Delrith",
                    9 + 8,
                )?;
                l(
                    h,
                    "<str>like the great hero Wally did many years before.",
                    10 + 8,
                )?;
                l(h, "<col=FF0000>QUEST COMPLETE!", 12 + 7)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the reward lines and Silverlight's
    /// model (PacketDispatch), the four attributes removed, then
    /// `syncronizeTab`.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "3 Quests Points", 277, 8 + 2)?;
        h.send_string(player, "Silverlight", 277, 9 + 2)?;
        h.item_zoom(player, SILVERLIGHT, 230, 277, 5)?;
        for key in [TRAIBORN, INCANTATION, POURED, RECEIVED] {
            h.remove_attribute(player, key)?;
        }
        repository::syncronize_tab(h, player)
    }
}
