//! The summoning skill around the familiar framework (`world::familiars`):
//! pouch and scroll creation at an obelisk and renewing points
//! (`SummoningCreator`, `SummoningCreationPlugin`, `ObeliskOptionPlugin`,
//! the creation members of `SummoningPouch` and `SummoningScroll`), and
//! the beast of burden interface's buttons (`BurdenInterfacePlugin`), and
//! the Taverley training room's scenery (`SummoningTrainingRoom`), the
//! familiar classes of [`specials`], and the pets' feeding and item options
//! (`FamiliarFeedPlugin`, `FamiliarItemOptionPlugin`: [`pets`]).
//!
//! Differential corpus: `fixtures/summoning` (oracle/summoning), replayed by
//! `tests/summoning.rs`. See docs/summoning.md.
pub mod bogrog;
pub mod burden;
pub mod creation;
pub mod data;
pub mod dialogues;
pub mod fluffy;
pub mod incubator;
pub mod pets;
pub mod specials;
pub mod training_room;
