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
    /// Players who left the world whose manager and zone are dropped once
    /// no teardown pulse of their house is pending ([`Live::house_reclaim`]).
    pub retired: std::collections::BTreeSet<Node>,
    /// Building and removing furniture (super::furnish).
    pub furnishing: super::furnish::Furnishing,
    /// BoneOfferPlugin's running pulses (super::chapel).
    pub offerings: Vec<(
        crate::pulses::Handle,
        super::P,
        crate::world::construction::chapel::Offering,
    )>,
    /// LecternPlugin's, TeleTabInterface's and TelescopePlugin's running
    /// pulses (super::study).
    pub study: Vec<(crate::pulses::Handle, super::P, super::study::StudyTask)>,
    /// StaySeated's timers, as world pulses (super::workshop).
    pub seated: Vec<(crate::pulses::Handle, super::P)>,
    /// ClimbPohLadder's 1-tick climbs, as world pulses (super::stairs).
    /// ChairBenchPlugin's and FireplacePlugin's running pulses
    /// (super::seats).
    pub seats: Vec<(crate::pulses::Handle, super::P, super::seats::SeatTask)>,
    pub climbs: Vec<(
        crate::pulses::Handle,
        super::P,
        i32,
        crate::world::doors::Handle,
    )>,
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
            // The save view starts as the parsed manager, so a save before
            // any change writes the loaded house back, not a fresh one.
            let saved = manager.saved();
            if let Err(e) = self
                .inner
                .with_profile(p, |profile| profile.persisted.house = saved)
            {
                self.inner
                    .log_line(format!("HouseManager save view after the load: {e:?}"));
            }
            self.inner
                .houses
                .managers
                .insert(p.node(), House::new(manager));
        }
    }

    /// A player left the world: its HouseManager and HouseZone go once its
    /// house's teardown pulse (HouseZone.leave at logout) has run, which
    /// still finds the zone through the owner's manager.
    pub fn house_logout(&mut self, node: Node) {
        self.inner.houses.pending.remove(&node);
        self.inner.houses.visits.logout.remove(&node);
        self.inner.houses.retired.insert(node);
        self.house_reclaim();
    }

    /// Drops the manager, zone and servant record of every player who left
    /// whose house has no teardown or servant pulse pending and no servant
    /// NPC left in the world.
    pub fn house_reclaim(&mut self) {
        let houses = &mut self.inner.houses;
        let retired: Vec<Node> = houses.retired.iter().copied().collect();
        for node in retired {
            // Busy while a teardown or servant pulse of the house is pending
            // or its servant NPC is still in the world.
            let busy = houses.managers.get(&node).is_some_and(|house| {
                houses
                    .visits
                    .pulses
                    .iter()
                    .any(|(_, pending)| match pending {
                        super::house::Pending::Teardown(h, ..)
                        | super::house::Pending::Spawn(_, h)
                        | super::house::Pending::Return(_, h, ..) => h.same(house),
                        super::house::Pending::Close(_) => false,
                    })
                    || houses
                        .visits
                        .servants
                        .iter()
                        .any(|s| s.house.same(house) && s.npc.is_some())
            });
            if busy {
                continue;
            }
            if let Some(house) = houses.managers.get(&node) {
                // Its servant record (the NPC is gone, nothing pending).
                houses.visits.servants.retain(|s| !s.house.same(house));
            }
            houses.managers.remove(&node);
            houses.visits.zones.remove(&node);
            houses.retired.remove(&node);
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
