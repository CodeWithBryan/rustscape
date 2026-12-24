//! The saved quest data's Dragon Slayer members that the quest's dialogues
//! read and write (`player.getSavedData().getQuestData()`, the original
//! QuestData): its attributes ("ship", "memorized", "repaired", "ned",
//! "poured"), the four magic door items ("lobster", "bowl", "silk",
//! "wizard": the first four of the same array) and the plank count.
//! A shared service of the Dragon Slayer dialogue ports: the recording host
//! answers it as the kit's QuestData stand-in does (oracle/content-kit/stand-
//! ins/core/game/node/entity/player/link/QuestData.java), live it is the
//! player's saved data (player/saved_data).
use crate::world::{
    content,
    dialogue::{NodeHandle, Result},
};

/// The members (recorded `dsAttribute`, `setDsAttribute`, `dsItem`,
/// `dsPlanks`, `setDsPlanks`).
pub trait Host: content::Services {
    /// `getDragonSlayerAttribute(name)`.
    fn ds_attribute(&mut self, player: &NodeHandle, name: &str) -> Result<bool>;
    /// `setDragonSlayerAttribute(name, value)`.
    fn set_ds_attribute(&mut self, player: &NodeHandle, name: &str, value: bool) -> Result<()>;
    /// `getDragonSlayerItem(name)`.
    fn ds_item(&mut self, player: &NodeHandle, name: &str) -> Result<bool>;
    /// `getDragonSlayerPlanks()`.
    fn ds_planks(&mut self, player: &NodeHandle) -> Result<i32>;
    /// `setDragonSlayerPlanks(value)`.
    fn set_ds_planks(&mut self, player: &NodeHandle, value: i32) -> Result<()>;
}
