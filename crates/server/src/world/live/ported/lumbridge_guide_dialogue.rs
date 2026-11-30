//! The live world's answers to `world::content::lumbridge::lumbridge_guide_dialogue::Host`
//! (content/region/misthalin/lumbridge/dialogue/LumbridgeGuideDialogue.kt).
//! Joined to the canonical player: `isStaff` (the profile's rights),
//! the native IronmanManager (`isIronman`, `getMode`, `setMode`), the
//! combat level as Properties.getCurrentCombatLevel (the NPC behaviour
//! host's read) and the Lumbridge diary's `finishTask` (as the eighth
//! round's diary join, world/live/subclasses.rs). Refused by name, listed in
//! docs/live-world.md: `ModeratorZone.teleport` (the P-Mod room is not
//! ported) and `Graphics.send` at a location (GraphicUpdateFlag has no
//! native chunk flag), so a de-iron stops at the spell, before the mode
//! changes. The live binding has no corpus of its own.
use super::super::{P, host::Live};
use crate::{
    player::{details::Rights, ironman::Mode},
    world::{
        content::lumbridge::lumbridge_guide_dialogue,
        dialogue::{Error, NodeHandle, Result},
        doors::Location,
        npc_behaviour as nb,
        player_managers::diary,
    },
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

fn refused(what: &str) -> Error {
    crate::world::content::refused(&format!("{what} (LumbridgeGuideDialogue)"))
}

impl Live {
    /// A player of this world, or the ClassCastException of a node that is
    /// not one.
    fn guide_player(&self, player: &NodeHandle) -> Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(Error::Cast)
        }
    }
}

/// The index of the quest class of a Quests constant the Guide names
/// (CooksAssistant.kt and SheepShearer.kt, `Quest(quest, index, ...)`).
fn quest_index(quest: &str) -> Option<i32> {
    match quest {
        "COOKS_ASSISTANT" => Some(15),
        "SHEEP_SHEARER" => Some(28),
        _ => None,
    }
}

impl lumbridge_guide_dialogue::Host for Live {
    fn guide_quest_stage(&mut self, player: &NodeHandle, quest: &str) -> Result<i32> {
        // QuestRepository.getStage: the stage the save holds for the quest
        // class's index, 0 without one (as world/live/items/fletching.rs).
        let p = self.guide_player(player)?;
        let index = quest_index(quest).ok_or_else(|| refused(&format!("getStage({quest})")))?;
        let stage = self
            .inner
            .with_profile(&p, |profile| {
                profile.persisted.quests.stages.get(index).copied()
            })
            .map_err(bind)?;
        Ok(stage.unwrap_or(0))
    }
    fn is_staff(&mut self, player: &NodeHandle) -> Result<bool> {
        // `getDetails().getRights() != Rights.REGULAR_PLAYER`.
        let p = self.guide_player(player)?;
        let rights = self
            .inner
            .with_profile(&p, |profile| profile.details.rights())
            .map_err(bind)?
            .map_err(bind)?;
        Ok(rights != Rights::RegularPlayer)
    }
    fn is_ironman(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = self.guide_player(player)?;
        Ok(self.inner.canonical(&p).player.ironman().is_ironman())
    }
    fn ironman_mode(&mut self, player: &NodeHandle) -> Result<Option<Mode>> {
        let p = self.guide_player(player)?;
        Ok(self.inner.canonical(&p).player.ironman().mode())
    }
    fn set_ironman_mode(&mut self, player: &NodeHandle, mode: Option<Mode>) -> Result<()> {
        let p = self.guide_player(player)?;
        self.inner.canonical(&p).player.ironman().set_mode(mode);
        Ok(())
    }
    fn current_combat_level(&mut self, player: &NodeHandle) -> Result<i32> {
        let p = self.guide_player(player)?;
        nb::Host::current_combat_level(self, &p).map_err(bind)
    }
    fn finish_diary_task(
        &mut self,
        player: &NodeHandle,
        kind: usize,
        level: i32,
        index: i32,
    ) -> Result<()> {
        let p = self.guide_player(player)?;
        super::super::subclasses::with_diaries(self, &p, |h, owner| {
            diary::finish_task(h, owner, owner, Some(kind), level, index)
        })
        .map_err(bind)
    }
    fn moderator_teleport(&mut self, _: &NodeHandle) -> Result<()> {
        Err(refused("ModeratorZone.teleport (the P-Mod room)"))
    }
    fn send_graphics(&mut self, _: i32, _: &Location) -> Result<()> {
        Err(refused("Graphics.send at a location (GraphicUpdateFlag)"))
    }
}
