//! The slayer skill (world/slayer) bound to the live world.
//!
//! - `SlayerManager.login` (a login listener): a fresh manager per player,
//!   kept in [`SlayerWorld`], and its `NPCKilled` hook on the player.
//! - The `slayer` section of the save file: `savePlayer`/`parsePlayer`, the
//!   fourth persist-player hook (inner.rs `Rest`).
//! - The kill hook (`SlayerManager.process`): the task count, the slayer
//!   experience, the streak and the points with their messages.
//!
//! Every call the slayer classes make outside themselves is answered by the
//! live library that owns it ([`LiveSlayer`]); the ones with no live port
//! (the achievement diary's `finishTask`, the Fist of Guthix gloves'
//! charges) are named refusals.
use super::{P, host::Live};
use crate::world::{
    content_api as api,
    player_walk::Node,
    slayer::{self, Error, Manager, Master, Result},
};
use std::collections::HashMap;

/// The persist-player class this binding answers.
pub const CLASS: &str = "content.global.skill.slayer.SlayerManager";

/// The players' managers (`getAttribute(player, "slayer-manager")`).
#[derive(Default)]
pub struct SlayerWorld {
    pub managers: HashMap<Node, Manager>,
}

/// The slayer classes' host over the live world, for one player and (for the
/// kill hook) one killed NPC.
pub struct LiveSlayer<'a> {
    pub live: &'a mut Live,
    pub p: P,
    /// The killed NPC.
    pub npc: Option<Node>,
}

fn host(e: impl std::fmt::Debug) -> Error {
    Error::Host(format!("{e:?}"))
}
fn refused<T>(what: &str) -> Result<T> {
    Err(match crate::world::content::refused(what) {
        crate::world::dialogue::Error::Binding(text) => Error::Host(text),
        other => Error::Host(other.to_string()),
    })
}

/// A slayer error as the dialogue library's: the Java failures as
/// themselves, a host failure or refusal as a binding failure with its text.
pub fn dialogue_error(e: Error) -> crate::world::dialogue::Error {
    use crate::world::dialogue::Error as D;
    match e {
        Error::Null => D::Null,
        Error::Index => D::Index,
        Error::Number => D::Number,
        Error::Cast => D::Cast,
        Error::Host(text) => D::Binding(text),
    }
}

impl LiveSlayer<'_> {
    fn api<T>(
        &mut self,
        f: impl FnOnce(
            &mut super::ported::content_api::LiveApi<'_>,
            &super::ported::content_api::Node,
        ) -> api::Result<T>,
    ) -> Result<T> {
        let node = self.live.content_api_player(&self.p.0).map_err(host)?;
        self.live.with_content_api(|h| f(h, &node)).map_err(host)
    }
}

impl slayer::Host for LiveSlayer<'_> {
    fn instance(&mut self) -> Result<()> {
        Ok(())
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| Error::Host("RANDOM.nextInt: bound must be positive".into()))
    }
    fn slayer_level(&mut self) -> Result<i32> {
        let p = self.p.clone();
        self.live
            .with_skills(&p, |skills, ctx| {
                skills.level(slayer::manager::SLAYER, false, ctx)
            })
            .map_err(host)?
            .map_err(host)
    }
    fn combat_level(&mut self) -> Result<i32> {
        self.live
            .inner
            .with_profile(&self.p, |profile| profile.properties.combat_level)
            .map_err(host)
    }
    fn quest_requirement(&mut self, quest: &str) -> Result<bool> {
        self.api(|h, p| api::quests::has_quest_requirement(h, p, quest, false))
    }
    fn finish_diary_task(&mut self, _: &str, _: i32, _: i32) -> Result<()> {
        refused("AchievementDiaryManager.finishTask from a slayer assignment (diary content)")
    }
    fn set_varp(&mut self, varp: i32, value: i32) -> Result<()> {
        // ContentAPI setVarp: the player's varp maps and the varp packet.
        let p = self.p.clone();
        let set = self
            .live
            .inner
            .variables(&p, |ctx, owner| {
                api::vars::set_varp(ctx, owner, varp, value, false)
            })
            .map_err(host);
        self.live.inner.drain(&p);
        set
    }
    fn npc_name(&mut self, id: i32) -> Result<Option<String>> {
        self.live.npc_definition_name(id).map_err(host)
    }
    fn in_equipment(&mut self, id: i32) -> Result<bool> {
        self.api(|h, p| api::items::in_equipment(h, p, id, 1))
    }
    fn update_fog_charges(&mut self) -> Result<()> {
        refused("FOGGlovesManager.updateCharges (Fist of Guthix gloves)")
    }
    fn npc_max_lifepoints(&mut self) -> Result<i32> {
        let npc = self.npc.ok_or(Error::Null)?;
        let row = self.live.inner.npcs.rows.get(&npc).ok_or(Error::Null)?;
        Ok(row.static_levels[3])
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        self.api(|h, p| api::services::reward_xp(h, p, skill, xp))
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(host)
    }
    fn send_messages(&mut self, lines: &[String]) -> Result<()> {
        for line in lines {
            self.live.inner.message(&self.p, line).map_err(host)?;
        }
        Ok(())
    }
    fn spell_book(&mut self) -> Result<i32> {
        self.live
            .inner
            .with_profile(&self.p, |profile| profile.spell_book)
            .map_err(host)
    }
}

impl Live {
    /// Runs `f` on the player's manager with the live host. A player the
    /// login listener never reached has none: `getAttribute`'s default, a
    /// fresh manager, is used and dropped, as in the original.
    pub fn with_slayer<T>(
        &mut self,
        p: &P,
        npc: Option<Node>,
        f: impl FnOnce(&mut Manager, &mut LiveSlayer<'_>) -> Result<T>,
    ) -> Result<T> {
        let node = p.node();
        let stored = self.inner.slayer.managers.remove(&node);
        let had = stored.is_some();
        let mut manager = stored.unwrap_or_default();
        let result = f(
            &mut manager,
            &mut LiveSlayer {
                live: self,
                p: p.clone(),
                npc,
            },
        );
        if had {
            self.inner.slayer.managers.insert(node, manager);
        }
        result
    }

    /// `SlayerManager.login(player)`: a new manager for the player and its
    /// `NPCKilled` hook.
    pub fn slayer_login(&mut self, p: &P) {
        self.inner
            .slayer
            .managers
            .insert(p.node(), Manager::default());
        self.inner.hook_entity(
            p.node(),
            crate::world::entity_events::EventClass::NpcKill,
            super::events::LiveHook::Slayer,
        );
    }

    /// The kill hook: `SlayerManager.process(player, NPCKillEvent(npc))`.
    pub fn slayer_kill(&mut self, p: &P, npc: Node) -> Result<()> {
        let id = self
            .inner
            .npcs
            .rows
            .get(&npc)
            .map(|row| row.id)
            .ok_or(Error::Null)?;
        self.with_slayer(p, Some(npc), |m, h| m.process(h, id))
    }

    /// `SlayerManager.getInstance(player).flags`: a fresh manager's for a
    /// player the login listener never reached.
    pub fn slayer_flags(&self, p: &P) -> slayer::Flags {
        self.inner
            .slayer
            .managers
            .get(&p.node())
            .map(|m| m.flags.clone())
            .unwrap_or_default()
    }

    /// The player's manager, read (a copy).
    pub fn slayer_manager(&self, p: &P) -> Option<Manager> {
        self.inner.slayer.managers.get(&p.node()).cloned()
    }

    /// `SlayerManager.getInstance(player).generate(master)`.
    pub fn slayer_generate(&mut self, p: &P, master: Master) -> Result<()> {
        self.with_slayer(p, None, |m, h| m.generate(h, master))
    }
}

/// The index of SlayerManager among the persist-player hooks
/// (`scan.listeners.persistPlayer`), if the scan lists it.
pub fn hook_index() -> Option<usize> {
    crate::startup::scan::section("listeners.persistPlayer")
        .iter()
        .position(|class| *class == CLASS)
}

/// The host of the save hooks: they call nothing outside the manager but
/// `getInstance` (whose manager is the caller's).
pub struct Recorded;

impl slayer::Host for Recorded {
    fn instance(&mut self) -> Result<()> {
        Ok(())
    }
    fn next_int(&mut self, _: i32) -> Result<i32> {
        unreachable!("the save hooks draw nothing")
    }
    fn slayer_level(&mut self) -> Result<i32> {
        unreachable!("the save hooks read no level")
    }
    fn combat_level(&mut self) -> Result<i32> {
        unreachable!("the save hooks read no level")
    }
    fn quest_requirement(&mut self, _: &str) -> Result<bool> {
        unreachable!("the save hooks read no quest")
    }
    fn finish_diary_task(&mut self, _: &str, _: i32, _: i32) -> Result<()> {
        unreachable!("the save hooks finish no diary task")
    }
    fn set_varp(&mut self, _: i32, _: i32) -> Result<()> {
        unreachable!("the save hooks send no varp")
    }
    fn npc_name(&mut self, _: i32) -> Result<Option<String>> {
        unreachable!("the save hooks read no name")
    }
    fn in_equipment(&mut self, _: i32) -> Result<bool> {
        unreachable!("the save hooks read no equipment")
    }
    fn update_fog_charges(&mut self) -> Result<()> {
        unreachable!("the save hooks charge no gloves")
    }
    fn npc_max_lifepoints(&mut self) -> Result<i32> {
        unreachable!("the save hooks read no NPC")
    }
    fn reward_xp(&mut self, _: i32, _: f64) -> Result<()> {
        unreachable!("the save hooks reward nothing")
    }
    fn send_message(&mut self, _: &str) -> Result<()> {
        unreachable!("the save hooks send no message")
    }
    fn send_messages(&mut self, _: &[String]) -> Result<()> {
        unreachable!("the save hooks send no message")
    }
    fn spell_book(&mut self) -> Result<i32> {
        unreachable!("the save hooks read no spell book")
    }
}

/// A slayer failure as the save file's error.
pub fn save_error(e: Error) -> crate::player::save::Error {
    use crate::player::save::Error as S;
    match e {
        Error::Null => S::Null,
        Error::Index => S::Index,
        Error::Number => S::Number,
        Error::Cast => S::Type,
        Error::Host(s) => S::Host(s),
    }
}
