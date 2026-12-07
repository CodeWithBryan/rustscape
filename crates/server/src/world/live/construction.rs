//! The players' `HouseManager`s in the live world (world/construction).
//!
//! `PlayerSaveParser.parseHouse` runs inside the load ([`Rest::parse_house`]
//! of super::inner): the parse needs no world but the style's template
//! region, so the region ids it would load are kept and loaded right after
//! the load, with the manager installed for the player. A parse failure is
//! the load's own failure, as in the original. Every change the live world
//! makes to a manager is written back to the save view
//! (`profile.persisted.house`, what `PlayerSaver.saveHouseData` writes)
//! through [`Live::house_run`].
//!
//! [`Rest::parse_house`]: super::inner::Rest
use super::{P, host::Live};
use crate::{
    player::save,
    world::{
        construction::{self, Error, Host, house::Manager, visit::House},
        player_walk::Node,
    },
};
use rs09_game_core::java_json::Json;
use std::collections::BTreeMap;

/// The live world's houses.
#[derive(Default)]
pub struct HouseWorld {
    /// `player.getHouseManager()` of each player whose manager was parsed
    /// or changed (absent: a new HouseManager).
    pub managers: BTreeMap<Node, House>,
    /// A manager parsed by a load, with the template regions its rooms
    /// load, installed once the load ends.
    pub pending: BTreeMap<Node, (Manager, Vec<i32>)>,
    /// The houses' zones, logout listeners and pulses (super::house).
    pub visits: super::house::Visits,
}

/// The parse's host inside a load: the regions are kept for the world.
#[derive(Default)]
pub struct Deferred {
    pub regions: Vec<i32>,
}
impl Host for Deferred {
    fn region_load(&mut self, region: i32) -> construction::Result<()> {
        self.regions.push(region);
        Ok(())
    }
    fn log(&mut self, origin: &str, level: &str, message: &str) {
        eprintln!("[live] {origin} {level} {message}");
    }
    fn static_level(&mut self, _: i32) -> construction::Result<i32> {
        // HouseManager.parse reads no level.
        Err(Error::Service("a level read while a save is parsed".into()))
    }
}

/// The original exception family of a construction failure, as the save
/// parser reports it.
pub fn save_error(error: Error) -> save::Error {
    match error {
        Error::Null => save::Error::Null,
        Error::Index => save::Error::Index,
        Error::Cast => save::Error::Type,
        Error::NumberFormat => save::Error::Number,
        Error::IllegalArgument => save::Error::Host("IllegalArgumentException".into()),
        Error::Service(what) => save::Error::Host(what),
    }
}

/// `HouseManager.parse(data)` during a load.
pub fn parse(data: &Json) -> save::Result<(Manager, Vec<i32>)> {
    let mut manager = Manager::default();
    let mut host = Deferred::default();
    manager.parse(&mut host, data).map_err(save_error)?;
    Ok((manager, host.regions))
}

/// The live answers of a construction host for one player.
pub struct LiveHouse<'a> {
    pub live: &'a mut Live,
    pub player: P,
}
impl Host for LiveHouse<'_> {
    fn region_load(&mut self, region: i32) -> construction::Result<()> {
        // `RegionManager.forId(id)` then `Region.load(region)`: the scene
        // loads the region's map on first use.
        self.live.region(region);
        Ok(())
    }
    fn log(&mut self, origin: &str, level: &str, message: &str) {
        self.live
            .inner
            .log_line(format!("{origin} {level} {message}"));
    }
    fn static_level(&mut self, skill: i32) -> construction::Result<i32> {
        self.live
            .inner
            .with_profile(&self.player, |profile| {
                usize::try_from(skill)
                    .ok()
                    .and_then(|slot| profile.skills.static_levels.get(slot).copied())
            })
            .map_err(|e| Error::Service(format!("{e:?}")))?
            .ok_or(Error::Index)
    }
}

impl Live {
    /// A save's parsed manager, installed after its load: the template
    /// regions its rooms loaded are loaded now.
    pub fn house_install(&mut self, p: &P) {
        if let Some((manager, regions)) = self.inner.houses.pending.remove(&p.node()) {
            for region in regions {
                self.region(region);
            }
            self.inner
                .houses
                .managers
                .insert(p.node(), House::new(manager));
        }
    }

    /// Runs `f` on the player's HouseManager (a new one if the player has
    /// none yet), then writes the manager back to the save view.
    pub fn house_run<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Manager, &mut LiveHouse<'_>) -> construction::Result<T>,
    ) -> construction::Result<T> {
        let house = self.house_of(p);
        let mut manager = house.manager.read().clone();
        let out = f(
            &mut manager,
            &mut LiveHouse {
                live: self,
                player: p.clone(),
            },
        );
        let saved = manager.saved();
        *house.manager.write() = manager;
        self.inner
            .with_profile(p, |profile| profile.persisted.house = saved)
            .map_err(|e| Error::Service(format!("{e:?}")))?;
        out
    }

    /// Reads the player's HouseManager (a new one if the player has none).
    pub fn house_read<T>(&self, p: &P, f: impl FnOnce(&Manager) -> T) -> T {
        match self.inner.houses.managers.get(&p.node()) {
            Some(house) => f(&house.manager.read()),
            None => f(&Manager::default()),
        }
    }
}
