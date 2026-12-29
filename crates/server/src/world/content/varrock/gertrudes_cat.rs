//! `GertrudesCat` (content/region/misthalin/varrock/quest/gertrude/GertrudesCat.java):
//! Gertrude's lost cat Fluffs. Gertrude starts it (`gertrude_dialogue`,
//! stage 10), her sons Shilop and Wilough take 100 coins to say where the
//! cat is (`shilop_dialogue`, `wilough_dialogue`: 20), and in the lumber
//! yard the milk (30), the doogle sardine (40), the kittens found in a crate
//! (50) and given back (60) are world::gertrudes_cat's; Gertrude finishes it
//! and gives a kitten (100).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters.
//! docs/gertrudes-cat.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.varrock.quest.gertrude.GertrudesCat";
/// `Quests.GERTRUDES_CAT`.
pub const GERTRUDES_CAT: &str = "GERTRUDES_CAT";
/// `Skills.COOKING`.
pub const COOKING: i32 = 7;
/// The chocolate cake of the reward.
pub const CHOCOLATE_CAKE: i32 = 1897;
/// The bowl of stew of the reward.
pub const STEW: i32 = 2003;
/// The quest log component.
const JOURNAL: i32 = 275;
/// The reward component.
const REWARD: i32 = 277;

/// The quest object: `Quest(Quests.GERTRUDES_CAT, 67, 66, 1, 180, 0, 1,
/// 100)`; `newInstance` answers itself.
pub struct GertrudesCat {
    definition: Definition,
}

impl Default for GertrudesCat {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(GERTRUDES_CAT).expect("a Quests constant"),
                index: 67,
                button: 66,
                points: 1,
                configs: vec![180, 0, 1, 100],
            },
        }
    }
}

const STARTED: &str = "<str>I accepted the challenge of finding Gertrude's lost cat.";
const SHILOP: &str = "<str>I spoke to Shilop, Gertrude's Son.";
const FOUND: &str = "<str>I found the lost cat but it won't come back.</str>";
const FED: &str = "<str>I gave the cat milk and sardines.</str>";

/// `RandomFunction.random(a, b)`: `min(a, b) + random(|b - a|)` (0 for an
/// empty range), `random(n)` being `RANDOM.nextInt(n)` for a positive `n`.
pub fn random_function(h: &mut dyn QuestHost, a: i32, b: i32) -> Result<i32> {
    let n = b.wrapping_sub(a).wrapping_abs();
    // `n == 0` draws nothing; random(maxValue) answers 0 without a draw for
    // a bound below 0 too (|i32::MIN| wraps).
    let r = if n <= 0 {
        0
    } else {
        h.random_function_next_int(n)?
    };
    Ok(a.min(b).wrapping_add(r))
}

impl GertrudesCat {
    /// `getKitten()`: `new Item(RandomFunction.random(1555, 1560))`, one of
    /// the five kittens 1555 to 1559.
    pub fn kitten(h: &mut dyn QuestHost) -> Result<i32> {
        random_function(h, 1555, 1560)
    }
}

impl Quest for GertrudesCat {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the lines of the
    /// argument's stage (`switch (stage)`; 40 and 50 share theirs), each a
    /// plain `sendString` on 275.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let (blue, red) = (quest::BLUE, quest::RED);
        let lines: Vec<(String, i32)> = match stage {
            0 => vec![
                (
                    format!("{blue}I can start this quest by speaking to {red}Gertrude."),
                    4,
                ),
                (
                    format!("{blue}She can be found to the {red}west of Varrock."),
                    5,
                ),
            ],
            10 => vec![
                (STARTED.into(), 4),
                (
                    format!(
                        "{blue}I need {red}to speak to Shilop and Wilough{blue} at the {red}marketplace."
                    ),
                    6,
                ),
            ],
            20 => vec![
                (STARTED.into(), 4),
                (SHILOP.into(), 5),
                (
                    format!(
                        "{blue}I need to {red}go to their play area {blue}and {red}find the lost cat and"
                    ),
                    7,
                ),
                (format!("{red}return it to Gertrude."), 8),
            ],
            30 => vec![
                (STARTED.into(), 4),
                (SHILOP.into(), 5),
                (FOUND.into(), 6),
                (
                    format!("{red}I still need to {red}get her to follow me home."),
                    8,
                ),
            ],
            40 | 50 => vec![
                (STARTED.into(), 4),
                (SHILOP.into(), 5),
                (FOUND.into(), 6),
                (FED.into(), 7),
                (
                    format!("{blue}I still need to {red}get her to follow me home."),
                    9,
                ),
            ],
            60 => vec![
                (STARTED.into(), 4),
                (SHILOP.into(), 5),
                (FOUND.into(), 6),
                (FED.into(), 7),
                (format!("{blue}She ran off home."), 9),
            ],
            100 => vec![
                ("<str>I helped Gertrude to find her lost cat,".into(), 4),
                ("<str>I fed it and returned her missing kitten,".into(), 5),
                (
                    "<str>Gertrude gave me my very own pet for a reward.".into(),
                    6,
                ),
                ("<col=FF0000>QUEST COMPLETE!".into(), 8),
            ],
            _ => Vec::new(),
        };
        for (text, line) in lines {
            h.send_string(player, &text, JOURNAL, line + 7)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the kitten drawn, the six reward
    /// lines, the Cooking experience, the kitten's model at zoom 240,
    /// `setStage(100)` again, the kitten summoned as a pet (or added to the
    /// inventory or bank when a familiar is out), then the cake and the stew
    /// (each dropped where the player stands when the inventory is full).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        let kitten = Self::kitten(h)?;
        for (text, line) in [
            ("1 Quest Point", 8),
            ("A kitten!", 9),
            ("1525 Cooking XP", 10),
            ("A chocolate cake", 11),
            ("A bowl of stew", 12),
            ("The ability to raise cats", 13),
        ] {
            h.send_string(player, text, REWARD, line + 2)?;
        }
        h.add_experience(player, COOKING, 1525.0)?;
        h.item_zoom(player, kitten, 240, REWARD, 3 + 2)?;
        self.set_stage(h, player, 100)?;
        if h.has_familiar(player)? {
            h.api_add_item_or_bank(player, kitten, 1)?;
        } else {
            h.summon_pet(player, kitten, true, false)?;
        }
        for item in [CHOCOLATE_CAKE, STEW] {
            if !h.inventory_add_item(player, item, 1)? {
                h.ground_create_here(player, item, 1, false)?;
            }
        }
        Ok(())
    }
}
