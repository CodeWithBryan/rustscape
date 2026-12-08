//! The summoning skill around the familiar framework (`world::familiars`):
//! pouch and scroll creation at an obelisk and renewing points
//! (`SummoningCreator`, `SummoningCreationPlugin`, `ObeliskOptionPlugin`,
//! the creation members of `SummoningPouch` and `SummoningScroll`), and
//! the beast of burden interface's buttons (`BurdenInterfacePlugin`), and
//! the Taverley training room's scenery (`SummoningTrainingRoom`).
//!
//! Differential corpus: `fixtures/summoning` (oracle/summoning), replayed by
//! `tests/summoning.rs`. See docs/summoning.md.
pub mod burden;
pub mod creation;
pub mod data;
pub mod specials;
pub mod training_room;
