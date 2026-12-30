//! `GoblinDiplomacy` (content/region/asgarnia/goblinvillage/quest/goblindiplomacy/GoblinDiplomacy.java):
//! Generals Wartface and Bentnoze of the Goblin Village argue over the
//! colour of their armour; the player brings them orange, blue and at last
//! brown goblin mail.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters (the three
//! plugins `newInstance` defines over compile-only stand-ins).
//! docs/goblin-diplomacy.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result,
    quest::{self, BLUE, RED},
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str =
    "content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GoblinDiplomacy";
/// `Quests.GOBLIN_DIPLOMACY`.
pub const GOBLIN_DIPLOMACY: &str = "GOBLIN_DIPLOMACY";
/// The plugins `newInstance` defines (`definePlugins`, in order).
pub const CUTSCENE: &str =
    "content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GDiplomacyCutscene";
pub const PLUGIN: &str =
    "content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GoblinDiplomacyPlugin";
pub const GRUBFOOT_DIALOGUE: &str =
    "content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GrubfootDialogue";
/// `ORANGE_MAIL`, `BLUE_MAIL`, `GOBLIN_MAIL`, `GOLD_BAR`.
pub const ORANGE_MAIL: i32 = 286;
pub const BLUE_MAIL: i32 = 287;
pub const GOBLIN_MAIL: i32 = 288;
pub const GOLD_BAR: i32 = 2357;
/// `getConfig`'s varp.
pub const VARP: i32 = 62;
/// `Skills.CRAFTING`.
const CRAFTING: i32 = 12;

/// The quest object: `Quest(Quests.GOBLIN_DIPLOMACY, 20, 19, 5)` (no
/// configs: `getConfig` is overridden).
pub struct GoblinDiplomacy {
    definition: Definition,
}

impl Default for GoblinDiplomacy {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(GOBLIN_DIPLOMACY).expect("a Quests constant"),
                index: 20,
                button: 19,
                points: 5,
                configs: vec![],
            },
        }
    }
}

/// Quest's `line` for each text from line `from`.
fn lines(h: &mut dyn QuestHost, player: Player, from: i32, texts: &[&str]) -> Result<()> {
    for (at, text) in (from..).zip(texts) {
        quest::line(h, player, text, at)?;
    }
    Ok(())
}

/// The four struck lines every stage from 10 starts with.
const SPOKE: [&str; 4] = [
    "<str>I spoke to Generals Wartface and Bentnoze in the Goblin",
    "<str>Village and found that the goblins were on the bring of civil",
    "<str>war over the colour of their armour. I offered to help the",
    "<str>generals by finding another colour that they both like.",
];
const ORANGE_DONE: [&str; 2] = [
    "<str>I brought the goblins some orange goblin armour, but they",
    "<str>didn't like it.",
];
const BLUE_DONE: [&str; 2] = [
    "<str>I brought the goblins some blue goblin armour, but they",
    "<str>didn't like it.",
];

impl Quest for GoblinDiplomacy {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `newInstance`: `ClassScanner.definePlugins(new GDiplomacyCutscene(),
    /// new GoblinDiplomacyPlugin(), new GrubfootDialogue())`.
    fn new_instance(&self, h: &mut dyn QuestHost) -> Result<()> {
        h.define_plugin(CUTSCENE)?;
        h.define_plugin(PLUGIN)?;
        h.define_plugin(GRUBFOOT_DIALOGUE)
    }

    /// `drawJournal(player, stage)`: the base body, then the argument's
    /// stage (0, 10, 20, 30, 100). Stage 0's lines are PacketDispatch
    /// strings; at 30 the brown armour's two lines overwrite the blue
    /// armour's (lines 19 and 20), as the original numbers them.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mail = |h: &mut dyn QuestHost, item: i32, colour: &str, at: i32| -> Result<()> {
            if h.inventory_contains(player, item, 1)? {
                let have = format!(
                    "{BLUE}I have some {RED}{colour} Goblin Armour. {BLUE}I should show it to the"
                );
                quest::line(h, player, &have, at)?;
                quest::line(h, player, &format!("{BLUE}generals."), at + 1)
            } else {
                let bring =
                    format!("{BLUE}I should bring the goblins some {RED}{colour} Goblin Armour");
                quest::line(h, player, &bring, at)?;
                let hint = format!("{BLUE}Maybe the generals will know where to get some.");
                quest::line(h, player, &hint, at + 1)
            }
        };
        match stage {
            0 => {
                let first =
                    format!("{BLUE}I can start this quest by speaking to {RED}Generals Wartface");
                h.send_string(player, &first, 275, 4 + 7)?;
                let second = format!("{RED}and Bentnoze {BLUE}in the {RED} Goblin Village.");
                h.send_string(player, &second, 275, 5 + 7)?;
                let third = format!("{BLUE}There are no requirements for this quest.");
                h.send_string(player, &third, 275, 6 + 7)?;
            }
            10 => {
                lines(h, player, 4 + 7, &SPOKE)?;
                mail(h, ORANGE_MAIL, "Orange", 9 + 7)?;
            }
            20 => {
                lines(h, player, 4 + 7, &SPOKE)?;
                lines(h, player, 9 + 7, &ORANGE_DONE)?;
                mail(h, BLUE_MAIL, "Blue", 12 + 7)?;
            }
            30 => {
                lines(h, player, 4 + 7, &SPOKE)?;
                lines(h, player, 9 + 7, &ORANGE_DONE)?;
                lines(h, player, 12 + 7, &BLUE_DONE)?;
                mail(h, GOBLIN_MAIL, "Brown", 12 + 7)?;
            }
            100 => {
                lines(h, player, 4 + 7, &SPOKE)?;
                lines(h, player, 9 + 7, &ORANGE_DONE)?;
                lines(h, player, 12 + 7, &BLUE_DONE)?;
                lines(
                    h,
                    player,
                    15 + 7,
                    &[
                        "<str>Unfortunately the goblins were very stupid, and it turned",
                        "<str>out that they liked the original colour the most. That's goblins",
                        "<str>for you I guess.",
                        "<col=FF0000>QUEST COMPLETE!</col>",
                    ],
                )?;
            }
            _ => {}
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the reward lines, the model, 200
    /// Crafting experience and the gold bar (dropped for the player when
    /// the inventory is full).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "5 Quests Points", 277, 8 + 2)?;
        h.send_string(player, "200 Crafting XP", 277, 9 + 2)?;
        h.send_string(player, "A gold bar", 277, 10 + 2)?;
        h.send_string(
            player,
            "You have completed the Goblin Diplomacy Quest!",
            277,
            2 + 2,
        )?;
        h.item_zoom(player, GOBLIN_MAIL, 230, 277, 3 + 2)?;
        h.add_experience(player, CRAFTING, 200.0)?;
        if !h.inventory_add_item(player, GOLD_BAR, 1)? {
            h.ground_create(player, GOLD_BAR, 1)?;
        }
        Ok(())
    }

    /// `getConfig(player, stage)`: varp 62 by stage (0, 10: 1, 20: 4, 30: 5,
    /// 100: 6; any other stage 0).
    fn get_config(
        &self,
        _h: &mut dyn QuestHost,
        _player: Player,
        stage: i32,
    ) -> Result<Option<Vec<i32>>> {
        let value = match stage {
            10 => 1,
            20 => 4,
            30 => 5,
            100 => 6,
            _ => 0,
        };
        Ok(Some(vec![VARP, value]))
    }
}
