//! The summoning skill around the familiar framework (`world::familiars`):
//! pouch and scroll creation at an obelisk and renewing points
//! (`SummoningCreator`, `SummoningCreationPlugin`, `ObeliskOptionPlugin`,
//! the creation members of `SummoningPouch` and `SummoningScroll`).
//!
//! Differential corpus: `fixtures/summoning` (oracle/summoning), replayed by
//! `tests/summoning.rs`. See docs/summoning.md.
pub mod creation;
pub mod data;
