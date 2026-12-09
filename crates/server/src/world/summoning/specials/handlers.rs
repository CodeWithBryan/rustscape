//! The three familiar classes that set their own combat swing handler:
//! `DreadfowlNPC` (Farming +1; its `MeleeSwingHandler` subclass, one
//! object for every dreadfowl, swings with the magic handler's `canSwing`
//! and runs the special move in place of a swing once a swing drew
//! `randomize(10) == 0` or the special found the familiar unable to cast;
//! Dreadfowl Strike: a magic hit of up to 3 on the target),
//! `IronTitanNPC` and `SteelTitanNPC` (a `MultiSwingHandler` made by each
//! instance's constructor: the iron titan's one melee attack, the steel
//! titan's ranged, magic and melee attacks; their special charges the next
//! swing, which then hits the victim 2 or 3 more times).
//!
//! `specialMove` is the class's private boolean, kept as the class field
//! `"specialMove"` (0 or 1) on the familiar object.
use super::*;
use crate::world::combat_swing::InteractionType;

/// The class field the three classes' `specialMove` boolean is kept in.
pub const SPECIAL_MOVE: &str = "specialMove";
/// `Skills.FARMING`.
pub const FARMING: i32 = 19;
/// `WeaponInterface.STYLE_CAST`.
pub const STYLE_CAST: i32 = 8;

/// Whether the class is one of this module's.
pub fn is_handler_class(class: Class) -> bool {
    matches!(
        class,
        Class::Dreadfowl | Class::IronTitan | Class::SteelTitan
    )
}

pub(super) fn name(class: Class) -> &'static str {
    match class {
        Class::Dreadfowl => "content.global.skill.summoning.familiar.DreadfowlNPC",
        Class::IronTitan => "content.global.skill.summoning.familiar.IronTitanNPC",
        Class::SteelTitan => "content.global.skill.summoning.familiar.SteelTitanNPC",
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
        Class::Dreadfowl => Construction {
            boosts: vec![(FARMING, 1.0)],
            ..base(400, 12043, 3, STYLE_CAST, &[6825, 6826])
        },
        Class::IronTitan => base(6000, 12822, 12, STYLE_DEFENSIVE, &[7375, 7376]),
        Class::SteelTitan => base(6400, 12790, 12, STYLE_RANGE_ACCURATE, &[7343, 7344]),
        other => unreachable!("{other:?} is not constructed here"),
    }
}

/// `specialMove(special)`. `item` is whether the node is an inventory item
/// (the 662 packet), which the dreadfowl's `(Entity)` cast refuses; the
/// titans do not read the node.
pub fn special_move<H: Host>(
    h: &mut H,
    class: Class,
    node: Option<&H::Node>,
    item: bool,
) -> Result<bool> {
    match class {
        Class::Dreadfowl => {
            if item {
                return Err(Error::Cast);
            }
            let target = entity(h, node)?;
            dreadfowl_strike(h, target.as_ref())
        }
        Class::IronTitan | Class::SteelTitan => {
            if h.field(SPECIAL_MOVE)? != 0 {
                let owner = h.owner()?;
                h.message(&owner, "Your familiar is already charging its attack.")?;
                return Ok(false);
            }
            h.set_field(SPECIAL_MOVE, 1)?;
            let me = h.this()?;
            let gfx = if class == Class::IronTitan {
                1450
            } else {
                1449
            };
            h.visualize(&me, Anim::mid(8183), Gfx::of(gfx))?;
            Ok(true)
        }
        other => unreachable!("{other:?} is not special-moved here"),
    }
}

/// `DreadfowlNPC.specialMove` with its target.
fn dreadfowl_strike<H: Host>(h: &mut H, target: Option<&H::Node>) -> Result<bool> {
    if !h.can_attack(target)? {
        return Ok(false);
    }
    let owner = h.owner()?;
    if !h.is_attacking(&owner)? && !h.in_combat(&owner)? {
        h.message(
            &owner,
            "Your familiar can only attack when you're in combat.",
        )?;
        return Ok(false);
    }
    let me = h.this()?;
    if h.next_attack_tick(&me)? > h.ticks()?
        || h.magic_can_swing(&me, target)? == InteractionType::NoInteract
    {
        h.set_field(SPECIAL_MOVE, 1)?;
        h.combat_attack(&me, target)?;
        return Ok(true);
    }
    h.visualize(
        &me,
        Anim {
            id: 5387,
            priority: Priority::High,
        },
        Gfx::of(1523),
    )?;
    h.projectile(&me, target, magic(1318, 40, 36, 51, 10))?;
    let ticks = hit_delay(h, target)?;
    h.next_attack(&me, 4)?;
    let target_node = target.ok_or(Error::Null)?;
    h.submit(
        ticks,
        SpecialPulse::Dreadfowl {
            familiar: me,
            target: target_node.clone(),
            owner,
        },
    )?;
    Ok(true)
}

/// The dreadfowl's pulse: a magic hit of up to 3, the owner as the source.
pub(super) fn dreadfowl_pulse<H: Host>(
    h: &mut H,
    familiar: &H::Node,
    target: &H::Node,
    owner: &H::Node,
) -> Result<bool> {
    let mut state = h.battle_state(familiar, target)?;
    let mut hit = 0;
    if h.accurate_impact(Style::Magic, familiar, target)? {
        hit = h.randomize(3)?;
    }
    h.set_estimated_hit(&mut state, hit)?;
    h.handle_impact(target, owner, hit, Style::Magic, &mut state)?;
    Ok(true)
}

/// The dreadfowl handler's `canSwing(entity, victim)`: the magic
/// singleton's while `specialMove` is set, otherwise the melee base's.
pub fn dreadfowl_can_swing<H: Host>(
    h: &mut H,
    entity: &H::Node,
    victim: &H::Node,
) -> Result<InteractionType> {
    if h.field(SPECIAL_MOVE)? != 0 {
        return h.magic_can_swing(entity, Some(victim));
    }
    h.super_can_swing(entity, victim)
}

/// The dreadfowl handler's `swing(entity, victim, state)`: the special
/// move on the victim in place of a swing (-1) while `specialMove` is set,
/// otherwise the next swing's draw and the melee base's swing.
pub fn dreadfowl_swing<H: Host>(
    h: &mut H,
    entity: &H::Node,
    victim: Option<&H::Node>,
    state: &mut H::State,
) -> Result<i32> {
    if h.field(SPECIAL_MOVE)? != 0 {
        // npc.specialMove(new FamiliarSpecial(victim)): the body, no scroll.
        dreadfowl_strike(h, victim)?;
        h.set_field(SPECIAL_MOVE, 0)?;
        return Ok(-1);
    }
    let draw = h.randomize(10)?;
    h.set_field(SPECIAL_MOVE, i32::from(draw == 0))?;
    h.super_swing(entity, victim, state)
}

/// A titan handler's `swing(entity, victim, s)`: the `MultiSwingHandler`
/// swing, then while `specialMove` is set 2 (iron) or 3 (steel) more
/// battle states on the victim, each its own accuracy roll and
/// `random(calculateHit)` at the current attack's style, as the swing's
/// targets after `s`.
pub fn titan_swing<H: Host>(
    h: &mut H,
    class: Class,
    entity: &H::Node,
    victim: &H::Node,
    s: &mut H::State,
) -> Result<i32> {
    let ticks = h.super_swing(entity, Some(victim), s)?;
    if h.field(SPECIAL_MOVE)? != 0 {
        let count = if class == Class::IronTitan { 3 } else { 4 };
        let mut states = Vec::new();
        for _ in 1..count {
            let mut state = h.battle_state(entity, victim)?;
            let mut hit = 0;
            if h.handler_accurate_impact(entity, victim)? {
                let max = h.handler_calculate_hit(entity, victim)?;
                h.set_maximum_hit(&mut state, max)?;
                hit = h.random(max)?;
                if class == Class::IronTitan {
                    h.set_estimated_hit(&mut state, hit)?;
                }
            }
            h.set_estimated_hit(&mut state, hit)?;
            let style = h.handler_current_style()?;
            h.set_style(&mut state, style)?;
            states.push(state);
        }
        h.set_targets(s, states)?;
        h.set_field(SPECIAL_MOVE, 0)?;
    }
    Ok(ticks)
}
