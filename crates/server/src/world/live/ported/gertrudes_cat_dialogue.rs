//! The live world's answers to `world::content::varrock::gertrudes_cat_dialogue::Host`
//! (content/region/misthalin/varrock/dialogue/GertrudesCatDialogue.java):
//! Fluffs' Pick-up and Stroke pulses, run by [`Live::gertrudes_cat_pulses`]
//! each tick.
//!
//! `player.getPulseManager().run(pulse)` replaces the player's current
//! pulse; here it replaces only an earlier Fluffs pulse of the player, and
//! walking away does not stop it (docs/gertrudes-cat.md).
use super::super::{P, host::Live};
use crate::world::{
    content::varrock::gertrudes_cat_dialogue::{self as cat, CatPulse},
    dialogue::{NodeHandle, Plugin, Result},
};

/// A pulse waiting for its tick.
pub enum CatTask {
    /// Pick-up's or Stroke's `Pulse(1, player)`.
    Pulse(CatPulse<Live>),
    /// Stroke's `Pulse(7, player)` on the Pulser.
    End(Plugin<Live>),
}

/// Gertrude's Cat's pending pulses: (the player, the tick it runs, the
/// pulse).
#[derive(Default)]
pub struct GertrudesCatWorld {
    pub pulses: Vec<(P, i32, CatTask)>,
    /// The listeners', the crate plugin's and the NPC classes' binding
    /// (super::super::items::gertrudes_cat).
    pub world: super::super::items::gertrudes_cat::GcWorld,
}

impl cat::Host for Live {
    fn cat_pulse_run(&mut self, player: &NodeHandle, pulse: CatPulse<Live>) -> Result<()> {
        let at = self.inner.ticks + 1;
        let pulses = &mut self.content.gertrudes_cat.pulses;
        pulses.retain(|(p, _, t)| p.node() != player.node || !matches!(t, CatTask::Pulse(_)));
        pulses.push((P(player.clone()), at, CatTask::Pulse(pulse)));
        Ok(())
    }
    fn cat_submit_end(&mut self, player: &NodeHandle, plugin: Plugin<Live>) -> Result<()> {
        let at = self.inner.ticks + 7;
        let task = (P(player.clone()), at, CatTask::End(plugin));
        self.content.gertrudes_cat.pulses.push(task);
        Ok(())
    }
}

impl Live {
    /// Runs the Fluffs pulses due this tick (a pulse of a player who left
    /// is dropped).
    pub fn gertrudes_cat_pulses(&mut self) {
        // GCItemOnCat's kittens' pulses first (they do not stop with a
        // departed player).
        self.gc_kitten_pulses();
        let now = self.inner.ticks;
        let pulses = std::mem::take(&mut self.content.gertrudes_cat.pulses);
        for (p, at, mut task) in pulses {
            if at > now {
                self.content.gertrudes_cat.pulses.push((p, at, task));
                continue;
            }
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            let result = match &mut task {
                CatTask::Pulse(pulse) => cat::pulse(self, pulse),
                CatTask::End(plugin) => cat::end_pulse(self, plugin),
            };
            self.inner.drain(&p);
            match result {
                Ok(true) => {}
                Ok(false) => self.content.gertrudes_cat.pulses.push((p, now + 1, task)),
                Err(e) => self
                    .inner
                    .log_line(format!("GertrudesCatDialogue's pulse failed: {e:?}")),
            }
        }
    }

    /// A player left the world: its Fluffs pulses go.
    pub fn gertrudes_cat_forget(&mut self, player: usize) {
        let pulses = &mut self.content.gertrudes_cat.pulses;
        pulses.retain(|(p, _, _)| p.node() != player);
    }
}
