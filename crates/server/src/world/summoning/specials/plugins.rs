//! The use-with handlers two classes' `configureFamiliar()` add:
//! `GiantEntNPC`'s (pure essence on the giant ent, NPC 6800 only: an earth
//! or nature rune) and `BunyipNPC`'s (a raw fish on the bunyip, NPC 6813
//! only: water runes). Both are `UseWithHandler.addHandler(id, NPC_TYPE,
//! handler)` with the anonymous handler's own `newInstance` never called,
//! so the second form (6801, 6814) has none. Neither reads whose familiar
//! it is.
use super::items::ItemNode;
use super::*;

/// `UseWithHandler.NPC_TYPE`.
pub const NPC_TYPE: i32 = 1;
/// The giant ent's pure essence.
pub const PURE_ESSENCE: i32 = 7936;
/// `BunyipNPC.FISH`: the handler's item ids, in order.
pub const BUNYIP_FISH: [i32; 27] = [
    317, 327, 3150, 345, 321, 353, 335, 341, 349, 3379, 331, 5004, 359, 10138, 5001, 377, 363, 371,
    2148, 7944, 3142, 383, 395, 389, 401, 405, 407,
];

/// The `(npc id, type)` keys and the item ids of the use-with handler the
/// class's `configureFamiliar()` adds, if it adds one.
pub fn use_handler(class: Class) -> Option<((i32, i32), &'static [i32])> {
    match class {
        Class::GiantEnt => Some(((6800, NPC_TYPE), &[PURE_ESSENCE])),
        Class::Bunyip => Some(((6813, NPC_TYPE), &BUNYIP_FISH)),
        _ => None,
    }
}

/// The handler's `handle(event)`: `player` used the item `used` on the
/// familiar (`this`), whoever owns it.
pub fn use_with<H: Host>(
    h: &mut H,
    class: Class,
    player: &H::Node,
    used: ItemNode,
) -> Result<bool> {
    let player = player.clone();
    let item = Item::new(used.id, used.amount);
    match class {
        Class::GiantEnt => {
            h.lock(&player, 1)?;
            let rune = if h.random(9)? < 4 { 557 } else { 561 };
            if h.inventory_remove(&player, item)? {
                h.inventory_add(&player, Item::one(rune))?;
                let name = h.item_name(rune)?.to_lowercase();
                h.message(
                    &player,
                    &format!("The giant ent transmutes the pure essence into a {name}."),
                )?;
            }
            Ok(true)
        }
        Class::Bunyip => {
            // Fish.forItem(item): a null fish throws at getItem().
            if crate::world::gathering::fishing::Fish::for_item(used.id).is_none() {
                return Err(Error::Null);
            }
            // Consumables.getConsumableById(id + 2).getConsumable(): a
            // missing entry throws, a null consumable answers true.
            let cooked = used.id.wrapping_add(2);
            if !h.cooked_consumable(cooked)? {
                return Ok(true);
            }
            h.lock(&player, 1)?;
            let value = h.health_effect(&player, cooked)?;
            let amount = h.random_range(1, value)?;
            if h.inventory_remove(&player, item)? {
                h.animate(&player, Anim::mid(2779))?;
                let me = h.this()?;
                h.projectile(
                    &player,
                    Some(&me),
                    Projectile {
                        kind: ProjectileKind::Create,
                        id: 1435,
                        start_height: 40,
                        end_height: 36,
                        delay: 41,
                        angle: 5,
                        speed: None,
                    },
                )?;
                h.inventory_add(&player, Item::new(555, amount))?;
                h.message(
                    &player,
                    "The bunyip transmutes the fish into some water runes.",
                )?;
            }
            Ok(true)
        }
        other => unreachable!("{other:?} adds no use-with handler"),
    }
}
