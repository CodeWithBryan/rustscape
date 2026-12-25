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
//!
//! DiceGameInterfaceListener (interface 99) is registered here when the
//! class scan names it. Its button listener runs with the live world as its
//! host (super::super::buttons); its open and close listeners are reached
//! from the interface manager, which has no live host, so each is noted
//! there and run by [`Live::dice_drain`]: right after HaroldDialogueFile
//! opens the game ([`harold::Host::harold_open_dice`]), right after the close
//! button closes it, and at each tick for any other close. Its roll pulses
//! (`submitWorldPulse`) tick from the tick after they are submitted.
use super::super::{P, host::Live};
use crate::world::{
    component_objects::NativeObject,
    content::burthorpe::{
        dice_game_interface_listener::{self as dice, RollPulse},
        harold_dialogue::{self as harold, Resume, Task},
    },
    dialogue::{Error, NodeHandle, Result},
    interface_listeners::Callback,
    player_walk::Node,
};
use std::collections::BTreeMap;

/// DiceGameInterfaceListener's three listeners in the registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiceListener {
    Open,
    Close,
    Buttons,
}
impl NativeObject for DiceListener {}

/// Harold's pending tasks and the dice callbacks stored on players.
#[derive(Default)]
pub struct HaroldWorld {
    /// (the NPC, the tick it runs at, the task).
    tasks: Vec<(P, i32, Task<Live>)>,
    /// "deathplateau:dicegameclose" by player.
    dice_close: BTreeMap<Node, Resume<Live>>,
    /// The dice game's roll pulses: (the player, the tick it first runs,
    /// the pulse).
    dice_pulses: Vec<(P, i32, RollPulse)>,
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
    fn harold_open_dice(&mut self, player: &NodeHandle) -> Result<()> {
        crate::world::content::Services::api_open_interface(self, player, harold::DICE)?;
        self.dice_drain();
        Ok(())
    }
    fn harold_player_name(&mut self, player: &NodeHandle) -> Result<String> {
        Ok(self.inner.slot(&P(player.clone())).name.clone())
    }
}

impl dice::Host for Live {
    fn dice_submit_pulse(&mut self, player: &NodeHandle, pulse: RollPulse) -> Result<()> {
        let at = self.inner.ticks.wrapping_add(1);
        self.content
            .harold
            .dice_pulses
            .push((P(player.clone()), at, pulse));
        Ok(())
    }
    fn dice_close_callback(&mut self, player: &NodeHandle) -> Result<Option<Resume<Self>>> {
        // The close button's closeInterface ran just before.
        self.dice_drain();
        Ok(self.harold_dice_close(player))
    }
}

impl Live {
    /// DiceGameInterfaceListener's `defineInterfaceListeners`, if the class
    /// scan names it.
    pub fn install_dice_game(&mut self) -> std::result::Result<(), String> {
        if !crate::startup::scan::section("scan.contentInterfaces").contains(&dice::CLASS) {
            return Ok(());
        }
        let listeners = self.listeners.clone();
        let err = |e| format!("{}: {e:?}", dice::CLASS);
        listeners
            .add_open(harold::DICE, Callback::open(DiceListener::Open))
            .map_err(err)?;
        listeners
            .add(harold::DICE, None, Callback::button(DiceListener::Buttons))
            .map_err(err)?;
        listeners
            .add_close(harold::DICE, Callback::open(DiceListener::Close))
            .map_err(err)
    }

    /// `on(99)`, if the callback is the dice game's.
    pub fn dice_button(
        &mut self,
        callback: &Callback,
        p: &P,
        button: i32,
    ) -> Option<std::result::Result<bool, String>> {
        callback.value::<DiceListener>()?;
        let result = dice::on_button(self, &p.0, button);
        self.inner.drain(p);
        Some(result.map_err(|e| format!("DiceGameInterfaceListener: {e:?}")))
    }

    /// The dice game's open and close listeners the interface manager
    /// noted, run in order.
    pub fn dice_drain(&mut self) {
        let pending = std::mem::take(&mut self.inner.dice_listeners);
        for (p, open) in pending {
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            let result = if open {
                dice::on_open(self, &p.0)
            } else {
                dice::on_close(self, &p.0)
            };
            self.inner.drain(&p);
            if let Err(e) = result {
                self.inner.log_line(format!(
                    "DiceGameInterfaceListener's listener failed: {e:?}"
                ));
            }
        }
    }

    /// Runs Harold's tasks and the dice game's pulses due this tick.
    pub fn harold_tasks(&mut self) {
        self.dice_drain();
        let now = self.inner.ticks;
        let pulses = std::mem::take(&mut self.content.harold.dice_pulses);
        for (p, at, mut pulse) in pulses {
            if at > now {
                self.content.harold.dice_pulses.push((p, at, pulse));
                continue;
            }
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            let result = dice::pulse(self, &p.0, &mut pulse);
            self.inner.drain(&p);
            match result {
                Ok(true) => {}
                Ok(false) => self.content.harold.dice_pulses.push((p, at, pulse)),
                Err(e) => self
                    .inner
                    .log_line(format!("DiceGameInterfaceListener's pulse failed: {e:?}")),
            }
        }
        let tasks = std::mem::take(&mut self.content.harold.tasks);
        let (due, later): (Vec<_>, Vec<_>) = tasks.into_iter().partition(|(_, at, _)| *at <= now);
        self.content.harold.tasks = later;
        for (npc, _, task) in due {
            let Some(p) = player_of(&task) else { continue };
            if !self.inner.players.contains_key(&p.node) {
                self.harold_abandon(&npc, &task);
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

    /// A task dropped because its player left: the Blurberry Special's
    /// chain (Wow, Glow, NowThat, Sober) stopped Harold walking and only its
    /// last task restores it, so that is done here; the chat, graphics and
    /// dialogue for the departed player are not.
    fn harold_abandon(&mut self, npc: &P, task: &Task<Live>) {
        let chain = matches!(
            task,
            Task::Wow(_) | Task::Glow(_) | Task::NowThat(_) | Task::Sober(_)
        );
        if !chain || !self.inner.npcs.rows.contains_key(&npc.node()) {
            return;
        }
        if let Err(e) = harold::Host::harold_set_walks(self, npc, true) {
            self.inner
                .log_line(format!("HaroldDialogueFile's task failed: {e:?}"));
        }
    }

    /// `getAttribute(player, "deathplateau:dicegameclose", null)`: the
    /// callback HaroldDialogueFile stored, if any.
    pub fn harold_dice_close(&mut self, player: &NodeHandle) -> Option<Resume<Live>> {
        self.content.harold.dice_close.get(&player.node).cloned()
    }

    /// A player left the world: its stored callback (an attribute, which
    /// is not saved) and its roll pulses go, so a later player given the
    /// same node finds none of them.
    pub fn harold_forget(&mut self, player: Node) {
        self.content.harold.dice_close.remove(&player);
        let tasks = std::mem::take(&mut self.content.harold.tasks);
        for (npc, at, task) in tasks {
            if player_of(&task).is_some_and(|p| p.node == player) {
                self.harold_abandon(&npc, &task);
            } else {
                self.content.harold.tasks.push((npc, at, task));
            }
        }
        self.content
            .harold
            .dice_pulses
            .retain(|(p, _, _)| p.node() != player);
        self.inner
            .dice_listeners
            .retain(|(p, _)| p.node() != player);
    }
}
