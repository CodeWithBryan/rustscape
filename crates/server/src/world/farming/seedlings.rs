//! The tree seedlings and the felled trees' stumps: `SeedlingListener` (a
//! tree seed sown in a plant pot, a seedling watered), the `SeedlingGrowth`
//! timer (a watered seedling becomes a sapling in the inventory or the
//! bank after five minutes, `Seedling`) and the `StumpGrowth` timer (a
//! farmed tree's stump grows back, `Stump`, started by WoodcuttingListener
//! when a farmed tree falls).
use super::{
    Error, FarmingPatch, Host, Result,
    actions::{Actions, prepend_article},
    minutes_to_millis,
};
use crate::definitions::item_config::json::Json;

pub const LISTENER_CLASS: &str = "content.global.skill.farming.SeedlingListener";
/// The seedling timer's class name and identifier.
pub const SEEDLING_CLASS: &str = "SeedlingGrowth";
pub const SEEDLING_IDENTIFIER: &str = "farming:seedling";
/// The stump timer's class name and identifier.
pub const STUMP_CLASS: &str = "StumpGrowth";
pub const STUMP_IDENTIFIER: &str = "farming:stump";
/// Both timers' run interval.
pub const INTERVAL: i32 = 1;

pub const PLANT_POT: i32 = 5354;
const TROWEL: i32 = 5325;
const WATERING_CAN: i32 = 5331;

/// `TREE_SEEDS` and `getSeedling`'s seedling of each, in their order.
pub const TREE_SEEDS: [(i32, i32); 14] = [
    (5312, 5358),
    (5313, 5359),
    (5314, 5360),
    (5315, 5361),
    (5316, 5362),
    (5283, 5480),
    (5284, 5481),
    (5285, 5482),
    (5286, 5483),
    (5287, 5484),
    (5288, 5485),
    (5289, 5486),
    (5317, 5363),
    (5290, 5487),
];
/// `TREE_SEEDLINGS`.
pub const TREE_SEEDLINGS: [i32; 14] = [
    5358, 5359, 5360, 5361, 5362, 5480, 5481, 5482, 5483, 5484, 5485, 5486, 5363, 5487,
];
/// `WATERING_CANS`, fullest first.
pub const WATERING_CANS: [i32; 8] = [5340, 5339, 5338, 5337, 5336, 5335, 5334, 5333];

/// `getSeedling(id)`.
pub fn seedling_of(seed: i32) -> i32 {
    TREE_SEEDS
        .iter()
        .find(|(s, _)| *s == seed)
        .map_or(-1, |(_, s)| *s)
}

/// `Int.getNext()`: the next emptier can, the empty can after the last.
fn next_can(can: i32) -> i32 {
    match WATERING_CANS.iter().position(|c| *c == can) {
        Some(i) if i != WATERING_CANS.len() - 1 => WATERING_CANS[i + 1],
        _ => WATERING_CAN,
    }
}

/// `seedling + if (seedling > 5400) 8 else 6`: a seedling's watered form,
/// and a watered seedling's sapling.
pub fn grown_form(id: i32) -> i32 {
    id.wrapping_add(if id > 5400 { 8 } else { 6 })
}

/// What SeedlingListener calls besides the handlers' services.
pub trait Nursery: Actions {
    /// `getOrStartTimer<SeedlingGrowth>(player).addSeedling(watered)`.
    fn add_seedling(&mut self, watered: i32) -> Result<()>;
}

/// `addSeedToPot(player, used, with)`: `seed` and `pot` (id, amount).
pub fn add_seed_to_pot(h: &mut impl Nursery, seed: (i32, i32), pot: (i32, i32)) -> Result<bool> {
    if !h.in_inventory(TROWEL, 1)? {
        h.dialogue("You need a gardening trowel on you to do this.")?;
        return Ok(false);
    }
    let seedling = seedling_of(seed.0);
    if seedling == -1 {
        return Ok(false);
    }
    if !h.remove_item(seed.0, 1)? || !h.remove_item(pot.0, pot.1)? {
        return Ok(true);
    }
    h.add_item(seedling, 1)?;
    let name = h.item_name(seed.0)?.to_lowercase();
    h.message(&format!(
        "You sow {} in the plantpot.",
        prepend_article(&name)?
    ))?;
    h.message("It needs watering before it will grow.")?;
    Ok(true)
}

/// `waterSeedling(player, used, with)`: `seedling` and `can` (id, amount).
pub fn water_seedling(h: &mut impl Nursery, seedling: (i32, i32), can: (i32, i32)) -> Result<bool> {
    let next = next_can(can.0);
    let watered = grown_form(seedling.0);
    if !h.remove_item(can.0, can.1)? || !h.remove_item(seedling.0, seedling.1)? {
        return Ok(false);
    }
    h.add_item(watered, 1)?;
    h.add_item(next, 1)?;
    h.add_seedling(watered)?;
    Ok(true)
}

/// A `Seedling`: the watered seedling, when it grows, its sapling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seedling {
    pub id: i32,
    pub ttl: i64,
    pub sapling: i32,
}

/// The inventory and bank calls `SeedlingGrowth.run` makes.
pub trait Garden: Host {
    /// `player.inventory.get(Item(id))?.slot`.
    fn inventory_slot(&mut self, id: i32) -> Result<Option<i32>>;
    /// `player.inventory.replace(Item(id), slot)`.
    fn inventory_replace(&mut self, id: i32, slot: i32) -> Result<()>;
    /// `player.bank.get(Item(id)) != null`.
    fn bank_holds(&mut self, id: i32) -> Result<bool>;
    /// `player.bank.remove(Item(id, amount))`.
    fn bank_remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.bank.add(Item(id))`.
    fn bank_add(&mut self, id: i32) -> Result<bool>;
}

fn put(o: &mut Json, key: &str, value: Json) -> Result<()> {
    o.put(key, value).map(|_| ()).map_err(|_| Error::Cast)
}
/// `(root[key] as JSONArray)`, each element `as JSONObject`.
fn rows<'a>(root: &'a Json, key: &str) -> Result<Vec<&'a Json>> {
    let rows = match root.get(key) {
        Some(Json::Array(rows)) => rows,
        None | Some(Json::Null) => return Err(Error::Null),
        Some(_) => return Err(Error::Cast),
    };
    rows.iter()
        .map(|r| match r {
            Json::Object(_) => Ok(r),
            Json::Null => Err(Error::Null),
            _ => Err(Error::Cast),
        })
        .collect()
}
/// `s[key].toString().toInt()`.
fn int(o: &Json, key: &str) -> Result<i32> {
    let text = o.get(key).unwrap_or(&Json::Null).text();
    rs09_game_core::java_string::parse_i32(&text).ok_or(Error::Number)
}
/// `s[key].toString().toLong()`.
fn long(o: &Json, key: &str) -> Result<i64> {
    let text = o.get(key).unwrap_or(&Json::Null).text();
    rs09_game_core::java_string::parse_i64(&text).ok_or(Error::Number)
}

/// `SeedlingGrowth`'s `seedlings`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seedlings {
    pub seedlings: Vec<Seedling>,
}
impl Seedlings {
    /// `addSeedling(seedling)` at `now`.
    pub fn add_seedling(&mut self, now: i64, seedling: i32) {
        self.seedlings.push(Seedling {
            id: seedling,
            ttl: now.wrapping_add(minutes_to_millis(5)),
            sapling: grown_form(seedling),
        });
    }

    /// `run(entity)`.
    pub fn run(&mut self, h: &mut impl Garden) -> Result<bool> {
        let mut remove = Vec::new();
        for (i, seed) in self.seedlings.iter().enumerate() {
            if h.now()? > seed.ttl {
                if let Some(slot) = h.inventory_slot(seed.id)? {
                    h.inventory_replace(seed.sapling, slot)?;
                    remove.push(i);
                } else if !h.bank_holds(seed.id)? {
                    remove.push(i);
                } else {
                    h.bank_remove(seed.id, 1)?;
                    h.bank_add(seed.sapling)?;
                    remove.push(i);
                }
            }
        }
        // `removeAll(removeList)`: `Seedling` has identity equality.
        let mut i = 0;
        self.seedlings.retain(|_| {
            i += 1;
            !remove.contains(&(i - 1))
        });
        Ok(!self.seedlings.is_empty())
    }

    /// `save(root, entity)`.
    pub fn save(&self, root: &mut Json) -> Result<()> {
        let mut all = Vec::new();
        for s in &self.seedlings {
            let mut o = Json::object();
            put(&mut o, "id", Json::Int(i64::from(s.id)))?;
            put(&mut o, "ttl", Json::Int(s.ttl))?;
            put(&mut o, "sapling", Json::Int(i64::from(s.sapling)))?;
            all.push(o);
        }
        put(root, "seedlings", Json::Array(all))
    }

    /// `parse(root, entity)`.
    pub fn parse(&mut self, root: &Json) -> Result<()> {
        for s in rows(root, "seedlings")? {
            let id = int(s, "id")?;
            let ttl = long(s, "ttl")?;
            let sapling = int(s, "sapling")?;
            self.seedlings.push(Seedling { id, ttl, sapling });
        }
        Ok(())
    }
}

/// A `Stump`: the patch's varbit and when it grows back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stump {
    pub varbit: i32,
    pub ttl: i64,
}

/// `StumpGrowth`'s `stumps`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stumps {
    pub stumps: Vec<Stump>,
}
impl Stumps {
    /// `addStump(varbit, ttl)` at `now`: `ttl` ticks, through whole
    /// seconds (`ticksToSeconds`).
    pub fn add_stump(&mut self, now: i64, varbit: i32, ttl: i32) {
        let seconds = ttl.wrapping_mul(600) / 1000;
        self.stumps.push(Stump {
            varbit,
            ttl: now.wrapping_add(i64::from(seconds).wrapping_mul(1000)),
        });
    }

    /// `run(entity)`: `regrow` is `FarmingPatch.patches[varbit]
    /// ?.getPatchFor(player)?.regrowIfTreeStump()` of a known varbit.
    pub fn run<H: Host>(
        &mut self,
        h: &mut H,
        mut regrow: impl FnMut(&mut H, FarmingPatch) -> Result<()>,
    ) -> Result<bool> {
        let mut gone = Vec::new();
        for (i, stump) in self.stumps.iter().enumerate() {
            if h.now()? > stump.ttl {
                if let Some(fp) = FarmingPatch::for_varbit(stump.varbit) {
                    regrow(h, fp)?;
                }
                gone.push(i);
            }
        }
        // `removeAll(removeList)`: `Stump` has identity equality.
        let mut i = 0;
        self.stumps.retain(|_| {
            i += 1;
            !gone.contains(&(i - 1))
        });
        Ok(!self.stumps.is_empty())
    }

    /// `save(root, entity)`.
    pub fn save(&self, root: &mut Json) -> Result<()> {
        let mut all = Vec::new();
        for s in &self.stumps {
            let mut o = Json::object();
            put(&mut o, "patch", Json::Int(i64::from(s.varbit)))?;
            put(&mut o, "ttl", Json::Int(s.ttl))?;
            all.push(o);
        }
        put(root, "stumps", Json::Array(all))
    }

    /// `parse(root, entity)`.
    pub fn parse(&mut self, root: &Json) -> Result<()> {
        for s in rows(root, "stumps")? {
            let varbit = int(s, "patch")?;
            let ttl = long(s, "ttl")?;
            self.stumps.push(Stump { varbit, ttl });
        }
        Ok(())
    }
}
