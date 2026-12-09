//! The two Kotlin familiar classes: `AbyssalTitanNPC` (a beast of burden
//! of 7 that holds unnoted essence only; Essence Shipment sends the
//! essence of the inventory and of the beast to the bank) and
//! `SpiritGraahkNPC` (Hunter +5; Goad: the graahk attacks the target;
//! `getText` draws "Howl!" or "Rowr!").
//!
//! Neither class reads the special's node but through
//! `special.getTarget()` (the graahk's `(Entity)` cast), so the 662 packet
//! on an inventory item runs the titan's special as the tab's button does
//! and fails the graahk's cast. The graahk's "Interact" option
//! (`SpiritGraahkOptionPlugin`, the dialogue of 7364) is refused by name
//! with the other familiar dialogues.
use super::*;

/// The essence the titan takes.
pub const RUNE_ESSENCE: i32 = 1436;
pub const PURE_ESSENCE: i32 = 7936;

/// Whether the class is one of this module's.
pub fn is_kotlin_class(class: Class) -> bool {
    matches!(class, Class::AbyssalTitan | Class::SpiritGraahk)
}

pub(super) fn name(class: Class) -> &'static str {
    match class {
        Class::AbyssalTitan => "content.global.skill.summoning.familiar.AbyssalTitanNPC",
        Class::SpiritGraahk => "content.global.skill.summoning.familiar.SpiritGraahkNPC",
        other => unreachable!("{other:?} is not named here"),
    }
}

pub(super) fn construction(class: Class) -> Construction {
    let base = |ticks, pouch_id, special_cost, attack_style, ids: &[i32]| Construction {
        ticks,
        pouch_id,
        special_cost,
        attack_style,
        burden: None,
        boosts: Vec::new(),
        ids: ids.to_vec(),
        poison_immune: false,
        style: Style::Magic,
        forager: None,
        prototype: ids[0],
    };
    match class {
        Class::AbyssalTitan => Construction {
            burden: Some(7),
            ..base(3200, 12796, 6, STYLE_ACCURATE, &[7349, 7350])
        },
        Class::SpiritGraahk => Construction {
            boosts: vec![(HUNTER, 5.0)],
            ..base(4900, 12810, 3, STYLE_AGGRESSIVE, &[7363, 7364])
        },
        other => unreachable!("{other:?} is not constructed here"),
    }
}

/// The graahk's `getText()`: `random(2) == 0` howls.
pub(super) fn text<H: Host>(h: &mut H, class: Class) -> Result<Option<String>> {
    if class != Class::SpiritGraahk {
        return Ok(None);
    }
    Ok(Some(
        if h.random(2)? == 0 { "Howl!" } else { "Rowr!" }.to_owned(),
    ))
}

/// The titan's `isAllowed(owner, item)` before `BurdenBeast`'s: unnoted
/// essence only.
pub(super) fn allowed<H: Host>(h: &mut H, class: Class, item: Item) -> Result<Option<bool>> {
    if class != Class::AbyssalTitan {
        return Ok(None);
    }
    if item.id == RUNE_ESSENCE || item.id == PURE_ESSENCE {
        return Ok(Some(true));
    }
    let owner = h.owner()?;
    h.message(&owner, "Your familiar can only hold unnoted essence.")?;
    Ok(Some(false))
}

/// `specialMove(special)`; `item` is whether the node is an inventory
/// item (the 662 packet), which the graahk's `getTarget()` cast refuses.
pub fn special_move<H: Host>(
    h: &mut H,
    class: Class,
    node: Option<&H::Node>,
    item: bool,
) -> Result<bool> {
    match class {
        Class::AbyssalTitan => essence_shipment(h),
        Class::SpiritGraahk => {
            // `special.target ?: return false`: an item or a plain node
            // fails the cast first.
            if item {
                return Err(Error::Cast);
            }
            let Some(target) = entity(h, node)? else {
                return Ok(false);
            };
            if !h.can_combat_special(Some(&target))? {
                return Ok(false);
            }
            let me = h.this()?;
            h.combat_attack(&me, Some(&target))?;
            Ok(true)
        }
        other => unreachable!("{other:?} is not special-moved here"),
    }
}

fn essence_shipment<H: Host>(h: &mut H) -> Result<bool> {
    let owner = h.owner()?;
    let player_rune = h.inventory_amount(&owner, RUNE_ESSENCE)?;
    let player_pure = h.inventory_amount(&owner, PURE_ESSENCE)?;
    let beast_rune = h.burden_amount(RUNE_ESSENCE)?;
    let beast_pure = h.burden_amount(PURE_ESSENCE)?;
    let total_rune = player_rune.wrapping_add(beast_rune);
    let total_pure = player_pure.wrapping_add(beast_pure);
    if total_rune.wrapping_add(total_pure) == 0 {
        h.message(&owner, "You have no essence to send to the bank.")?;
        return Ok(false);
    }
    if !h.bank_has_space(
        &owner,
        &[
            Item::new(RUNE_ESSENCE, total_rune),
            Item::new(PURE_ESSENCE, total_pure),
        ],
    )? {
        h.message(
            &owner,
            "You have no space in your bank to deposit your essence.",
        )?;
        return Ok(false);
    }
    for (id, amount) in [(RUNE_ESSENCE, player_rune), (PURE_ESSENCE, player_pure)] {
        if h.container_remove(&owner, Holder::Inventory, Item::new(id, amount))? {
            h.bank_add(&owner, id, amount)?;
        }
    }
    for (id, amount) in [(RUNE_ESSENCE, beast_rune), (PURE_ESSENCE, beast_pure)] {
        if h.burden_remove(Item::new(id, amount))? {
            h.bank_add(&owner, id, amount)?;
        }
    }
    h.message(
        &owner,
        &format!(
            "The titan sends {total_rune} rune essence and {total_pure} pure essence to your bank."
        ),
    )?;
    Ok(true)
}

/// The visualize overrides: the titan's owner 7660/1316 then its own
/// 7694/1457, the graahk's owner 7660/1316.
pub(super) fn visualize_override<H: Host>(h: &mut H, class: Class) -> Result<bool> {
    if !is_kotlin_class(class) {
        return Ok(false);
    }
    let owner = h.owner()?;
    h.visualize(&owner, OWNER_SPECIAL_ANIM, Gfx::of(1316))?;
    if class == Class::AbyssalTitan {
        let me = h.this()?;
        h.visualize(&me, Anim::mid(7694), Gfx::of(1457))?;
    }
    Ok(true)
}
