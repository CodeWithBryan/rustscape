//! `EquipmentContainer.add(item, slot, fire, fromInventory)` and
//! `remove(item)` on a live player's canonical equipment container
//! (`inventory::equipment`), with the live equipment context
//! ([`super::inner::EquipmentContext`]): requirements
//! (`ItemDefinition.hasRequirement`), the container listeners (the
//! EquipmentListener's packet, bonuses, weapon tab and appearance; the
//! InventoryListener of the inventory) and the equip listeners of the
//! world's `InteractionListeners`.
use super::{P, host::Live, inner::EquipmentContext};
use crate::inventory::{self, equipment, item::Handle};

/// `player.equipment.add(item, slot, fire, fromInventory)`.
pub fn add(
    live: &mut Live,
    p: &P,
    item: &Handle,
    slot: i32,
    fire: bool,
    from_inventory: bool,
) -> inventory::Result<bool> {
    let mut container = live.inner.canonical(p).player.equipment();
    let definitions = live.inner.items.clone();
    let listeners = Some(live.item_actions.listeners.clone());
    let in_falconry = Some(in_falconry(live, p)?);
    let mut ctx = EquipmentContext {
        inner: &mut live.inner,
        p: p.clone(),
        listeners,
        in_falconry,
        falconry_refused: false,
    };
    let result = equipment::add_at(
        &mut container,
        Some(item),
        slot,
        fire,
        from_inventory,
        &definitions,
        &mut ctx,
    );
    let refused = ctx.falconry_refused;
    live.inner.drain(p);
    falconry_dialogue(live, p, refused)?;
    result
}

/// `player.equipment.remove(item)`.
pub fn remove(live: &mut Live, p: &P, item: &Handle) -> inventory::Result<bool> {
    with(live, p, |c, defs, ctx| {
        c.remove(Some(item), None, true, defs, ctx)
    })
}

/// `f` on the player's equipment with the live equipment context (its
/// listeners fire as `player.equipment`'s do): `remove(item, fire)`,
/// `update()`.
pub fn with<T>(
    live: &mut Live,
    p: &P,
    f: impl FnOnce(
        &mut inventory::container::Container,
        &crate::definitions::item::Registry,
        &mut EquipmentContext<'_>,
    ) -> inventory::Result<T>,
) -> inventory::Result<T> {
    let mut container = live.inner.canonical(p).player.equipment();
    let definitions = live.inner.items.clone();
    let listeners = Some(live.item_actions.listeners.clone());
    let in_falconry = Some(in_falconry(live, p)?);
    let mut ctx = EquipmentContext {
        inner: &mut live.inner,
        p: p.clone(),
        listeners,
        in_falconry,
        falconry_refused: false,
    };
    let result = f(&mut container, &definitions, &mut ctx);
    let refused = ctx.falconry_refused;
    live.inner.drain(p);
    falconry_dialogue(live, p, refused)?;
    result
}

/// Whether the player is in the falconry zone (FalconryPlugin's equipment
/// plugin answers "unequip" from it).
fn in_falconry(live: &mut Live, p: &P) -> inventory::Result<bool> {
    live.monitor(&p.0)
        .is_in_zone(Some(crate::world::hunter::falconry::NAME))
        .map_err(|e| inventory::Error::Binding(format!("{e:?}")))
}

/// The equipment plugin's refusal dialogue, sent once the equipment
/// context is released (the plugin needs the live world for it; the
/// original sends it inside `fireEvent("unequip")`, before the operation's
/// rollback).
fn falconry_dialogue(live: &mut Live, p: &P, refused: bool) -> inventory::Result<()> {
    if !refused {
        return Ok(());
    }
    live.falconry_equipment_event(p, "unequip")
        .map(|_| ())
        .map_err(|e| inventory::Error::Binding(format!("{e:?}")))
}
