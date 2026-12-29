//! Ernest the Chicken's live state (docs/ernest-the-chicken.md): the answers
//! to `world::content::draynor::professor_oddenstein_dialogue::Host` and
//! what the quest's pulses keep.
//!
//! - Professor Oddenstein's machine (`Pulse(1, player)`): kept here with its
//!   counter, run once a tick from the tick after it was submitted, after
//!   the world runner's pulses ([`Live::ernest_the_chicken_tick`]), until it
//!   answers true. Its player leaving the world stops it (the pulse's checked
//!   node).
//! - `npc.setAttribute("target", player)` on the Ernest it makes is read only
//!   by ErnestNPC.isHidden, which is not ported: nothing keeps it.
//! - The projectile is built and never sent by the original: nothing to do.
use super::{P, host::Live};
use crate::world::{
    content::draynor::professor_oddenstein_dialogue as od,
    dialogue::{Error, NodeHandle, Result},
    doors::Location,
    player_walk::Node,
};

/// A running machine pulse.
pub struct Machine {
    pub player: P,
    pub npc: P,
    pub chicken: Option<P>,
    pub counter: i32,
    /// The first tick it may run on.
    pub from: i32,
}

/// What the live world keeps for Ernest the Chicken.
#[derive(Default)]
pub struct ErnestWorld {
    pub machines: Vec<Machine>,
}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    /// A player left the world: its machine pulse stops.
    pub fn ernest_the_chicken_logout(&mut self, node: Node) {
        self.content
            .ernest
            .machines
            .retain(|m| m.player.node() != node);
    }
    /// The machine pulses due this tick, each run once.
    pub fn ernest_the_chicken_tick(&mut self) -> std::result::Result<(), String> {
        let now = self.inner.ticks;
        let machines = std::mem::take(&mut self.content.ernest.machines);
        let mut kept = Vec::new();
        for mut m in machines {
            if m.from > now {
                kept.push(m);
                continue;
            }
            if !self.inner.node_active(m.player.node()) {
                continue;
            }
            let done = od::pulse(
                self,
                &m.player.0,
                &m.npc,
                m.chicken.as_ref(),
                &mut m.counter,
            );
            self.inner.drain(&m.player);
            // As the canonical pulse runner: a failed pulse is logged and
            // dropped alone; the others (other players') keep running.
            match done {
                Ok(false) => kept.push(m),
                Ok(true) => {}
                Err(e) => self
                    .inner
                    .log_line(format!("ProfessorOddensteinPlugin pulse failed: {e:?}")),
            }
        }
        // A pulse submitted while these ran (none does) would be kept too.
        kept.append(&mut self.content.ernest.machines);
        self.content.ernest.machines = kept;
        Ok(())
    }
}

impl od::Host for Live {
    fn od_npc_face_location(&mut self, npc: &P, at: [i32; 3]) -> Result<()> {
        let [x, y, z] = at;
        self.npc_face_location(npc.node(), Some(Location::new(x, y, z)))
            .map(|_| ())
            .map_err(bind)
    }
    fn od_projectile_create(&mut self, _: &P, _: Option<&P>, _: [i32; 7]) -> Result<()> {
        // Projectile.create only builds it; the original never sends it.
        Ok(())
    }
    fn od_npc_location(&mut self, npc: &P) -> Result<[i32; 3]> {
        Ok(self
            .inner
            .state
            .node_location(npc.node())
            .map_err(bind)?
            .ok_or(Error::Null)?
            .coordinates())
    }
    fn od_npc_set_target(&mut self, _: &P, _: &NodeHandle) -> Result<()> {
        // Read only by ErnestNPC.isHidden (not ported, docs/ernest-the-chicken.md).
        Ok(())
    }
    fn od_lock_forever(&mut self, player: &NodeHandle) -> Result<()> {
        let state = &mut self.inner.state;
        let locks = state.locks(&P(player.clone()).0).map_err(bind)?;
        locks
            .lock_forever(state, &mut crate::world::action_locks::Clock)
            .map_err(bind)
    }
    fn od_submit_pulse(&mut self, player: &NodeHandle, npc: &P, chicken: Option<P>) -> Result<()> {
        let from = self.inner.ticks + 1;
        self.content.ernest.machines.push(Machine {
            player: P(player.clone()),
            npc: npc.clone(),
            chicken,
            counter: 0,
            from,
        });
        Ok(())
    }
}
