//! The Mage Training Arena in the live world (`world::mta`, corpus
//! `fixtures/mta`; MTAListeners: the `mta-` cases of
//! `fixtures/modern-spells`).
//!
//! Held here: the arena's statics ([`MtaWorld::statics`]). Installed when
//! `MageTrainingArenaPlugin` is in the class scan: the Alchemists'
//! Playground's prices, shuffled as `AlchemistZone.configure` does
//! (`Collections.shuffle`'s draws from the shared generator), which
//! MTAListeners' playground alchemy reads with the free convert.
use super::super::host::Live;
use crate::world::mta;

/// The arena's statics (players and NPCs by node).
#[derive(Default)]
pub struct MtaWorld {
    /// `MageTrainingArenaPlugin` was installed (the class is in the scan).
    pub installed: bool,
    pub statics: mta::Statics<usize, usize>,
}

impl Live {
    /// `MageTrainingArenaPlugin.newInstance`'s parts bound here (see the
    /// module), when the class is in the scan.
    pub fn install_mta(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&mta::PLUGIN_CLASS) {
            return Ok(());
        }
        let generators = &mut self.inner.generators;
        let costs = mta::alchemist::shuffled_costs(|bound| {
            generators
                .shared_next_int(bound)
                .ok_or_else(|| mta::Error::Binding("Collections.shuffle bound".into()))
        })
        .map_err(|e| format!("{}: {e:?}", mta::alchemist::CLASS))?;
        self.round.mta.statics.alchemist.costs = costs;
        self.round.mta.installed = true;
        Ok(())
    }
}
