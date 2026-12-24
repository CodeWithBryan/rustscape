//! LostCityListeners (content/region/misthalin/lumbridge/quest/lostcity/LostCityListeners.kt):
//! the shed door in the Lumbridge Swamp (DOOR_2406 "open"), which walks the
//! player through and, from outside with a Dramen staff worn past stage 20,
//! submits the 2-tick pulse to Zanaris; and the knife on a Dramen branch
//! (Crafting 31), whose 2-tick task carves the staff.
//!
//! Each body is over [`World`], whose answers are the world's (the live
//! world's, super::super::super::live::lost_city; the corpus's recording
//! world, oracle/lost-city/native.rs). Checked against fixtures/lost-city
//! (docs/lost-city.md).

/// A location `[x, y, z]`.
pub type Loc = [i32; 3];

/// What a body can fail with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException (`!!` on a null).
    Null,
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The scanned class name.
pub const CLASS: &str = "content.region.misthalin.lumbridge.quest.lostcity.LostCityListeners";
/// `Scenery.DOOR_2406`.
pub const DOOR: i32 = 2406;
/// `Items.KNIFE_946`.
pub const KNIFE: i32 = 946;
/// `Items.DRAMEN_BRANCH_771`.
pub const DRAMEN_BRANCH: i32 = 771;
/// `Items.DRAMEN_STAFF_772`.
pub const DRAMEN_STAFF: i32 = 772;
/// `Skills.CRAFTING`.
pub const CRAFTING: i32 = 12;
/// Zanaris, where the shed's pulse sends the player.
pub const ZANARIS: Loc = [2452, 4473, 0];
/// The door handler's lambda (`defineListeners$1`).
pub const DOOR_LAMBDA: &str = "LostCityListeners$defineListeners$1";
/// The knife handler's lambda (`defineListeners$2`).
pub const KNIFE_LAMBDA: &str = "LostCityListeners$defineListeners$2";

/// The world the listener's bodies run over.
pub trait World {
    type P: Clone;
    /// `on(id, type, option...)` of SCENERY.
    fn on_scenery(&mut self, id: i32, options: &[&str], lambda: &'static str) -> Result<()>;
    /// `onUseWith(ITEM, used, with...)`.
    fn on_use_with_item(&mut self, used: i32, with: &[i32], lambda: &'static str) -> Result<()>;
    /// ContentAPI `handleAutowalkDoor(player, door)` (its answer is not read).
    fn handle_autowalk_door(&mut self, p: &Self::P, door: i32, at: Loc) -> Result<bool>;
    /// `player.location`.
    fn player_location(&mut self, p: &Self::P) -> Result<Loc>;
    /// ContentAPI `inEquipment(player, id, amount)`.
    fn in_equipment(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `getQuestStage(player, LOST_CITY)`.
    fn quest_stage(&mut self, p: &Self::P) -> Result<i32>;
    /// `GameWorld.Pulser.submit(Pulse(delay) {...})`: [`door_pulse`] every
    /// `delay` ticks with its own count, until it answers true.
    fn submit_door_pulse(&mut self, p: &Self::P, delay: i32) -> Result<()>;
    /// `player.isTeleBlocked()`.
    fn tele_blocked(&mut self, p: &Self::P) -> Result<bool>;
    /// ContentAPI `sendMessage(player, text)`.
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// ContentAPI `teleport(player, to, FAIRY_RING)` (its answer is not read).
    fn teleport_fairy_ring(&mut self, p: &Self::P, to: Loc) -> Result<bool>;
    /// ContentAPI `isQuestComplete(player, LOST_CITY)`.
    fn quest_complete(&mut self, p: &Self::P) -> Result<bool>;
    /// ContentAPI `finishQuest(player, LOST_CITY)`.
    fn finish_quest(&mut self, p: &Self::P) -> Result<()>;
    /// `player.skills.hasLevel(skill, level)`.
    fn has_level(&mut self, p: &Self::P, skill: i32, level: i32) -> Result<bool>;
    /// ContentAPI `sendDialogue(player, text)`.
    fn send_dialogue(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// ContentAPI `runTask(player, delay, repeatTimes) {...}`: the player's
    /// pulse manager runs [`knife_task`] after `delay` ticks.
    fn run_task(&mut self, p: &Self::P, delay: i32, repeat: i32) -> Result<()>;
    /// ContentAPI `removeItem(player, Item(id, amount), INVENTORY)`.
    fn remove_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `addItem(player, id, amount, INVENTORY)` (its answer is
    /// not read).
    fn add_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
}

/// `defineListeners()`.
pub fn define<W: World + ?Sized>(w: &mut W) -> Result<()> {
    w.on_scenery(DOOR, &["open"], DOOR_LAMBDA)?;
    w.on_use_with_item(KNIFE, &[DRAMEN_BRANCH], KNIFE_LAMBDA)
}

/// The shed door's "open": through the door, then the pulse to Zanaris
/// when the player was outside (west of the door) with the staff worn past
/// stage 20. True.
pub fn door<W: World + ?Sized>(w: &mut W, p: &W::P, door: i32, at: Loc) -> Result<bool> {
    w.handle_autowalk_door(p, door, at)?;
    // Read after the walk is queued: the player has not moved yet.
    let outside = w.player_location(p)?[0] < at[0];
    let can = w.in_equipment(p, DRAMEN_STAFF, 1)? && w.quest_stage(p)? > 20 && outside;
    if can {
        w.submit_door_pulse(p, 2)?;
    }
    Ok(true)
}

/// The door pulse's `pulse()`: `count` is its own counter.
pub fn door_pulse<W: World + ?Sized>(w: &mut W, p: &W::P, count: &mut i32) -> Result<bool> {
    let step = *count;
    *count = count.wrapping_add(1);
    match step {
        0 => {
            if w.tele_blocked(p)? {
                w.message(p, "A magical force has stopped you from teleporting.")?;
            } else {
                w.message(p, "The world starts to shimmer...")?;
                w.teleport_fairy_ring(p, ZANARIS)?;
            }
        }
        1 => return w.quest_complete(p),
        2 => {
            w.finish_quest(p)?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}

/// The knife on the branch: Crafting 31, else the dialogue and false; then
/// the 2-tick task and true.
pub fn knife<W: World + ?Sized>(w: &mut W, p: &W::P) -> Result<bool> {
    if !w.has_level(p, CRAFTING, 31)? {
        w.send_dialogue(p, "You need a crafting level of 31 to do this.")?;
        return Ok(false);
    }
    w.run_task(p, 2, 1)?;
    Ok(true)
}

/// The knife's task: the branch carved into the staff.
pub fn knife_task<W: World + ?Sized>(w: &mut W, p: &W::P) -> Result<()> {
    if w.remove_item(p, DRAMEN_BRANCH, 1)? {
        w.send_dialogue(p, "You carve the branch into a staff.")?;
        w.add_item(p, DRAMEN_STAFF, 1)?;
    }
    Ok(())
}
