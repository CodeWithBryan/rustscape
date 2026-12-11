//! What the Mage Training Arena dialogues (docs/mta-dialogues.md) call
//! outside the dialogue library: the arena's saved data, its shop and the
//! Telekinetic Theatre, as one [`Host`] the four ports that need it share
//! (EntranceGuardianDialogue, RewardsGuardianDialogue, ProgressHatDialogue,
//! MazeGuardianDialogue), and the Java helpers they repeat. Not a port: it
//! has no `PORT`.
use crate::world::{
    content::{self, Container},
    dialogue::{Error, NodeHandle, Plugin, Result},
};

/// `MageTrainingArenaPlugin.PROGRESS_HAT`.
pub const PROGRESS_HAT: (i32, i32) = (6885, 1);

/// The arena's calls (oracle/mta-dialogues/stand-ins and the kit's
/// content/minigame/mta stand-ins record them).
pub trait Host: content::Services {
    /// `player.getSavedData().getActivityData().isStartedMta()`.
    fn mta_started(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `player.getSavedData().getActivityData().setStartedMta(value)`.
    fn mta_set_started(&mut self, player: &NodeHandle, value: bool) -> Result<()>;
    /// `player.getSavedData().getActivityData().getPizazzPoints(index)`.
    fn mta_pizazz_points(&mut self, player: &NodeHandle, index: i32) -> Result<i32>;
    /// `MageTrainingArenaPlugin.SHOP.open(player)`.
    fn mta_shop_open(&mut self, player: &NodeHandle) -> Result<()>;
    /// `TelekineticZone.getZone(player)` (the player's theatre, built when
    /// there is none) then its `setUp()`, the next maze.
    fn mta_telekinetic_zone(&mut self, player: &NodeHandle) -> Result<()>;
    /// `zone.setUp()` on the zone [`Host::mta_telekinetic_zone`] answered.
    fn mta_telekinetic_set_up(&mut self, player: &NodeHandle) -> Result<()>;
    /// `npc.clear()`.
    fn npc_clear(&mut self, npc: &Self::Npc) -> Result<()>;
}

/// The plugin's `player` field (null fails the call on it).
pub fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}

/// `npc(...)` with literal lines.
pub fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}

/// `player(...)` with literal lines.
pub fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}

/// A static `Item` constant: built by a class initialiser, not recorded.
pub fn constant<H: content::Host>(host: &mut H, (id, amount): (i32, i32)) -> Result<H::Item> {
    content::lumbridge::tutors::Host::constant_item(host, id, amount)
}

/// `player.hasItem(item)`: the inventory, the active bank, then the
/// equipment.
pub fn has_item<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<bool> {
    for c in [Container::Inventory, Container::Bank, Container::Equipment] {
        if host.container_contains_item(p, c, item)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `player.getInventory().add(item, player)`: the add, else
/// `GroundItemManager.create(item, player)`.
pub fn add_or_drop<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<bool> {
    if host.container_add(p, Container::Inventory, item)? {
        return Ok(true);
    }
    content::taverley::pikkupstix_dialogue::Host::ground_create_player(host, p, item)?;
    Ok(false)
}
