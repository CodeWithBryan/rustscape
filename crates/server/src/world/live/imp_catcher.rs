//! Imp Catcher's live state (docs/imp-catcher.md): the answers to
//! `world::content::wiztower::wizard_mizgog_dialogue::Host`.
//!
//! - Mizgog's finishing pulse (`Pulse(3, player)`): kept here and run once,
//!   three ticks after it was submitted, after the world runner's pulses
//!   ([`Live::imp_catcher_tick`]). Its player leaving the world drops it
//!   (the pulse's checked node).
use super::{P, host::Live};
use crate::world::{
    content::wiztower::wizard_mizgog_dialogue::{self as mz, FINISH_DELAY},
    dialogue::{Error, NodeHandle, Result},
    doors::Location,
    player_walk::Node,
};

/// What the live world keeps for Imp Catcher: the finishing pulses, each
/// with its player and the tick it runs on.
#[derive(Default)]
pub struct ImpWorld {
    pub pulses: Vec<(P, i32)>,
}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    /// A player left the world: its pulse stops.
    pub fn imp_catcher_logout(&mut self, node: Node) {
        self.content
            .imp_catcher
            .pulses
            .retain(|(p, _)| p.node() != node);
    }
    /// The finishing pulses due this tick.
    pub fn imp_catcher_tick(&mut self) -> std::result::Result<(), String> {
        let now = self.inner.ticks;
        let pulses = std::mem::take(&mut self.content.imp_catcher.pulses);
        let mut kept = Vec::new();
        for (p, at) in pulses {
            if at > now {
                kept.push((p, at));
                continue;
            }
            if !self.inner.node_active(p.node()) {
                continue;
            }
            let done = mz::finish_pulse(self, &p.0);
            self.inner.drain(&p);
            if let Err(e) = done {
                self.inner
                    .log_line(format!("WizardMizgogDialogue pulse failed: {e:?}"));
            }
        }
        kept.append(&mut self.content.imp_catcher.pulses);
        self.content.imp_catcher.pulses = kept;
        Ok(())
    }
}

impl mz::Host for Live {
    fn mz_npc_face_location(&mut self, npc: &P, [x, y, z]: [i32; 3]) -> Result<()> {
        self.npc_face_location(npc.node(), Some(Location::new(x, y, z)))
            .map(|_| ())
            .map_err(bind)
    }
    fn mz_submit_finish_pulse(&mut self, player: &NodeHandle) -> Result<()> {
        let at = self.inner.ticks + FINISH_DELAY;
        self.content
            .imp_catcher
            .pulses
            .push((P(player.clone()), at));
        Ok(())
    }
}
