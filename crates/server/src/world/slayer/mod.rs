//! The slayer skill (`content.global.skill.slayer`): its data (`Tasks`,
//! `Master`), the player's flags (`SlayerFlags`), the manager's save, parse,
//! kill hook and task assignment (`SlayerManager`, `SlayerUtils`).
//!
//! Differential corpus: `fixtures/slayer` (oracle/slayer), replayed by
//! `tests/slayer.rs`. docs/slayer.md says what is ported and bound live.
pub mod combat;
pub mod data;
pub mod flags;
pub mod manager;
pub mod rewards;

pub use data::{Master, Task};
pub use flags::Flags;
pub use manager::{Host, Manager};

/// The Java failures the slayer classes can end in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A null dereference or a null non-null argument.
    Null,
    /// An array index out of range (`values()[ordinal]`).
    Index,
    /// `Integer.parseInt` rejected a text.
    Number,
    /// A cast to the wrong type.
    Cast,
    /// A host service failed.
    Host(String),
}

pub type Result<T> = std::result::Result<T, Error>;
