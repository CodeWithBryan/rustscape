//! The live world's answer to `world::content::burthorpe::harold_dialogue::Host`
//! (HaroldDialogue and HaroldDialogueFile): the tasks Harold's drinks keep,
//! run on the tick they are due, his walking flag, the glow of the Blurberry
//! Special and the dice game's close callback.
//!
//! `runTask(npc, delay)` runs a pulse on the NPC's pulse manager; here each
//! task waits in [`HaroldWorld::tasks`] and runs at its tick (the order kept
//! among tasks due on one tick). A new task on the same NPC replaces a task
//! still waiting there, as the pulse manager's `run` replaces its current
//! standard pulse; nothing else on Harold's pulse manager is modelled.
use super::super::{P, host::Live};
use crate::world::{
    content::burthorpe::harold_dialogue::{self as harold, Resume, Task},
    dialogue::{Error, NodeHandle, Result},
    player_walk::Node,
};
use std::collections::BTreeMap;

/// Harold's pending tasks and the dice callbacks stored on players.
#[derive(Default)]
pub struct HaroldWorld {
    /// (the NPC, the tick it runs at, the task).
    tasks: Vec<(P, i32, Task<Live>)>,
    /// "deathplateau:dicegameclose" by player.
    dice_close: BTreeMap<Node, Resume<Live>>,
}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The player a task's dialogue talks to.
fn player_of(task: &Task<Live>) -> Option<NodeHandle> {
    match task {
        Task::Burp(plugin) => plugin.player(),
        Task::HitTheSpot(f) | Task::Wow(f) | Task::Glow(f) | Task::NowThat(f) | Task::Sober(f) => {
            f.player()
        }
    }
}

impl harold::Host for Live {
    fn harold_run_task(&mut self, npc: &P, delay: i32, task: Task<Self>) -> Result<()> {
        let at = self.inner.ticks.wrapping_add(delay);
        let tasks = &mut self.content.harold.tasks;
        tasks.retain(|(n, _, _)| n.node() != npc.node());
        tasks.push((npc.clone(), at, task));
        Ok(())
    }
    fn harold_set_walks(&mut self, npc: &P, walks: bool) -> Result<()> {
        self.inner
            .npcs
            .rows
            .get(&npc.node())
            .ok_or(Error::Null)?
            .brain
            .fields
            .write()
            .walks = walks;
        Ok(())
    }
    fn harold_graphics_at(&mut self, npc: &P, id: i32, height: i32) -> Result<()> {
        let at = self
            .inner
            .state
            .node_location(npc.node())
            .map_err(bind)?
            .ok_or(Error::Null)?;
        self.send_graphics_at([id, height, 0], at.coordinates())
            .map_err(Error::Binding)
    }
    fn harold_set_dice_close(&mut self, player: &NodeHandle, callback: Resume<Self>) -> Result<()> {
        self.content.harold.dice_close.insert(player.node, callback);
        Ok(())
    }
    fn harold_player_name(&mut self, player: &NodeHandle) -> Result<String> {
        Ok(self.inner.slot(&P(player.clone())).name.clone())
    }
}

impl Live {
    /// Runs Harold's tasks due this tick.
    pub fn harold_tasks(&mut self) {
        let now = self.inner.ticks;
        let tasks = std::mem::take(&mut self.content.harold.tasks);
        let (due, later): (Vec<_>, Vec<_>) = tasks.into_iter().partition(|(_, at, _)| *at <= now);
        self.content.harold.tasks = later;
        for (_, _, task) in due {
            let Some(p) = player_of(&task) else { continue };
            if !self.inner.players.contains_key(&p.node) {
                continue;
            }
            let result = harold::run_task(self, task);
            self.inner.drain(&P(p));
            if let Err(e) = result {
                self.inner
                    .log_line(format!("HaroldDialogueFile's task failed: {e:?}"));
            }
        }
    }

    /// `getAttribute(player, "deathplateau:dicegameclose", null)`: the
    /// callback HaroldDialogueFile stored, if any.
    pub fn harold_dice_close(&mut self, player: &NodeHandle) -> Option<Resume<Live>> {
        self.content.harold.dice_close.get(&player.node).cloned()
    }

    /// A player's stored callback dropped (logout: attributes are not
    /// saved).
    pub fn harold_forget(&mut self, player: Node) {
        self.content.harold.dice_close.remove(&player);
    }
}
