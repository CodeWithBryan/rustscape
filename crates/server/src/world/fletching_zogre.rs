//! Zogre Flesh Eaters' fletching listeners (the pinned
//! `content/region/kandarin/feldip/quest/zogreflesheaters/ZogreFletchingListeners.kt`):
//! `BrutalArrows`, the comp ogre bow's `onEquip` gate and the nails on
//! flighted ogre arrows, with the skill dialogue's callbacks and the task
//! `runTask` runs.
//!
//! The bodies are functions over [`Host`]; every call the original makes
//! outside the class is a required method with no default. The quest
//! stage is `getQuestStage(player, ZogreFleshEaters.questName)`.
use crate::world::fletching_logs::{Error, Quest, Result};

pub const CLASS: &str =
    "content.region.kandarin.feldip.quest.zogreflesheaters.ZogreFletchingListeners";
/// The onEquip lambda and the onUseWith lambda, as the class compiles them.
pub const EQUIP_LAMBDA: &str = "content.region.kandarin.feldip.quest.zogreflesheaters.ZogreFletchingListeners$defineListeners$1";
pub const USE_LAMBDA: &str = "content.region.kandarin.feldip.quest.zogreflesheaters.ZogreFletchingListeners$defineListeners$2";
/// `runTask`'s pulse.
pub const TASK_CLASS: &str = "core.api.ContentAPIKt$runTask$1";

pub const COMP_OGRE_BOW: i32 = 4827;
pub const FLIGHTED_OGRE_ARROW: i32 = 2865;
pub const FLETCHING: i32 = 9;
/// `runTask(player, delay = 2, ...)`.
pub const TASK_DELAY: i32 = 2;
/// `withItems(Item(product, 5))`: the dialogue's one item and its amount.
pub const DIALOGUE_AMOUNT: i32 = 5;

/// One `BrutalArrows` constant.
#[derive(Debug, PartialEq)]
pub struct BrutalArrow {
    pub nail: i32,
    pub level: i32,
    pub product: i32,
    pub experience: f64,
}

/// `BrutalArrows.values()`, in declaration order (`nailItemArray`'s order).
pub const BRUTAL_ARROWS: [BrutalArrow; 7] = [
    BrutalArrow {
        nail: 4819,
        level: 7,
        product: 4773,
        experience: 8.4,
    },
    BrutalArrow {
        nail: 4820,
        level: 18,
        product: 4778,
        experience: 15.6,
    },
    BrutalArrow {
        nail: 1539,
        level: 33,
        product: 4783,
        experience: 30.6,
    },
    BrutalArrow {
        nail: 4821,
        level: 38,
        product: 4788,
        experience: 39.0,
    },
    BrutalArrow {
        nail: 4822,
        level: 49,
        product: 4793,
        experience: 45.0,
    },
    BrutalArrow {
        nail: 4823,
        level: 62,
        product: 4798,
        experience: 61.2,
    },
    BrutalArrow {
        nail: 4824,
        level: 77,
        product: 4803,
        experience: 75.0,
    },
];

/// `BrutalArrows.nailItemArray`: the use-with registration's used ids.
pub fn nail_ids() -> Vec<i32> {
    BRUTAL_ARROWS.iter().map(|a| a.nail).collect()
}

/// `nailItemMap[id]!!`: a nail without a constant is a NullPointerException.
pub fn for_nail(id: i32) -> Result<&'static BrutalArrow> {
    BRUTAL_ARROWS
        .iter()
        .find(|a| a.nail == id)
        .ok_or(Error::Null)
}

pub trait Host {
    /// `getQuestStage(player, Quests.ZOGRE_FLESH_EATERS)`.
    fn quest_stage(&mut self, quest: Quest) -> Result<i32>;
    /// `getStatLevel(player, Skills.FLETCHING)`.
    fn static_level(&mut self) -> Result<i32>;
    /// `sendMessage(player, message)`.
    fn message(&mut self, message: &str) -> Result<()>;
    /// `amountInInventory(player, id)`.
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32>;
    /// `removeItem(player, Item(id, amount))`.
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `addItem(player, id, amount)`.
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `rewardXP(player, Skills.FLETCHING, experience)`.
    fn reward_xp(&mut self, experience: f64) -> Result<()>;
    /// `sendSkillDialogue(player) { ... withItems(Item(product, 5)) }`: a
    /// ONE_OPTION SkillDialogueHandler opened over the product, whose
    /// `create` is [`create`] and whose `getAll` is [`get_all`] with the
    /// two ids.
    fn open_dialogue(&mut self, arrow: &'static BrutalArrow, used: i32, with: i32) -> Result<()>;
    /// `runTask(player, 2, repeatTimes, ::process)`: a [`Task`] on the
    /// player's pulse manager.
    fn run_task(&mut self, task: Task) -> Result<()>;
}

/// The onEquip lambda for the comp ogre bow.
pub fn equip<H: Host>(h: &mut H) -> Result<bool> {
    if h.quest_stage(Quest::ZogreFleshEaters)? >= 8 {
        return Ok(true);
    }
    h.message("You need to complete part of Zogre Flesh Eaters to equip this.")?;
    Ok(false)
}

/// The onUseWith lambda for the nail `used` on the flighted ogre arrow
/// `with`; its answer is always `true`.
pub fn use_with<H: Host>(h: &mut H, used: i32, with: i32) -> Result<bool> {
    if h.quest_stage(Quest::ZogreFleshEaters)? < 7 {
        h.message("You need to complete part of Zogre Flesh Eaters to make these.")?;
        return Ok(true);
    }
    let arrow = for_nail(used)?;
    if h.static_level()? < arrow.level {
        h.message(&format!(
            "You need a Fletching level of {} to make these.",
            arrow.level
        ))?;
        return Ok(true);
    }
    h.open_dialogue(arrow, used, with)?;
    Ok(true)
}

/// The lambda's `getMaxAmount()`: the smaller of the two stacks.
pub fn max_amount<H: Host>(h: &mut H, used: i32, with: i32) -> Result<i32> {
    let tips = h.amount_in_inventory(used)?;
    let shafts = h.amount_in_inventory(with)?;
    Ok(tips.min(shafts))
}

/// The dialogue's one item: `items[index]`, an index out of bounds for any
/// other index.
fn item(index: i32) -> Result<()> {
    if index == 0 {
        Ok(())
    } else {
        Err(Error::Index)
    }
}

/// The handler's `getAll(index)`: `calculateMaxAmount(::getMaxAmount)`.
pub fn get_all<H: Host>(h: &mut H, used: i32, with: i32, index: i32) -> Result<i32> {
    item(index)?;
    max_amount(h, used, with)
}

/// The handler's `create(amount, index)`: the builder's `create { id,
/// amount -> runTask(...) }`.
pub fn create<H: Host>(h: &mut H, used: i32, with: i32, amount: i32, index: i32) -> Result<()> {
    item(index)?;
    let repeats = amount.min(max_amount(h, used, with)? / 6 + 1);
    h.run_task(Task {
        used,
        with,
        cycles: repeats,
    })
}

/// The lambda's `process()`: at most six of each, then the product, the
/// message and the experience when both removals succeed.
pub fn process<H: Host>(h: &mut H, used: i32, with: i32) -> Result<()> {
    let amount = 6.min(max_amount(h, used, with)?);
    if h.remove_item(used, amount)? && h.remove_item(with, amount)? {
        let arrow = for_nail(used)?;
        h.add_item(arrow.product, amount)?;
        h.message(&format!("You make {amount} brutal arrows."))?;
        h.reward_xp(for_nail(used)?.experience)?;
    }
    Ok(())
}

/// `runTask`'s pulse: its two ids and the cycles left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Task {
    pub used: i32,
    pub with: i32,
    pub cycles: i32,
}
impl Task {
    /// `pulse()`: `task.invoke()`, then `--cycles <= 0`.
    pub fn pulse<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        process(h, self.used, self.with)?;
        self.cycles = self.cycles.wrapping_sub(1);
        Ok(self.cycles <= 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_the_seven_nails_in_order() {
        assert_eq!(nail_ids(), vec![4819, 4820, 1539, 4821, 4822, 4823, 4824]);
        assert_eq!(for_nail(1539).unwrap().product, 4783);
        assert_eq!(for_nail(2865), Err(Error::Null));
    }
}
