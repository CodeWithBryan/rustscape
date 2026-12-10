//! `impl/GraveyardZone`: the Creature Graveyard (its zone, the bone piles,
//! the food chute, the falling-bones pulse, the death penalty).
use super::{Cont, Host, MAGIC, Result, Room, Type, WorldPulse, increment_points};

pub const CLASS: &str = "content.minigame.mta.impl.GraveyardZone";
pub const NAME: &str = "Creature Graveyard";
pub const ITEMS: [i32; 6] = [6904, 6905, 6906, 6907, 1963, 6883];
/// `configure`'s borders (zero-plane check on).
pub const BORDERS: [i32; 5] = [3333, 9610, 3390, 9663, 1];
pub const CHUTE: i32 = 10735;
pub const BANANA: i32 = 1963;
pub const PEACH: i32 = 6883;
/// `RUNES`: one nature, water or earth rune.
pub const RUNES: [i32; 3] = [561, 555, 557];
pub const PULSE_DELAY: i32 = 6;
pub const AMOUNT_ATTRIBUTE: &str = "grave-amt";
/// `GFX_POS`.
pub const GFX_POS: [super::Loc; 38] = [
    [3370, 9634, 1],
    [3359, 9634, 1],
    [3360, 9643, 1],
    [3363, 9643, 1],
    [3363, 9633, 1],
    [3367, 9637, 1],
    [3366, 9642, 1],
    [3380, 9647, 1],
    [3375, 9648, 1],
    [3370, 9649, 1],
    [3372, 9644, 1],
    [3379, 9646, 1],
    [3381, 9651, 1],
    [3379, 9656, 1],
    [3373, 9658, 1],
    [3353, 9648, 1],
    [3356, 9653, 1],
    [3346, 9657, 1],
    [3347, 9655, 1],
    [3354, 9634, 1],
    [3352, 9631, 1],
    [3355, 9627, 1],
    [3345, 9631, 1],
    [3345, 9627, 1],
    [3347, 9623, 1],
    [3351, 9621, 1],
    [3368, 9624, 1],
    [3368, 9631, 1],
    [3375, 9630, 1],
    [3375, 9635, 1],
    [3371, 9621, 1],
    [3377, 9621, 1],
    [3381, 9624, 1],
    [3382, 9629, 1],
    [3371, 9635, 1],
    [3365, 9634, 1],
    [3361, 9641, 1],
    [3363, 9644, 1],
];

/// `BoneType`: the piles' objects and their bones, in ordinal order.
pub const BONES: [(i32, i32); 4] = [(10725, 6904), (10726, 6905), (10727, 6906), (10728, 6907)];

/// The room's statics.
#[derive(Clone, Debug)]
pub struct Statics<P> {
    pub players: Vec<P>,
}
impl<P> Default for Statics<P> {
    fn default() -> Self {
        Self {
            players: Vec::new(),
        }
    }
}

fn st<H: Host>(h: &mut H) -> &mut Statics<H::P> {
    &mut h.statics().graveyard
}

/// `configure()`.
pub fn configure<H: Host>(h: &mut H) -> Result<()> {
    h.pulse_stop(WorldPulse::Graveyard)?;
    h.register_borders(Room::Graveyard, BORDERS, true)
}

/// The pulse's `pulse()`.
pub fn pulse<H: Host>(h: &mut H) -> Result<bool> {
    if st(h).players.is_empty() {
        return Ok(true);
    }
    let mut locs = Vec::new();
    for l in GFX_POS {
        if h.random(12)? >= 8 {
            continue;
        }
        locs.push(l);
    }
    let players = st(h).players.clone();
    for p in players {
        if !h.is_active(&p)? {
            continue;
        }
        for l in &locs {
            h.positioned_graphics(&p, 520, *l)?;
        }
        if !h.has_dialogue(&p)? {
            h.manual_hit(&p, 2)?;
        }
    }
    let delay = 6 + h.random(6)?;
    h.pulse_delay(WorldPulse::Graveyard, delay)?;
    Ok(false)
}

/// `enter(entity)` for a player (then MTAZone's).
pub fn enter<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    if !st(h).players.contains(p) {
        st(h).players.push(p.clone());
        if !h.pulse_running(WorldPulse::Graveyard)? {
            h.pulse_start(WorldPulse::Graveyard)?;
        }
    }
    super::zone_enter(h, p, Room::Graveyard)
}

/// `leave(entity, logout)` for a player.
pub fn leave<H: Host>(h: &mut H, p: &H::P, logout: bool) -> Result<bool> {
    if let Some(i) = st(h).players.iter().position(|q| q == p) {
        st(h).players.remove(i);
    }
    super::zone_leave(h, p, Room::Graveyard, logout)
}

/// `interact(e, target, option)` for a player.
pub fn interact<H: Host>(h: &mut H, p: &H::P, target: i32, scenery: Option<&H::S>) -> Result<bool> {
    if target == CHUTE {
        deposit(h, p)?;
        return Ok(true);
    }
    if let Some(i) = BONES.iter().position(|(o, _)| *o == target) {
        let object = scenery.ok_or(super::Error::Null)?;
        grab(h, p, i, object)?;
        return Ok(true);
    }
    super::zone_interact(h, p, Room::Graveyard, target)
}

/// `death(e, killer)` for a player: up to ten Graveyard points lost;
/// false (MapZone's).
pub fn death<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    let index = Type::Graveyard.ordinal();
    let points = h.pizazz(p, index)?;
    h.decrement_pizazz(p, index, if points >= 10 { 10 } else { points })?;
    Ok(false)
}

/// `StringUtils.isPlusN(word)`.
fn plus_n(word: &str) -> bool {
    let s: Vec<char> = word.to_lowercase().chars().collect();
    match s.first() {
        None => false,
        Some('a' | 'e' | 'i' | 'o' | 'u') => true,
        Some('h') => s.len() > 1 && s[1] != 'e',
        _ => false,
    }
}

/// `deposit(player)`.
fn deposit<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    if !h.contains_item(p, Cont::Inventory, BANANA, 1)?
        && !h.contains_item(p, Cont::Inventory, PEACH, 1)?
    {
        return h.send_dialogue(p, &["You don't have any bananas or peaches to deposit."]);
    }
    let mut total = h.attr_int(p, AMOUNT_ATTRIBUTE, 0)?;
    for id in [BANANA, PEACH] {
        if h.contains_item(p, Cont::Inventory, id, 1)? {
            let amount = h.amount(p, Cont::Inventory, id)?;
            total = total.wrapping_add(amount);
            h.remove(p, Cont::Inventory, id, amount)?;
        }
    }
    if total >= 16 {
        total = if total > 16 { total - 16 } else { 0 };
        let rune = RUNES[h.random(3)? as usize];
        let name = h.item_name(rune)?.to_lowercase();
        h.add_or_drop(p, rune, 1)?;
        increment_points(h, p, Room::Graveyard, Type::Graveyard.ordinal(), 1)?;
        h.add_experience(p, MAGIC, 50.0, true)?;
        let n = if plus_n(&name) { "n" } else { "" };
        h.send_dialogue(
            p,
            &[
                &format!("Congratulations - you've been awarded a{n} {name} and extra"),
                "magic XP.",
            ],
        )?;
    }
    h.set_attr_int(p, AMOUNT_ATTRIBUTE, total)
}

/// `BoneType.grab(player, object)`.
fn grab<H: Host>(h: &mut H, p: &H::P, ordinal: usize, object: &H::S) -> Result<()> {
    if h.free_slots(p)? < 1 {
        return h.message(p, "You have no free space!");
    }
    let mut life = h.scenery_life(object, 4)?;
    h.lock(p, 1)?;
    h.add(p, Cont::Inventory, BONES[ordinal].1, 1)?;
    h.animate(p, 827)?;
    life -= 1;
    if life < 1 {
        life = 4;
        let next = if ordinal + 1 > BONES.len() - 1 {
            0
        } else {
            ordinal + 1
        };
        h.replace_scenery(object, BONES[next].0, -1)?;
    }
    h.set_scenery_life(object, life)
}
