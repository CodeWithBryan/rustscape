//! The live world's answers to
//! `world::content::lumbridge::rune_mysteries::Host`, the calls Rune
//! Mysteries' dialogues (Duke Horacio, Sedridor, Aubury) make outside the
//! dialogue library. Every quest call runs through the world's quest
//! framework (`inner.quest_call`, world/live/quests.rs), where Rune Mysteries
//! is the native `RuneMysteries`; a dropped item is the ground item manager's
//! `create(item, location, player)`; `player.lock(ticks)` is the player's
//! action locks; `Skillcape.isMaster` is its one line (the static level is
//! 99) over the canonical skills.
//!
//! Refused by name: `EssenceTeleport.teleport` (the NPC's animation, graphics and projectile,
//! the teleport pulse, the rune essence mine's random location and the
//! scrying orb charges: content/global/travel/EssenceTeleport.kt is not
//! ported) and Sedridor's retrieval pulse (`GameWorld.Pulser.submit` of a
//! pulse that talks on in the dialogue two ticks later). The live binding
//! has no corpus of its own: the scenario tests/live_quests/rune_mysteries.toml
//! walks it.
use super::super::{P, host::Live};
use crate::{
    inventory::item::Handle as ItemHandle,
    world::{
        action_locks,
        content::{
            self,
            lumbridge::{
                lumbridge_cook_dialogue::dialogue_error,
                rune_mysteries::{self as rm, QuestCall},
            },
        },
        dialogue::{Error, NodeHandle, Result},
        doors::Location,
    },
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    fn rune_player(&self, player: &NodeHandle) -> Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(Error::Cast)
        }
    }
}

impl rm::Host for Live {
    fn rune_quest(
        &mut self,
        player: &NodeHandle,
        quest: &str,
        call: QuestCall,
    ) -> Result<Option<i32>> {
        let p = self.rune_player(player)?;
        let result = crate::world::live::quests::QuestHost::run_in_world(
            &mut self.inner,
            Some(&mut self.walk),
            &p,
            None,
            |h, me| rm::quest_call(h, me, quest, call),
        )
        .map_err(dialogue_error);
        // A finish that summoned a pet (GertrudesCat's kitten) or replaced
        // a scenery (ImpCatcher's table).
        self.summon_quest_pets();
        self.replace_quest_scenery();
        result
    }
    fn ground_create(
        &mut self,
        player: &NodeHandle,
        item: &ItemHandle,
        location: &Location,
    ) -> Result<()> {
        let p = self.rune_player(player)?;
        let manager = self.walk.ground.manager.clone();
        let dropped = crate::world::ground_manager::create_at(
            self,
            &manager,
            Some(item.clone()),
            Some(location.clone()),
            Some(player.clone()),
        )
        .map(|_| ())
        .map_err(bind);
        self.inner.drain(&p);
        dropped
    }
    fn skillcape_master(&mut self, player: &NodeHandle, skill: i32) -> Result<bool> {
        // Skillcape.isMaster: `player.getSkills().getStaticLevel(skill) == 99`.
        Ok(content::lumbridge::tutors::Host::static_level(self, player, skill)? == 99)
    }
    fn essence_teleport(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        // EssenceTeleport.teleport (super::super::items::runecrafting).
        let p = self.rune_player(player)?;
        self.essence_teleport_spell(npc, &p).map_err(|e| match e {
            crate::world::runecrafting::Error::Null => Error::Null,
            crate::world::runecrafting::Error::Cast => Error::Cast,
            other => Error::Binding(format!("{other:?}")),
        })
    }
    fn lock_player(&mut self, player: &NodeHandle, ticks: i32) -> Result<()> {
        let p = self.rune_player(player)?;
        let state = &mut self.inner.state;
        let locks = state.locks(&p.0).map_err(bind)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(bind)
    }
    fn submit_retrieval_pulse(&mut self, _: &NodeHandle, _: i32) -> Result<()> {
        Err(content::refused(
            "GameWorld.Pulser.submit (SedridorDialogue's package retrieval pulse: \
             a pulse that talks on in an open dialogue)",
        ))
    }
}

/// Pikkupstix's (`world::content::taverley::pikkupstix_dialogue::Host`):
/// `GroundItemManager.create(item, player)` at the player's location, the
/// shared content services' drop. Its quest calls are this file's
/// `rune_quest` over the world's quest framework, where Wolf Whistle is the
/// native `WolfWhistle`.
impl content::taverley::pikkupstix_dialogue::Host for Live {
    fn ground_create_player(&mut self, player: &NodeHandle, item: &ItemHandle) -> Result<()> {
        self.content_drop(item, player)
    }
}
