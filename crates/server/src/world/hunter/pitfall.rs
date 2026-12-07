//! Pitfalls (`content.global.skill.hunter.pitfall`, HunterPitfall.kt):
//! `PitfallListeners` (the pits' "trap", "jump" and "dismantle", their
//! `setDest`, the beasts' "tease", `lootCorpse`, `setPitState` and the
//! collapse pulse) and `PitfallNPC`.
//!
//! Differential corpus: `fixtures/hunter` (oracle/hunter, group 6). Every
//! outside call is a [`Host`] method, in the original's order.
use super::{HUNTER, Loc, Result, distance};
use rs09_game_core::java_lower::lowercase_root;

/// The file's classes (HunterPitfall.kt has no package).
pub const LISTENERS_CLASS: &str = "PitfallListeners";
pub const NPC_CLASS: &str = "PitfallNPC";

/// `LARUPIA_IDS`, `GRAAHK_IDS` and `KYATT_IDS`, in `BEAST_IDS`'s order.
pub const BEAST_IDS: [i32; 7] = [5104, 5105, 5106, 5107, 5108, 5103, 7497];
/// `PitfallNPC`'s `walkRadius`.
pub const WALK_RADIUS: i32 = 22;

/// The pit scenery ids.
pub const PIT: i32 = 19227;
pub const SPIKED_PIT: i32 = 19228;
pub const GRAAHK_PIT: i32 = 19231;
pub const LARUPIA_PIT: i32 = 19232;
pub const KYATT_PIT: i32 = 19233;
/// The ids `setDest` covers, and its options.
pub const DEST_IDS: [i32; 5] = [PIT, SPIKED_PIT, LARUPIA_PIT, GRAAHK_PIT, KYATT_PIT];
pub const DEST_OPTIONS: [&str; 3] = ["trap", "jump", "dismantle"];

pub const KNIFE: i32 = 946;
pub const TEASING_STICK: i32 = 10029;
pub const LOGS: i32 = 1511;
pub const BIG_BONES: i32 = 532;
/// `ForceMovement.WALK_ANIMATION` and the jump's animation.
pub const WALK_ANIMATION: i32 = 819;
pub const JUMP_ANIMATION: i32 = 1603;
/// The beast's leap over the pit.
pub const LEAP_ANIMATION: i32 = 5232;

/// `Sounds.HUNTING_PLACEBRANCHES_2639`, `HUNTING_JUMP_2635`,
/// `HUNTING_PITFALL_COLLAPSE_2638`, `PANTHER_DEATH_667`,
/// `HUNTING_BIGCAT_JUMP_2619`, `HUNTING_TAKEBRANCHES_2649`,
/// `HUNTING_TEASE_FELINE_2651`.
pub const PLACE_BRANCHES: i32 = 2639;
pub const JUMP: i32 = 2635;
pub const PIT_COLLAPSE: i32 = 2638;
pub const PANTHER_DEATH: i32 = 667;
pub const BIGCAT_JUMP: i32 = 2619;
pub const TAKE_BRANCHES: i32 = 2649;
pub const TEASE_FELINE: i32 = 2651;

pub const COUNT: &str = "pitfall:count";
pub const PITFALL_NPC: &str = "pitfall_npc";
pub const LAST_PIT: &str = "last_pit_loc";
/// `TimeUnit.MINUTES.toMillis(2)`.
pub const COLLAPSE_MILLIS: i64 = 120_000;
/// The collapse pulse's delay.
pub const COLLAPSE_DELAY: i32 = 201;

/// `"pitfall:timestamp:x:y"`.
pub fn timestamp_key(pit: Loc) -> String {
    format!("pitfall:timestamp:{}:{}", pit[0], pit[1])
}

/// A `Pit`: its varbit and whether its jump spots are east and west.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pit {
    pub varbit: i32,
    pub horizontal: bool,
}

/// `pitVarps` (the duplicate varbit 2966 is the original's).
pub const PITS: [(Loc, Pit); 17] = [
    ([2565, 2888, 0], pit(2967, true)),
    ([2573, 2885, 0], pit(2968, false)),
    ([2556, 2893, 0], pit(2964, false)),
    ([2552, 2904, 0], pit(2966, true)),
    ([2543, 2908, 0], pit(2965, false)),
    ([2538, 2899, 0], pit(2966, true)),
    ([2700, 3795, 0], pit(2958, true)),
    ([2700, 3785, 0], pit(2959, false)),
    ([2706, 3789, 0], pit(2960, false)),
    ([2730, 3791, 0], pit(2961, true)),
    ([2737, 3784, 0], pit(2962, true)),
    ([2730, 3780, 0], pit(2963, false)),
    ([2766, 3010, 0], pit(2969, false)),
    ([2762, 3005, 0], pit(2970, false)),
    ([2771, 3004, 0], pit(2971, true)),
    ([2777, 3001, 0], pit(2972, false)),
    ([2784, 3001, 0], pit(2973, true)),
];
const fn pit(varbit: i32, horizontal: bool) -> Pit {
    Pit { varbit, horizontal }
}

/// `pitVarps[loc]`.
pub fn pit_at(at: Loc) -> Option<Pit> {
    PITS.iter().find(|(l, _)| *l == at).map(|(_, p)| *p)
}

/// The four directions a jump takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    North,
    South,
    East,
    West,
}
impl Dir {
    pub fn name(self) -> &'static str {
        match self {
            Dir::North => "NORTH",
            Dir::South => "SOUTH",
            Dir::East => "EAST",
            Dir::West => "WEST",
        }
    }
    /// `Location.transform(dir, steps)`.
    pub fn transform(self, [x, y, z]: Loc, steps: i32) -> Loc {
        let (dx, dy): (i32, i32) = match self {
            Dir::North => (0, 1),
            Dir::South => (0, -1),
            Dir::East => (1, 0),
            Dir::West => (-1, 0),
        };
        [
            x.wrapping_add(dx.wrapping_mul(steps)),
            y.wrapping_add(dy.wrapping_mul(steps)),
            z,
        ]
    }
}

/// `Location.hashCode()`: the LocationHash packing.
fn location_hash([x, y, z]: Loc) -> i32 {
    ((z & 0x3) << 30) | ((x & 0x7FFF) << 15) | (y & 0x7FFF)
}

/// `pitJumpSpots(loc)`: the four spots and their jump directions, in the
/// iteration order of the `hashMapOf` the original builds (a HashMap of
/// table size 8: by bucket, then in insertion order).
pub fn jump_spots(at: Loc) -> Option<Vec<(Loc, Dir)>> {
    let p = pit_at(at)?;
    let t = |dx, dy| super::transform(at, dx, dy, 0);
    let spots = if p.horizontal {
        [
            (t(-1, 0), Dir::East),
            (t(-1, 1), Dir::East),
            (t(2, 0), Dir::West),
            (t(2, 1), Dir::West),
        ]
    } else {
        [
            (t(0, -1), Dir::North),
            (t(1, -1), Dir::North),
            (t(0, 2), Dir::South),
            (t(1, 2), Dir::South),
        ]
    };
    let mut ordered = spots.to_vec();
    ordered.sort_by_key(|(l, _)| {
        let h = location_hash(*l);
        (h ^ ((h as u32) >> 16) as i32) & 7
    });
    Some(ordered)
}

/// `HUNTER_REQS[name]`.
pub fn hunter_requirement(name: &str) -> Option<i32> {
    match name {
        "Spined larupia" => Some(31),
        "Horned graahk" => Some(41),
        "Sabre-toothed kyatt" => Some(55),
        _ => None,
    }
}

/// `RandomFunction.getSkillSuccessChance(low, high, level)`.
pub fn skill_success_chance(low: f64, high: f64, level: i32) -> f64 {
    let value = ((low * (f64::from(99 - level) / 98.0)).floor()
        + (high * (f64::from(level - 1) / 98.0)).floor()
        + 1.0) as i32;
    (f64::from(value) / 256.0).clamp(0.0, 1.0) * 100.0
}

/// The outside calls of the pitfall listeners.
pub trait Host {
    type Player: Clone;
    type Npc: Clone;
    /// `player.skills.getLevel(skill)`.
    fn level(&mut self, p: &Self::Player, skill: i32) -> Result<i32>;
    /// `player.sendMessage(text)`.
    fn message(&mut self, p: &Self::Player, text: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, text)`.
    fn api_message(&mut self, p: &Self::Player, text: &str) -> Result<()>;
    /// `HunterManager.getInstance(player).maximumTraps` (a null manager
    /// fails).
    fn maximum_traps(&mut self, p: &Self::Player) -> Result<i32>;
    /// `player.getAttribute(key, default)` of an Integer.
    fn int_attribute(&mut self, p: &Self::Player, key: &str, default: i32) -> Result<i32>;
    fn set_int_attribute(&mut self, p: &Self::Player, key: &str, value: i32) -> Result<()>;
    /// `player.setAttribute(key, System.currentTimeMillis())`.
    fn set_stamp(&mut self, p: &Self::Player, key: &str) -> Result<()>;
    /// `player.getAttribute(key, System.currentTimeMillis())` (the default
    /// is the clock).
    fn stamp(&mut self, p: &Self::Player, key: &str) -> Result<i64>;
    /// `System.currentTimeMillis()`.
    fn now_millis(&mut self) -> Result<i64>;
    fn remove_attribute(&mut self, p: &Self::Player, key: &str) -> Result<()>;
    /// `getInventory().containsItem(new Item(id, amount))`.
    fn contains(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `getInventory().remove(new Item(id, amount))`.
    fn remove_item(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `getInventory().add(new Item(id, amount))`.
    fn add_item(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<()>;
    fn free_slots(&mut self, p: &Self::Player) -> Result<i32>;
    /// ContentAPI `setVarbit(player, varbit, value)` (save false).
    fn set_varbit(&mut self, p: &Self::Player, varbit: i32, value: i32) -> Result<()>;
    /// ContentAPI `playAudio(player, id, delay, loops, location, radius)`.
    fn audio(
        &mut self,
        p: &Self::Player,
        id: i32,
        delay: i32,
        loops: i32,
        at: Option<Loc>,
        radius: i32,
    ) -> Result<()>;
    /// `GameWorld.Pulser.submit(new Pulse(201, player) { .. })`: the host
    /// runs [`collapse`] for `pit` at the pulse's first run.
    fn submit_collapse(&mut self, p: &Self::Player, pit: Loc) -> Result<()>;
    fn player_location(&mut self, p: &Self::Player) -> Result<Loc>;
    /// `ForceMovement.run(player, start, end, WALK_ANIMATION,
    /// Animation(1603), dir, 16)`.
    fn force_jump(&mut self, p: &Self::Player, start: Loc, end: Loc, dir: Dir) -> Result<()>;
    /// `player.getAttribute("pitfall_npc", null)`.
    fn pitfall_npc(&mut self, p: &Self::Player) -> Result<Option<Self::Npc>>;
    fn set_pitfall_npc(&mut self, p: &Self::Player, n: &Self::Npc) -> Result<()>;
    fn npc_location(&mut self, n: &Self::Npc) -> Result<Loc>;
    /// `entity.name` (the definition's).
    fn npc_name(&mut self, n: &Self::Npc) -> Result<String>;
    /// `npc.getAttribute("last_pit_loc", null)`.
    fn npc_last_pit(&mut self, n: &Self::Npc) -> Result<Option<Loc>>;
    fn set_npc_last_pit(&mut self, n: &Self::Npc, pit: Loc) -> Result<()>;
    fn remove_npc_last_pit(&mut self, n: &Self::Npc) -> Result<()>;
    /// `RandomFunction.RANDOM.nextDouble()`.
    fn next_double(&mut self) -> Result<f64>;
    /// ContentAPI `teleport(npc, location)` (INSTANT).
    fn teleport_npc(&mut self, n: &Self::Npc, to: Loc) -> Result<()>;
    /// `npc.startDeath(null)`.
    fn npc_start_death(&mut self, n: &Self::Npc) -> Result<()>;
    /// `npc.animate(new Animation(id, Priority.HIGH))`.
    fn npc_animate(&mut self, n: &Self::Npc, id: i32) -> Result<()>;
    /// `npc.attack(player)`.
    fn npc_attack(&mut self, n: &Self::Npc, p: &Self::Player) -> Result<()>;
    /// `getSkills().addExperience(skill, xp, true)`.
    fn add_experience(&mut self, p: &Self::Player, skill: i32, xp: f64) -> Result<()>;
    /// `achievementDiaryManager.finishTask(player, type, level, index)`.
    fn finish_task(&mut self, p: &Self::Player, diary: &str, level: i32, index: i32) -> Result<()>;
}

/// `RandomFunction.random(a, b)` of doubles.
fn random_between<H: Host>(h: &mut H, a: f64, b: f64) -> Result<f64> {
    let (min, max) = (a.min(b), a.max(b));
    Ok(min + (max - min) * h.next_double()?)
}

fn increment<H: Host>(h: &mut H, p: &H::Player, amount: i32) -> Result<()> {
    let v = h.int_attribute(p, COUNT, 0)?;
    h.set_int_attribute(p, COUNT, v.wrapping_add(amount))
}

/// `setPitState(player, loc, state)`: `pitVarps[loc]!!`.
fn set_pit_state<H: Host>(h: &mut H, p: &H::Player, at: Loc, state: i32) -> Result<()> {
    let pit = pit_at(at).ok_or(super::Error::Null)?;
    h.set_varbit(p, pit.varbit, state)
}

/// `setDest(SCENERY, [the pits], "trap", "jump", "dismantle")`: the jump
/// spot nearest the player (a later spot wins a tie), or the pit.
pub fn destination<H: Host>(h: &mut H, p: &H::Player, pit: Loc) -> Result<Loc> {
    let src = h.player_location(p)?;
    let mut dst = pit;
    match jump_spots(pit) {
        Some(spots) => {
            for (at, _) in spots {
                if distance(src, at) <= distance(src, dst) {
                    dst = at;
                }
            }
        }
        None => {
            let text = format!(
                "Error: Unimplemented pit at [{}, {}, {}]",
                pit[0], pit[1], pit[2]
            );
            h.message(p, &text)?;
        }
    }
    Ok(dst)
}

/// `on(PIT, SCENERY, "trap")`.
pub fn trap<H: Host>(h: &mut H, p: &H::Player, pit: Loc) -> Result<bool> {
    if h.level(p, HUNTER)? < 31 {
        h.message(p, "You need a hunter level of 31 to set a pitfall trap.")?;
        return Ok(true);
    }
    let max = h.maximum_traps(p)?;
    if h.int_attribute(p, COUNT, 0)? >= max {
        let text = format!("You can't set up more than {max} pitfall traps at your hunter level.");
        h.message(p, &text)?;
        return Ok(true);
    }
    increment(h, p, 1)?;
    if !h.contains(p, KNIFE, 1)? || !h.remove_item(p, LOGS, 1)? {
        h.message(p, "You need some logs and a knife to set a pitfall trap.")?;
        return Ok(true);
    }
    h.set_stamp(p, &timestamp_key(pit))?;
    set_pit_state(h, p, pit, 1)?;
    h.audio(p, PLACE_BRANCHES, 0, 1, None, 8)?;
    h.submit_collapse(p, pit)?;
    Ok(true)
}

/// The collapse pulse's body (it always returns true).
pub fn collapse<H: Host>(h: &mut H, p: &H::Player, pit: Loc) -> Result<bool> {
    let now = h.now_millis()?;
    let old = h.stamp(p, &timestamp_key(pit))?;
    if now.wrapping_sub(old) >= COLLAPSE_MILLIS {
        h.message(p, "Your pitfall trap has collapsed.")?;
        set_pit_state(h, p, pit, 0)?;
        increment(h, p, -1)?;
    }
    Ok(true)
}

/// `on(SPIKED_PIT, SCENERY, "jump")`.
pub fn jump<H: Host>(h: &mut H, p: &H::Player, pit: Loc) -> Result<bool> {
    let src = h.player_location(p)?;
    let spots = jump_spots(pit).ok_or(super::Error::Null)?;
    let Some(dir) = spots.iter().find(|(l, _)| *l == src).map(|(_, d)| *d) else {
        return Ok(true);
    };
    let dst = dir.transform(src, 3);
    h.force_jump(p, src, dst, dir)?;
    h.audio(p, JUMP, 0, 1, None, 8)?;
    let Some(npc) = h.pitfall_npc(p)? else {
        return Ok(true);
    };
    if distance(h.npc_location(&npc)?, src) >= 3.0 {
        return Ok(true);
    }
    if h.npc_last_pit(&npc)? == Some(pit) {
        let name = lowercase_root(&h.npc_name(&npc)?);
        let text = format!("The {name} won't jump the same pit twice in a row.");
        h.message(p, &text)?;
        return Ok(true);
    }
    let chance = skill_success_chance(50.0, 100.0, h.level(p, HUNTER)?);
    if random_between(h, 0.0, 100.0)? < chance {
        h.teleport_npc(&npc, pit)?;
        h.remove_npc_last_pit(&npc)?;
        h.audio(p, PIT_COLLAPSE, 0, 1, Some(pit), 10)?;
        h.audio(p, PANTHER_DEATH, 50, 1, Some(pit), 10)?;
        h.npc_start_death(&npc)?;
        h.remove_attribute(p, &timestamp_key(pit))?;
        increment(h, p, -1)?;
        set_pit_state(h, p, pit, 3)?;
    } else {
        let further = matches!(dir, Dir::South | Dir::West);
        let to = dir.transform(dst, if further { 1 } else { 0 });
        h.teleport_npc(&npc, to)?;
        h.npc_animate(&npc, LEAP_ANIMATION)?;
        h.audio(p, BIGCAT_JUMP, 0, 1, Some(pit), 10)?;
        h.npc_attack(&npc, p)?;
        h.set_npc_last_pit(&npc, pit)?;
    }
    Ok(true)
}

/// `on(SPIKED_PIT, SCENERY, "dismantle")`.
pub fn dismantle<H: Host>(h: &mut H, p: &H::Player, pit: Loc) -> Result<bool> {
    h.audio(p, TAKE_BRANCHES, 0, 1, None, 8)?;
    h.remove_attribute(p, &timestamp_key(pit))?;
    increment(h, p, -1)?;
    set_pit_state(h, p, pit, 0)?;
    Ok(true)
}

/// A caught beast's pit: its experience, fur, tatty fur and message.
pub fn corpse(id: i32) -> Option<(f64, i32, i32, &'static str)> {
    match id {
        LARUPIA_PIT => Some((180.0, 10095, 10093, "You've caught a spined larupia!")),
        GRAAHK_PIT => Some((240.0, 10099, 10097, "You've caught a horned graahk!")),
        KYATT_PIT => Some((300.0, 10103, 10101, "You've caught a sabretoothed kyatt!")),
        _ => None,
    }
}

/// `on(LARUPIA_PIT | GRAAHK_PIT | KYATT_PIT, SCENERY, "dismantle")`:
/// `lootCorpse`, then (the graahk's) the diary task and the message, both
/// even when the corpse could not be looted.
pub fn dismantle_corpse<H: Host>(h: &mut H, p: &H::Player, id: i32, pit: Loc) -> Result<bool> {
    let (xp, good, bad, text) = corpse(id).ok_or(super::Error::Null)?;
    loot_corpse(h, p, pit, xp, good, bad)?;
    if id == GRAAHK_PIT {
        h.finish_task(p, "KARAMJA", 1, 13)?;
    }
    h.api_message(p, text)?;
    Ok(true)
}

/// `lootCorpse(player, pit, xp, goodFur, badFur)`.
fn loot_corpse<H: Host>(
    h: &mut H,
    p: &H::Player,
    pit: Loc,
    xp: f64,
    good: i32,
    bad: i32,
) -> Result<()> {
    if h.free_slots(p)? < 2 {
        h.message(
            p,
            "You don't have enough inventory space. You need 2 more free slots.",
        )?;
        return Ok(());
    }
    set_pit_state(h, p, pit, 0)?;
    h.add_experience(p, HUNTER, xp)?;
    h.add_item(p, BIG_BONES, 1)?;
    h.audio(p, TAKE_BRANCHES, 0, 1, None, 8)?;
    let chance = skill_success_chance(50.0, 100.0, h.level(p, HUNTER)?);
    if random_between(h, 0.0, 100.0)? < chance {
        h.add_item(p, good, 1)?;
    } else {
        h.add_item(p, bad, 1)?;
    }
    Ok(())
}

/// `on(BEAST_IDS, NPC, "tease")`.
pub fn tease<H: Host>(h: &mut H, p: &H::Player, npc: &H::Npc) -> Result<bool> {
    let name = h.npc_name(npc)?;
    let requirement = hunter_requirement(&name).ok_or(super::Error::Null)?;
    let lower = lowercase_root(&name);
    if h.level(p, HUNTER)? < requirement {
        let text = format!("You need a hunter level of {requirement} to hunt {lower}s.");
        h.message(p, &text)?;
        return Ok(true);
    }
    if !h.contains(p, TEASING_STICK, 1)? {
        let text = format!("You need a teasing stick to hunt {lower}s.");
        h.message(p, &text)?;
        return Ok(true);
    }
    h.npc_attack(npc, p)?;
    h.audio(p, TEASE_FELINE, 0, 1, None, 8)?;
    h.set_pitfall_npc(p, npc)?;
    Ok(true)
}

/// A pit's `on` handler by scenery id and option, as `defineListeners`
/// registers them.
pub fn handles(id: i32, option: &str) -> bool {
    matches!(
        (id, option),
        (PIT, "trap")
            | (SPIKED_PIT, "jump" | "dismantle")
            | (LARUPIA_PIT | GRAAHK_PIT | KYATT_PIT, "dismantle")
    )
}

/// Runs a pit's `on` handler.
pub fn pit_option<H: Host>(
    h: &mut H,
    p: &H::Player,
    id: i32,
    option: &str,
    pit: Loc,
) -> Result<bool> {
    match (id, option) {
        (PIT, "trap") => trap(h, p, pit),
        (SPIKED_PIT, "jump") => jump(h, p, pit),
        (SPIKED_PIT, "dismantle") => dismantle(h, p, pit),
        (LARUPIA_PIT | GRAAHK_PIT | KYATT_PIT, "dismantle") => dismantle_corpse(h, p, id, pit),
        _ => Err(super::Error::Null),
    }
}

/// The registrations `defineListeners` makes, as the corpus records them
/// (kind, option, id, the handler's class).
pub fn registrations() -> Vec<String> {
    let class = |n: i32| format!("{LISTENERS_CLASS}$defineListeners${n}");
    let mut all = Vec::new();
    for id in DEST_IDS {
        for o in DEST_OPTIONS {
            all.push(format!("dest.SCENERY|{o}|{id}|{}", class(1)));
        }
    }
    all.push(format!("listener.SCENERY|trap|{PIT}|{}", class(2)));
    all.push(format!("listener.SCENERY|jump|{SPIKED_PIT}|{}", class(3)));
    all.push(format!(
        "listener.SCENERY|dismantle|{SPIKED_PIT}|{}",
        class(4)
    ));
    all.push(format!(
        "listener.SCENERY|dismantle|{LARUPIA_PIT}|{}",
        class(5)
    ));
    all.push(format!(
        "listener.SCENERY|dismantle|{GRAAHK_PIT}|{}",
        class(6)
    ));
    all.push(format!(
        "listener.SCENERY|dismantle|{KYATT_PIT}|{}",
        class(7)
    ));
    for id in BEAST_IDS {
        all.push(format!("listener.NPC|tease|{id}|{}", class(8)));
    }
    all.sort();
    all
}
