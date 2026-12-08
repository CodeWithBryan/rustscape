//! The compost bins: `CompostBins`, `CompostBin`, the `Compost` timer
//! (`PersistTimer(500, "farming:compost", isSoft = true)`),
//! `CompostBinOptionHandler` ("open", "close", "take-tomato") and
//! `UseWithBinHandler` (an item used on a bin), over
//! [`super::actions::Actions`].
//!
//! The original's pulses capture the `CompostBin` object itself, not the
//! timer's map entry: a bin the timer drops (a bin in its default state) is
//! still the pulse's. A bin is therefore a shared handle ([`BinHandle`]) the
//! map and the pulses hold alike. The map is a `HashMap<CompostBins,
//! CompostBin>` in the original (identity-hash order); here it keeps
//! insertion order and the corpus replays the original's.
use super::{
    Error, Host, Plantable, Result,
    actions::{self, Actions},
};
use crate::definitions::item_config::json::Json;
use std::sync::{Arc, Mutex, MutexGuard};

/// The timer's identifier.
pub const IDENTIFIER: &str = "farming:compost";
/// The timer's class name.
pub const CLASS: &str = "Compost";
/// The constructor's run interval.
pub const INTERVAL: i32 = 500;

pub const OPTION_CLASS: &str = "content.global.skill.farming.CompostBinOptionHandler";
pub const USE_CLASS: &str = "content.global.skill.farming.UseWithBinHandler";
/// `CompostBinOptionHandler.newInstance`: the bins whose children get the
/// options.
pub const OPTION_BINS: std::ops::RangeInclusive<i32> = 7836..=7839;
/// The options it sets on each child definition, in order.
pub const OPTIONS: [&str; 3] = ["option:open", "option:close", "option:take-tomato"];
/// `UseWithBinHandler.bins`.
pub const BIN_NODES: std::ops::RangeInclusive<i32> = 7836..=7840;

pub const TOMATO: i32 = 1982;
pub const ROTTEN_TOMATO: i32 = 2518;
pub const COCONUT_SHELL: i32 = 5978;
pub const SCARECROW: i32 = 6059;
pub const COMPOST_POTION4: i32 = 6470;
pub const COMPOST_POTION3: i32 = 6472;
pub const COMPOST_POTION2: i32 = 6474;
pub const COMPOST_POTION1: i32 = 6476;

const COMPOST_CLOSE: i32 = 2428;
const COMPOST_OPEN: i32 = 2429;
const FARMING_SCOOP: i32 = 2443;
const FARMING_PUTIN: i32 = 2441;
const FILL_ANIM: i32 = 832;
const POTION_ANIM: i32 = 2259;
const SCOOP_ANIM: i32 = 8905;

/// `CompostBins`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CompostBins {
    FaladorCompost,
    CatherbyCompost,
    PortPhasCompost,
    ArdougneCompost,
}

impl CompostBins {
    pub const ALL: [Self; 4] = [
        Self::FaladorCompost,
        Self::CatherbyCompost,
        Self::PortPhasCompost,
        Self::ArdougneCompost,
    ];
    pub fn ordinal(self) -> i32 {
        self as i32
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::FaladorCompost => "FALADOR_COMPOST",
            Self::CatherbyCompost => "CATHERBY_COMPOST",
            Self::PortPhasCompost => "PORT_PHAS_COMPOST",
            Self::ArdougneCompost => "ARDOUGNE_COMPOST",
        }
    }
    pub fn varbit(self) -> i32 {
        740 + self as i32
    }
    /// `bins[varbit]`.
    pub fn for_varbit(varbit: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.varbit() == varbit)
    }
    /// `forObjectID(id)`: the bin of the definition's varbit.
    pub fn for_object(h: &mut impl Actions, id: i32) -> Result<Option<Self>> {
        Ok(Self::for_varbit(h.object_varbit(id)?))
    }
}

/// `CompostBin`'s fields.
#[derive(Clone, Debug, PartialEq)]
pub struct CompostBin {
    pub bin: CompostBins,
    pub items: Vec<i32>,
    pub is_super_compost: bool,
    pub is_tomatoes: bool,
    pub is_closed: bool,
    pub finished_time: i64,
    pub is_finished: bool,
}

/// A bin as the map and the pulses hold it.
pub type BinHandle = Arc<Mutex<CompostBin>>;

/// Locks a bin (a poisoned lock is still the bin).
pub fn lock(bin: &BinHandle) -> MutexGuard<'_, CompostBin> {
    bin.lock().unwrap_or_else(|e| e.into_inner())
}

/// `checkSuperCompostItem(id)`.
pub fn is_super_compost_item(id: i32) -> bool {
    matches!(
        id,
        5982 | 2114
            | 5980
            | 6043
            | 6045
            | 6047
            | 6049
            | 6051
            | 5974
            | 5978
            | 5972
            | 247
            | 239
            | 6018
            | 2998
            | 261
            | 263
            | 265
            | 267
            | 269
            | 2481
            | 3000
            | 3049
            | 213
            | 211
            | 219
            | 217
            | 2485
            | 3051
            | 215
    )
}

impl CompostBin {
    pub fn new(bin: CompostBins) -> Self {
        Self {
            bin,
            items: Vec::new(),
            is_super_compost: true,
            is_tomatoes: true,
            is_closed: false,
            finished_time: 0,
            is_finished: false,
        }
    }

    /// `reset()`.
    pub fn reset(&mut self, h: &mut impl Host) -> Result<()> {
        self.items.clear();
        self.is_super_compost = true;
        self.is_tomatoes = true;
        self.is_closed = false;
        self.finished_time = 0;
        self.is_finished = false;
        self.update_bit(h)
    }

    /// `isFull()`.
    pub fn is_full(&self) -> bool {
        self.items.len() == 15
    }

    /// `close()`.
    pub fn close(&mut self, h: &mut impl Actions) -> Result<()> {
        self.is_closed = true;
        h.message("You close the compost bin.")?;
        h.audio(COMPOST_CLOSE)?;
        h.message("The contents have begun to rot.")?;
        let minutes = super::random_range(h, 35, 50)?;
        self.finished_time = h
            .now()?
            .wrapping_add(super::minutes_to_millis(i64::from(minutes)));
        self.update_bit(h)
    }

    /// `open()`.
    pub fn open(&mut self, h: &mut impl Actions) -> Result<()> {
        self.is_closed = false;
        h.audio(COMPOST_OPEN)?;
        h.message("You open the compost bin.")?;
        self.update_bit(h)
    }

    /// `takeItem()`: the item taken, if the bin held one.
    pub fn take_item(&mut self, h: &mut impl Actions) -> Result<Option<i32>> {
        if self.items.is_empty() {
            return Ok(None);
        }
        let item = self.items.remove(0);
        if self.items.is_empty() {
            self.is_finished = false;
            self.finished_time = 0;
            self.is_tomatoes = true;
            self.is_super_compost = true;
            self.is_closed = false;
        }
        h.audio(FARMING_SCOOP)?;
        self.update_bit(h)?;
        h.reward_xp(if self.is_super_compost { 8.5 } else { 4.5 })?;
        Ok(Some(item))
    }

    /// `isDefaultState()`.
    pub fn is_default_state(&self) -> bool {
        !self.is_finished && self.finished_time == 0 && self.items.is_empty()
    }

    /// `isReady()`.
    pub fn is_ready(&self, h: &mut impl Host) -> Result<bool> {
        Ok(h.now()? > self.finished_time && self.finished_time != 0)
    }

    /// `addItem(item: Int)`.
    pub fn add_id(&mut self, h: &mut impl Host, item: i32) -> Result<()> {
        if !self.is_full() {
            self.items.push(item);
            if !is_super_compost_item(item) {
                self.is_super_compost = false;
            }
            if item != TOMATO {
                self.is_tomatoes = false;
            }
        }
        self.update_bit(h)
    }

    /// `addItem(item: Item)`.
    pub fn add_item(&mut self, h: &mut impl Actions, id: i32, amount: i32) -> Result<()> {
        let remaining = 15 - self.items.len() as i32;
        let amount = if amount > remaining {
            remaining
        } else {
            amount
        };
        for _ in 0..amount.max(0) {
            h.audio(FARMING_PUTIN)?;
            self.add_id(h, id)?;
        }
        Ok(())
    }

    /// `updateBit()`.
    pub fn update_bit(&self, h: &mut impl Host) -> Result<()> {
        let varbit = self.bin.varbit();
        if self.items.is_empty() {
            return h.set_varbit(varbit, 0);
        }
        if self.is_closed {
            h.set_varbit(varbit, 0x40)
        } else if self.is_finished {
            let mut value = if self.items.len() == 15 { 15 } else { 14 };
            if self.is_tomatoes {
                value += 0x80;
            } else if self.is_super_compost {
                value += 0x20;
            }
            h.set_varbit(varbit, value)
        } else {
            let mut value = self.items.len() as i32;
            if self.is_tomatoes {
                value += 0x80;
            }
            h.set_varbit(varbit, value)
        }
    }

    /// `save(root)`.
    pub fn save(&self, root: &mut Json) -> Result<()> {
        let mut b = Json::object();
        let mut put = |k: &str, v: Json| b.put(k, v).map(|_| ()).map_err(|_| Error::Cast);
        put("isSuper", Json::Bool(self.is_super_compost))?;
        put(
            "items",
            Json::Array(
                self.items
                    .iter()
                    .map(|i| Json::Int(i64::from(*i)))
                    .collect(),
            ),
        )?;
        put("finishTime", Json::Int(self.finished_time))?;
        put("isTomato", Json::Bool(self.is_tomatoes))?;
        put("isClosed", Json::Bool(self.is_closed))?;
        put("isFinished", Json::Bool(self.is_finished))?;
        root.put("binData", b).map(|_| ()).map_err(|_| Error::Cast)
    }

    /// `parse(_data)`.
    pub fn parse(&mut self, h: &mut impl Host, data: &Json) -> Result<()> {
        let boolean = |key: &str| -> Result<Option<bool>> {
            match data.get(key) {
                None => Ok(None),
                Some(Json::Bool(v)) => Ok(Some(*v)),
                Some(Json::Null) => Err(Error::Null),
                Some(_) => Err(Error::Cast),
            }
        };
        // `isSuper` is read (and cast) but not used.
        boolean("isSuper")?;
        match data.get("items") {
            None => {}
            Some(Json::Array(rows)) => {
                for row in rows {
                    let id =
                        rs09_game_core::java_string::parse_i32(&row.text()).ok_or(Error::Number)?;
                    self.add_id(h, id)?;
                }
            }
            Some(Json::Null) => return Err(Error::Null),
            Some(_) => return Err(Error::Cast),
        }
        if let Some(v) = data.get("finishTime") {
            self.finished_time =
                rs09_game_core::java_string::parse_i64(&v.text()).ok_or(Error::Number)?;
        }
        if let Some(v) = boolean("isTomato")? {
            self.is_tomatoes = v;
        }
        if let Some(v) = boolean("isClosed")? {
            self.is_closed = v;
        }
        if let Some(v) = boolean("isFinished")? {
            self.is_finished = v;
        }
        self.update_bit(h)
    }

    /// `finish()`.
    pub fn finish(&mut self) {
        let to = if self.is_tomatoes {
            ROTTEN_TOMATO
        } else if self.is_super_compost {
            actions::SUPERCOMPOST
        } else {
            actions::COMPOST
        };
        self.items.iter_mut().for_each(|i| *i = to);
        self.is_finished = true;
    }

    /// `convert()`.
    pub fn convert(&mut self, h: &mut impl Host) -> Result<()> {
        if !self.is_super_compost {
            self.items
                .iter_mut()
                .for_each(|i| *i = actions::SUPERCOMPOST);
            self.is_super_compost = true;
            self.update_bit(h)?;
        }
        Ok(())
    }
}

/// The timer's fields: `binMap`.
#[derive(Clone, Debug, Default)]
pub struct Compost {
    pub bins: Vec<(CompostBins, BinHandle)>,
}

impl Compost {
    /// `getBin(bin)`: the map's bin, or a new one put in the map.
    pub fn get_bin(&mut self, bin: CompostBins) -> BinHandle {
        if let Some((_, b)) = self.bins.iter().find(|(k, _)| *k == bin) {
            return b.clone();
        }
        let b = Arc::new(Mutex::new(CompostBin::new(bin)));
        self.bins.push((bin, b.clone()));
        b
    }

    /// `getInitialRunDelay()`.
    pub fn initial_delay() -> i32 {
        1
    }

    /// `run(entity)`: whether the timer runs again.
    pub fn run(&mut self, h: &mut impl Host) -> Result<bool> {
        let mut remove = Vec::new();
        for (key, bin) in &self.bins {
            let mut b = lock(bin);
            if b.is_ready(h)? && !b.is_finished {
                b.finish();
            } else if b.is_default_state() {
                remove.push(*key);
            }
        }
        self.bins.retain(|(k, _)| !remove.contains(k));
        Ok(!self.bins.is_empty())
    }

    /// `save(root, entity)`.
    pub fn save(&self, root: &mut Json) -> Result<()> {
        let mut bins = Vec::new();
        for (key, bin) in &self.bins {
            let mut b = Json::object();
            b.put("bin-ordinal", Json::Int(i64::from(key.ordinal())))
                .map_err(|_| Error::Cast)?;
            lock(bin).save(&mut b)?;
            bins.push(b);
        }
        root.put("bins", Json::Array(bins))
            .map(|_| ())
            .map_err(|_| Error::Cast)
    }

    /// `parse(root, entity)`.
    pub fn parse(&mut self, h: &mut impl Host, root: &Json) -> Result<()> {
        let rows = match root.get("bins") {
            Some(Json::Array(rows)) => rows,
            None | Some(Json::Null) => return Err(Error::Null),
            Some(_) => return Err(Error::Cast),
        };
        for row in rows {
            match row {
                Json::Object(_) => {}
                Json::Null => return Err(Error::Null),
                _ => return Err(Error::Cast),
            }
            let text = row.get("bin-ordinal").unwrap_or(&Json::Null).text();
            let ordinal = rs09_game_core::java_string::parse_i32(&text).ok_or(Error::Number)?;
            let key = usize::try_from(ordinal)
                .ok()
                .and_then(|i| CompostBins::ALL.get(i).copied())
                .ok_or(Error::Index)?;
            let b = Arc::new(Mutex::new(CompostBin::new(key)));
            // `binMap[cBin] = it` replaces an earlier entry in place.
            match self.bins.iter_mut().find(|(k, _)| *k == key) {
                Some(entry) => entry.1 = b.clone(),
                None => self.bins.push((key, b.clone())),
            }
            let data = match row.get("binData") {
                Some(d @ Json::Object(_)) => d,
                None | Some(Json::Null) => return Err(Error::Null),
                Some(_) => return Err(Error::Cast),
            };
            lock(&b).parse(h, data)?;
        }
        Ok(())
    }
}

/// `getBinForPlayer(player)`: `getOrStartTimer<Compost>` (`slot` is the
/// player's running timer; a start is reported to the host) and its bin.
pub fn bin_for_player(
    h: &mut impl Actions,
    slot: &mut Option<Compost>,
    bin: CompostBins,
) -> Result<BinHandle> {
    if slot.is_none() {
        h.start_compost()?;
        *slot = Some(Compost::default());
    }
    Ok(slot.as_mut().ok_or(Error::Null)?.get_bin(bin))
}

/// `CompostBinOptionHandler.handle`.
pub fn option(
    h: &mut impl Actions,
    slot: &mut Option<Compost>,
    object: i32,
    option: &str,
) -> Result<bool> {
    let Some(c_bin) = CompostBins::for_object(h, object)? else {
        return Ok(false);
    };
    let handle = bin_for_player(h, slot, c_bin)?;
    let mut bin = lock(&handle);
    match option {
        "close" => {
            if !bin.is_full() {
                h.message("This shouldn't be happening. Report this.")?;
            } else {
                bin.close(h)?;
            }
        }
        "open" => {
            if !bin.is_finished {
                h.message("I should probably wait until it is done to open it.")?;
            } else {
                bin.open(h)?;
            }
        }
        "take-tomato" => {
            if !bin.is_tomatoes || !bin.is_finished {
                h.message("This shouldn't be happening. Report this.")?;
            } else if h.inventory_full()? {
                h.message("You don't have enough inventory space to do this.")?;
            } else if let Some(reward) = bin.take_item(h)? {
                h.inventory_add(reward, 1)?;
            }
        }
        _ => {}
    }
    Ok(true)
}

/// `UseWithBinHandler.loadNodes()`.
pub fn allowed_nodes() -> Vec<i32> {
    let mut out: Vec<i32> = Plantable::all()
        .map(|p| p.row().harvest_item)
        .filter(|i| *i != SCARECROW)
        .collect();
    out.extend([
        COCONUT_SHELL,
        actions::WEEDS,
        COMPOST_POTION4,
        COMPOST_POTION3,
        COMPOST_POTION2,
        COMPOST_POTION1,
        actions::BUCKET,
    ]);
    out
}

/// What a bin pulse does.
#[derive(Clone, Debug)]
pub enum BinPulseKind {
    /// A compost potion on a bin of finished compost.
    Potion,
    /// A bucket scooping the bin.
    Scoop,
    /// An item put in the bin.
    Fill,
}

/// A submitted bin pulse: the bin it captured, the used item and its
/// `delay` field.
#[derive(Clone, Debug)]
pub struct BinPulse {
    pub kind: BinPulseKind,
    pub bin: BinHandle,
    pub item: (i32, i32),
    pub delay: i32,
}

impl BinPulse {
    pub fn class(&self) -> &'static str {
        match self.kind {
            BinPulseKind::Potion => {
                "content.global.skill.farming.UseWithBinHandler$defineListeners$1$1"
            }
            BinPulseKind::Scoop => {
                "content.global.skill.farming.UseWithBinHandler$defineListeners$1$2"
            }
            BinPulseKind::Fill => {
                "content.global.skill.farming.UseWithBinHandler$defineListeners$1$3"
            }
        }
    }

    /// `pulse()`: true when the pulse is done.
    pub fn pulse(&mut self, h: &mut impl Actions) -> Result<bool> {
        let (id, amount) = self.item;
        let mut bin = lock(&self.bin);
        match self.kind {
            BinPulseKind::Potion => {
                if h.remove_item(id, amount)? {
                    bin.convert(h)?;
                    let next = if id != COMPOST_POTION1 {
                        id + 2
                    } else {
                        actions::VIAL
                    };
                    h.add_item(next, 1)?;
                }
                Ok(true)
            }
            BinPulseKind::Scoop => {
                if !h.in_inventory(id, amount)? {
                    return Ok(true);
                }
                h.animate(SCOOP_ANIM)?;
                let item = bin.take_item(h)?;
                if let Some(taken) = item
                    && h.remove_item(id, amount)?
                {
                    h.inventory_add(taken, 1)?;
                }
                Ok(item.is_none() || !h.in_inventory(id, amount)?)
            }
            BinPulseKind::Fill => {
                h.animate(FILL_ANIM)?;
                if h.remove_item(id, amount)? {
                    bin.add_item(h, id, amount)?;
                }
                Ok(bin.is_full() || h.amount_in_inventory(id)? == 0)
            }
        }
    }
}

/// `UseWithBinHandler`'s `onUseWith` lambda: `used` the inventory item (id,
/// amount), `object` the bin.
pub fn use_with(
    h: &mut impl Actions,
    slot: &mut Option<Compost>,
    used: (i32, i32),
    object: i32,
) -> Result<bool> {
    let Some(c_bin) = CompostBins::for_object(h, object)? else {
        return Ok(true);
    };
    let handle = bin_for_player(h, slot, c_bin)?;
    let (is_super, is_finished, is_closed, is_full) = {
        let b = lock(&handle);
        (b.is_super_compost, b.is_finished, b.is_closed, b.is_full())
    };
    let pulse = |h: &mut _, kind, anim| -> Result<BinPulse> {
        let delay = Actions::animation_duration(h, anim)?;
        Ok(BinPulse {
            kind,
            bin: handle.clone(),
            item: used,
            delay,
        })
    };
    match used.0 {
        COMPOST_POTION1 | COMPOST_POTION2 | COMPOST_POTION3 | COMPOST_POTION4 => {
            if !is_super && is_finished && !is_closed {
                h.animate(POTION_ANIM)?;
                let p = pulse(h, BinPulseKind::Potion, POTION_ANIM)?;
                h.submit_bin(p)?;
            } else {
                h.dialogue("You can only do this with an open bin of finished regular compost.")?;
            }
        }
        actions::BUCKET => {
            if is_finished && !is_closed {
                let p = pulse(h, BinPulseKind::Scoop, SCOOP_ANIM)?;
                h.submit_bin(p)?;
            } else {
                h.dialogue("You can only scoop an opened bin of finished compost.")?;
            }
        }
        _ => {
            if is_full {
                h.message("This compost bin is already full.")?;
                return Ok(true);
            } else if !is_finished {
                let p = pulse(h, BinPulseKind::Fill, FILL_ANIM)?;
                h.submit_bin(p)?;
            } else {
                h.dialogue(
                    "The compost bin must be empty of compost before you can put new items in it.",
                )?;
            }
        }
    }
    Ok(true)
}
