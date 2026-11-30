//! `CooksAssistant` (content/region/misthalin/lumbridge/quest/cooksassistant/
//! CooksAssistant.kt): the quest class only, its journal and its reward
//! screen. The cook's dialogue that starts and finishes it is separate
//! content (not ported here).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters.
use crate::world::quests::{self, Definition, Host, Player, Quest, Result, quest};

/// The class name.
pub const CLASS: &str = "content.region.misthalin.lumbridge.quest.cooksassistant.CooksAssistant";
/// `MILK` (a bucket of milk).
pub const MILK: i32 = 1927;
/// `FLOUR` (a pot of flour).
pub const FLOUR: i32 = 1933;
/// `EGG`.
pub const EGG: i32 = 1944;

const MILK_SUBMITTED: &str = "cooks_assistant:milk_submitted";
const FLOUR_SUBMITTED: &str = "cooks_assistant:flour_submitted";
const EGG_SUBMITTED: &str = "cooks_assistant:egg_submitted";
const ALL_SUBMITTED: &str = "cooks_assistant:all_submitted";

/// The quest object: `Quest(Quests.COOKS_ASSISTANT, 15, 14, 1, 29, 0, 1, 2)`.
pub struct CooksAssistant {
    definition: Definition,
}

impl Default for CooksAssistant {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal("COOKS_ASSISTANT").expect("a Quests constant"),
                index: 15,
                button: 14,
                points: 1,
                configs: vec![29, 0, 1, 2],
            },
        }
    }
}

fn submitted(h: &mut dyn Host, player: Player, key: &str) -> Result<bool> {
    Ok(h.attribute_bool(player, key, false)? || h.attribute_bool(player, ALL_SUBMITTED, false)?)
}

/// `line(player, text, line++)`: draws at `line` and moves it on.
fn next(h: &mut dyn Host, player: Player, text: &str, line: &mut i32) -> Result<()> {
    let at = *line;
    *line += 1;
    quest::line(h, player, text, at)
}

impl Quest for CooksAssistant {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    fn draw_journal(&self, h: &mut dyn Host, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut line = 12;
        // `var stage = player?.questRepository?.getStage(Quests.COOKS_ASSISTANT)!!`
        let stage = quests::repository::stage_of(h, player, self.definition.quest)?;
        if stage < 10 {
            next(
                h,
                player,
                "I can start this quest by speaking to the !!Cook?? in the",
                &mut line,
            )?;
            quest::line(
                h,
                player,
                "!!Kitchen?? on the ground floor of !!Lumbridge Castle.??",
                line,
            )?;
        } else if (10..=99).contains(&stage) {
            next(
                h,
                player,
                "It's the !!Duke of Lumbridge's?? birthday and I have to help",
                &mut line,
            )?;
            next(
                h,
                player,
                "his !!Cook?? make him a !!birthday cake.?? To do this I need to",
                &mut line,
            )?;
            next(h, player, "bring him the following ingredients:", &mut line)?;

            if submitted(h, player, MILK_SUBMITTED)? {
                next(
                    h,
                    player,
                    "---I have given the cook a bucket of milk./--",
                    &mut line,
                )?;
            } else if h.inventory_contains(player, MILK, 1)? {
                next(
                    h,
                    player,
                    "I have found a !!bucket of milk?? to give to the cook.",
                    &mut line,
                )?;
            } else {
                next(
                    h,
                    player,
                    "I need to find a !!bucket of milk.?? There's a cattle field east",
                    &mut line,
                )?;
                next(
                    h,
                    player,
                    "of Lumbridge, I should make sure I take an empty bucket",
                    &mut line,
                )?;
                next(h, player, "with me.", &mut line)?;
            }

            if submitted(h, player, FLOUR_SUBMITTED)? {
                next(
                    h,
                    player,
                    "---I have given the cook a pot of flour./--",
                    &mut line,
                )?;
            } else if h.inventory_contains(player, FLOUR, 1)? {
                next(
                    h,
                    player,
                    "I have found a !!pot of flour?? to give to the cook.",
                    &mut line,
                )?;
            } else {
                next(
                    h,
                    player,
                    "I need to find a !!pot of flour.?? There's a mill found north-",
                    &mut line,
                )?;
                next(
                    h,
                    player,
                    "west of Lumbridge, I should take an empty pot with me.",
                    &mut line,
                )?;
            }

            if submitted(h, player, EGG_SUBMITTED)? {
                next(h, player, "---I have given the cook an egg./--", &mut line)?;
            } else if h.inventory_contains(player, EGG, 1)? {
                next(
                    h,
                    player,
                    "I have found an !!egg?? to give to the cook.",
                    &mut line,
                )?;
            } else {
                next(
                    h,
                    player,
                    "I need to find an !!egg.?? The cook normally gets his eggs from",
                    &mut line,
                )?;
                next(
                    h,
                    player,
                    "the Groats' farm, found just to the west of the cattle",
                    &mut line,
                )?;
                quest::line(h, player, "field.", line)?;
            }

            let all = h.attribute_bool(player, ALL_SUBMITTED, false)?
                || (h.attribute_bool(player, MILK_SUBMITTED, false)?
                    && h.attribute_bool(player, FLOUR_SUBMITTED, false)?
                    && h.attribute_bool(player, EGG_SUBMITTED, false)?);
            if all {
                quest::line(h, player, "I should return to the !!Cook.??", line)?;
            }
        } else if stage >= 100 {
            next(
                h,
                player,
                "---It was the Duke of Lumbridge's birthday,  but his cook had/--",
                &mut line,
            )?;
            next(
                h,
                player,
                "---forgotten to buy the ingredients he needed to make him a/--",
                &mut line,
            )?;
            next(
                h,
                player,
                "---cake. I brought the cook an egg, some flour and some milk/--",
                &mut line,
            )?;
            next(
                h,
                player,
                "---and then cook made a delicious looking cake with them./--",
                &mut line,
            )?;
            line += 1;
            next(
                h,
                player,
                "---As a reward he now lets me use his high quality range/--",
                &mut line,
            )?;
            next(
                h,
                player,
                "---which lets me burn things less whenever I wish to cook/--",
                &mut line,
            )?;
            next(h, player, "---there./--", &mut line)?;
            line += 1;
            quest::line(h, player, "<col=FF0000>QUEST COMPLETE!</col>", line)?;
        }
        Ok(())
    }

    fn finish(&self, h: &mut dyn Host, player: Player) -> Result<()> {
        let mut ln = 10;
        let this = quests::registered(h, &self.definition, CLASS)?;
        quest::finish(h, this, player)?;
        h.send_string(
            player,
            "You have completed the Cook's Assistant Quest!",
            277,
            4,
        )?;
        h.item_zoom(player, 1891, 240, 277, 5)?;
        quest::draw_reward(h, player, "1 Quest Point", ln)?;
        ln += 1;
        quest::draw_reward(h, player, "300 Cooking XP", ln)?;
        h.add_experience(player, 7, 300.0)?;
        h.remove_attribute(player, MILK_SUBMITTED)?;
        h.remove_attribute(player, FLOUR_SUBMITTED)?;
        h.remove_attribute(player, EGG_SUBMITTED)?;
        h.remove_attribute(player, ALL_SUBMITTED)?;
        h.remove_attribute(player, "cooks_assistant:submitted_some_items")
    }
}
