//! `RockCrabNPC` in the live world (`world::rock_crab`), when the class
//! scan names the class: an NPC whose original id is one of its `getIds()`
//! (1266, 1268, 2453, 2890) is a crab. Its fields live in
//! `ContentWorld::rock_crabs`, made the first time a hook reaches it.
//!
//! - `onAttack(target)` from `CombatPulse.attack` (super::subclasses::on_attack):
//!   the rock becomes the crab one id below (`NPC.transform`,
//!   super::runtime_npcs).
//! - `handleTickActions()`'s own part, after the NPC tick kernel's
//!   (super::npcs: `NPC.handleTickActions`, whose aggression selects with
//!   `AggressiveBehavior.DEFAULT`, as `NPC.init`'s `setDefaultBehavior`
//!   leaves it in the original).
//! - `sendImpact(state)` from the combat pulse (super::combat::host).
//!
//! - The constructor's `AggressiveHandler(this, AGGRO_BEHAVIOR)`: kept for a
//!   crab whose start-up `NPC.init` made no handler (`setDefaultBehavior`
//!   makes one only for an aggressive NPC with a combat level), as
//!   [`CrabAggression`] (super::combat::behaviour); `has_handler` is set at
//!   install, and the start-up NPC gets a handler object too, where the
//!   NPC tick's `setPauseTicks` (the return to spawn) lands.
//!
//! `setAggressive(true)` and `setWalks(false)` of the constructor are not
//! replayed: NPCSpawner's `isWalks` and initConfig's `aggressive`
//! configuration overwrite both for every spawned crab before it ticks.
use super::{P, host::Live};
use crate::world::{
    npc_behaviour::{self as nb, aggression},
    rock_crab::{self as rc, Crab, Error, Result},
};

/// The class's scanned name.
pub const CLASS: &str = "content.region.fremennik.rellekka.handlers.RockCrabNPC";

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

struct Host<'a> {
    live: &'a mut Live,
}

/// `RockCrabNPC.AGGRO_BEHAVIOR`.
pub struct CrabAggression;

impl aggression::AggressiveBehaviour<Live> for CrabAggression {
    fn can_select_target(&self, h: &mut Live, entity: &P, target: &P) -> nb::Result<bool> {
        rc::can_select_target(&mut Host { live: h }, entity, target)
            .map_err(|e| nb::Error::Binding(format!("RockCrabNPC.AGGRO_BEHAVIOR: {e:?}")))
    }
    fn ignore_combat_level_difference(&self, _: &mut Live) -> nb::Result<bool> {
        Ok(rc::ignore_combat_level_difference())
    }
}

impl Live {
    /// The NPC's original id (`getOriginalId()`).
    fn crab_original(&self, node: usize) -> Option<i32> {
        let row = self.inner.npcs.rows.get(&node)?;
        Some(
            self.content
                .spawning
                .original
                .get(&node)
                .copied()
                .unwrap_or(row.id),
        )
    }

    /// The NPC was made as a `RockCrabNPC` (`AbstractNPC.forId`).
    pub fn is_rock_crab(&self, node: usize) -> bool {
        self.content.rock_crab_installed
            && self
                .crab_original(node)
                .is_some_and(|id| rc::IDS.contains(&id))
    }

    fn with_crab<T>(
        &mut self,
        npc: &P,
        f: impl FnOnce(&mut Host, &mut Crab<P>) -> Result<T>,
    ) -> Result<T> {
        let mut crab = self
            .content
            .rock_crabs
            .remove(&npc.node())
            .unwrap_or_default();
        let result = f(&mut Host { live: self }, &mut crab);
        self.content.rock_crabs.insert(npc.node(), crab);
        result
    }

    /// Install: the class is scanned; a crab the start-up left without an
    /// aggressive handler keeps its constructor's (`has_handler`).
    pub fn install_rock_crab(&mut self) {
        if !crate::startup::scan::section("scan.initializable").contains(&CLASS) {
            return;
        }
        self.content.rock_crab_installed = true;
        let nodes: Vec<usize> = self.inner.npcs.rows.keys().copied().collect();
        let (mut kept, mut replaced) = (0, 0);
        for node in nodes {
            if !self.is_rock_crab(node) {
                continue;
            }
            let has = self
                .inner
                .npcs
                .ai
                .get(&node)
                .is_some_and(|ai| ai.handler.is_some());
            if has {
                replaced += 1;
            } else if let Some(row) = self.inner.npcs.rows.get(&node) {
                row.brain.fields.write().has_handler = true;
                // The start-up's handler object, where NPC.tick's
                // setPauseTicks lands (the live handler reads it back:
                // super::combat::behaviour); its behaviour is never asked.
                let handler = aggression::Handler::new(
                    &self.inner.npcs,
                    node,
                    std::sync::Arc::new(aggression::DefaultAggression),
                );
                if let Some(ai) = self.inner.npcs.ai.get_mut(&node) {
                    ai.handler = Some(handler);
                }
                self.content.rock_crab_kept.insert(node);
                kept += 1;
            }
        }
        self.inner.log_line(format!(
            "[RockCrabNPC] {kept} crabs keep AGGRO_BEHAVIOR, {replaced} have the default"
        ));
    }

    /// `RockCrabNPC.onAttack(target)`.
    pub fn rock_crab_on_attack(&mut self, npc: &P, target: &P) -> Result<()> {
        self.with_crab(npc, |h, crab| rc::on_attack(h, crab, npc, Some(target)))
    }

    /// `RockCrabNPC.handleTickActions()`'s own part, after `super`'s.
    pub fn rock_crab_tick(&mut self, npc: &P) -> Option<Result<()>> {
        if !self.is_rock_crab(npc.node()) {
            return None;
        }
        Some(self.with_crab(npc, |h, crab| rc::tick_actions(h, crab, npc)))
    }

    /// `RockCrabNPC.sendImpact(state)`.
    pub fn rock_crab_send_impact(&mut self, estimated_hit: &mut i32) -> Result<()> {
        rc::send_impact(&mut Host { live: self }, estimated_hit)
    }
}

impl rc::Host for Host<'_> {
    type E = P;
    fn id(&mut self, npc: &P) -> Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .map(|r| r.id)
            .ok_or(Error::Null)
    }
    fn original_id(&mut self, npc: &P) -> Result<i32> {
        self.live.crab_original(npc.node()).ok_or(Error::Null)
    }
    fn transform(&mut self, npc: &P, id: i32) -> Result<()> {
        self.live.npc_transform(npc.node(), id).map_err(bind)
    }
    fn re_transform(&mut self, npc: &P) -> Result<()> {
        // NPC.reTransform(): nothing when the id is the original's.
        let original = self.original_id(npc)?;
        if original == self.id(npc)? {
            return Ok(());
        }
        self.live.npc_transform(npc.node(), original).map_err(bind)
    }
    fn set_crab_aggressive_handler(&mut self, _: &P) -> Result<()> {
        Err(Error::Binding(
            "RockCrabNPC's constructor is not replayed (NPC.init replaces its handler)".into(),
        ))
    }
    fn set_aggressive(&mut self, npc: &P, value: bool) -> Result<()> {
        let row = self
            .live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .ok_or(Error::Null)?;
        row.brain.fields.write().aggressive = value;
        Ok(())
    }
    fn set_walks(&mut self, npc: &P, value: bool) -> Result<()> {
        let row = self
            .live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .ok_or(Error::Null)?;
        row.brain.fields.write().walks = value;
        Ok(())
    }
    fn base_can_select_target(&mut self, entity: &P, target: &P) -> Result<bool> {
        aggression::base_can_select_target(&CrabAggression, self.live, entity, target).map_err(bind)
    }
    fn location(&mut self, entity: &P) -> Result<Option<[i32; 3]>> {
        // A player who logged out keeps its last location in the original
        // (the crab's `target` field holds the Player object): the binding
        // keeps the last location it read of each entity.
        let node = entity.node();
        match self.live.cloc(entity).map(|l| l.coordinates()) {
            Some(at) => {
                self.live.content.rock_crab_seen.insert(node, at);
                Ok(Some(at))
            }
            None => Ok(self.live.content.rock_crab_seen.get(&node).copied()),
        }
    }
    fn in_combat(&mut self, npc: &P) -> Result<bool> {
        nb::combat::in_combat(self.live, npc).map_err(bind)
    }
    fn is_invisible(&mut self, npc: &P) -> Result<bool> {
        nb::combat::npc_is_invisible(self.live, npc).map_err(bind)
    }
    fn walking_reset(&mut self, npc: &P) -> Result<()> {
        let node = npc.node();
        self.live
            .with_walk(|world| crate::world::movement::Context::walk_reset(world, None, node, None))
            .map_err(bind)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        // RandomFunction.random(maxValue): 0 for a bound of 0 or less.
        if bound <= 0 {
            return Ok(0);
        }
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or(Error::Binding("nextInt bound".into()))
    }
}
