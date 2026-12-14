//! The Blast Furnace (`content/minigame/blastfurnace`): `BlastFurnace` (the
//! MapArea, PersistPlayer and TickListener with its companion statics),
//! `BlastConsts`, `BlastState`, `BFOreContainer`, `BFPlayerState`,
//! `BFBeltOre`, `BFSceneryController`, `BFTempEntranceTimer`,
//! `BlastFurnaceListeners`, `BlastFurnaceInterfaceListener` and
//! KeldagrimPlugin's `BlastFurnaceDoorDialogue`.
//!
//! Differential corpus: `fixtures/blast-furnace` (oracle/blast-furnace),
//! replayed by `tests/blast_furnace.rs` over these functions with the
//! oracle's declared state. The companion statics are [`Furnace`], held by
//! the caller; every outside call is a [`Host`] method. docs/blast-furnace.md
//! has the scope.
use crate::world::smelting::{BARS, for_ore};
use std::collections::BTreeMap;

pub type Loc = [i32; 3];

/// `BlastConsts`.
pub const ENTRANCE_LOC: Loc = [1940, 4958, 0];
pub const EXIT_LOC: Loc = [2931, 10197, 0];
pub const STAIR_ENTRANCE_ID: i32 = 9084;
pub const STAIR_EXIT_ID: i32 = 9138;
pub const BELT: i32 = 9100;
pub const PEDALS: i32 = 9097;
pub const STOVE: [i32; 3] = [STOVE_COLD, STOVE_WARM, STOVE_HOT];
pub const PUMP: i32 = 9090;
pub const COKE: i32 = 9088;
pub const TEMP_GAUGE: i32 = 9089;
pub const SINK: i32 = 9143;
pub const DISPENSER: [i32; 4] = [9093, 9094, 9095, 9096];
pub const SMITH_REQ: i32 = 60;
pub const ENTRANCE_FEE: i32 = 2500;
pub const FEE_ENTRANCE_DURATION: i32 = 1000;
pub const COAL_LIMIT: i32 = 226;
pub const ORE_LIMIT: i32 = 28;
pub const BAR_LIMIT: i32 = 28;
pub const COKE_LIMIT: i32 = 15;

/// `BlastFurnace.bfArea`: `ZoneBorders(1934, 4955, 1958, 4975)`.
pub const AREA: [i32; 4] = [1934, 4955, 1958, 4975];
/// The timer's name (`PersistTimer(1000, "bf-tempentrance")`).
pub const TIMER: &str = "bf-tempentrance";
/// The save key `savePlayer` writes.
pub const SAVE_KEY: &str = "bf-state";

/// `BFSceneryController`'s scenery ids, tiles and animations.
pub const DEFAULT_BELT: i32 = 9102;
pub const BROKEN_BELT: i32 = 9103;
pub const DEFAULT_COG: i32 = 9104;
pub const BROKEN_COG: i32 = 9105;
pub const DEFAULT_POT_PIPE: i32 = 9116;
pub const BROKEN_POT_PIPE: i32 = 9117;
pub const DEFAULT_PUMP_PIPE: i32 = 9120;
pub const BROKEN_PUMP_PIPE: i32 = 9121;
pub const STOVE_COLD: i32 = 9085;
pub const STOVE_WARM: i32 = 9086;
pub const STOVE_HOT: i32 = 9087;
pub const BELT_ANIM: i32 = 2435;
pub const GEAR_ANIM: i32 = 2436;
pub const BELT1: Loc = [1943, 4967, 0];
pub const BELT2: Loc = [1943, 4966, 0];
pub const BELT3: Loc = [1943, 4965, 0];
pub const POT_PIPE: Loc = [1943, 4961, 0];
pub const PUMP_PIPE: Loc = [1947, 4961, 0];
pub const COG_LEFT: Loc = [1945, 4965, 0];
pub const COG_RIGHT: Loc = [1945, 4967, 0];
pub const BELT_GEAR_LEFT: Loc = [1944, 4965, 0];
pub const BELT_GEAR_RIGHT: Loc = [1944, 4967, 0];
pub const CENTRAL_GEAR: Loc = [1945, 4966, 0];
pub const STOVE_LOC: Loc = [1948, 4963, 0];

/// `BFBeltOre`'s tiles and the deposit animation.
pub const ORE_START: Loc = [1942, 4966, 0];
pub const ORE_END: Loc = [1942, 4963, 0];
pub const ORE_DEPOSIT_ANIM: i32 = 2434;

/// `BlastFurnaceListeners`' tiles and animations.
pub const PUMP_LOC: Loc = [1950, 4961, 0];
pub const PUMP_FACE: Loc = [1949, 4961, 0];
pub const PUMP_DEST: Loc = [1951, 4961, 0];
pub const PEDAL_LOC: Loc = [1947, 4966, 0];
pub const PEDAL_DISMOUNT: Loc = [1947, 4967, 0];
pub const PEDAL_FACE: Loc = [1946, 4966, 0];
pub const PEDAL_DEST: Loc = [1948, 4966, 0];
pub const PUMP_ANIM: i32 = 2432;
pub const PEDAL_ANIM: i32 = 2433;
/// The valid ores (`validOreIds`), in order.
pub const VALID_ORES: [i32; 9] = [440, 436, 438, 453, 447, 449, 442, 444, 451];

/// `BFPlayerState`'s varbits.
pub const DISPENSER_STATE: i32 = 936;
pub const COAL_NEEDED: i32 = 940;
pub const BRONZE_COUNT: i32 = 941;
pub const IRON_COUNT: i32 = 942;
pub const STEEL_COUNT: i32 = 943;
pub const MITHRIL_COUNT: i32 = 944;
pub const ADDY_COUNT: i32 = 945;
pub const RUNITE_COUNT: i32 = 946;
pub const GOLD_COUNT: i32 = 947;
pub const SILVER_COUNT: i32 = 948;

/// The interfaces.
pub const BAR_STOCK: i32 = 28;
pub const TEMP_GAUGE_IFACE: i32 = 30;

/// Item ids.
pub const COAL: i32 = 453;
pub const COPPER: i32 = 436;
pub const TIN: i32 = 438;
pub const IRON_ORE: i32 = 440;
pub const SPADE: i32 = 952;
pub const SPADEFUL_OF_COKE: i32 = 6448;
pub const BUCKET: i32 = 1925;
pub const BUCKET_OF_WATER: i32 = 1929;
pub const HAMMER: i32 = 2347;
pub const COINS: i32 = 995;
pub const RING_OF_CHAROS: i32 = 4202;
pub const RING_OF_CHAROS_A: i32 = 6465;

/// Skill ids.
pub const STRENGTH: i32 = 2;
pub const FIREMAKING: i32 = 11;
pub const CRAFTING: i32 = 12;
pub const SMITHING: i32 = 13;
pub const AGILITY: i32 = 16;

/// `Bar` ordinals the furnace names.
pub const BRONZE: usize = 0;
pub const IRON: usize = 2;
pub const SILVER: usize = 3;
pub const STEEL: usize = 4;
pub const GOLD: usize = 5;
pub const MITHRIL: usize = 6;
pub const ADAMANT: usize = 7;
pub const RUNITE: usize = 8;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException (`!!` on null among them).
    Null,
    /// An ArrayIndexOutOfBounds/IndexOutOfBounds exception.
    Index,
    /// A ClassCastException.
    Cast,
    /// A NumberFormatException (`toInt()` of a saved value).
    NumberFormat,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// `Location.transform(Direction.SOUTH, 1)`.
fn south(at: Loc) -> Loc {
    [at[0], at[1] - 1, at[2]]
}

/// `Bar.forOre(id)` through `BlastFurnace.getBarForOreId(id, coal, level)`.
pub fn bar_for_ore(id: i32, coal: i32, level: i32) -> Option<usize> {
    match id {
        COPPER | TIN => Some(BRONZE),
        IRON_ORE => Some(if coal >= 1 && level >= BARS[STEEL].level {
            STEEL
        } else {
            IRON
        }),
        _ => for_ore(id),
    }
}

/// `BlastFurnace.getNeededCoal(bar)`.
pub fn needed_coal(bar: usize) -> i32 {
    let ores = BARS[bar].ores;
    if ores.len() == 1 {
        return 0;
    }
    let mut coal = ores
        .iter()
        .find(|(id, _)| *id == COAL)
        .map_or(0, |(_, n)| *n);
    if coal > 1 {
        coal /= 2;
    }
    coal
}

/// `BlastFurnace.getNpcForOre(id)`.
pub fn npc_for_ore(id: i32) -> i32 {
    match id {
        440 => 2556,
        436 => 2555,
        438 => 2554,
        453 => 2562,
        447 => 2557,
        449 => 2558,
        442 => 2560,
        444 => 2561,
        451 => 2559,
        _ => -1,
    }
}

/// `BlastFurnace.getEntranceFee(hasCharos, smithLevel)`.
pub fn entrance_fee(charos: bool, smith: i32) -> i32 {
    if smith >= SMITH_REQ {
        0
    } else if charos {
        ENTRANCE_FEE / 2
    } else {
        ENTRANCE_FEE
    }
}

/// `insideBorders(player)`: `bfArea.insideBorder(location)`.
pub fn inside(at: Loc) -> bool {
    at[0] >= AREA[0] && at[1] >= AREA[1] && at[0] <= AREA[2] && at[1] <= AREA[3]
}

/// `BFPlayerState.getVarbitForBar(bar)`: 0 for BLURITE.
pub fn varbit_for_bar(bar: usize) -> i32 {
    match bar {
        BRONZE => BRONZE_COUNT,
        IRON => IRON_COUNT,
        STEEL => STEEL_COUNT,
        MITHRIL => MITHRIL_COUNT,
        ADAMANT => ADDY_COUNT,
        RUNITE => RUNITE_COUNT,
        SILVER => SILVER_COUNT,
        GOLD => GOLD_COUNT,
        _ => 0,
    }
}

/// The order a `HashMap<Int, _>` of a default capacity (16, never resized
/// by the nine ores) iterates: by `(h ^ h >>> 16) & 15`, then insertion.
fn hash_order(keys: &mut [i32]) {
    keys.sort_by_key(|k| {
        let h = *k as u32;
        (h ^ (h >> 16)) & 15
    });
}

/// `BFOreContainer`.
#[derive(Debug, Clone, PartialEq)]
pub struct OreContainer {
    pub coal: i32,
    pub ores: [i32; 56],
    pub bars: [i32; 9],
}

impl Default for OreContainer {
    fn default() -> Self {
        Self {
            coal: 0,
            ores: [-1; 56],
            bars: [0; 9],
        }
    }
}

impl OreContainer {
    /// `addCoal(amount)`: the amount left over.
    pub fn add_coal(&mut self, amount: i32) -> i32 {
        let add = amount.min(COAL_LIMIT - self.coal);
        self.coal += add;
        amount - add
    }
    /// `addOre(id, amount)`: the amount left over.
    pub fn add_ore(&mut self, id: i32, amount: i32) -> Result<i32> {
        if id == COAL {
            return Ok(self.add_coal(amount));
        }
        let mut limit = ORE_LIMIT;
        if bar_for_ore(id, -1, 99) == Some(BRONZE) {
            limit *= 2;
        }
        let mut left = amount;
        let mut max = self.available_space(id, 99)?;
        for i in 0..limit as usize {
            if self.ores[i] == -1 {
                self.ores[i] = id;
                left -= 1;
                if left == 0 {
                    break;
                }
                max -= 1;
                if max == 0 {
                    break;
                }
            }
        }
        Ok(left)
    }
    /// `getOreAmount(id)`.
    pub fn ore_amount(&self, id: i32) -> i32 {
        if id == COAL {
            return self.coal;
        }
        self.ores[..ORE_LIMIT as usize]
            .iter()
            .filter(|o| **o == id)
            .count() as i32
    }
    /// `indexOfOre(id)`.
    pub fn index_of(&self, id: i32) -> i32 {
        self.ores
            .iter()
            .position(|o| *o == id)
            .map_or(-1, |i| i as i32)
    }
    /// `getOreAmounts()`, by ore id.
    pub fn ore_amounts(&self) -> BTreeMap<i32, i32> {
        let mut map = BTreeMap::new();
        for ore in self.ores {
            if ore == -1 {
                break;
            }
            *map.entry(ore).or_insert(0) += 1;
        }
        map
    }
    /// `convertToBars(level)`: the experience.
    pub fn convert_to_bars(&mut self, level: i32) -> f64 {
        let mut fresh = [-1; 56];
        let mut index = 0;
        let mut xp = 0.0;
        for i in 0..ORE_LIMIT as usize {
            let Some(bar) = bar_for_ore(self.ores[i], self.coal, level) else {
                self.ores[i] = -1;
                continue;
            };
            if self.bars[bar] >= BAR_LIMIT {
                fresh[index] = self.ores[i];
                index += 1;
                continue;
            }
            let needed = needed_coal(bar);
            if bar == BRONZE {
                let complement = match self.ores[i] {
                    COPPER => self.index_of(TIN),
                    TIN => self.index_of(COPPER),
                    _ => -1,
                };
                if complement == -1 {
                    fresh[index] = self.ores[i];
                    index += 1;
                    continue;
                }
                self.ores[complement as usize] = -1;
            }
            if self.coal >= needed {
                self.coal -= needed;
                self.ores[i] = -1;
                self.bars[bar] += 1;
                xp += BARS[bar].experience;
            } else {
                fresh[index] = self.ores[i];
                index += 1;
            }
        }
        self.ores = fresh;
        xp
    }
    /// `getTotalBarAmount()`.
    pub fn total_bars(&self) -> i32 {
        self.bars.iter().sum()
    }
    /// `takeBars(bar, amount)`: the product and amount, or null.
    pub fn take_bars(&mut self, bar: usize, amount: i32) -> Option<(i32, i32)> {
        let amount = amount.min(self.bars[bar]);
        if amount == 0 {
            return None;
        }
        self.bars[bar] -= amount;
        Some((BARS[bar].product, amount))
    }
    /// `getAvailableSpace(ore, level)`.
    pub fn available_space(&self, ore: i32, level: i32) -> Result<i32> {
        if ore == COAL {
            return Ok(COAL_LIMIT - self.coal);
        }
        let mut free = 0;
        let bar = bar_for_ore(ore, self.coal, level).ok_or(Error::Null)?;
        let mut current = 0;
        for i in 0..ORE_LIMIT as usize {
            if self.ores[i] == -1 {
                let limit = if bar == BRONZE {
                    ORE_LIMIT * 2
                } else {
                    ORE_LIMIT
                };
                free = limit - i as i32;
                break;
            } else if self.ores[i] == ore {
                current += 1;
            }
        }
        free = (ORE_LIMIT - current).min(free);
        Ok((free - self.bars[bar]).max(0))
    }
    /// `hasAnyOre()`.
    pub fn has_any_ore(&self) -> bool {
        self.ores[0] != -1
    }
    /// `toJson()`: every value a string.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "ores": self.ores.iter().map(|o| o.to_string()).collect::<Vec<_>>(),
            "bars": self.bars.iter().map(|o| o.to_string()).collect::<Vec<_>>(),
            "coal": self.coal.to_string(),
        })
    }
    /// `fromJson(root)`: the first 28 ores, the nine bars and the coal
    /// (`toIntOrNull() ?: default`); a missing array leaves the rest empty.
    pub fn from_json(root: &serde_json::Value) -> Result<Self> {
        let mut out = Self::default();
        let (Some(ores), Some(bars)) = (
            root.get("ores").and_then(|v| v.as_array()),
            root.get("bars").and_then(|v| v.as_array()),
        ) else {
            return Ok(out);
        };
        let int = |v: &serde_json::Value| json_string(v).parse::<i32>().ok();
        for i in 0..ORE_LIMIT as usize {
            out.ores[i] = int(ores.get(i).ok_or(Error::Index)?).unwrap_or(-1);
        }
        for i in 0..9 {
            out.bars[i] = int(bars.get(i).ok_or(Error::Index)?).unwrap_or(0);
        }
        out.coal = root
            .get("coal")
            .and_then(|v| json_string(v).parse::<i32>().ok())
            .unwrap_or(0);
        Ok(out)
    }
}

/// `Object.toString()` of a json-simple value (`null` for null).
fn json_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => "null".into(),
        other => other.to_string(),
    }
}

/// `BlastState`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlastState {
    pub disable_breaking: bool,
    pub force_breaking: bool,
    pub pot_pipe_broken: bool,
    pub pump_pipe_broken: bool,
    pub belt_broken: bool,
    pub cog_broken: bool,
    pub ticks_elapsed: i32,
    pub stove_temp: i32,
    pub furnace_temp: i32,
    pub coke_in_stove: i32,
}

/// `RandomFunction`'s draws.
pub trait Random {
    /// `RandomFunction.random(bound)`.
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `RandomFunction.nextBool()`.
    fn next_bool(&mut self) -> Result<bool>;
}

/// `NPCs.BLAST_FURNACE_FOREMAN_2553`: `BlastFurnaceForemanNPC.getIds()`.
pub const FOREMAN: i32 = 2553;

/// `BlastFurnaceForemanNPC.MESSAGES`.
pub const FOREMAN_MESSAGES: [&str; 8] = [
    "Somebody fix the conveyor belt!",
    "Somebody work the conveyor belt!",
    "Somebody fix that pipe!",
    "Somebody operate the pump!",
    "Somebody refuel the stove!",
    "Keep the temperature controlled.",
    "Work faster!",
    "That's, it keep it going.",
];

/// The calls `BlastFurnaceForemanNPC` (content/region/misc/keldagrim/dialogue)
/// makes.
pub trait ForemanHost: Random {
    type N;
    /// `super.handleTickActions()` (NPC's).
    fn npc_base_tick(&mut self, npc: &Self::N) -> Result<()>;
    /// `MESSAGES.random()`: an index into [`FOREMAN_MESSAGES`], drawn from
    /// Kotlin's `Random.Default` (not RandomFunction's generator).
    fn foreman_message(&mut self) -> Result<usize>;
    /// ContentAPI `sendChat(entity, message, delay)`.
    fn send_chat(&mut self, npc: &Self::N, message: &str, delay: i32) -> Result<()>;
}

/// `BlastFurnaceForemanNPC.handleTickActions()`: the NPC's own, then one
/// tick in 20 (`RandomFunction.random(20) < 1`) a random message.
pub fn foreman_tick<H: ForemanHost + ?Sized>(h: &mut H, npc: &H::N) -> Result<()> {
    h.npc_base_tick(npc)?;
    if h.random(20)? < 1 {
        let index = h.foreman_message()?;
        let message = FOREMAN_MESSAGES.get(index).ok_or(Error::Index)?;
        h.send_chat(npc, message, -1)?;
    }
    Ok(())
}

/// `RandomFunction.roll(chance)`.
pub fn roll<R: Random + ?Sized>(r: &mut R, chance: i32) -> Result<bool> {
    if chance <= 1 {
        return Ok(true);
    }
    Ok(r.random(chance)? == 1)
}

impl BlastState {
    /// `tick(pumping, pedaling)`.
    pub fn tick<R: Random + ?Sized>(
        &mut self,
        r: &mut R,
        pumping: bool,
        pedaling: bool,
    ) -> Result<()> {
        self.ticks_elapsed += 1;
        self.stove_temp = if self.coke_in_stove > 0 {
            (self.stove_temp + 1).min(100)
        } else {
            (self.stove_temp - 1).max(0)
        };
        if pumping
            && !self.pump_pipe_broken
            && !self.pot_pipe_broken
            && !self.belt_broken
            && !self.cog_broken
        {
            match self.stove_temp {
                1..=32 => self.furnace_temp += 1,
                33..=66 => self.furnace_temp += 2,
                67..=100 => self.furnace_temp += 3,
                _ => {}
            }
        } else {
            self.furnace_temp -= 1;
        }
        self.furnace_temp = self.furnace_temp.clamp(0, 100);
        if self.ticks_elapsed % 10 == 0 {
            self.coke_in_stove = (self.coke_in_stove - 1).max(0);
        }
        if self.disable_breaking {
            return Ok(());
        }
        if pumping
            && (!self.pot_pipe_broken || !self.pump_pipe_broken)
            && (roll(r, 50)? || self.force_breaking)
        {
            if r.next_bool()? {
                self.pot_pipe_broken = true;
            } else {
                self.pump_pipe_broken = true;
            }
        }
        if pedaling && (!self.belt_broken || !self.cog_broken) {
            if roll(r, 50)? || self.force_breaking {
                self.belt_broken = true;
            } else if roll(r, 50)? || self.force_breaking {
                self.cog_broken = true;
            }
        }
        Ok(())
    }
    /// `addCoke(amount)`.
    pub fn add_coke(&mut self, amount: i32) {
        self.coke_in_stove += amount.min(COKE_LIMIT - self.coke_in_stove);
    }
}

/// `BFBeltOre`: its NPC is the host's `N`.
#[derive(Debug, Clone, PartialEq)]
pub struct BeltOre<N> {
    pub id: i32,
    pub amount: i32,
    pub location: Loc,
    pub npc: Option<N>,
}

/// `BFPlayerState` (its player is the key it is held under).
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerState<N> {
    pub container: OreContainer,
    pub belt: Vec<BeltOre<N>>,
    pub bars_need_cooled: bool,
}

impl<N> Default for PlayerState<N> {
    fn default() -> Self {
        Self {
            container: OreContainer::default(),
            belt: Vec::new(),
            bars_need_cooled: false,
        }
    }
}

/// `BlastFurnace`'s companion statics: `playersInArea`, `playerStates` (by
/// `details.uid`), `state`, `pedaler` and `pumper`.
#[derive(Debug, Clone)]
pub struct Furnace<P, N> {
    pub players: Vec<P>,
    pub states: BTreeMap<i32, PlayerState<N>>,
    pub state: BlastState,
    pub pedaler: Option<P>,
    pub pumper: Option<P>,
}

impl<P, N> Default for Furnace<P, N> {
    fn default() -> Self {
        Self {
            players: Vec::new(),
            states: BTreeMap::new(),
            state: BlastState::default(),
            pedaler: None,
            pumper: None,
        }
    }
}

/// A dialogue the listeners open (`openDialogue(player, file)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialogue {
    /// KeldagrimPlugin's `BlastFurnaceDoorDialogue(fee)`.
    Door(i32),
    /// The belt's "put-ore-on" DialogueFile.
    Belt,
}

/// The individual pulses the listeners submit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PulseKind {
    /// The pump's operate pulse (`Pulse()`, never done).
    Pump,
    /// The pedals' pulse.
    Pedal,
    /// The stove's refuel pulse.
    Refuel,
    /// The sink's `Pulse(1)` (the pulse manager's `run`).
    Sink,
    /// The temperature gauge's animation pulse.
    Gauge,
}

/// Every call the furnace makes outside itself.
pub trait Host: Random {
    /// A player.
    type P: Clone + PartialEq + std::fmt::Debug;
    /// An NPC (a belt ore's).
    type N: Clone + PartialEq + std::fmt::Debug;
    /// `player.details.uid`.
    fn uid(&mut self, p: &Self::P) -> Result<i32>;
    /// `player.location`.
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    /// `getVarbit(player, id)`, `setVarbit(player, id, value, save)`.
    fn varbit(&mut self, p: &Self::P, id: i32) -> Result<i32>;
    fn set_varbit(&mut self, p: &Self::P, id: i32, value: i32, save: bool) -> Result<()>;
    /// `getStatLevel` (static) and `getDynLevel` (dynamic).
    fn static_level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    fn level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    /// `rewardXP(player, skill, amount)`.
    fn reward_xp(&mut self, p: &Self::P, skill: i32, amount: f64) -> Result<()>;
    /// `freeSlots(player)`.
    fn free_slots(&mut self, p: &Self::P) -> Result<i32>;
    /// `player.inventory.toArray()`: each slot's id and amount.
    fn inventory(&mut self, p: &Self::P) -> Result<Vec<Option<(i32, i32)>>>;
    /// `inInventory(player, id, amount)`, `inEquipment(player, id)`.
    fn in_inventory(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    fn in_equipment(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    /// `removeItem(player, Item(id, amount))` from the inventory.
    fn remove_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `addItem(player, id, amount)`.
    fn add_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `addItemOrDrop(player, id)`.
    fn add_item_or_drop(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `sendMessage(player, text)`, `sendDialogue(player, text)`.
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    fn send_dialogue(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `teleport(entity, location)`.
    fn teleport(&mut self, p: &Self::P, to: Loc) -> Result<()>;
    /// `animate(player, id)`, `resetAnimator`, `face(player, location)`.
    fn animate(&mut self, p: &Self::P, anim: i32) -> Result<()>;
    fn reset_animator(&mut self, p: &Self::P) -> Result<()>;
    fn face(&mut self, p: &Self::P, at: Loc) -> Result<()>;
    /// `lock(player, ticks)`, `lockInteractions(player, ticks)`.
    fn lock(&mut self, p: &Self::P, ticks: i32) -> Result<()>;
    fn lock_interactions(&mut self, p: &Self::P, ticks: i32) -> Result<()>;
    /// `player.pulseManager.clear()`.
    fn clear_pulses(&mut self, p: &Self::P) -> Result<()>;
    /// `impact(player, amount)` and `skills.maximumLifepoints`.
    fn impact(&mut self, p: &Self::P, amount: i32) -> Result<()>;
    fn max_lifepoints(&mut self, p: &Self::P) -> Result<i32>;
    /// `settings.runEnergy` and its setter.
    fn run_energy(&mut self, p: &Self::P) -> Result<f64>;
    fn set_run_energy(&mut self, p: &Self::P, energy: f64) -> Result<()>;
    /// `getWorldTicks()`.
    fn world_ticks(&mut self) -> Result<i32>;
    /// `openInterface(player, id)`, `animateInterface(player, iface, child, anim)`.
    fn open_interface(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn animate_interface(&mut self, p: &Self::P, iface: i32, child: i32, anim: i32) -> Result<()>;
    /// `openDialogue(player, file)`.
    fn open_dialogue(&mut self, p: &Self::P, dialogue: Dialogue) -> Result<()>;
    /// `submitIndividualPulse(player, pulse)` (`pulseManager.run(pulse)`
    /// for the sink).
    fn submit_pulse(&mut self, p: &Self::P, pulse: PulseKind) -> Result<()>;
    /// `forceMove(player, player.location, to, 0, 30) { callback }`: the
    /// callback is [`force_move_arrived`], run by the host on arrival.
    fn force_move(&mut self, p: &Self::P, to: Loc, then: PulseKind) -> Result<()>;
    /// `hasTimerActive<BFTempEntranceTimer>`, `registerTimer`.
    fn timer_active(&mut self, p: &Self::P) -> Result<bool>;
    fn register_timer(&mut self, p: &Self::P) -> Result<()>;
    /// `getScenery(location)!!.id` (null: no scenery there).
    fn scenery_id(&mut self, at: Loc) -> Result<Option<i32>>;
    /// `replaceScenery(scenery, id, -1)`, `animateScenery(scenery, anim)`.
    fn replace_scenery(&mut self, at: Loc, id: i32) -> Result<()>;
    fn animate_scenery(&mut self, at: Loc, anim: i32) -> Result<()>;
    /// `removeScenery(PUMP_SCENERY / PEDAL_SCENERY)` and `addScenery(..)`:
    /// the listener's cached scenery at that tile.
    fn remove_scenery(&mut self, at: Loc) -> Result<()>;
    fn add_scenery(&mut self, at: Loc) -> Result<()>;
    /// `NPC.create(id, location)`, `isWalks = false`, `init()`.
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<Self::N>;
    /// `npc.clear()`, `teleport(npc, location)`.
    fn npc_clear(&mut self, n: &Self::N) -> Result<()>;
    fn npc_teleport(&mut self, n: &Self::N, to: Loc) -> Result<()>;
    /// `queueScript(npc, 1, STRONG) { animate(npc, ORE_DEPOSIT_ANIM) }`.
    fn npc_queue_deposit(&mut self, n: &Self::N) -> Result<()>;
}

type F<H> = Furnace<<H as Host>::P, <H as Host>::N>;

/// `getPlayerState(p)`: created on first use.
pub fn player_state<'a, H: Host>(
    h: &mut H,
    f: &'a mut F<H>,
    p: &H::P,
) -> Result<&'a mut PlayerState<H::N>> {
    let uid = h.uid(p)?;
    Ok(f.states.entry(uid).or_default())
}

/// `BFBeltOre.createNpc()`.
fn create_npc<H: Host>(h: &mut H, ore: &mut BeltOre<H::N>) -> Result<()> {
    if ore.npc.is_some() {
        return Ok(());
    }
    ore.npc = Some(h.npc_create(npc_for_ore(ore.id), ore.location)?);
    Ok(())
}

/// `BFBeltOre.tick()`: true when the ore reached the furnace.
fn belt_tick<H: Host>(
    h: &mut H,
    container: &mut OreContainer,
    ore: &mut BeltOre<H::N>,
) -> Result<bool> {
    if ore.location == ORE_END
        && let Some(n) = ore.npc.clone()
    {
        container.add_ore(ore.id, ore.amount)?;
        h.npc_clear(&n)?;
        ore.npc = None;
        return Ok(true);
    }
    if let Some(n) = ore.npc.clone() {
        ore.location = south(ore.location);
        h.npc_teleport(&n, ore.location)?;
        if ore.location == ORE_END {
            h.npc_queue_deposit(&n)?;
        }
    }
    Ok(false)
}

/// `BFPlayerState.updateOres()`.
fn update_ores<H: Host>(h: &mut H, state: &mut PlayerState<H::N>) -> Result<()> {
    let mut done = Vec::new();
    for (i, ore) in state.belt.iter_mut().enumerate() {
        if belt_tick(h, &mut state.container, ore)? {
            done.push(i);
        }
    }
    for i in done.into_iter().rev() {
        state.belt.remove(i);
    }
    Ok(())
}

/// `areaEnter(entity)` of a player.
pub fn area_enter<H: Host>(h: &mut H, f: &mut F<H>, p: &H::P) -> Result<()> {
    f.players.push(p.clone());
    let state = player_state(h, f, p)?;
    for ore in &mut state.belt {
        create_npc(h, ore)?;
    }
    Ok(())
}

/// `areaLeave(entity, logout)` of a player.
pub fn area_leave<H: Host>(h: &mut H, f: &mut F<H>, p: &H::P) -> Result<()> {
    if let Some(i) = f.players.iter().position(|q| q == p) {
        f.players.remove(i);
    }
    let state = player_state(h, f, p)?;
    for ore in &mut state.belt {
        if let Some(n) = ore.npc.take() {
            h.npc_clear(&n)?;
        }
    }
    Ok(())
}

/// `savePlayer(player, save)`: the state's JSON, if it has one.
pub fn save_player<H: Host>(h: &mut H, f: &F<H>, p: &H::P) -> Result<Option<serde_json::Value>> {
    let uid = h.uid(p)?;
    Ok(f.states.get(&uid).map(state_json))
}

/// `BFPlayerState.toJson()`.
pub fn state_json<N>(state: &PlayerState<N>) -> serde_json::Value {
    let mut save = serde_json::Map::new();
    save.insert("bf-ore-cont".into(), state.container.to_json());
    if !state.belt.is_empty() {
        save.insert(
            "bf-belt-ores".into(),
            state
                .belt
                .iter()
                .map(|o| {
                    serde_json::json!({
                        "id": o.id.to_string(),
                        "amount": o.amount.to_string(),
                        "location": format!("[{}, {}, {}]", o.location[0], o.location[1], o.location[2]),
                    })
                })
                .collect(),
        );
    }
    save.insert("barsHot".into(), state.bars_need_cooled.into());
    serde_json::Value::Object(save)
}

/// `Location.fromString(text)`: `removeSurrounding("[", "]")`, split on
/// commas, each trimmed `toInt()`; fewer than three parts is an
/// IndexOutOfBoundsException.
fn location_from(text: &str) -> Result<Loc> {
    let inner = if text.len() >= 2 && text.starts_with('[') && text.ends_with(']') {
        &text[1..text.len() - 1]
    } else {
        text
    };
    let parts = inner
        .split(',')
        .map(|s| java_int(s.trim()))
        .collect::<Result<Vec<_>>>()?;
    match parts.as_slice() {
        [x, y, z, ..] => Ok([*x, *y, *z]),
        _ => Err(Error::Index),
    }
}

/// Kotlin's `String.toInt()`.
fn java_int(s: &str) -> Result<i32> {
    s.parse::<i32>().map_err(|_| Error::NumberFormat)
}

/// `parsePlayer(player, data)`: the state dropped, then read from
/// `bf-state` if the save has one.
pub fn parse_player<H: Host>(
    h: &mut H,
    f: &mut F<H>,
    p: &H::P,
    data: &serde_json::Value,
) -> Result<()> {
    let uid = h.uid(p)?;
    parse_states(&mut f.states, uid, data)
}

/// [`parse_player`] over the companion's `playerStates` and the player's
/// uid.
pub fn parse_states<N>(
    states: &mut BTreeMap<i32, PlayerState<N>>,
    uid: i32,
    data: &serde_json::Value,
) -> Result<()> {
    states.remove(&uid);
    let Some(root) = data.get(SAVE_KEY) else {
        return Ok(());
    };
    let root = root.as_object().ok_or(Error::Cast)?;
    let state = states.entry(uid).or_default();
    state.belt.clear();
    if let Some(cont) = root.get("bf-ore-cont") {
        if !cont.is_object() {
            return Err(Error::Cast);
        }
        state.container = OreContainer::from_json(cont)?;
    }
    if let Some(belt) = root.get("bf-belt-ores") {
        let belt = belt.as_array().ok_or(Error::Cast)?;
        for ore in belt {
            let ore = ore.as_object().ok_or(Error::Cast)?;
            let field = |k: &str| ore.get(k).map_or("null".to_string(), json_string);
            let id = java_int(&field("id"))?;
            let amount = java_int(&field("amount"))?;
            let location = location_from(&field("location"))?;
            state.belt.push(BeltOre {
                id,
                amount,
                location,
                npc: None,
            });
        }
    }
    if let Some(hot) = root.get("barsHot") {
        state.bars_need_cooled = hot.as_bool().ok_or(Error::Cast)?;
    }
    Ok(())
}

/// `BFPlayerState.processOresIntoBars()`.
pub fn process_ores<H: Host>(h: &mut H, f: &mut F<H>, p: &H::P) -> Result<bool> {
    let cooled = player_state(h, f, p)?.bars_need_cooled;
    if cooled && h.varbit(p, DISPENSER_STATE)? == 1 {
        h.set_varbit(p, DISPENSER_STATE, 2, true)?;
        return Ok(false);
    }
    if h.varbit(p, DISPENSER_STATE)? != 0 || !player_state(h, f, p)?.container.has_any_ore() {
        return Ok(false);
    }
    let level = h.static_level(p, SMITHING)?;
    let xp = player_state(h, f, p)?.container.convert_to_bars(level);
    if xp > 0.0 {
        h.reward_xp(p, SMITHING, xp)?;
        h.set_varbit(p, DISPENSER_STATE, 1, true)?;
        player_state(h, f, p)?.bars_need_cooled = true;
        return Ok(true);
    }
    Ok(false)
}

/// `BFPlayerState.coolBars()`.
pub fn cool_bars<H: Host>(h: &mut H, f: &mut F<H>, p: &H::P) -> Result<()> {
    player_state(h, f, p)?.bars_need_cooled = false;
    h.set_varbit(p, DISPENSER_STATE, 3, true)
}

/// `BFPlayerState.checkBars()`.
pub fn check_bars<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    if h.varbit(p, DISPENSER_STATE)? == 3 {
        h.set_varbit(p, DISPENSER_STATE, 0, true)?;
    }
    Ok(())
}

/// `BFPlayerState.claimBars(bar, amount)`.
pub fn claim_bars<H: Host>(
    h: &mut H,
    f: &mut F<H>,
    p: &H::P,
    bar: usize,
    amount: i32,
) -> Result<bool> {
    if player_state(h, f, p)?.bars_need_cooled {
        return Ok(false);
    }
    let max = amount.min(h.free_slots(p)?);
    if max == 0 {
        return Ok(false);
    }
    let Some((id, n)) = player_state(h, f, p)?.container.take_bars(bar, max) else {
        return Ok(false);
    };
    h.add_item(p, id, n)?;
    set_bar_claim_varbits(h, f, p)?;
    Ok(true)
}

/// `BFPlayerState.setBarClaimVarbits()`.
pub fn set_bar_claim_varbits<H: Host>(h: &mut H, f: &mut F<H>, p: &H::P) -> Result<()> {
    let container = player_state(h, f, p)?.container.clone();
    for (bar, amount) in container.bars.iter().enumerate() {
        let varbit = varbit_for_bar(bar);
        if varbit == 0 {
            continue;
        }
        if h.varbit(p, varbit)? == *amount {
            continue;
        }
        h.set_varbit(p, varbit, *amount, true)?;
    }
    let level = h.static_level(p, SMITHING)?;
    let mut needed = 0;
    for (id, amount) in container.ore_amounts() {
        let bar = bar_for_ore(id, container.coal, level).ok_or(Error::Null)?;
        needed += needed_coal(bar) * amount;
    }
    h.set_varbit(p, COAL_NEEDED, (needed - container.coal).max(0), false)
}

/// `BlastFurnace.placeAllOre(p, id, accountForSkill)`.
pub fn place_all_ore<H: Host>(
    h: &mut H,
    f: &mut F<H>,
    p: &H::P,
    id: i32,
    account_for_skill: bool,
) -> Result<()> {
    let level = if account_for_skill {
        h.static_level(p, SMITHING)?
    } else {
        99
    };
    let mut counts: Vec<(i32, i32)> = Vec::new();
    for (item, amount) in h.inventory(p)?.into_iter().flatten() {
        if npc_for_ore(item) == -1 {
            continue;
        }
        if id != -1 && item != id {
            continue;
        }
        let coal = player_state(h, f, p)?.container.coal;
        let bar = bar_for_ore(item, coal, level).ok_or(Error::Null)?;
        if BARS[bar].level > level {
            continue;
        }
        match counts.iter_mut().find(|(k, _)| *k == item) {
            Some((_, n)) => *n += amount,
            None => counts.push((item, amount)),
        }
    }
    let mut keys: Vec<i32> = counts.iter().map(|(k, _)| *k).collect();
    hash_order(&mut keys);
    for ore in keys {
        let amount = counts
            .iter()
            .find(|(k, _)| *k == ore)
            .map_or(0, |(_, n)| *n);
        let state = player_state(h, f, p)?;
        let mut max = state.container.available_space(ore, level)?;
        let on_belt = |state: &PlayerState<H::N>, id: i32| {
            state
                .belt
                .iter()
                .filter(|o| o.id == id)
                .map(|o| o.amount)
                .sum::<i32>()
        };
        if ore == COPPER || ore == TIN {
            max += ORE_LIMIT - on_belt(state, ore);
        }
        if ore == COAL {
            max -= on_belt(state, COAL);
        } else {
            max -= state
                .belt
                .iter()
                .filter(|o| o.id != COAL)
                .map(|o| o.amount)
                .sum::<i32>();
        }
        let max = max.min(amount).max(0);
        if max == 0 {
            continue;
        }
        if h.remove_item(p, ore, max)? {
            add_ore_to_belt(h, f, p, ore, max)?;
        }
    }
    Ok(())
}

/// `BlastFurnace.addOreToBelt(p, id, amount)`.
pub fn add_ore_to_belt<H: Host>(
    h: &mut H,
    f: &mut F<H>,
    p: &H::P,
    id: i32,
    amount: i32,
) -> Result<()> {
    let mut ore = BeltOre {
        id,
        amount,
        location: ORE_START,
        npc: None,
    };
    create_npc(h, &mut ore)?;
    player_state(h, f, p)?.belt.push(ore);
    Ok(())
}

/// `BlastFurnace.enter(player, feePaid)`.
pub fn enter<H: Host>(h: &mut H, p: &H::P, fee_paid: bool) -> Result<()> {
    if fee_paid && !h.timer_active(p)? {
        h.register_timer(p)?;
    }
    h.teleport(p, ENTRANCE_LOC)
}

/// `BFTempEntranceTimer.run(entity)` of a player: false (the timer ends).
pub fn timer_run<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    if inside(h.location(p)?) {
        h.teleport(p, EXIT_LOC)?;
        h.clear_pulses(p)?;
        h.reset_animator(p)?;
    }
    Ok(false)
}

/// `BlastFurnace.tick()`.
pub fn tick<H: Host>(h: &mut H, f: &mut F<H>) -> Result<()> {
    if f.state.belt_broken || f.state.cog_broken {
        f.pedaler = None;
    }
    if f.state.pot_pipe_broken || f.state.pump_pipe_broken {
        f.pumper = None;
    }
    let (pumping, pedaling) = (f.pumper.is_some(), f.pedaler.is_some());
    f.state.tick(h, pumping, pedaling)?;
    if !f.players.is_empty() {
        update_visuals(h, f)?;
        if h.world_ticks()? % 2 == 0 {
            update_pedaler(h, f)?;
            update_pumper(h, f)?;
        }
        process_bars(h, f)?;
    }
    f.pumper = None;
    f.pedaler = None;
    Ok(())
}

fn update_pumper<H: Host>(h: &mut H, f: &mut F<H>) -> Result<()> {
    let Some(pumper) = f.pumper.clone() else {
        return Ok(());
    };
    if f.state.stove_temp == 0 {
        return Ok(());
    }
    if f.state.furnace_temp == 100 && roll(h, 5)? {
        let max = h.max_lifepoints(&pumper)?;
        h.impact(&pumper, (0.2 * f64::from(max)) as i32)?;
        h.message(&pumper, "A blast of hot air cooks you a bit.")?;
        h.clear_pulses(&pumper)?;
        return Ok(());
    }
    h.reward_xp(&pumper, STRENGTH, 4.0)
}

fn update_pedaler<H: Host>(h: &mut H, f: &mut F<H>) -> Result<()> {
    let Some(pedaler) = f.pedaler.clone() else {
        return Ok(());
    };
    let mut pedaled = false;
    let uids: Vec<i32> = f.states.keys().copied().collect();
    for uid in uids {
        let Some(state) = f.states.get_mut(&uid) else {
            continue;
        };
        if state.belt.is_empty() {
            continue;
        }
        update_ores(h, state)?;
        pedaled = true;
    }
    if pedaled {
        h.reward_xp(&pedaler, AGILITY, 2.0)?;
        let energy = h.run_energy(&pedaler)?;
        h.set_run_energy(&pedaler, energy - 2.0)?;
    }
    Ok(())
}

fn update_visuals<H: Host>(h: &mut H, f: &F<H>) -> Result<()> {
    update_stove(h, f.state.stove_temp)?;
    update_breakable(h, &f.state)?;
    update_animations(
        h,
        f.pedaler.is_some(),
        f.state.belt_broken,
        f.state.cog_broken,
    )
}

fn scenery<H: Host>(h: &mut H, at: Loc) -> Result<i32> {
    h.scenery_id(at)?.ok_or(Error::Null)
}

/// `BFSceneryController.updateBreakable(..)`.
pub fn update_breakable<H: Host>(h: &mut H, s: &BlastState) -> Result<()> {
    let belt = scenery(h, BELT_GEAR_RIGHT)?;
    let gear = scenery(h, COG_RIGHT)?;
    let pot = scenery(h, POT_PIPE)?;
    let pump = scenery(h, PUMP_PIPE)?;
    for (broken, id, at, broken_id, default_id) in [
        (
            s.pot_pipe_broken,
            pot,
            POT_PIPE,
            BROKEN_POT_PIPE,
            DEFAULT_POT_PIPE,
        ),
        (
            s.pump_pipe_broken,
            pump,
            PUMP_PIPE,
            BROKEN_PUMP_PIPE,
            DEFAULT_PUMP_PIPE,
        ),
        (
            s.belt_broken,
            belt,
            BELT_GEAR_RIGHT,
            BROKEN_BELT,
            DEFAULT_BELT,
        ),
        (s.cog_broken, gear, COG_RIGHT, BROKEN_COG, DEFAULT_COG),
    ] {
        if broken && id != broken_id {
            h.replace_scenery(at, broken_id)?;
        } else if !broken && id == broken_id {
            h.replace_scenery(at, default_id)?;
        }
    }
    Ok(())
}

/// `BFSceneryController.updateAnimations(pedaling, beltBroken, cogBroken)`.
pub fn update_animations<H: Host>(h: &mut H, pedaling: bool, belt: bool, cog: bool) -> Result<()> {
    let tiles = [
        BELT1,
        BELT2,
        BELT3,
        BELT_GEAR_LEFT,
        BELT_GEAR_RIGHT,
        COG_LEFT,
        COG_RIGHT,
        CENTRAL_GEAR,
    ];
    for at in tiles {
        scenery(h, at)?;
    }
    let running = pedaling && !belt && !cog;
    let belt_anim = if running { BELT_ANIM } else { -1 };
    let gear_anim = if running { GEAR_ANIM } else { -1 };
    for (i, at) in tiles.into_iter().enumerate() {
        h.animate_scenery(at, if i < 3 { belt_anim } else { gear_anim })?;
    }
    Ok(())
}

/// `BFSceneryController.updateStove(temp)`.
pub fn update_stove<H: Host>(h: &mut H, temp: i32) -> Result<()> {
    let id = scenery(h, STOVE_LOC)?;
    if temp >= 67 && id != STOVE_HOT {
        h.replace_scenery(STOVE_LOC, STOVE_HOT)
    } else if (34..=66).contains(&temp) && id != STOVE_WARM {
        h.replace_scenery(STOVE_LOC, STOVE_WARM)
    } else if (0..=33).contains(&temp) && id != STOVE_COLD {
        h.replace_scenery(STOVE_LOC, STOVE_COLD)
    } else {
        Ok(())
    }
}

/// `BFSceneryController.resetAllScenery()`.
pub fn reset_all_scenery<H: Host>(h: &mut H) -> Result<()> {
    for at in [BELT_GEAR_RIGHT, COG_RIGHT, POT_PIPE, PUMP_PIPE, STOVE_LOC] {
        scenery(h, at)?;
    }
    h.replace_scenery(COG_RIGHT, DEFAULT_COG)?;
    h.replace_scenery(BELT_GEAR_RIGHT, DEFAULT_BELT)?;
    h.replace_scenery(PUMP_PIPE, DEFAULT_PUMP_PIPE)?;
    h.replace_scenery(POT_PIPE, DEFAULT_POT_PIPE)?;
    h.replace_scenery(STOVE_LOC, STOVE_COLD)
}

fn process_bars<H: Host>(h: &mut H, f: &mut F<H>) -> Result<()> {
    if !(51..=66).contains(&f.state.furnace_temp) {
        return Ok(());
    }
    let mut total = 0;
    for p in f.players.clone() {
        if process_ores(h, f, &p)? {
            total += 1;
        }
    }
    if total == 0 {
        return Ok(());
    }
    for p in f.players.clone() {
        h.reward_xp(&p, SMITHING, f64::from(total))?;
    }
    Ok(())
}

/// The listeners' handlers (`BlastFurnaceListeners.defineListeners`), by
/// the scenery or item and option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Option_ {
    ClimbDown,
    ClimbUp,
    Pump,
    Pedal,
    Collect,
    Empty,
    Refuel,
    PutOreOn,
    Read,
    Dispenser,
    /// A broken part's "repair": the BFSceneryController id.
    Repair(i32),
    FillBucket,
}

/// A registration `defineListeners`/`defineInterfaceListeners` makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Registration {
    /// `on(id, type, option)`: scenery (true) or item, its handler.
    On(i32, bool, &'static str, Option_),
    /// `onUseWith(SCENERY, used, with)`.
    UseWith(i32, i32),
    /// `setDest(SCENERY, id)`: the destination.
    Dest(i32, Loc),
    /// `onOpen`, `onClose`, `on` of a component.
    IfaceOpen(i32),
    IfaceClose(i32),
    IfaceOn(i32),
}

/// Every registration, in the original's order.
pub fn registrations() -> Vec<Registration> {
    use Registration::*;
    let mut out = vec![
        On(STAIR_ENTRANCE_ID, true, "climb-down", Option_::ClimbDown),
        On(STAIR_EXIT_ID, true, "climb-up", Option_::ClimbUp),
        On(PUMP, true, "operate", Option_::Pump),
        Dest(PUMP, PUMP_DEST),
        On(PEDALS, true, "pedal", Option_::Pedal),
        Dest(PEDALS, PEDAL_DEST),
        On(COKE, true, "collect", Option_::Collect),
        On(SPADEFUL_OF_COKE, false, "empty", Option_::Empty),
    ];
    for id in STOVE {
        out.push(On(id, true, "refuel", Option_::Refuel));
    }
    out.push(On(BELT, true, "put-ore-on", Option_::PutOreOn));
    for ore in VALID_ORES {
        out.push(UseWith(ore, BELT));
    }
    out.push(On(TEMP_GAUGE, true, "read", Option_::Read));
    for option in ["search", "take"] {
        for id in DISPENSER {
            out.push(On(id, true, option, Option_::Dispenser));
        }
    }
    for id in DISPENSER {
        out.push(UseWith(BUCKET_OF_WATER, id));
    }
    for id in [BROKEN_POT_PIPE, BROKEN_PUMP_PIPE, BROKEN_BELT, BROKEN_COG] {
        out.push(On(id, true, "repair", Option_::Repair(id)));
    }
    out.push(On(SINK, true, "fill-bucket", Option_::FillBucket));
    out.extend([
        IfaceOpen(BAR_STOCK),
        IfaceOpen(TEMP_GAUGE_IFACE),
        IfaceClose(TEMP_GAUGE_IFACE),
        IfaceOn(BAR_STOCK),
    ]);
    out
}

/// The `on` handler of a scenery (true) or item id and option.
pub fn listener(id: i32, scenery: bool, option: &str) -> Option<Option_> {
    registrations().into_iter().find_map(|r| match r {
        Registration::On(i, s, o, h) if i == id && s == scenery && o == option => Some(h),
        _ => None,
    })
}

/// A listener's `on` body: always true.
pub fn handle<H: Host>(h: &mut H, f: &mut F<H>, p: &H::P, option: Option_) -> Result<bool> {
    match option {
        Option_::ClimbDown => {
            let charos =
                h.in_equipment(p, RING_OF_CHAROS)? || h.in_equipment(p, RING_OF_CHAROS_A)?;
            let level = h.static_level(p, SMITHING)?;
            let fee = entrance_fee(charos, level);
            if fee > 0 && !h.timer_active(p)? {
                h.open_dialogue(p, Dialogue::Door(fee))?;
                return Ok(true);
            }
            enter(h, p, false)?;
        }
        Option_::ClimbUp => h.teleport(p, EXIT_LOC)?,
        Option_::Pump => {
            if h.level(p, STRENGTH)? >= 30 && f.pumper.is_none() {
                h.force_move(p, PUMP_LOC, PulseKind::Pump)?;
            } else if f.pumper.is_some() {
                h.message(p, "Someone else is already doing that.")?;
            } else {
                h.message(p, "You need a Strength level of 30 to do that.")?;
            }
        }
        Option_::Pedal => {
            if h.level(p, AGILITY)? > 30 && f.pedaler.is_none() {
                h.force_move(p, PEDAL_LOC, PulseKind::Pedal)?;
            } else if f.pedaler.is_some() {
                h.message(p, "Someone else is already doing that.")?;
            } else {
                h.message(p, "You need an Agility level of 30 to do that.")?;
            }
        }
        Option_::Collect => {
            if h.in_inventory(p, SPADE, 1)? {
                if h.remove_item(p, SPADE, 1)? && h.add_item(p, SPADEFUL_OF_COKE, 1)? {
                    h.lock_interactions(p, 1)?;
                    h.animate(p, 2441)?;
                }
            } else {
                h.message(p, "You need a spade to do this!")?;
            }
        }
        Option_::Empty => {
            // removeItem(p, n): the used item (its id and amount).
            if h.remove_item(p, SPADEFUL_OF_COKE, 1)? {
                h.add_item(p, SPADE, 1)?;
            }
        }
        Option_::Refuel => {
            if h.in_inventory(p, SPADEFUL_OF_COKE, 1)? {
                if f.state.coke_in_stove >= COKE_LIMIT {
                    h.message(p, "The stove is already full of coke!")?;
                    return Ok(true);
                }
                if h.level(p, FIREMAKING)? < 30 {
                    h.message(p, "You need a Firemaking level of 30 to do this.")?;
                    return Ok(true);
                }
                h.animate(p, 2442)?;
                h.lock(p, 2)?;
                h.submit_pulse(p, PulseKind::Refuel)?;
            } else {
                h.message(p, "You need some coke to do that!")?;
            }
        }
        Option_::PutOreOn => h.open_dialogue(p, Dialogue::Belt)?,
        Option_::Read => h.open_interface(p, TEMP_GAUGE_IFACE)?,
        Option_::Dispenser => h.open_interface(p, BAR_STOCK)?,
        Option_::Repair(id) => {
            // The cog's says "Craft" (the original's text).
            let refusal = if id == BROKEN_COG {
                "I need 30 Craft in order to do this"
            } else {
                "I need 30 Crafting in order to do this"
            };
            if h.level(p, CRAFTING)? >= 30 {
                let broken = match id {
                    BROKEN_POT_PIPE => f.state.pot_pipe_broken,
                    BROKEN_PUMP_PIPE => f.state.pump_pipe_broken,
                    BROKEN_BELT => f.state.belt_broken,
                    _ => f.state.cog_broken,
                };
                if !broken {
                    h.message(p, "You can't fix something that isn't broken.")?;
                    return Ok(true);
                }
                if h.in_inventory(p, HAMMER, 1)? {
                    h.reward_xp(p, CRAFTING, 50.0)?;
                    match id {
                        BROKEN_POT_PIPE => f.state.pot_pipe_broken = false,
                        BROKEN_PUMP_PIPE => f.state.pump_pipe_broken = false,
                        BROKEN_BELT => f.state.belt_broken = false,
                        _ => f.state.cog_broken = false,
                    }
                } else {
                    h.message(p, "I need a hammer to do this!")?;
                }
            } else {
                h.send_dialogue(p, refusal)?;
            }
        }
        Option_::FillBucket => h.submit_pulse(p, PulseKind::Sink)?,
    }
    Ok(true)
}

/// `onUseWith(SCENERY, validOreIds, BELT)`: true.
pub fn ore_on_belt<H: Host>(h: &mut H, f: &mut F<H>, p: &H::P, used: i32) -> Result<bool> {
    place_all_ore(h, f, p, used, true)?;
    Ok(true)
}

/// `onUseWith(SCENERY, BUCKET_OF_WATER, *DISPENSER)`: true.
pub fn water_on_dispenser<H: Host>(h: &mut H, f: &mut F<H>, p: &H::P) -> Result<bool> {
    match h.varbit(p, DISPENSER_STATE)? {
        1 | 2 => {
            let mut cooled = false;
            for q in f.players.clone() {
                if player_state(h, f, &q)?.bars_need_cooled {
                    cool_bars(h, f, &q)?;
                    cooled = true;
                }
            }
            if cooled {
                h.remove_item(p, BUCKET_OF_WATER, 1)?;
                h.add_item(p, BUCKET, 1)?;
            }
        }
        0 => h.send_dialogue(p, "There's nothing to cool off!")?,
        3 => h.send_dialogue(p, "These bars have already cooled off!")?,
        _ => {}
    }
    Ok(true)
}

/// `forceMove`'s callback for the pump or the pedals: the animation, the
/// listener's scenery removed and the pulse submitted.
pub fn force_move_arrived<H: Host>(h: &mut H, p: &H::P, kind: PulseKind) -> Result<()> {
    let (anim, at) = match kind {
        PulseKind::Pump => (PUMP_ANIM, PUMP_LOC),
        _ => (PEDAL_ANIM, PEDAL_LOC),
    };
    h.animate(p, anim)?;
    h.remove_scenery(at)?;
    h.submit_pulse(p, kind)
}

/// A submitted pulse's `pulse()`: true ends it.
pub fn pulse<H: Host>(h: &mut H, f: &mut F<H>, p: &H::P, kind: PulseKind) -> Result<bool> {
    match kind {
        PulseKind::Pump => {
            h.face(p, PUMP_FACE)?;
            h.animate(p, PUMP_ANIM)?;
            f.pumper = Some(p.clone());
            Ok(false)
        }
        PulseKind::Pedal => {
            if h.run_energy(p)? < 1.0 {
                h.teleport(p, PEDAL_DISMOUNT)?;
                return Ok(true);
            }
            h.face(p, PEDAL_FACE)?;
            h.animate(p, PEDAL_ANIM)?;
            f.pedaler = Some(p.clone());
            Ok(false)
        }
        PulseKind::Refuel => {
            if h.remove_item(p, SPADEFUL_OF_COKE, 1)? && h.add_item(p, SPADE, 1)? {
                h.animate(p, 2443)?;
                h.reward_xp(p, FIREMAKING, 5.0)?;
                f.state.add_coke(1);
                Ok(true)
            } else {
                Ok(false)
            }
        }
        PulseKind::Sink => {
            if h.remove_item(p, BUCKET, 1)? {
                h.animate(p, 832)?;
                h.message(p, "You fill the bucket from the sink.")?;
                h.add_item_or_drop(p, BUCKET_OF_WATER)?;
            }
            Ok(true)
        }
        PulseKind::Gauge => {
            let anim = f.state.furnace_temp + 2452;
            h.animate_interface(p, TEMP_GAUGE_IFACE, 4, anim)?;
            Ok(false)
        }
    }
}

/// A submitted pulse's `stop()` (the pump's and the pedals' overrides).
pub fn pulse_stop<H: Host>(h: &mut H, f: &mut F<H>, p: &H::P, kind: PulseKind) -> Result<()> {
    match kind {
        PulseKind::Pump => {
            h.reset_animator(p)?;
            f.pumper = None;
            h.add_scenery(PUMP_LOC)
        }
        PulseKind::Pedal => {
            h.reset_animator(p)?;
            f.pedaler = None;
            h.add_scenery(PEDAL_LOC)
        }
        _ => Ok(()),
    }
}

/// `BlastFurnaceInterfaceListener`'s `onOpen(28)`: true.
pub fn open_bar_stock<H: Host>(h: &mut H, f: &mut F<H>, p: &H::P) -> Result<bool> {
    set_bar_claim_varbits(h, f, p)?;
    check_bars(h, p)?;
    Ok(true)
}

/// `onOpen(30)`: the gauge pulse; true.
pub fn open_gauge<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    h.submit_pulse(p, PulseKind::Gauge)?;
    Ok(true)
}

/// `onClose(30)`: `pulseManager.clear()`; true.
pub fn close_gauge<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    h.clear_pulses(p)?;
    Ok(true)
}

/// `getBarForButton(id)`: (all, bar).
pub fn bar_for_button(id: i32) -> (bool, usize) {
    match id {
        43 | 44 => (id == 44, BRONZE),
        40 | 41 => (id == 41, IRON),
        36 | 38 => (id == 38, STEEL),
        33 | 35 => (id == 35, MITHRIL),
        30 | 32 => (id == 32, ADAMANT),
        27 | 29 => (id == 29, RUNITE),
        24 | 26 => (id == 26, SILVER),
        21 | 23 => (id == 23, GOLD),
        _ => (false, BRONZE),
    }
}

/// `on(28)`'s button: true.
pub fn bar_stock_button<H: Host>(h: &mut H, f: &mut F<H>, p: &H::P, button: i32) -> Result<bool> {
    let (all, bar) = bar_for_button(button);
    let amount = if all {
        player_state(h, f, p)?.container.bars[bar]
    } else {
        1
    };
    claim_bars(h, f, p, bar, amount)?;
    Ok(true)
}

/// The belt's DialogueFile `handle(component, button)` at `stage`: the next
/// stage, or `None` at its end. Its texts and topics are the host's.
pub trait Chat: Host {
    /// `showTopics(Topic(text, stage, skipPlayer)..)`.
    fn chat_topics(&mut self, p: &Self::P, topics: &[(&str, i32)]) -> Result<()>;
    /// `options(texts..)`.
    fn chat_options(&mut self, p: &Self::P, texts: &[&str]) -> Result<()>;
    /// `end()`.
    fn chat_end(&mut self, p: &Self::P) -> Result<()>;
}

/// `END_DIALOGUE`.
pub const END_DIALOGUE: i32 = 1_000_000;

/// The belt's DialogueFile: the stage after `handle` at `stage`.
pub fn belt_dialogue<H: Chat>(h: &mut H, f: &mut F<H>, p: &H::P, stage: i32) -> Result<i32> {
    match stage {
        0 => {
            h.send_dialogue(p, "Really place all your ore on the belt?")?;
            Ok(1)
        }
        1 => {
            h.chat_topics(p, &[("Yes.", 100), ("Nevermind.", END_DIALOGUE)])?;
            Ok(1)
        }
        100 => {
            h.chat_end(p)?;
            place_all_ore(h, f, p, -1, true)?;
            Ok(100)
        }
        other => Ok(other),
    }
}

/// `BlastFurnaceDoorDialogue(fee).handle(component, button)` at `stage`:
/// the next stage.
pub fn door_dialogue<H: Chat>(
    h: &mut H,
    p: &H::P,
    fee: i32,
    stage: i32,
    button: i32,
) -> Result<i32> {
    match stage {
        0 => {
            h.send_dialogue(
                p,
                "You must be Smithing Level 60 or higher in order to enter the Blast Furnace",
            )?;
            Ok(1)
        }
        1 => {
            h.send_dialogue(
                p,
                &format!(
                    "However, you may enter for 10 minutes if you pay the entrance fee.<br>({fee} gp)"
                ),
            )?;
            Ok(2)
        }
        2 => {
            h.chat_options(p, &["Yes", "No"])?;
            Ok(3)
        }
        3 => match button {
            1 => {
                if h.remove_item(p, COINS, fee)? {
                    enter(h, p, true)?;
                } else {
                    h.send_dialogue(p, "You don't have enough gold to cover the entrance fee!")?;
                }
                Ok(END_DIALOGUE)
            }
            // The original answers button 20, which a two-option menu never
            // sends: "No" keeps the stage.
            20 => {
                h.send_dialogue(p, "Then get out of here!")?;
                Ok(END_DIALOGUE)
            }
            _ => Ok(3),
        },
        other => Ok(other),
    }
}
