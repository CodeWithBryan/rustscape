//! Four familiar classes whose special move takes an inventory item:
//! `SpiritCobraNPC` (Ophidian Incubation: a cockatrice-family egg becomes
//! its familiar egg in place), `PackYakNPC` (Winter Storage: one of the
//! item to the bank), `BunyipNPC` (Swallow Whole: a raw fish eaten as its
//! cooked food; the bunyip also heals its owner by 2 every 25 ticks from
//! its `tick()`) and `PyreLordNPC` (Immense Heat: gold bars open the
//! jewellery interface). The 662 packet passes the item as the special's
//! node and item ([`ItemNode`]); the tab's special button passes the owner
//! (a cast failure or a null item here).
//!
//! The bunyip's raw fish on it (`configureFamiliar`'s water runes) and the
//! pyre lord's logs on it (`PyreLordFiremake`) are named as not ported at
//! boot by the live world.
use super::*;

/// `SpiritCobraNPC.Egg`: (egg, product) in declaration order.
pub const COBRA_EGGS: [(i32, i32); 7] = [
    (1944, 12109),
    (5077, 12113),
    (5076, 12115),
    (5078, 12111),
    (11964, 12119),
    (12483, 12117),
    (11965, 12121),
];
/// `SummoningScroll.WINTER_STORAGE_SCROLL`'s item.
pub const WINTER_STORAGE_SCROLL: i32 = 12435;
/// The gold bar the pyre lord takes.
pub const GOLD_BAR: i32 = 2357;
/// The pinned `Skills` ids of this batch.
pub const COOKING: i32 = 7;
pub const FIREMAKING: i32 = 11;
/// `(int) (15 / 0.6)`: the bunyip's heal interval.
pub const BUNYIP_HEAL_DELAY: i32 = 25;

/// The special's node when it is an inventory item (`special.getNode()`,
/// which is also `special.getItem()`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemNode {
    pub id: i32,
    pub amount: i32,
    pub slot: i32,
}

/// What a class's `specialMove(special)` receives: an entity node (or
/// null) with no item, or an item node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Node<'a, N> {
    Entity(Option<&'a N>),
    Item(ItemNode),
}

/// Whether the class is one of this module's.
pub fn is_item_class(class: Class) -> bool {
    matches!(
        class,
        Class::SpiritCobra | Class::PackYak | Class::Bunyip | Class::PyreLord
    )
}

pub(super) fn name(class: Class) -> &'static str {
    match class {
        Class::SpiritCobra => "content.global.skill.summoning.familiar.SpiritCobraNPC",
        Class::PackYak => "content.global.skill.summoning.familiar.PackYakNPC",
        Class::Bunyip => "content.global.skill.summoning.familiar.BunyipNPC",
        Class::PyreLord => "content.global.skill.summoning.familiar.PyreLordNPC",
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
        Class::SpiritCobra => base(5600, 12015, 3, STYLE_ACCURATE, &[6802, 6803]),
        Class::PackYak => Construction {
            burden: Some(30),
            ..base(5800, 12093, 12, STYLE_AGGRESSIVE, &[6873, 6874])
        },
        Class::Bunyip => Construction {
            poison_immune: true,
            ..base(4400, 12029, 3, STYLE_ACCURATE, &[6813, 6814])
        },
        Class::PyreLord => Construction {
            boosts: vec![(FIREMAKING, 3.0)],
            ..base(3200, 12816, 6, STYLE_AGGRESSIVE, &[7377, 7378])
        },
        other => unreachable!("{other:?} is not constructed here"),
    }
}

/// The bunyip's constructor ends with `setLastHeal()`.
pub(super) fn constructed<H: Host>(h: &mut H, class: Class) -> Result<()> {
    if class == Class::Bunyip {
        set_last_heal(h)?;
    }
    Ok(())
}

fn set_last_heal<H: Host>(h: &mut H) -> Result<()> {
    let ticks = h.ticks()?;
    h.set_field("lastHeal", ticks.wrapping_add(BUNYIP_HEAL_DELAY))
}

/// What the class's `tick()` override does after `super.tick()` (the
/// bunyip's heal).
pub fn ticked<H: Host>(h: &mut H, class: Class) -> Result<()> {
    if class != Class::Bunyip {
        return Ok(());
    }
    if h.field("lastHeal")? < h.ticks()? {
        set_last_heal(h)?;
        let owner = h.owner()?;
        h.graphics(&owner, Gfx::of(1507), 1)?;
        h.heal(&owner, 2)?;
    }
    Ok(())
}

/// `(Item) special.getNode()`: an entity fails the cast; null passes and
/// fails at its first read.
fn item_node<N>(node: Node<'_, N>) -> Result<Option<ItemNode>> {
    match node {
        Node::Item(item) => Ok(Some(item)),
        Node::Entity(None) => Ok(None),
        Node::Entity(Some(_)) => Err(Error::Cast),
    }
}

/// `special.getItem()`: only an item node carries one.
fn special_item<N>(node: Node<'_, N>) -> Option<ItemNode> {
    match node {
        Node::Item(item) => Some(item),
        Node::Entity(_) => None,
    }
}

pub fn special_move<H: Host>(h: &mut H, class: Class, node: Node<'_, H::Node>) -> Result<bool> {
    let owner = h.owner()?;
    match class {
        Class::SpiritCobra => {
            let item = item_node(node)?;
            let item = item.ok_or(Error::Null)?;
            let Some(&(_, product)) = COBRA_EGGS.iter().find(|(egg, _)| *egg == item.id) else {
                h.message(&owner, "You can't use the special move on this item.")?;
                return Ok(false);
            };
            h.inventory_replace(&owner, Item::one(product), item.slot)?;
            Ok(true)
        }
        Class::PackYak => {
            let given = special_item(node).ok_or(Error::Null)?;
            let mut item = Item::one(given.id);
            if item.id == WINTER_STORAGE_SCROLL {
                return Ok(false);
            }
            if !h.bankable(item.id)? {
                h.message(
                    &owner,
                    "A magical force prevents you from banking this item.",
                )?;
                return Ok(false);
            }
            let mut remove = item;
            if !h.unnoted(item.id)? {
                remove = Item::one(item.id);
                item = Item::one(h.note_change(item.id)?);
            }
            let mut success = h.bank_add(&owner, item.id, item.amount)?;
            if success {
                success = h.container_remove(&owner, Holder::Inventory, remove)?;
                if !success {
                    let recovered = h.container_remove(&owner, Holder::Bank, item)?;
                    h.dupe_alert(
                        &owner,
                        if recovered {
                            "Successfully recovered from potential dupe attempt involving the winter storage scroll"
                        } else {
                            "Failed to recover from potentially successful dupe attempt involving the winter storage scroll"
                        },
                    )?;
                }
            }
            if success {
                h.close_dialogue(&owner)?;
                let me = h.this()?;
                h.graphics(&me, Gfx::of(1358), 0)?;
                h.message(&owner, "The pack yak has sent an item to your bank.")?;
            } else {
                h.message(&owner, "The pack yak can't send that item to your bank.")?;
            }
            Ok(true)
        }
        Class::Bunyip => {
            // Fish.forItem(special.getItem()): a null item throws.
            let given = special_item(node).ok_or(Error::Null)?;
            if crate::world::gathering::fishing::Fish::for_item(given.id).is_none() {
                h.message(&owner, "You can't use this special on an object like that.")?;
                return Ok(false);
            }
            // Consumables.getConsumableById(id + 2).getConsumable(): a
            // missing entry throws.
            let cooked = given.id.wrapping_add(2);
            if !h.cooked_consumable(cooked)? {
                h.message(&owner, "Error: Report to admin.")?;
                return Ok(false);
            }
            let level = h.level(&owner, COOKING)?;
            let required = h.cook_level(given.id)?;
            if level < required {
                let required = h.cook_level(given.id)?;
                h.message(
                    &owner,
                    &format!(
                        "You need a Cooking level of at least {required} in order to do that."
                    ),
                )?;
                return Ok(false);
            }
            if h.inventory_remove(&owner, Item::new(given.id, given.amount))? {
                let me = h.this()?;
                h.animate(&me, Anim::mid(7747))?;
                h.graphics(&me, Gfx::of(1481), 0)?;
                let value = h.health_effect(&owner, cooked)?;
                if value > 0 {
                    let value = h.health_effect(&owner, cooked)?;
                    h.heal(&owner, value)?;
                } else {
                    h.manual_hit(&owner, &owner, value)?;
                }
            }
            Ok(true)
        }
        Class::PyreLord => {
            let item = item_node(node)?;
            let item = item.ok_or(Error::Null)?;
            if item.id != GOLD_BAR {
                h.message(&owner, "You can only use this special on gold bars.")?;
                return Ok(false);
            }
            h.lock(&owner, 1)?;
            let me = h.this()?;
            h.animate(&me, Anim::mid(8081))?;
            h.graphics(&owner, Gfx::of(1463), 0)?;
            h.open_jewellery(&owner)?;
            Ok(true)
        }
        other => unreachable!("{other:?} is not special-moved here"),
    }
}

/// The pack yak's and the bunyip's `visualizeSpecialMove` overrides
/// (owner 7660 with 1316).
pub(super) fn visualize_override<H: Host>(h: &mut H, class: Class) -> Result<bool> {
    if matches!(class, Class::PackYak | Class::Bunyip) {
        let owner = h.owner()?;
        h.visualize(&owner, OWNER_SPECIAL_ANIM, Gfx::of(1316))?;
        return Ok(true);
    }
    Ok(false)
}
