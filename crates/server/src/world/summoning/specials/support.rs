//! Four more familiar classes: `BloatedLeechNPC` (the owner's poison,
//! disease and drained levels), `UnicornStallionNPC` (a heal of 15% and its
//! `visualizeSpecialMove` override), `SpiritTzKihNPC` (a hit on the first
//! two local entities around the owner) and `SmokeDevilNPC` (a hit on every
//! entity next to it). Their `configureFamiliar` plugins (the unicorn's
//! "cure", the smoke devil's "flames") are not ported (docs/summoning.md).
use super::*;

/// `Skills.SKILL_NAME.length` of the pinned build.
pub const SKILL_COUNT: i32 = 24;
/// `Sounds.HEALING_AURA_4372`.
pub const HEALING_AURA: i32 = 4372;

/// The constructor of a class of this module (each a plain `Familiar`).
pub(super) fn construction(class: Class) -> Construction {
    let (ticks, pouch_id, special_cost, attack_style, ids) = match class {
        Class::BloatedLeech => (3400, 12061, 6, STYLE_ACCURATE, [6843, 6844]),
        Class::UnicornStallion => (5400, 12039, 20, STYLE_CONTROLLED, [6822, 6823]),
        Class::SpiritTzKih => (1800, 12808, 6, other::STYLE_CAST, [7361, 7362]),
        Class::SmokeDevil => (4800, 12085, 6, other::STYLE_CAST, [6865, 6866]),
        other => unreachable!("{other:?} is not constructed here"),
    };
    Construction {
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
    }
}

/// The class's `specialMove(special)`.
pub(super) fn special_move<H: Host>(
    h: &mut H,
    class: Class,
    node: Option<&H::Node>,
) -> Result<bool> {
    match class {
        Class::BloatedLeech => leech(h),
        Class::UnicornStallion => {
            // `(Player) special.getNode()`; playAudio's non-null player.
            let player = node.ok_or(Error::Null)?;
            if h.kind(player) != NodeKind::Player {
                return Err(Error::Cast);
            }
            h.play_audio(player, HEALING_AURA)?;
            let me = h.this()?;
            h.visualize(&me, Anim::mid(8267), Gfx::of(1356))?;
            let max = h.maximum_lifepoints(player)?;
            h.heal(player, (f64::from(max) * 0.15) as i32)?;
            Ok(true)
        }
        Class::SpiritTzKih => tz_kih(h),
        Class::SmokeDevil => smoke_devil(h),
        other => unreachable!("{other:?}'s special is not here"),
    }
}

/// `BloatedLeechNPC.specialMove`.
fn leech<H: Host>(h: &mut H) -> Result<bool> {
    let owner = h.owner()?;
    h.cure_poison(&owner)?;
    h.remove_timer(&owner, "disease")?;
    for i in 0..SKILL_COUNT {
        if h.level(&owner, i)? < h.static_level(&owner, i)? {
            let amount = (f64::from(h.static_level(&owner, i)?) * 0.2).ceil() as i32;
            let maximum = h.static_level(&owner, i)?;
            h.update_level(&owner, i, amount, maximum)?;
        }
    }
    let hit = h.random_range(1, 5)?;
    h.manual_hit(&owner, &owner, hit)?;
    Ok(true)
}

/// `SpiritTzKihNPC.specialMove`: the loop reads index `i` whenever the list
/// holds at least `i` entities, so a list of one throws at its second turn.
fn tz_kih<H: Host>(h: &mut H) -> Result<bool> {
    let owner = h.owner()?;
    let at = h.location(&owner)?.ok_or(Error::Null)?;
    let entities = h.local_entities(at, 8)?;
    if entities.is_empty() {
        return Ok(false);
    }
    let me = h.this()?;
    let mut success = false;
    for i in 0..2usize {
        if entities.len() >= i {
            let target = entities.get(i).ok_or(Error::Index)?.clone();
            if target == me || target == owner {
                continue;
            }
            if !h.can_combat_special(Some(&target))? {
                continue;
            }
            success = true;
            h.send_familiar_hit(Some(&target), 7, Some(Gfx::of(1329)))?;
        }
    }
    if success {
        h.animate(&me, Anim::mid(8257))?;
        return Ok(true);
    }
    Ok(false)
}

/// `SmokeDevilNPC.specialMove`.
fn smoke_devil<H: Host>(h: &mut H) -> Result<bool> {
    if !h.is_owner_attackable()? {
        return Ok(false);
    }
    let me = h.this()?;
    let at = h.location(&me)?.ok_or(Error::Null)?;
    let mut entities = h.local_entities(at, 1)?;
    // `List.remove(Object)`: the first occurrence.
    if let Some(i) = entities.iter().position(|e| *e == me) {
        entities.remove(i);
    }
    let owner = h.owner()?;
    if let Some(i) = entities.iter().position(|e| *e == owner) {
        entities.remove(i);
    }
    h.visualize(&me, Anim::mid(7820), Gfx::of(1375))?;
    for e in &entities {
        if h.can_combat_special_quiet(Some(e))? {
            let hit = h.random(6)?;
            h.manual_hit(e, &me, hit)?;
        }
    }
    Ok(true)
}
