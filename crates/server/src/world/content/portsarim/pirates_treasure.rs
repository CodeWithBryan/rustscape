//! `PiratesTreasure` (content/region/asgarnia/portsarim/quest/piratestreasure/PiratesTreasure.java):
//! Redbeard Frank in Port Sarim trades the location of One-Eyed Hector's
//! treasure for Karamjan rum; the key opens a chest in the Blue Moon Inn whose
//! note points to Falador park, where the treasure is dug up.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters (its
//! PiratesTreasurePlugin a compile-only stand-in). docs/pirates-treasure.md
//! has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result,
    quest::{self, BLUE, RED},
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.asgarnia.portsarim.quest.piratestreasure.PiratesTreasure";
/// `Quests.PIRATES_TREASURE`.
pub const PIRATES_TREASURE: &str = "PIRATES_TREASURE";
/// The plugin `newInstance` defines.
pub const PLUGIN: &str =
    "content.region.asgarnia.portsarim.quest.piratestreasure.PiratesTreasurePlugin";
/// `KARAMJAN_RUM`, `KEY`, `PIRATE_MESSAGE` and `CASKET`.
pub const KARAMJAN_RUM: i32 = 431;
pub const KEY: i32 = 432;
pub const PIRATE_MESSAGE: i32 = 433;
pub const CASKET: i32 = 7956;

/// The quest object: `Quest(Quests.PIRATES_TREASURE, 23, 22, 2, 71, 0, 1, 4)`;
/// `newInstance` defines PiratesTreasurePlugin and answers itself.
pub struct PiratesTreasure {
    definition: Definition,
}

impl Default for PiratesTreasure {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(PIRATES_TREASURE).expect("a Quests constant"),
                index: 23,
                button: 22,
                points: 2,
                configs: vec![71, 0, 1, 4],
            },
        }
    }
}

impl Quest for PiratesTreasure {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `newInstance`: `ClassScanner.definePlugin(new PiratesTreasurePlugin())`.
    fn new_instance(&self, h: &mut dyn QuestHost) -> Result<()> {
        h.define_plugin(PLUGIN)
    }

    /// `drawJournal(player, stage)`: the base body, then a switch on the
    /// argument: 0 (PacketDispatch `sendString`, not `line`), 10 (the rum held
    /// or not), 20 (by `pirate-read`, then the note, then the key) and 100.
    /// Lines are `n + 7`.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let line = |h: &mut dyn QuestHost, text: &str, n: i32| quest::line(h, player, text, n + 7);
        match stage {
            0 => {
                h.send_string(
                    player,
                    &format!(
                        "{BLUE}I can start this quest by speaking to {RED}Redbeard Frank {BLUE}who"
                    ),
                    275,
                    11,
                )?;
                h.send_string(player, &format!("{BLUE}is at {RED} Port Sarim."), 275, 12)?;
                h.send_string(
                    player,
                    &format!("{BLUE}There aren't any requirements for this quest."),
                    275,
                    14,
                )?;
            }
            10 => {
                if !h.inventory_contains(player, KARAMJAN_RUM, 1)? {
                    line(
                        h,
                        &format!(
                            "{BLUE}I have spoken to {RED} Redbeard Frank.{BLUE} He has agreed to tell me"
                        ),
                        4,
                    )?;
                    line(
                        h,
                        &format!(
                            "{BLUE}the location of some {RED} treasure {BLUE}for some {RED}Karamjan rum."
                        ),
                        5,
                    )?;
                    line(
                        h,
                        &format!(
                            "{BLUE}I have taken employment on the {RED}banana plantation {BLUE}, as the"
                        ),
                        6,
                    )?;
                    line(
                        h,
                        &format!(
                            "{RED}Customs Officers {BLUE}might not notice the {RED}rum {BLUE}if it is covered"
                        ),
                        7,
                    )?;
                    line(h, &format!("{BLUE}in {RED}bananas."), 8)?;
                    line(
                        h,
                        &format!(
                            "{BLUE}Now all I need is some {RED} rum {BLUE}to hide in the next crate"
                        ),
                        10,
                    )?;
                    line(
                        h,
                        &format!("{BLUE}destined for {RED}Wydin's store{BLUE}..."),
                        11,
                    )?;
                } else {
                    line(
                        h,
                        &format!(
                            "{BLUE}I have spoken to {RED}Redbeard Frank {BLUE}. He has agreed to tell me"
                        ),
                        5,
                    )?;
                    line(
                        h,
                        &format!(
                            "{BLUE}the location of some {RED}treasure {BLUE}for some {RED}Karamjan rum."
                        ),
                        6,
                    )?;
                    line(
                        h,
                        &format!(
                            "{BLUE}I have the {RED}Karamjan rum. {BLUE}I should take it to {RED}Redbeard Frank."
                        ),
                        8,
                    )?;
                }
            }
            20 => {
                line(
                    h,
                    "<str>I have smuggled some rum off Karamja, and retrieved it",
                    4,
                )?;
                line(h, "<str>from the back room of Wydin's shop.", 5)?;
                line(
                    h,
                    &format!(
                        "{BLUE}I have given the rum to {RED}Redbeard Frank.{BLUE} He has told me"
                    ),
                    7,
                )?;
                line(
                    h,
                    &format!(
                        "{BLUE}that the {RED}treasure {BLUE}is hidden in the chest in the upstairs"
                    ),
                    8,
                )?;
                line(
                    h,
                    &format!("{BLUE}room of the {RED}Blue Moon Inn {BLUE}in {RED}Varrock."),
                    9,
                )?;
                if h.attribute_present(player, "pirate-read")? {
                    line(
                        h,
                        &format!(
                            "{BLUE}The note reads {RED}'Visit the city of the White Knights. In the"
                        ),
                        11,
                    )?;
                    line(
                        h,
                        &format!("{RED}park, Saradomin points to the X which marks the spot.'"),
                        12,
                    )?;
                    if !h.inventory_contains(player, PIRATE_MESSAGE, 1)?
                        && !h.bank_contains(player, PIRATE_MESSAGE, 1)?
                    {
                        line(
                            h,
                            &format!(
                                "{BLUE}It's a good job I remembered that, as I have lost the {RED}note."
                            ),
                            14,
                        )?;
                    }
                    return Ok(());
                }
                if h.inventory_contains(player, PIRATE_MESSAGE, 1)? {
                    line(
                        h,
                        &format!(
                            "{BLUE}I have opened the chest in the {RED}Blue Moon{BLUE}, and found a"
                        ),
                        11,
                    )?;
                    line(
                        h,
                        &format!("{RED}note {BLUE}inside. I think it will tell me where to dig."),
                        12,
                    )?;
                    return Ok(());
                }
                if h.inventory_contains(player, KEY, 1)? {
                    line(
                        h,
                        &format!(
                            "{BLUE}I have a {RED}key {BLUE}that can be used to unlock the chest that"
                        ),
                        11,
                    )?;
                    line(h, &format!("{BLUE}holds the treasure."), 12)?;
                } else {
                    line(
                        h,
                        &format!(
                            "{BLUE}I have lost the {RED}key {BLUE}that {RED}Redbeard Frank {BLUE}gave me. I should"
                        ),
                        11,
                    )?;
                    line(h, &format!("{BLUE}see if he has another."), 12)?;
                }
            }
            100 => {
                line(
                    h,
                    "<str>The note reads 'Visit the city of the White Knights. In the",
                    4,
                )?;
                line(
                    h,
                    "<str>park, Saradomin points to the X which marks the spot.'",
                    5,
                )?;
                line(h, "<col=FF0000>QUEST COMPLETE!", 7)?;
                line(
                    h,
                    &format!("{BLUE}I've found a treasure, gained 2 Quest Points and gained"),
                    9,
                )?;
                line(
                    h,
                    &format!("{BLUE}access to the Pay-fare option to travel to and from"),
                    10,
                )?;
                line(h, &format!("{BLUE}Karamja!"), 11)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the reward lines and the title
    /// (PacketDispatch `sendString`), the casket's model at zoom 230, both
    /// attributes removed, the casket added (or dropped for the player).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        for (text, child) in [
            ("2 Quest Points", 10),
            ("One-Eyed Hector's Treasure", 11),
            ("Chest", 12),
            ("You can also use the Pay-", 13),
            ("fare option to go to and from", 14),
            ("Karamja", 15),
            ("You have completed the Pirate's Treasure Quest!", 4),
        ] {
            h.send_string(player, text, 277, child)?;
        }
        h.item_zoom(player, CASKET, 230, 277, 5)?;
        h.remove_attribute(player, "gardener-attack")?;
        h.remove_attribute(player, "pirate-read")?;
        if !h.inventory_add_constant(player, CASKET, 1)? {
            h.ground_create(player, CASKET, 1)?;
        }
        Ok(())
    }
}
