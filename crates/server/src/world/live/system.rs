//! The system manager (`world::system_manager`) installed in the live world:
//! `SystemManager.flag` at boot (`GameWorld.prompt(true)`: PRIVATE in dev
//! mode, otherwise ACTIVE), the `::update`, `::cancelupdate` and `::shutdown`
//! commands, the updater pulse on the world runner, and the termination
//! (`SystemShutdownHook.run` -> `flag(TERMINATED)` ->
//! `SystemTermination.terminate`) that Ctrl+C runs too.
//!
//! [`SystemHost`] is `system_manager::Host` over the live world. Every
//! termination enters the library on the worker thread: between ticks for
//! Ctrl+C ([`Live::system_shutdown_hook`]), inside the tick for the
//! updater's last pulse and `::shutdown`'s `exitProcess`. Whichever started
//! it, the worker loop ends afterwards and the process waits for the saver
//! thread to write every queued save before it exits.
//!
//! What it answers natively:
//! - The worker's `started`/`running` fields. `MajorUpdateWorker.start()`
//!   with `started` false on a thread that already runs is the JDK's
//!   `IllegalThreadStateException`, as in the original (`::cancelupdate`
//!   fails that way after it has put the state back to ACTIVE).
//! - `Server.getReactor().terminate()`. The original closes the one
//!   selector every client session is registered on, so every session's
//!   key is invalid: a later write (the LOGOUT of the disconnection queue)
//!   finds `!key.isValid()` and disconnects instead. Here every session's
//!   link to the transport is dropped and its pending admission refused, so
//!   frames queued afterwards (LOGOUT included) are never delivered and the
//!   transport ends each connection. Kept on purpose: the pinned
//!   `SystemTermination.terminate()` terminates the reactor (closing the
//!   selector every session's key is on) before its `p.clear()` loop; the
//!   LOGOUT then goes `Logout.send` -> `IoSession.write(Object)` (168),
//!   which submits the writer to `IoEventHandler`'s pool (still running),
//!   whose `queue` -> `write()` (211) starts with
//!   `if (!key.isValid()) { disconnect(); return; }`, so the original's
//!   client never receives that LOGOUT either (docs/live-world.md,
//!   "Termination", has the whole chain).
//! - The repository's players, `isArtificial` (false: no bots),
//!   `details.save()`, `player.clear()` and the disconnection queue
//!   (`world::disconnection` over the live world, so the logout listeners,
//!   `finishClear` and the logout save are the ones a normal logout runs;
//!   the save text is built on this thread and the saver thread writes it).
//! - SystemUpdatePacket (`world::command_packets::system_update`), the
//!   updater's submission to `GameWorld.Pulser`, the clock, `Thread.sleep`,
//!   `ServerConstants.DATA_PATH` and the directory calls.
//!
//! Named in `not_ported`, never a fabricated success:
//! - `AIRepository.clearAllBots()` over the empty bot list
//!   (`enable_bots = false`), `GameWorld.getShutdownListeners()` (the class
//!   scan registers none) and `PlayerMonitor.flushRemainingEventsImmediately()`
//!   (PlayerMonitor is not ported).
//! - The two world persists (`ServerStore`, then `GraveController`, saved
//!   last as the original does): the live world makes no archive writes
//!   (`ServerStore.addToList` and the grave archive are not ported), so the
//!   store is the one the start-up parsed; neither is written.
//! - `SystemUpdate.schedule`'s own thread when the worker is not running is
//!   refused: the worker runs from boot to termination.
use super::{
    P,
    host::{Live, Sent},
};
use crate::world::{
    commands::{Error, Result},
    disconnection,
    repository::{self, Host as _},
    system_manager::{self as sm, Manager, Persist, State},
};

/// The system manager and the worker fields it reads and writes.
pub struct SystemState {
    pub manager: Manager,
    /// `MajorUpdateWorker.started` (the worker thread sets it when it runs).
    pub worker_started: bool,
    /// `MajorUpdateWorker.running`: the loop ends when it is false.
    pub worker_running: bool,
    /// The worker thread has been started (`Thread.start()` was called).
    pub worker_thread_alive: bool,
    /// `Server.running`.
    pub server_running: bool,
    /// `Server.getReactor().terminate()` has run.
    pub reactor_terminated: bool,
    /// `Server.getWebSocketServer() != null`. The live world's WebSocket
    /// listener belongs to the transport, not to a `GameWebSocketServer`:
    /// false, and its sessions close with the reactor's termination.
    pub websocket: bool,
    /// `terminate()` has reached `MajorUpdateWorker.stop()`: from here on no
    /// packet is handled and no world pulse body runs (see
    /// [`Live::system_terminated`]).
    pub terminated: bool,
    /// The drain of `save(directory)` has run one `update()`: with the
    /// worker stopped nothing in the queue can change any more, so the
    /// drain's later clock reads answer past its 5 s bound.
    pub drain_updated: bool,
    /// What the termination found and left (for the process's report).
    pub report: TerminationReport,
    /// `SystemTermination.terminate()` reached its last log line ("Server
    /// successfully terminated!"): everything it does ran to the end.
    pub completed: bool,
    /// The characters whose save text was handed to the saver thread since
    /// the worker was stopped, in that order (the emergency save skips
    /// them, so nobody is saved twice).
    pub saved: Vec<String>,
}

/// What a termination found and left behind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TerminationReport {
    /// Players in the repository and entries in the disconnection queue
    /// when the worker was stopped.
    pub players_at: usize,
    pub queued_at: usize,
    /// The same after the termination.
    pub players_left: usize,
    pub queued_left: usize,
    /// Failures the termination printed (`e.printStackTrace()`).
    pub failures: u64,
}
impl Default for SystemState {
    fn default() -> Self {
        Self {
            manager: Manager::new(),
            worker_started: false,
            worker_running: false,
            worker_thread_alive: false,
            server_running: true,
            reactor_terminated: false,
            websocket: false,
            terminated: false,
            drain_updated: false,
            report: TerminationReport::default(),
            completed: false,
            saved: Vec::new(),
        }
    }
}

fn refused(what: &str) -> Error {
    Error::Binding(Some(format!("not ported in the live world: {what}")))
}
fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(Some(format!("{e:?}")))
}

/// `system_manager::Host` over the live world.
pub struct SystemHost<'a> {
    pub live: &'a mut Live,
}

impl sm::Host for SystemHost<'_> {
    type Player = P;
    fn worker_started(&mut self) -> bool {
        self.live.system.worker_started
    }
    fn set_worker_started(&mut self, started: bool) -> Result<()> {
        self.live.system.worker_started = started;
        Ok(())
    }
    fn worker_start(&mut self) -> Result<()> {
        // MajorUpdateWorker.start(): if (!started) { running = true;
        // worker.start() }.
        let system = &mut self.live.system;
        if !system.worker_started {
            system.worker_running = true;
            if system.worker_thread_alive {
                return Err(Error::Binding(Some(
                    "java.lang.IllegalThreadStateException".into(),
                )));
            }
        }
        Ok(())
    }
    fn worker_stop(&mut self) -> Result<()> {
        // running = false; worker.interrupt(): the loop ends after the
        // tick it is in.
        let players_at = self.live.repository.players().occupied().len();
        let queued_at = self.live.repository.disconnection_queue().entries().len();
        let system = &mut self.live.system;
        system.worker_running = false;
        system.terminated = true;
        system.report.players_at = players_at;
        system.report.queued_at = queued_at;
        Ok(())
    }
    fn players(&mut self) -> Vec<P> {
        self.live
            .repository
            .players()
            .occupied()
            .into_iter()
            .map(|(_, p)| p)
            .collect()
    }
    fn send_system_update(&mut self, player: &P, time: i32) -> Result<()> {
        let session = self.live.inner.session_of(player).ok_or(Error::Null)?;
        let packet = Sent {
            session,
            class: "SystemUpdatePacket",
            frame: crate::world::command_packets::system_update(time),
            at: 0,
        };
        let driver = self.live.driver.clone();
        driver
            .send(self.live, "SystemUpdatePacket", Some(packet))
            .map(|_| ())
            .map_err(bind)
    }
    fn submit_update(&mut self, pulse: &crate::pulses::Handle) -> Result<()> {
        self.live
            .driver
            .pulser()
            .submit(Some(pulse.clone()))
            .map_err(bind)
    }
    fn start_update_thread(&mut self, _: &crate::pulses::Handle) -> Result<()> {
        Err(refused(
            "SystemUpdate.schedule's own thread (the worker runs from boot to termination)",
        ))
    }
    fn log(&mut self, origin: &str, message: &str) -> Result<()> {
        // core.api.log at INFO: the console, as the original's logger.
        println!("[{origin}] {message}");
        self.live.inner.log_line(format!("{origin}: {message}"));
        // terminate()'s last statement: the termination ran to its end.
        if origin == sm::TERMINATION && message == "Server successfully terminated!" {
            self.live.system.completed = true;
        }
        Ok(())
    }
    fn data_path(&mut self) -> Option<String> {
        self.live.commands.data_path.clone()
    }
    fn set_server_running(&mut self, running: bool) -> Result<()> {
        self.live.system.server_running = running;
        Ok(())
    }
    fn clear_all_bots(&mut self) -> Result<()> {
        self.live
            .inner
            .not_ported
            .default_answer("AIRepository.clearAllBots (no bots: enable_bots = false)");
        Ok(())
    }
    fn terminate_reactor(&mut self) -> Result<()> {
        self.live.system.reactor_terminated = true;
        for session in self.live.inner.sessions.values_mut() {
            // The selector is closed: the session's key is invalid, nothing
            // more is read or written, and the connection ends.
            session.link.output = None;
            session.link.input = None;
            session.link.pending = None;
        }
        Ok(())
    }
    fn websocket_present(&mut self) -> bool {
        self.live.system.websocket
    }
    fn stop_websocket(&mut self, _: i32, _: &str) -> Result<()> {
        // The WebSocket sessions share the links the reactor's termination
        // dropped; the listener itself closes with the transport when the
        // worker has ended.
        Ok(())
    }
    fn clear_websocket(&mut self) -> Result<()> {
        self.live.system.websocket = false;
        Ok(())
    }
    fn is_artificial(&mut self, player: &P) -> Result<bool> {
        Ok(repository::Host::is_artificial(self.live, player))
    }
    fn save_details(&mut self, player: &P) -> Result<()> {
        self.live.details_save(player).map_err(bind)
    }
    fn clear_player(&mut self, player: &P) -> Result<()> {
        let repository = self.live.repository.clone();
        disconnection::player_clear(self.live, &repository, player).map_err(bind)
    }
    fn shutdown_listeners(&mut self) -> Vec<String> {
        // [listeners.shutdown] of the class scan is empty.
        Vec::new()
    }
    fn shutdown_listener(&mut self, listener: &str) -> Result<()> {
        Err(refused(&format!("the shutdown listener {listener}")))
    }
    fn monitor_flush(&mut self) -> Result<()> {
        self.live
            .inner
            .not_ported
            .skip("PlayerMonitor.flushRemainingEventsImmediately (PlayerMonitor not ported)");
        Ok(())
    }
    fn world_persists(&mut self) -> Vec<Persist> {
        // GameWorld.worldPersists in the class scan's order.
        vec![
            Persist {
                name: "core.ServerStore".into(),
                server_store: true,
            },
            Persist {
                name: "core.game.node.entity.combat.graves.GraveController".into(),
                server_store: false,
            },
        ]
    }
    fn persist_save(&mut self, store: &Persist) -> Result<()> {
        self.live.inner.not_ported.skip(if store.server_store {
            "ServerStore.save at termination (no archive writes are ported: the store is the start-up's)"
        } else {
            "GraveController.serializeToServerStore at termination (the grave archive is not ported)"
        });
        Ok(())
    }
    fn absolute_path(&mut self, directory: &str) -> String {
        std::path::absolute(directory)
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| directory.to_owned())
    }
    fn is_directory(&mut self, directory: &str) -> bool {
        std::path::Path::new(directory).is_dir()
    }
    fn mkdirs(&mut self, directory: &str) {
        let _ = std::fs::create_dir_all(directory);
    }
    fn now(&mut self) -> i64 {
        // Deviation: once the drain has run one update, the worker is
        // stopped, so the tick counter (`update()` acts only when it is a
        // multiple of 3) and every allowRemoval input are frozen; waiting
        // out the rest of the 5 s changes nothing. The read answers past
        // the bound and the forced clear follows, as in the original.
        if self.live.system.drain_updated {
            return super::now_millis().wrapping_add(5_001);
        }
        super::now_millis()
    }
    fn queue_empty(&mut self) -> Result<bool> {
        Ok(self.live.repository.disconnection_queue().is_empty())
    }
    fn queue_update(&mut self) -> Result<()> {
        let repository = self.live.repository.clone();
        let result = repository
            .disconnection_queue()
            .update(self.live, &repository)
            .map_err(bind);
        self.live.system.drain_updated = true;
        result
    }
    fn queue_clear(&mut self) -> Result<()> {
        let repository = self.live.repository.clone();
        let result = repository
            .disconnection_queue()
            .clear(self.live, &repository)
            .map_err(bind);
        self.live.system.drain_updated = false;
        result
    }
    fn sleep(&mut self, millis: i64) {
        std::thread::sleep(std::time::Duration::from_millis(millis.max(0) as u64));
    }
    fn print_stack_trace(&mut self, error: &Error) {
        self.live.system.report.failures += 1;
        eprintln!("[live] system manager: {}", error.java_string());
        self.live
            .inner
            .log_line(format!("printStackTrace {}", error.java_string()));
    }
}

impl Live {
    /// Runs `f` with the manager taken out of the world, so the host can
    /// reach the rest of it.
    fn with_system<T>(&mut self, f: impl FnOnce(&mut Manager, &mut SystemHost<'_>) -> T) -> T {
        let mut manager = std::mem::take(&mut self.system.manager);
        let result = f(&mut manager, &mut SystemHost { live: self });
        self.system.manager = manager;
        result
    }

    /// `SystemManager.flag(state)`.
    pub fn system_flag(&mut self, state: State) -> Result<()> {
        self.with_system(|manager, host| manager.flag(host, state))
    }

    /// `SystemShutdownHook.run()`: Ctrl+C, `::shutdown`'s `exitProcess`
    /// and a stop of the world all end here. A failure is printed.
    pub fn system_shutdown_hook(&mut self) {
        let result = self.with_system(|manager, host| manager.shutdown_hook(host));
        if let Err(error) = result {
            self.system.report.failures += 1;
            eprintln!("[live] shutdown hook failed: {}", error.java_string());
            self.inner
                .log_line(format!("shutdown hook failed: {}", error.java_string()));
        }
        self.system_record_left();
    }

    /// The players and queue entries a termination left.
    pub fn system_record_left(&mut self) {
        self.system.report.players_left = self.repository.players().occupied().len();
        self.system.report.queued_left = self.repository.disconnection_queue().entries().len();
    }

    /// The termination has stopped the worker: packets and world pulse
    /// bodies are no longer run (a cleared player must not change after
    /// its save was built).
    pub fn system_terminated(&self) -> bool {
        self.system.terminated
    }

    /// The last resort when the termination did not run to its end (a
    /// panic in a tick or in the termination itself): every player still
    /// in the repository or the disconnection queue whose save was not
    /// handed to the saver since the worker stopped is saved as
    /// `save(player, false)` does (`details.save()`, then the save text),
    /// each failure printed. Players already saved are not saved again.
    pub fn system_emergency_save(&mut self) {
        let mut players: Vec<P> = self
            .repository
            .players()
            .occupied()
            .into_iter()
            .map(|(_, p)| p)
            .collect();
        for (_, p, _) in self.repository.disconnection_queue().entries() {
            if !players.contains(&p) {
                players.push(p);
            }
        }
        // From here on every save counts as a termination save.
        self.system.terminated = true;
        for p in players {
            let name = self
                .inner
                .with_profile(&p, |profile| profile.name.clone())
                .ok();
            if name
                .as_ref()
                .is_some_and(|name| self.system.saved.contains(name))
            {
                continue;
            }
            let saved = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.details_save(&p)
                    .and_then(|()| repository::Host::save_immediately(self, &p))
            }));
            match saved {
                Ok(Ok(())) => {}
                Ok(Err(error)) => {
                    self.system.report.failures += 1;
                    eprintln!("[live] emergency save failed: {error:?}");
                }
                Err(_) => {
                    self.system.report.failures += 1;
                    eprintln!("[live] emergency save panicked");
                }
            }
        }
    }

    /// `SystemUpdate.setCountdown(ticks)`.
    pub fn system_set_countdown(&mut self, ticks: i32) {
        self.system.manager.updater.set_countdown(ticks);
    }

    /// `SystemUpdate.cancel()`.
    pub fn system_cancel_update(&mut self) -> Result<()> {
        self.with_system(|manager, host| manager.cancel(host))
    }

    /// `SystemManager.isUpdating()`.
    pub fn system_is_updating(&self) -> bool {
        self.system.manager.is_updating()
    }

    /// The updater's `pulse()` when the world runner reaches its handle.
    pub fn system_pulse_body(&mut self, pulse: &crate::pulses::Handle) -> Option<Result<bool>> {
        if !self.system.manager.updater.pulse.same(pulse) {
            return None;
        }
        Some(self.with_system(|manager, host| manager.pulse(host)))
    }
}
