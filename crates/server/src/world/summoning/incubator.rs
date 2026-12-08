//! The incubator: `IncubatorEgg`, `IncubatorTimer` (a `PersistTimer(500,
//! "incubation")` holding the player's eggs, one per region) and
//! `IncubatorHandler` (an `InteractionListener`: "inspect" and "take-egg"
//! on the three incubators, an egg used on one).
//!
//! The timer's egg map lives on the timer ([`Incubator`], the live world's
//! `Timer::content`); the handlers take the player's running timer as a
//! slot (`None` when none runs) and report a timer they start through
//! [`Listener::register_timer`]. Corpus: `fixtures/summoning` (the `inc*`
//! operations). See docs/summoning.md, "The incubator".
use crate::definitions::item_config::json::Json;
use rs09_game_core::{java_lower::lowercase_root, java_string};

/// `IncubatorTimer`'s class.
pub const TIMER_CLASS: &str = "content.global.skill.summoning.pet.IncubatorTimer";
/// `IncubatorHandler`'s class.
pub const HANDLER_CLASS: &str = "content.global.skill.summoning.pet.IncubatorHandler";
/// `PersistTimer(500, "incubation")`.
pub const IDENTIFIER: &str = "incubation";
pub const INTERVAL: i32 = 500;
/// `getInitialRunDelay()`.
pub const INITIAL_DELAY: i32 = 50;
/// `IncubatorHandler.incubators`.
pub const INCUBATORS: [i32; 3] = [28550, 28352, 28359];
pub const TAVERLEY_REGION: i32 = 11573;
pub const TAVERLEY_VARBIT: i32 = 4277;
pub const YANILLE_REGION: i32 = 10288;
pub const YANILLE_VARBIT: i32 = 4221;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A `NullPointerException` (a null item name, a null egg row).
    Null,
    /// A `ClassCastException` (an egg row that is not an array).
    Cast,
    /// A `NumberFormatException` (`toInt`, `toLong`).
    Number,
    /// An `ArrayIndexOutOfBoundsException` (`IncubatorEgg.values()[ordinal]`).
    ArrayIndex,
    /// An `IndexOutOfBoundsException` (a short egg row).
    ListIndex,
    /// A `StringIndexOutOfBoundsException` (`isPlusN` of an empty name).
    StringIndex,
    /// A service of the host failed or is not ported.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// `IncubatorEgg`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Egg {
    Penguin,
    Raven,
    SaradominOwl,
    ZamorakHawk,
    GuthixRaptor,
    Vulture,
    Chameleon,
    RedDragon,
    BlackDragon,
    BlueDragon,
    GreenDragon,
}

impl Egg {
    pub const ALL: [Egg; 11] = [
        Egg::Penguin,
        Egg::Raven,
        Egg::SaradominOwl,
        Egg::ZamorakHawk,
        Egg::GuthixRaptor,
        Egg::Vulture,
        Egg::Chameleon,
        Egg::RedDragon,
        Egg::BlackDragon,
        Egg::BlueDragon,
        Egg::GreenDragon,
    ];
    /// (egg, level, incubation time, product).
    const fn row(self) -> (i32, i32, i32, i32) {
        match self {
            Egg::Penguin => (12483, 30, 30, 12481),
            Egg::Raven => (11964, 50, 30, 12484),
            Egg::SaradominOwl => (5077, 70, 60, 12503),
            Egg::ZamorakHawk => (5076, 70, 60, 12506),
            Egg::GuthixRaptor => (5078, 70, 60, 12509),
            Egg::Vulture => (11965, 85, 60, 12498),
            Egg::Chameleon => (12494, 90, 60, 12492),
            Egg::RedDragon => (12477, 99, 60, 12469),
            Egg::BlackDragon => (12480, 99, 60, 12475),
            Egg::BlueDragon => (12478, 99, 60, 12471),
            Egg::GreenDragon => (12479, 99, 60, 12473),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Egg::Penguin => "PENGUIN",
            Egg::Raven => "RAVEN",
            Egg::SaradominOwl => "SARADOMIN_OWL",
            Egg::ZamorakHawk => "ZAMORAK_HAWK",
            Egg::GuthixRaptor => "GUTHIX_RAPTOR",
            Egg::Vulture => "VULTURE",
            Egg::Chameleon => "CHAMELEON",
            Egg::RedDragon => "RED_DRAGON",
            Egg::BlackDragon => "BLACK_DRAGON",
            Egg::BlueDragon => "BLUE_DRAGON",
            Egg::GreenDragon => "GREEN_DRAGON",
        }
    }
    pub fn ordinal(self) -> usize {
        Self::ALL.iter().position(|e| *e == self).expect("an egg")
    }
    /// `getEgg()` (amount 1).
    pub fn egg(self) -> i32 {
        self.row().0
    }
    /// `getLevel()`: never checked by the original.
    pub fn level(self) -> i32 {
        self.row().1
    }
    /// `getInucbationTime()`.
    pub fn incubation_time(self) -> i32 {
        self.row().2
    }
    /// `getProduct()` (amount 1).
    pub fn product(self) -> i32 {
        self.row().3
    }
    /// `forItem(item)`.
    pub fn for_item(id: i32) -> Option<Egg> {
        Self::ALL.into_iter().find(|e| e.egg() == id)
    }
    /// `IncubatorEgg.values()` ids, `IncubatorHandler.eggIds`.
    pub fn ids() -> Vec<i32> {
        Self::ALL.iter().map(|e| e.egg()).collect()
    }
}

/// `IncubatorTimer.IncubatingEgg`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Incubating {
    pub region: i32,
    pub egg: Egg,
    pub end_time: i64,
    pub finished: bool,
}

/// `IncubatorTimer.incubatingEggs`, a `HashMap<Int, IncubatingEgg>`: the
/// entries in insertion order and the table's capacity, which give the
/// map's iteration order (bucket by bucket, each bucket in insertion
/// order; a replaced key keeps its place).
#[derive(Clone, Debug, Default)]
pub struct Incubator {
    eggs: Vec<Incubating>,
    table: usize,
}

/// `HashMap.hash` of an `Integer` key.
fn spread(key: i32) -> u32 {
    let h = key as u32;
    h ^ (h >> 16)
}

impl Incubator {
    /// `incubatingEggs[region]`.
    pub fn get(&self, region: i32) -> Option<&Incubating> {
        self.eggs.iter().find(|e| e.region == region)
    }
    /// `incubatingEggs[egg.region] = egg`.
    pub fn put(&mut self, egg: Incubating) {
        if let Some(e) = self.eggs.iter_mut().find(|e| e.region == egg.region) {
            *e = egg;
            return;
        }
        if self.table == 0 {
            self.table = 16;
        }
        self.eggs.push(egg);
        // `++size > threshold` doubles the table.
        while self.eggs.len() > self.table / 4 * 3 {
            self.table *= 2;
        }
    }
    /// `incubatingEggs.remove(region)`.
    pub fn remove(&mut self, region: i32) -> Option<Incubating> {
        let i = self.eggs.iter().position(|e| e.region == region)?;
        Some(self.eggs.remove(i))
    }
    pub fn is_empty(&self) -> bool {
        self.eggs.is_empty()
    }
    /// The map's entries in its iteration order.
    pub fn ordered(&self) -> Vec<&Incubating> {
        let mask = self.table.max(1) as u32 - 1;
        let mut all: Vec<&Incubating> = self.eggs.iter().collect();
        all.sort_by_key(|e| spread(e.region) & mask);
        all
    }
    fn order(&self) -> Vec<usize> {
        let mask = self.table.max(1) as u32 - 1;
        let mut all: Vec<usize> = (0..self.eggs.len()).collect();
        all.sort_by_key(|&i| spread(self.eggs[i].region) & mask);
        all
    }

    /// `parse(root, entity)`: what was read before a failure is kept.
    pub fn parse(&mut self, root: &Json) -> Result<()> {
        let Some(Json::Array(rows)) = root.get("eggs") else {
            return Ok(());
        };
        for row in rows {
            let info = match row {
                Json::Array(info) => info,
                Json::Null => return Err(Error::Null),
                _ => return Err(Error::Cast),
            };
            let at = |i: usize| info.get(i).map(Json::text).ok_or(Error::ListIndex);
            let region = java_string::parse_i32(&at(0)?).ok_or(Error::Number)?;
            let ordinal = java_string::parse_i32(&at(1)?).ok_or(Error::Number)?;
            let egg = usize::try_from(ordinal)
                .ok()
                .and_then(|i| Egg::ALL.get(i).copied())
                .ok_or(Error::ArrayIndex)?;
            let end_time = java_string::parse_i64(&at(2)?).ok_or(Error::Number)?;
            // Kotlin's `toBoolean()`: "true", ignoring case.
            let finished = at(3)?.eq_ignore_ascii_case("true");
            self.put(Incubating {
                region,
                egg,
                end_time,
                finished,
            });
        }
        Ok(())
    }

    /// `save(root, entity)`: each egg as `[region, ordinal, endTime]` text
    /// and the `finished` boolean.
    pub fn save(&self, root: &mut Json) -> Result<()> {
        let rows = self
            .ordered()
            .into_iter()
            .map(|e| {
                Json::Array(vec![
                    Json::Text(e.region.to_string()),
                    Json::Text(e.egg.ordinal().to_string()),
                    Json::Text(e.end_time.to_string()),
                    Json::Bool(e.finished),
                ])
            })
            .collect();
        root.put("eggs", Json::Array(rows))
            .map(|_| ())
            .map_err(|_| Error::Cast)
    }

    /// `onRegister(entity)`: each egg's varbit set (saved) for a player.
    pub fn on_register(&self, h: &mut impl Host, is_player: bool) -> Result<()> {
        if !is_player {
            return Ok(());
        }
        for e in self.ordered() {
            h.set_varbit(varbit_for_region(e.region), 1, true)?;
        }
        Ok(())
    }

    /// `run(entity)`: an egg past its end time is finished, with a message;
    /// the timer keeps running while it holds an egg.
    pub fn run(&mut self, h: &mut impl Host, is_player: bool) -> Result<bool> {
        if !is_player {
            return Ok(false);
        }
        for i in self.order() {
            if self.eggs[i].finished {
                continue;
            }
            // `isDone()`: `endTime < System.currentTimeMillis()`.
            if self.eggs[i].end_time < h.now()? {
                let name = product_name(h, self.eggs[i].egg)?;
                let text = crate::timers::content::colorize(&format!(
                    "%RYour {name} egg has finished hatching."
                ));
                h.send_message(&text)?;
                self.eggs[i].finished = true;
            }
        }
        Ok(!self.eggs.is_empty())
    }
}

/// `varbitForRegion(region)`.
pub fn varbit_for_region(region: i32) -> i32 {
    match region {
        TAVERLEY_REGION => TAVERLEY_VARBIT,
        YANILLE_REGION => YANILLE_VARBIT,
        _ => -1,
    }
}

/// `ticksToSeconds(ticks)`: `ticks * 600 / 1000` in `Int` arithmetic.
pub fn ticks_to_seconds(ticks: i32) -> i32 {
    ticks.wrapping_mul(600) / 1000
}

/// `StringUtils.isPlusN(word)` of a non-null word.
pub fn is_plus_n(word: &str) -> Result<bool> {
    let s: Vec<u16> = word.to_lowercase().encode_utf16().collect();
    let first = *s.first().ok_or(Error::StringIndex)?;
    let is = |c: char| first == c as u16;
    Ok(is('a')
        || is('e')
        || is('i')
        || is('o')
        || is('u')
        || (is('h') && s.len() > 1 && s[1] != 'e' as u16))
}

/// `egg.product.name.lowercase()`.
fn product_name(h: &mut impl Host, egg: Egg) -> Result<String> {
    let name = h.item_name(egg.product())?.ok_or(Error::Null)?;
    Ok(lowercase_root(&name))
}

/// The timer's services.
pub trait Host {
    /// `System.currentTimeMillis()`.
    fn now(&mut self) -> Result<i64>;
    /// `sendMessage(player, text)`.
    fn send_message(&mut self, text: &str) -> Result<()>;
    /// `setVarbit(player, id, value, save)`.
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()>;
    /// `Item(id).name`, `None` for a null name.
    fn item_name(&mut self, id: i32) -> Result<Option<String>>;
}

/// The handlers' services.
pub trait Listener: Host {
    /// `player.location.regionId`.
    fn region(&mut self) -> Result<i32>;
    /// `freeSlots(player)`.
    fn free_slots(&mut self) -> Result<i32>;
    /// `removeItem(player, item)` from the inventory.
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `addItem(player, id)`.
    fn add_item(&mut self, id: i32) -> Result<bool>;
    /// `registerTimer(player, timer)` of a new timer holding `timer`'s
    /// eggs: the manager's `beforeRegister` and `onRegister` run here, so
    /// the host calls [`Incubator::on_register`] (or registers a timer
    /// whose `onRegister` does).
    fn register_timer(&mut self, timer: &Incubator) -> Result<()>;
}

/// `IncubatorTimer.getEggFor(player, region)`.
pub fn egg_for(slot: &Option<Incubator>, region: i32) -> Option<&Incubating> {
    slot.as_ref()?.get(region)
}

/// `IncubatorTimer.registerEgg(player, region, egg)`.
pub fn register_egg(
    h: &mut impl Listener,
    slot: &mut Option<Incubator>,
    region: i32,
    egg: Egg,
) -> Result<()> {
    let started = slot.is_none();
    let timer = slot.get_or_insert_with(Incubator::default);
    let length = ticks_to_seconds(egg.incubation_time().wrapping_mul(100)).wrapping_mul(1000);
    let end_time = h.now()?.wrapping_add(i64::from(length));
    timer.put(Incubating {
        region,
        egg,
        end_time,
        finished: false,
    });
    if started {
        h.register_timer(timer)?;
    }
    h.set_varbit(varbit_for_region(region), 1, true)
}

/// `IncubatorTimer.removeEgg(player, region)`.
pub fn remove_egg(
    h: &mut impl Listener,
    slot: &mut Option<Incubator>,
    region: i32,
) -> Result<Option<Egg>> {
    let Some(timer) = slot.as_mut() else {
        return Ok(None);
    };
    let Some(egg) = timer.remove(region) else {
        return Ok(None);
    };
    h.set_varbit(varbit_for_region(region), 0, true)?;
    Ok(Some(egg.egg))
}

/// `handleEggOnIncubator(player, used, with)`.
pub fn egg_on_incubator(
    h: &mut impl Listener,
    slot: &mut Option<Incubator>,
    used: i32,
    amount: i32,
) -> Result<bool> {
    let Some(egg) = Egg::for_item(used) else {
        return Ok(false);
    };
    let region = h.region()?;
    if egg_for(slot, region).is_some() {
        h.send_message("You already have an egg in this incubator.")?;
        return Ok(true);
    }
    if h.remove_item(used, amount)? {
        register_egg(h, slot, region, egg)?;
    }
    Ok(true)
}

/// `handleInspectOption(player, node)`.
pub fn inspect(h: &mut impl Listener, slot: &Option<Incubator>) -> Result<bool> {
    let region = h.region()?;
    let Some(active) = egg_for(slot, region) else {
        h.send_message("The incubator is currently empty.")?;
        return Ok(true);
    };
    if active.finished {
        h.send_message("The egg inside has finished incubating.")?;
        return Ok(true);
    }
    let name = product_name(h, active.egg)?;
    let article = if is_plus_n(&name)? { "an" } else { "a" };
    h.send_message(&format!(
        "There is currently {article} {name} egg incubating."
    ))?;
    Ok(true)
}

/// `handleTakeOption(player, node)`.
pub fn take_egg(h: &mut impl Listener, slot: &mut Option<Incubator>) -> Result<bool> {
    let region = h.region()?;
    let Some(active) = egg_for(slot, region) else {
        return Ok(false);
    };
    if !active.finished {
        h.send_message("That egg hasn't finished incubating!")?;
        return Ok(true);
    }
    if h.free_slots()? < 1 {
        h.send_message("You do not have enough inventory space to do that.")?;
        return Ok(true);
    }
    let Some(egg) = remove_egg(h, slot, region)? else {
        return Ok(false);
    };
    let name = product_name(h, egg)?;
    if h.add_item(egg.product())? {
        h.send_message(&format!("You take your {name} out of the incubator."))?;
    }
    Ok(true)
}
