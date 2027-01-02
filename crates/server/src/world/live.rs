//! The live world: the tick driver ([`super::driver`]), the login
//! ([`super::login`]), the repository, social and the canonical players bound
//! to a running server (`rs09-server --world`).
//!
//! What this module is:
//!
//! - [`boot`]: the native start-up ([`crate::startup::sequence`]) over a world
//!   directory assembled from the data directory, the cache and the saves
//!   directory, and the canonical world built from what it loaded.
//! - [`host`]: the production [`super::driver::Host`],
//!   [`super::repository::Host`] and [`super::login::Host`] over that world
//!   (the shape of the test bindings in `tests/world_login.rs` and
//!   `tests/world_login/tick_driver.rs`, with every replayed stand-in replaced
//!   by a native library or by a named "not ported" answer).
//! - [`inner`]: the canonical state those hosts answer from, the interface
//!   context, the social services and the contexts of the player's own
//!   libraries (skills, Settings, equipment, interaction options, the save
//!   file).
//! - [`walk`]: walking on the canonical actor state (`player_walk`), the
//!   cache scene for collision, `Player.tick`'s entity part and the player
//!   update masks.
//! - [`server`]: the 600 ms worker loop, the transport gate
//!   ([`super::session::World`]), the saver thread and [`server::run`], which
//!   `main.rs` calls for `--world`.
//! - [`ground_items`]: ground items (the manager, the start-up's spawns,
//!   ground item options and pickup, drops).
//! - [`not_ported`]: the registry of named answers for systems without a
//!   port; each is listed in docs/live-world.md.
//!
//! This is a playable engine slice, not a complete server: content (login
//! listeners, plugins, quests, music, emotes, NPC behaviour, tutorial) is not
//! ported and is answered by name. See docs/live-world.md.
pub mod activities;
pub mod appearance;
pub mod bank;
pub mod banks;
pub mod barcrawl;
pub mod bedroom;
pub mod benches;
pub mod black_knights_fortress;
pub mod boot;
pub mod buttons;
pub mod chapel;
pub mod clock_tower;
pub mod combat;
pub mod commands;
pub mod construction;
pub mod content;
pub mod content_zones;
pub mod creature_of_fenkenstrain;
pub mod demon_slayer;
pub mod desert_treasure;
pub mod destination;
pub mod dig_site;
pub mod dragons;
pub mod draynor_manor;
pub mod ds_cutscene;
pub mod dsl_cutscene;
pub mod eating;
pub mod ectophial;
pub mod equipment;
pub mod ernest_the_chicken;
pub mod events;
pub mod familiars;
pub mod family_crest;
pub mod farming;
pub mod faults;
pub mod fishing_spots;
pub mod follow;
pub mod fremennik_trials;
pub mod furnish;
pub mod gd_cutscene;
pub mod ge;
pub mod global;
pub mod global_ui;
pub mod graphics;
pub mod graves;
pub mod ground;
pub mod ground_items;
pub mod halls;
pub mod heroes_quest;
pub mod horror_from_the_deep;
pub mod host;
pub mod house;
pub mod house_doors;
pub mod house_tablet;
pub mod imp_catcher;
pub mod inner;
pub mod interface_container;
pub mod items;
pub mod jungle_potion;
pub mod kitchen;
pub mod log_tap;
pub mod lost_city;
pub mod lost_tribe;
pub mod lunar_spells;
pub mod magic;
pub mod magic_plugins;
pub mod modern_spells;
pub mod monks_friend;
pub mod nature_spirit;
pub mod nechryael;
pub mod not_ported;
pub mod npc_contact;
pub mod npc_life;
pub mod npcs;
pub mod pirates_treasure;
pub mod plague_city;
pub mod portal_chamber;
pub mod ported;
pub mod quests;
pub mod region_zones;
pub mod regions;
pub mod restless_ghost;
pub mod rj_cutscene;
pub mod rock_crab;
pub mod rooms;
pub mod round;
pub mod runtime_npcs;
pub mod scenery;
pub mod scorpion_catcher;
pub mod scripts;
pub mod seats;
pub mod servants;
pub mod server;
pub mod shield_of_arrav;
pub mod shopping;
pub mod skillcapes;
pub mod slayer;
pub mod spellbook_swap;
pub mod stairs;
pub mod storage;
pub mod study;
pub mod subclasses;
pub mod system;
pub mod tabs;
pub mod talk;
pub mod tears_of_guthix;
#[cfg(feature = "test-hooks")]
pub mod test_hooks;
pub mod timers;
pub mod trading;
pub mod tree_gnome_village;
pub mod troll_stronghold;
pub mod tutorial;
pub mod vampire_slayer;
pub mod walk;
pub mod wall_beast;
pub mod waterfall_quest;
pub mod witchs_house;
pub mod workshop;

use super::player_walk::NodeHandle;
use std::hash::{Hash, Hasher};

/// A player of the live world: the canonical actor's retained node handle.
/// Equality is the handle's (one allocation per actor); the hash is its node
/// id, which equal handles share.
#[derive(Clone, PartialEq, Eq)]
pub struct P(pub NodeHandle);
impl Hash for P {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.node.hash(state);
    }
}
impl std::fmt::Debug for P {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "P({})", self.0.node)
    }
}
impl P {
    pub fn node(&self) -> usize {
        self.0.node
    }
}

/// A session of the transport, by number.
pub type SessionId = u64;

/// `System.currentTimeMillis()`.
pub fn now_millis() -> i64 {
    crate::runtime::wall_clock()
}
