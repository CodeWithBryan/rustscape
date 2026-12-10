//! `PickaxeRepairPlugin`: a pickaxe head used on a pickaxe handle.
use super::{Host, Result};

/// The class name.
pub const CLASS: &str = "content.global.skill.gather.PickaxeRepairPlugin";
/// The handle, the key of `addHandler(466, ITEM_TYPE, this)`.
pub const HANDLE: i32 = 466;
/// `UseWithHandler(480, 482, 484, 486, 488, 490)`: the heads.
pub const ALLOWED: [i32; 6] = [480, 482, 484, 486, 488, 490];
/// `Sounds.EYEGLO_COIN_10`.
pub const SOUND: i32 = 10;

/// The pickaxe a head makes; `0` for any other item.
pub fn product(head: i32) -> i32 {
    match head {
        480 => 1265,
        482 => 1267,
        484 => 1269,
        488 => 1271,
        486 => 1273,
        490 => 1275,
        _ => 0,
    }
}

/// `handle(event)`: both parts removed (whatever the removals answer), the
/// pickaxe added, the message and the sound. Always true.
pub fn handle(h: &mut (impl Host + ?Sized), used: i32, used_amount: i32) -> Result<bool> {
    let product = product(used);
    h.remove(HANDLE, 1)?;
    h.remove(used, used_amount)?;
    h.add(product, 1)?;
    h.send_message("You carefully reattach the head to the handle.")?;
    h.play_audio(SOUND)?;
    Ok(true)
}
