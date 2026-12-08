//! Implings outside Puro Puro's NPC spawns (`content.global.skill.hunter.implings`):
//! `ImplingController` (the tick listener that makes the overworld impling
//! spawners every 30 minutes and clears them), `ImplingSpawnerBehavior` (the
//! invisible spawner NPCs that turn into a rolled impling), `ImplingBehavior`
//! (the implings themselves) and `ImplingData.kt` (`Impling`,
//! `ImplingSpawner`, `ImplingSpawnTypes`, `ImplingSpawnLocations`,
//! `ImplingClipper`), with `WeightedTable.roll` (`core.api.utils`).
//!
//! Differential corpus: `fixtures/hunter` (oracle/hunter, group 9). Every
//! outside call is a [`Host`] method, in the original's order. The
//! controller's companion state (`nextCycle`, `activeImplings`) is the
//! [`Controller`] the host keeps; `NPC.init()` runs the new NPC's
//! `behavior.onCreation` in the host (for a spawner,
//! [`spawner_on_creation`]). The `implings` admin command
//! (`defineCommands`) is not ported.
use super::{Loc, Result};

pub const CONTROLLER_CLASS: &str = "content.global.skill.hunter.implings.ImplingController";
pub const BEHAVIOUR_CLASS: &str = "content.global.skill.hunter.implings.ImplingBehavior";
pub const SPAWNER_CLASS: &str = "content.global.skill.hunter.implings.ImplingSpawnerBehavior";

/// `ImplingController.implingsClearedPerTick`.
pub const CLEARED_PER_TICK: usize = 5;
/// The teleport graphic a spawner's transform and an impling's respawn send.
pub const TRANSFORM_GRAPHIC: i32 = 1119;
/// `ImplingClipper`'s mask: `ChunkFlags.SOLID_TILE` and `TILE_OBJECT` off.
pub const SOLID_TILE: i32 = 0x200000;
pub const TILE_OBJECT: i32 = 0x40000;
/// `SpellBookManager.SpellBook.MODERN.interfaceId`.
pub const MODERN_BOOK: i32 = 192;
/// `Modern.BIND`, `SNARE`, `ENTANGLE`.
pub const BIND: i32 = 12;
pub const SNARE: i32 = 30;
pub const ENTANGLE: i32 = 56;
pub const CHAT: &str = "Tee-hee!";
pub const CANT: &str = "You can't do that.";
pub const TOO_FAST: &str = "The impling is too fast for that.";
pub const IMMUNE: &str = "The impling is immune to that magic.";
pub const IMPLING_RESPAWNED: &str = "Non-puro impling has respawned!";
pub const SPAWNER_RESPAWNED: &str = "Non-puro spawner has respawned!";

/// `secondsToTicks(seconds)` (core.tools.TickUtils: 1000 ms over 600 ms).
pub fn seconds_to_ticks(seconds: i32) -> i32 {
    seconds.wrapping_mul(1000) / 600
}

/// `ImplingClipper.getClippingFlag`: the world's flag without the solid tile
/// and tile object bits (implings walk on water and over small objects).
pub fn clipper_flag(flag: i32) -> i32 {
    flag & !SOLID_TILE & !TILE_OBJECT
}

/// `Impling` (its overworld id, its Puro Puro id).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Impling {
    Baby,
    Young,
    Gourmet,
    Earth,
    Essence,
    Eclectic,
    Ninja,
    Nature,
    Magpie,
    Dragon,
}

impl Impling {
    pub const ALL: [Impling; 10] = [
        Impling::Baby,
        Impling::Young,
        Impling::Gourmet,
        Impling::Earth,
        Impling::Essence,
        Impling::Eclectic,
        Impling::Ninja,
        Impling::Nature,
        Impling::Magpie,
        Impling::Dragon,
    ];
    pub fn npc_id(self) -> i32 {
        self.ids().0
    }
    pub fn puro_id(self) -> i32 {
        self.ids().1
    }
    fn ids(self) -> (i32, i32) {
        match self {
            Impling::Baby => (1028, 6055),
            Impling::Young => (1029, 6056),
            Impling::Gourmet => (1030, 6057),
            Impling::Earth => (1031, 6058),
            Impling::Essence => (1032, 6059),
            Impling::Eclectic => (1033, 6060),
            Impling::Ninja => (6053, 6063),
            Impling::Nature => (1034, 6061),
            Impling::Magpie => (1035, 6062),
            Impling::Dragon => (6054, 6064),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Impling::Baby => "Baby",
            Impling::Young => "Young",
            Impling::Gourmet => "Gourmet",
            Impling::Earth => "Earth",
            Impling::Essence => "Essence",
            Impling::Eclectic => "Eclectic",
            Impling::Ninja => "Ninja",
            Impling::Nature => "Nature",
            Impling::Magpie => "Magpie",
            Impling::Dragon => "Dragon",
        }
    }
    /// `Impling.getIds()`: each overworld id, then its Puro Puro id.
    pub fn all_ids() -> Vec<i32> {
        Self::ALL
            .iter()
            .flat_map(|i| [i.npc_id(), i.puro_id()])
            .collect()
    }
    /// ImplingBehavior's ids (the NPCBehavior it is registered for).
    pub fn is_impling(id: i32) -> bool {
        Self::ALL
            .iter()
            .any(|i| i.npc_id() == id || i.puro_id() == id)
    }
}

/// `ImplingSpawner` (the spawner NPC id and its impling table).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spawner {
    LowTier,
    MidTier,
    HighTier,
    LowPuroTier,
    MidPuroTier,
    HighPuroTier,
    Nothing,
}

const LOW: [(Impling, f64); 6] = [
    (Impling::Baby, 20.0),
    (Impling::Young, 20.0),
    (Impling::Gourmet, 20.0),
    (Impling::Earth, 20.0),
    (Impling::Essence, 10.0),
    (Impling::Eclectic, 10.0),
];
const MID: [(Impling, f64); 7] = [
    (Impling::Gourmet, 10.0),
    (Impling::Earth, 10.0),
    (Impling::Essence, 20.0),
    (Impling::Eclectic, 37.0),
    (Impling::Nature, 20.0),
    (Impling::Magpie, 2.0),
    (Impling::Ninja, 1.0),
];

impl Spawner {
    pub const ALL: [Spawner; 7] = [
        Spawner::LowTier,
        Spawner::MidTier,
        Spawner::HighTier,
        Spawner::LowPuroTier,
        Spawner::MidPuroTier,
        Spawner::HighPuroTier,
        Spawner::Nothing,
    ];
    pub fn npc_id(self) -> i32 {
        match self {
            Spawner::LowTier => 1024,
            Spawner::MidTier => 1025,
            Spawner::HighTier => 1026,
            Spawner::LowPuroTier => 6065,
            Spawner::MidPuroTier => 6066,
            Spawner::HighPuroTier => 6067,
            Spawner::Nothing => -1,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Spawner::LowTier => "LowTier",
            Spawner::MidTier => "MidTier",
            Spawner::HighTier => "HighTier",
            Spawner::LowPuroTier => "LowPuroTier",
            Spawner::MidPuroTier => "MidPuroTier",
            Spawner::HighPuroTier => "HighPuroTier",
            Spawner::Nothing => "Nothing",
        }
    }
    /// The spawner's impling table, in insertion order.
    pub fn table(self) -> Vec<(Impling, f64)> {
        match self {
            Spawner::LowTier | Spawner::LowPuroTier => LOW.to_vec(),
            Spawner::MidTier | Spawner::MidPuroTier => MID.to_vec(),
            Spawner::HighTier => vec![
                (Impling::Nature, 10.0),
                (Impling::Magpie, 50.0),
                (Impling::Ninja, 30.0),
                (Impling::Dragon, 10.0),
            ],
            Spawner::HighPuroTier => vec![
                (Impling::Nature, 150.0),
                (Impling::Magpie, 114.0),
                (Impling::Ninja, 37.0),
                (Impling::Dragon, 10.0),
            ],
            Spawner::Nothing => Vec::new(),
        }
    }
    /// `ImplingSpawner.forId(id)` (Nothing's id is -1).
    pub fn for_id(id: i32) -> Option<Spawner> {
        Self::ALL.iter().copied().find(|s| s.npc_id() == id)
    }
    /// ImplingSpawnerBehavior's ids (`ImplingSpawner.getIds()`, -1 among them).
    pub fn is_spawner(id: i32) -> bool {
        Self::for_id(id).is_some()
    }
}

/// `ImplingSpawnTypes` (the spawner table and the rolls per location).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnType {
    Standard,
    LowTierOnly,
    MidTierOnly,
    HighTierOnly,
    HighPuroTierOnly,
}

impl SpawnType {
    pub fn table(self) -> Vec<(Spawner, f64)> {
        match self {
            SpawnType::Standard => vec![
                (Spawner::LowTier, 14.0),
                (Spawner::MidTier, 7.0),
                (Spawner::HighTier, 4.0),
                (Spawner::Nothing, 75.0),
            ],
            SpawnType::LowTierOnly => vec![(Spawner::LowTier, 100.0)],
            SpawnType::MidTierOnly => vec![(Spawner::MidTier, 100.0)],
            SpawnType::HighTierOnly => vec![(Spawner::HighTier, 100.0)],
            SpawnType::HighPuroTierOnly => vec![(Spawner::HighPuroTier, 100.0)],
        }
    }
    pub fn spawn_rolls(self) -> i32 {
        match self {
            SpawnType::Standard => 3,
            _ => 1,
        }
    }
}

/// `ImplingSpawnLocations.StandardSpawns`.
pub const STANDARD_SPAWNS: [Loc; 31] = [
    [2204, 3232, 0],
    [2582, 2974, 0],
    [2522, 3105, 0],
    [2470, 3221, 0],
    [2593, 3251, 0],
    [2735, 3354, 0],
    [2646, 3424, 0],
    [2462, 3429, 0],
    [2386, 3513, 0],
    [2335, 3649, 0],
    [2740, 3536, 0],
    [2654, 3609, 0],
    [2724, 3769, 0],
    [2817, 3513, 0],
    [2844, 3154, 0],
    [2844, 3033, 0],
    [2841, 2926, 0],
    [2907, 3491, 0],
    [3020, 3525, 0],
    [3021, 3424, 0],
    [2981, 3276, 0],
    [3135, 3377, 0],
    [3149, 3233, 0],
    [3170, 3004, 0],
    [3239, 3289, 0],
    [3287, 3271, 0],
    [3418, 3124, 0],
    [3356, 3010, 0],
    [3550, 3529, 0],
    [3449, 3488, 0],
    [3441, 3352, 0],
];
/// `ImplingSpawnLocations.LowTierOnlySpawns`.
pub const LOW_TIER_SPAWNS: [Loc; 9] = [
    [2348, 3610, 0],
    [2277, 3186, 0],
    [2459, 3085, 0],
    [2564, 3393, 0],
    [2780, 3463, 0],
    [2966, 3411, 0],
    [3094, 3237, 0],
    [3281, 3427, 0],
    [3278, 3160, 0],
];

/// `ImplingSpawnLocations.values()`: each set's type and locations.
pub fn spawn_locations() -> [(SpawnType, &'static [Loc]); 2] {
    [
        (SpawnType::Standard, &STANDARD_SPAWNS),
        (SpawnType::LowTierOnly, &LOW_TIER_SPAWNS),
    ]
}

/// What `WeightedTable.roll` draws.
pub trait Draws {
    /// The unseeded `Random` of `Collections.shuffle` (Kotlin's `shuffled()`):
    /// `nextInt(bound)`.
    fn shuffle_draw(&mut self, bound: i32) -> Result<i32>;
    /// `RandomFunction.random(a, b)` of doubles.
    fn random_double(&mut self, a: f64, b: f64) -> Result<f64>;
}

/// `WeightedTable.roll()`: one element answers itself, none answer null;
/// otherwise the shuffled copy (`Collections.shuffle`: from the last index
/// down to 1, a swap with `nextInt(i + 1)`) is walked with
/// `random(0.0, totalWeight)` until the weight left is not positive.
pub fn roll<T: Copy, D: Draws + ?Sized>(d: &mut D, table: &[(T, f64)]) -> Result<Option<T>> {
    match table.len() {
        0 => return Ok(None),
        1 => return Ok(Some(table[0].0)),
        _ => {}
    }
    let total = table.iter().fold(0.0, |sum, (_, w)| sum + w);
    let mut shuffled = table.to_vec();
    for i in (1..shuffled.len()).rev() {
        let j = d.shuffle_draw(i as i32 + 1)?;
        let j = usize::try_from(j).map_err(|_| super::Error::Index)?;
        // Collections.swap: any index of the list (a declared draw may
        // exceed nextInt's bound).
        if j >= shuffled.len() {
            return Err(super::Error::Index);
        }
        shuffled.swap(i, j);
    }
    let mut left = d.random_double(0.0, total)?;
    for (element, weight) in shuffled {
        left -= weight;
        if left <= 0.0 {
            return Ok(Some(element));
        }
    }
    Ok(None)
}

/// ImplingController's companion state.
#[derive(Clone, Debug, Default)]
pub struct Controller<N> {
    pub next_cycle: i32,
    pub active: Vec<N>,
}

impl<N> Controller<N> {
    /// `getTicksBeforeNextCycleToDespawn()`.
    pub fn ticks_before_despawn(&self) -> i32 {
        (self.active.len() as f64 / CLEARED_PER_TICK as f64).ceil() as i32
    }
}

/// The services the impling classes reach.
pub trait Host: Draws {
    type Npc: Clone + PartialEq;
    type Entity;
    /// The controller's companion state.
    fn controller(&mut self) -> &mut Controller<Self::Npc>;
    /// `NPC.create(id, location)`.
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<Self::Npc>;
    /// `npc.init()` (with the behaviour's `onCreation`).
    fn npc_init(&mut self, npc: &Self::Npc) -> Result<()>;
    /// ContentAPI `poofClear(npc)` (a world pulse).
    fn poof_clear(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `npc.clear()`.
    fn npc_clear(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `npc.id`.
    fn npc_id(&mut self, npc: &Self::Npc) -> Result<i32>;
    /// `npc.originalId`.
    fn original_id(&mut self, npc: &Self::Npc) -> Result<i32>;
    /// `npc.location`.
    fn npc_location(&mut self, npc: &Self::Npc) -> Result<Loc>;
    /// `npc.properties.teleportLocation`.
    fn teleport_location(&mut self, npc: &Self::Npc) -> Result<Option<Loc>>;
    /// `self.isWalks = walks`.
    fn set_walks(&mut self, npc: &Self::Npc, walks: bool) -> Result<()>;
    /// `self.isNeverWalks = never`.
    fn set_never_walks(&mut self, npc: &Self::Npc, never: bool) -> Result<()>;
    /// `self.walkRadius = radius`.
    fn set_walk_radius(&mut self, npc: &Self::Npc, radius: i32) -> Result<()>;
    /// `self.setRespawnTicks(ticks)`.
    fn set_respawn_ticks(&mut self, npc: &Self::Npc, ticks: i32) -> Result<()>;
    /// `self.isRespawn = respawn`.
    fn set_respawn(&mut self, npc: &Self::Npc, respawn: bool) -> Result<()>;
    /// `self.setInvisible(invisible)`.
    fn set_invisible(&mut self, npc: &Self::Npc, invisible: bool) -> Result<()>;
    /// `self.transform(id)`.
    fn transform(&mut self, npc: &Self::Npc, id: i32) -> Result<()>;
    /// `self.reTransform()`.
    fn re_transform(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `self.behavior = NPCBehavior.forId(id)`.
    fn set_behaviour(&mut self, npc: &Self::Npc, id: i32) -> Result<()>;
    /// ContentAPI `getWorldTicks()`.
    fn world_ticks(&mut self) -> Result<i32>;
    /// ContentAPI `getAttribute(npc, key, 0)` of an int.
    fn int_attribute(&mut self, npc: &Self::Npc, key: &str) -> Result<i32>;
    /// ContentAPI `setAttribute(npc, key, value)`.
    fn set_int_attribute(&mut self, npc: &Self::Npc, key: &str, value: i32) -> Result<()>;
    /// ContentAPI `removeAttribute(npc, key)`.
    fn remove_attribute(&mut self, npc: &Self::Npc, key: &str) -> Result<()>;
    /// ContentAPI `sendGraphics(id, location)`.
    fn send_graphics(&mut self, id: i32, at: Option<Loc>) -> Result<()>;
    /// ContentAPI `sendChat(npc, text)`.
    fn send_chat(&mut self, npc: &Self::Npc, text: &str) -> Result<()>;
    /// `RandomFunction.roll(chance)`.
    fn roll(&mut self, chance: i32) -> Result<bool>;
    /// ContentAPI `log(class, Log.ERR, message)`.
    fn log_error(&mut self, class: &str, message: &str) -> Result<()>;
    /// `attacker is Player`.
    fn is_player(&mut self, entity: &Self::Entity) -> Result<bool>;
    /// `attacker.spellBookManager.spellBook`.
    fn spell_book(&mut self, entity: &Self::Entity) -> Result<i32>;
    /// `attacker.properties.spell.spellId` (a null spell fails).
    fn spell_id(&mut self, entity: &Self::Entity) -> Result<i32>;
    /// ContentAPI `sendMessage(attacker, text)`.
    fn message(&mut self, entity: &Self::Entity, text: &str) -> Result<()>;
}

/// `ImplingController.tick()`.
pub fn controller_tick<H: Host>(h: &mut H) -> Result<()> {
    let c = h.controller();
    c.next_cycle = c.next_cycle.wrapping_sub(1);
    if c.next_cycle > c.ticks_before_despawn() {
        return Ok(());
    }
    let active = c.active.len();
    if active > 0 {
        return clear_some(h, active.min(CLEARED_PER_TICK));
    }
    generate_spawners(h)?;
    h.controller().next_cycle = seconds_to_ticks(60 * 30);
    Ok(())
}

/// `clearSomeImplings(amount)`.
pub fn clear_some<H: Host>(h: &mut H, amount: usize) -> Result<()> {
    for _ in 0..amount {
        let c = h.controller();
        if c.active.is_empty() {
            return Err(super::Error::Index);
        }
        let impling = c.active.remove(0);
        h.poof_clear(&impling)?;
    }
    Ok(())
}

/// `generateSpawners()`.
pub fn generate_spawners<H: Host>(h: &mut H) -> Result<()> {
    for (kind, locations) in spawn_locations() {
        for at in locations {
            generate_spawners_at(h, *at, kind)?;
        }
    }
    Ok(())
}

/// `generateSpawnersAt(location, type)`.
pub fn generate_spawners_at<H: Host>(h: &mut H, at: Loc, kind: SpawnType) -> Result<()> {
    let table = kind.table();
    for _ in 0..kind.spawn_rolls() {
        let Some(spawner) = roll(h, &table)? else {
            continue;
        };
        if spawner == Spawner::Nothing {
            continue;
        }
        let npc = h.npc_create(spawner.npc_id(), at)?;
        h.npc_init(&npc)?;
        h.controller().active.push(npc);
    }
    Ok(())
}

/// `deregister(impling, graceful)`: always true.
pub fn deregister<H: Host>(h: &mut H, npc: &H::Npc, graceful: bool) -> Result<bool> {
    let c = h.controller();
    if let Some(i) = c.active.iter().position(|n| n == npc) {
        c.active.remove(i);
    }
    if graceful {
        h.poof_clear(npc)?;
    } else {
        h.npc_clear(npc)?;
    }
    Ok(true)
}

fn is_puro_spawner<H: Host>(h: &mut H, npc: &H::Npc) -> Result<bool> {
    Ok(h.npc_id(npc)? > 6000)
}

fn is_puro_impling<H: Host>(h: &mut H, npc: &H::Npc) -> Result<bool> {
    Ok(h.npc_id(npc)? > 6054)
}

/// `ImplingSpawnerBehavior.onCreation(self)`.
pub fn spawner_on_creation<H: Host>(h: &mut H, npc: &H::Npc) -> Result<()> {
    let puro = is_puro_spawner(h, npc)?;
    let delay = if puro { 120 } else { 180 };
    let ticks = h.world_ticks()?;
    h.set_int_attribute(
        npc,
        "transformTime",
        ticks.wrapping_add(seconds_to_ticks(delay)),
    )?;
    h.set_respawn_ticks(npc, 3)?;
    h.set_respawn(npc, puro)?;
    h.set_walk_radius(npc, if puro { 20 } else { 100 })?;
    h.set_walks(npc, true)?;
    h.set_never_walks(npc, false)?;
    h.set_invisible(npc, true)
}

/// `ImplingSpawnerBehavior.onRespawn(self)`.
pub fn spawner_on_respawn<H: Host>(h: &mut H, npc: &H::Npc) -> Result<()> {
    if !is_puro_spawner(h, npc)? {
        h.log_error(SPAWNER_CLASS, SPAWNER_RESPAWNED)?;
    }
    spawner_on_creation(h, npc)
}

/// `ImplingSpawnerBehavior.tick(self)`: always true.
pub fn spawner_tick<H: Host>(h: &mut H, npc: &H::Npc) -> Result<bool> {
    let transform_time = h.int_attribute(npc, "transformTime")?;
    if transform_time != 0 && transform_time <= h.world_ticks()? {
        let id = h.npc_id(npc)?;
        let Some(spawner) = Spawner::for_id(id) else {
            return deregister(h, npc, false);
        };
        let Some(impling) = roll(h, &spawner.table())? else {
            return deregister(h, npc, false);
        };
        let target = if is_puro_spawner(h, npc)? {
            impling.puro_id()
        } else {
            impling.npc_id()
        };
        h.transform(npc, target)?;
        let id = h.npc_id(npc)?;
        h.set_behaviour(npc, id)?;
        h.set_invisible(npc, false)?;
        h.remove_attribute(npc, "transformTime")?;
        let at = h.npc_location(npc)?;
        h.send_graphics(TRANSFORM_GRAPHIC, Some(at))?;
    }
    Ok(true)
}

/// `ImplingBehavior.onCreation(self)`.
pub fn impling_on_creation<H: Host>(h: &mut H, npc: &H::Npc) -> Result<()> {
    h.set_walks(npc, true)?;
    h.set_never_walks(npc, false)
}

/// `ImplingBehavior.tick(self)`: always true.
pub fn impling_tick<H: Host>(h: &mut H, npc: &H::Npc) -> Result<bool> {
    if h.roll(10)? {
        h.send_chat(npc, CHAT)?;
    }
    Ok(true)
}

/// `ImplingBehavior.onRespawn(self)`.
pub fn impling_on_respawn<H: Host>(h: &mut H, npc: &H::Npc) -> Result<()> {
    if !is_puro_impling(h, npc)? {
        h.log_error(BEHAVIOUR_CLASS, IMPLING_RESPAWNED)?;
    }
    let at = h.teleport_location(npc)?;
    h.send_graphics(TRANSFORM_GRAPHIC, at)
}

/// The attack style `canBeAttackedBy` is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Melee,
    Range,
    Magic,
}

/// `ImplingBehavior.canBeAttackedBy(self, attacker, style, shouldSendMessage)`.
pub fn impling_can_be_attacked_by<H: Host>(
    h: &mut H,
    attacker: &H::Entity,
    style: Style,
    message: bool,
) -> Result<bool> {
    if !h.is_player(attacker)? {
        return Ok(false);
    }
    if style != Style::Magic {
        if message {
            h.message(attacker, CANT)?;
        }
        return Ok(false);
    }
    if h.spell_book(attacker)? != MODERN_BOOK {
        if message {
            h.message(attacker, TOO_FAST)?;
        }
        return Ok(false);
    }
    let spell = h.spell_id(attacker)?;
    if spell != BIND && spell != SNARE && spell != ENTANGLE {
        if message {
            h.message(attacker, IMMUNE)?;
        }
        return Ok(false);
    }
    Ok(true)
}

/// `ImplingBehavior.onDeathFinished(self, killer)`.
pub fn impling_on_death_finished<H: Host>(h: &mut H, npc: &H::Npc) -> Result<()> {
    if !is_puro_impling(h, npc)? {
        deregister(h, npc, false)?;
    } else if h.original_id(npc)? != h.npc_id(npc)? {
        h.re_transform(npc)?;
        let id = h.npc_id(npc)?;
        h.set_behaviour(npc, id)?;
    }
    Ok(())
}

/// `ImplingBehavior.onDropTableRolled`: the rolled drops are cleared.
pub fn impling_on_drop_table_rolled<T>(drops: &mut Vec<T>) {
    drops.clear();
}
