//! The running live world: the transport gate, the 600 ms worker loop
//! (`MajorUpdateWorker`), the routed handlers and the saver thread.
use super::{
    P, SessionId,
    boot::{self, Booted, Options},
    host::{Live, SaveJob, Task},
    inner::{Link, Pending, Session},
    now_millis,
};
use crate::{
    player::Prepared,
    world::{
        driver::{self, dispatch},
        interfaces, login,
        session::{Admission, Joined, World},
    },
};
use rs09_protocol::{
    game::{Direction, Frame},
    login::AuthResponse,
};
use std::{
    collections::HashSet,
    net::IpAddr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc as std_mpsc,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};
use tokio::sync::{mpsc, oneshot};

/// `MajorUpdateWorker`'s sleep target.
pub const TICK: Duration = Duration::from_millis(600);
/// The most logins [`run_ticks`] admits in one tick. A deviation from the
/// original, which proceeds with every login as it arrives: a burst of
/// hundreds of logins in one tick stalled that tick for seconds and timed
/// out clients (docs/live-world.md).
pub const ADMISSIONS_PER_TICK: usize = 20;
/// The worker's ping timeout.
pub const PING_TIMEOUT_MILLIS: i64 = 20_000;
/// Frames waiting per session before it is treated as stalled.
const OUTPUT_BATCHES: usize = 64;
const INPUT_FRAMES: usize = 256;

/// One admission from the transport.
pub struct JoinRequest {
    pub prepared: Prepared,
    pub address: Option<IpAddr>,
    pub reply: oneshot::Sender<Result<Joined, AuthResponse>>,
}

/// The transport's view of the world ([`World`]): admissions go to the
/// worker thread; online names are the repository's.
pub struct Gate {
    joins: Mutex<std_mpsc::Sender<JoinRequest>>,
    online: Arc<Mutex<HashSet<String>>>,
}
impl World for Gate {
    fn is_online(&self, username: &str) -> bool {
        self.online
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(username)
    }
    fn enter(&self, player: Prepared) -> Admission<'_> {
        self.enter_from(player, None)
    }
    fn enter_from(&self, player: Prepared, address: Option<IpAddr>) -> Admission<'_> {
        let (reply, answer) = oneshot::channel();
        let sent = self
            .joins
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .send(JoinRequest {
                prepared: player,
                address,
                reply,
            });
        Box::pin(async move {
            if sent.is_err() {
                return Err(AuthResponse::LoginServerOffline);
            }
            answer.await.unwrap_or(Err(AuthResponse::UnexpectedError))
        })
    }
}

/// Tick statistics, shared with whoever started the world.
#[derive(Default)]
pub struct Stats {
    pub ticks: AtomicU64,
    /// Sum and maximum of the work per tick, in microseconds.
    pub work_micros: AtomicU64,
    pub max_work_micros: AtomicU64,
    /// Sum of the interval between tick starts, in microseconds.
    pub interval_micros: AtomicU64,
    pub players: AtomicU64,
    pub saves_written: AtomicU64,
    /// Saves the saver thread could not write.
    pub saves_failed: AtomicU64,
    /// The world's log lines a tick wrote that are refusals ("not ported in
    /// the live world: ...") or printed stack traces, in order: what a test
    /// asserts a plain action does not cause.
    pub logged: std::sync::Mutex<Vec<String>>,
}
impl Stats {
    /// Copies the refusals and stack traces `log` gained since `from`.
    fn tap(&self, log: &[String], from: usize) {
        let from = if from <= log.len() { from } else { 0 };
        let new: Vec<String> = log[from..]
            .iter()
            .filter(|l| {
                l.contains(crate::world::content::REFUSED) || l.starts_with("printStackTrace")
            })
            .cloned()
            .collect();
        if !new.is_empty() {
            self.logged
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .extend(new);
        }
    }
}

/// What the world's end left: the counts `run()` checks before it exits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// Save texts handed to the saver thread, and what it did with them.
    pub saves_queued: u64,
    pub saves_written: u64,
    pub saves_failed: u64,
    /// Characters whose save `saveImmediately` skipped (never parsed).
    pub saves_skipped: Vec<String>,
    /// The worker panicked (the termination then ran with what was left,
    /// or the emergency save did).
    pub worker_panicked: bool,
    pub termination: super::system::TerminationReport,
    /// The characters saved since the worker stopped, in order (the
    /// termination's saves and any emergency save).
    pub termination_saves: Vec<String>,
}
impl Summary {
    /// Every way this end lost or may have lost progress.
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.worker_panicked {
            problems.push("the worker panicked".to_owned());
        }
        if self.saves_failed > 0 {
            problems.push(format!("{} saves could not be written", self.saves_failed));
        }
        if self.saves_written + self.saves_failed != self.saves_queued {
            problems.push(format!(
                "{} saves were queued but {} written and {} failed",
                self.saves_queued, self.saves_written, self.saves_failed
            ));
        }
        if !self.saves_skipped.is_empty() {
            problems.push(format!("saves skipped: {}", self.saves_skipped.join(", ")));
        }
        let t = &self.termination;
        if t.failures > 0 {
            problems.push(format!("the termination printed {} failures", t.failures));
        }
        if t.players_left > 0 || t.queued_left > 0 {
            problems.push(format!(
                "{} players and {} disconnection-queue entries were left",
                t.players_left, t.queued_left
            ));
        }
        problems
    }
}

/// Notifies the world's end when the worker thread ends, however it ends.
struct EndedOnDrop(Arc<tokio::sync::Notify>);
impl Drop for EndedOnDrop {
    fn drop(&mut self) {
        self.0.notify_one();
    }
}
impl Stats {
    pub fn mean_work_millis(&self) -> f64 {
        let n = self.ticks.load(Ordering::Relaxed).max(1);
        self.work_micros.load(Ordering::Relaxed) as f64 / n as f64 / 1000.0
    }
    pub fn mean_interval_millis(&self) -> f64 {
        let n = self.ticks.load(Ordering::Relaxed).saturating_sub(1).max(1);
        self.interval_micros.load(Ordering::Relaxed) as f64 / n as f64 / 1000.0
    }
}

/// A started live world.
pub struct Running {
    pub gate: Arc<Gate>,
    pub authenticator: Arc<crate::auth::Authenticator>,
    pub configuration: crate::config::Configuration,
    pub store: rs09_cache::store::Store,
    pub stats: Arc<Stats>,
    pub boot: boot::Report,
    /// The account storage `Auth.configure` made (a test registers an
    /// account in it before its first login, as `AccountRegister` would).
    pub accounts: Arc<dyn crate::auth::storage::AccountStorage>,
    terminate: Arc<AtomicBool>,
    ended: Arc<tokio::sync::Notify>,
    log_tap: super::log_tap::LogTap,
    worker: Option<JoinHandle<Summary>>,
    saver: Option<JoinHandle<()>>,
}
impl Running {
    /// The world's log lines and not-ported answers by player, off until
    /// enabled (super::log_tap; the dialogue explorer reads it).
    pub fn log_tap(&self) -> super::log_tap::LogTap {
        self.log_tap.clone()
    }
    /// Asks the worker to run the shutdown hook (`SystemShutdownHook.run`,
    /// the termination of `super::system`) after its current tick: what
    /// Ctrl+C does.
    pub fn request_termination(&self) {
        self.terminate.store(true, Ordering::SeqCst);
    }
    /// Notified once the worker has ended, whichever way the world was
    /// terminated (Ctrl+C, `::shutdown`, the end of `::update`).
    pub fn ended(&self) -> Arc<tokio::sync::Notify> {
        self.ended.clone()
    }
    /// The flag [`Running::request_termination`] sets (for
    /// [`await_termination`]).
    pub fn terminate_flag(&self) -> Arc<AtomicBool> {
        self.terminate.clone()
    }
    /// Terminates the world (unless it has been already), waits for the
    /// worker and then for the saver thread to write every queued save,
    /// and answers what the end left ([`Summary::problems`]).
    pub fn stop(mut self) -> Summary {
        let summary = self.finish_worker();
        self.join_saver(summary)
    }
    /// Terminates the world (unless it has been already) and waits for the
    /// worker: what it handed to the saver is then final.
    pub fn finish_worker(&mut self) -> Summary {
        self.request_termination();
        match self.worker.take().map(JoinHandle::join) {
            Some(Ok(summary)) => summary,
            Some(Err(_)) | None => Summary {
                worker_panicked: true,
                ..Summary::default()
            },
        }
    }
    /// Waits for the saver thread to write every queued save and completes
    /// `summary` with what it wrote.
    pub fn join_saver(mut self, mut summary: Summary) -> Summary {
        if let Some(saver) = self.saver.take()
            && saver.join().is_err()
        {
            eprintln!("[live] the saver thread panicked");
            summary.saves_failed += 1;
        }
        summary.saves_written = self.stats.saves_written.load(Ordering::SeqCst);
        summary.saves_failed += self.stats.saves_failed.load(Ordering::SeqCst);
        summary
    }
}

/// The report of an exit that does not wait for the saver: what was
/// queued, written and failed so far, and how many saves may be lost.
pub fn unwritten_report(queued: Option<u64>, stats: &Stats) -> String {
    let written = stats.saves_written.load(Ordering::SeqCst);
    let failed = stats.saves_failed.load(Ordering::SeqCst);
    match queued {
        Some(queued) => format!(
            "saves queued {queued}, written {written}, failed {failed}: {} not written",
            queued.saturating_sub(written + failed) + failed
        ),
        None => format!(
            "saves written {written}, failed {failed}; the worker never finished, so every save since the last autosave may be lost"
        ),
    }
}

/// How a wait for the world's end ended ([`await_termination`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// A signal asked for the termination and the worker ended.
    Terminated,
    /// The world terminated itself (`::shutdown`, the end of `::update`).
    SelfTerminated,
    /// The worker did not end within the limit after the signal.
    TimedOut,
    /// A second signal while the termination ran: exit now.
    Forced,
}

/// How long the termination may take after a signal before the process
/// gives up on it.
pub const TERMINATION_LIMIT: Duration = Duration::from_secs(30);

/// `run()`'s wait: until a signal (`signal()` makes a future for each; the
/// first asks for the termination, a second forces the exit) or the
/// world's own end; after a signal, at most `limit` for the worker.
pub async fn await_termination<F: std::future::Future<Output = ()>>(
    terminate: &AtomicBool,
    ended: &tokio::sync::Notify,
    mut signal: impl FnMut() -> F,
    limit: Duration,
) -> Ended {
    tokio::select! {
        () = signal() => {}
        () = ended.notified() => return Ended::SelfTerminated,
    }
    println!("Terminating the world (a second signal exits at once)...");
    terminate.store(true, Ordering::SeqCst);
    tokio::select! {
        () = ended.notified() => Ended::Terminated,
        () = signal() => Ended::Forced,
        () = tokio::time::sleep(limit) => Ended::TimedOut,
    }
}

/// The signals that terminate `rs09-server --world`: Ctrl+C everywhere;
/// SIGTERM on Unix; on Windows also Ctrl+Break and the console's close,
/// logoff and shutdown events (for those three Windows ends the process on
/// its own after a few seconds, whether or not the termination finished).
pub async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => {}
                    _ = term.recv() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(windows)]
    {
        use tokio::signal::windows;
        let c = windows::ctrl_c();
        let brk = windows::ctrl_break();
        let close = windows::ctrl_close();
        let logoff = windows::ctrl_logoff();
        let shutdown = windows::ctrl_shutdown();
        tokio::select! {
            _ = async { match c { Ok(mut s) => { s.recv().await; } Err(_) => std::future::pending::<()>().await } } => {}
            _ = async { match brk { Ok(mut s) => { s.recv().await; } Err(_) => std::future::pending::<()>().await } } => {}
            _ = async { match close { Ok(mut s) => { s.recv().await; } Err(_) => std::future::pending::<()>().await } } => {}
            _ = async { match logoff { Ok(mut s) => { s.recv().await; } Err(_) => std::future::pending::<()>().await } } => {}
            _ = async { match shutdown { Ok(mut s) => { s.recv().await; } Err(_) => std::future::pending::<()>().await } } => {}
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

/// Removes the `<name>.json.tmp` files a forced exit can leave in the
/// players' directory (a save renamed over its file never leaves one); each
/// is logged. The save it was replacing is untouched.
pub fn remove_stale_saves(players: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut removed = Vec::new();
    let Ok(entries) = std::fs::read_dir(players) else {
        return removed;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "tmp") && path.is_file() {
            match std::fs::remove_file(&path) {
                Ok(()) => {
                    println!(
                        "[live] removed {}, left by an exit in the middle of a save (the save before it is kept)",
                        path.display()
                    );
                    removed.push(path);
                }
                Err(e) => eprintln!("[live] could not remove {}: {e}", path.display()),
            }
        }
    }
    removed
}

/// Boots the world and starts its worker and saver threads.
pub fn start(options: Options) -> Result<Running, String> {
    start_world(options, |_| {})
}

/// [`start`] with faults injected for the termination tests (the
/// `test-hooks` feature, never enabled for `rs09-server`).
#[cfg(feature = "test-hooks")]
pub fn start_with_faults(
    options: Options,
    faults: super::test_hooks::Faults,
) -> Result<Running, String> {
    start_world(options, move |live| live.test_faults = faults)
}

fn start_world(options: Options, prepare: impl FnOnce(&mut Live)) -> Result<Running, String> {
    remove_stale_saves(&options.saves.join("players"));
    let (saves, jobs) = std_mpsc::channel::<SaveJob>();
    let stats = Arc::new(Stats::default());
    let saver_stats = stats.clone();
    let saver = std::thread::Builder::new()
        .name("PlayerSave".into())
        .spawn(move || {
            for job in jobs {
                // Written next to the save and renamed over it: a kill in the
                // middle leaves the last good save.
                let written = (|| {
                    if let Some(parent) = job.path.parent() {
                        std::fs::create_dir_all(parent)?;
                    }
                    let mut temporary = job.path.clone().into_os_string();
                    temporary.push(".tmp");
                    let temporary = std::path::PathBuf::from(temporary);
                    {
                        use std::io::Write as _;
                        let mut file = std::fs::File::create(&temporary)?;
                        file.write_all(job.text.as_bytes())?;
                        file.sync_all()?;
                    }
                    std::fs::rename(&temporary, &job.path).inspect_err(|_| {
                        let _ = std::fs::remove_file(&temporary);
                    })
                })();
                match written {
                    Ok(()) => {
                        crate::player::save::pending::written(&job.path, job.generation);
                        saver_stats.saves_written.fetch_add(1, Ordering::SeqCst);
                    }
                    Err(e) => {
                        saver_stats.saves_failed.fetch_add(1, Ordering::SeqCst);
                        eprintln!("[live] SAVE FAILED: {}: {e}", job.path.display());
                    }
                }
            }
        })
        .map_err(|e| e.to_string())?;
    let Booted {
        live,
        configuration,
        authenticator,
        store,
        report,
    } = boot::boot(&options, saves)?;
    let accounts = live.inner.storage.clone();
    let (joins, admissions) = std_mpsc::channel();
    let gate = Arc::new(Gate {
        joins: Mutex::new(joins),
        online: live.online.clone(),
    });
    let terminate = Arc::new(AtomicBool::new(false));
    let ended = Arc::new(tokio::sync::Notify::new());
    let worker_terminate = terminate.clone();
    let worker_ended = ended.clone();
    let worker_stats = stats.clone();
    let mut live = live;
    prepare(&mut live);
    let log_tap = live.inner.not_ported.tap.clone();
    // MajorUpdateWorker.start(): worker.start().
    live.system.worker_thread_alive = true;
    let worker = std::thread::Builder::new()
        .name("Major Update Worker".into())
        .spawn(move || {
            let _ended = EndedOnDrop(worker_ended);
            worker_loop(live, admissions, worker_terminate, worker_stats)
        })
        .map_err(|e| e.to_string())?;
    Ok(Running {
        gate,
        authenticator,
        configuration,
        store,
        stats,
        boot: report,
        accounts,
        terminate,
        ended,
        log_tap,
        worker: Some(worker),
        saver: Some(saver),
    })
}

/// `MajorUpdateWorker`'s thread. It runs while `running` is true; the
/// termination (`super::system`) sets it false. A termination requested
/// from outside (Ctrl+C, [`Running::stop`]) runs the shutdown hook here,
/// between ticks. When the loop ends, the saves the termination queued are
/// built and handed to the saver thread, and the world is dropped, which
/// lets the saver finish.
fn worker_loop(
    mut live: Live,
    admissions: std_mpsc::Receiver<JoinRequest>,
    terminate: Arc<AtomicBool>,
    stats: Arc<Stats>,
) -> Summary {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let ticked = catch_unwind(AssertUnwindSafe(|| {
        run_ticks(&mut live, &admissions, &terminate, &stats)
    }));
    let worker_panicked = ticked.is_err();
    if worker_panicked {
        eprintln!("[live] the worker panicked: terminating with what is left");
    }
    // Ctrl+C or a stop: SystemShutdownHook.run (nothing when a command
    // or the updater has terminated the world already).
    let hooked = catch_unwind(AssertUnwindSafe(|| live.system_shutdown_hook()));
    if hooked.is_err() {
        eprintln!("[live] the termination panicked");
        live.system.report.failures += 1;
    }
    // The termination did not run to its end (a panic before or inside it;
    // the manager may be lost): every player not saved yet is saved as a
    // last resort.
    if !live.system.completed {
        eprintln!(
            "[live] the termination did not complete: emergency save of every player not saved yet"
        );
        live.system.report.failures += 1;
        live.system_emergency_save();
        live.system_record_left();
    }
    // The saves the termination left to TaskExecutor are built here; the
    // saver thread writes them once the world is dropped.
    if catch_unwind(AssertUnwindSafe(|| run_tasks(&mut live))).is_err() {
        eprintln!("[live] building the last saves panicked");
        live.system.report.failures += 1;
    }
    let summary = Summary {
        saves_queued: live.saved,
        saves_written: 0,
        saves_failed: 0,
        saves_skipped: std::mem::take(&mut live.saves_skipped),
        worker_panicked,
        termination: live.system.report,
        termination_saves: std::mem::take(&mut live.system.saved),
    };
    drop(live);
    summary
}

/// The ticks of [`worker_loop`] until the termination stops the worker or
/// one is requested from outside.
fn run_ticks(
    live: &mut Live,
    admissions: &std_mpsc::Receiver<JoinRequest>,
    terminate: &AtomicBool,
    stats: &Stats,
) {
    let mut next_session: SessionId = 1;
    let mut last_start: Option<Instant> = None;
    live.system.worker_started = true;
    std::thread::sleep(TICK);
    while live.system.worker_running && !terminate.load(Ordering::SeqCst) {
        let start = Instant::now();
        if let Some(last) = last_start {
            stats.interval_micros.fetch_add(
                start.duration_since(last).as_micros() as u64,
                Ordering::Relaxed,
            );
        }
        last_start = Some(start);
        let logged = live.inner.log.len();
        // What an admission queues (the management events' packets) waits
        // in the write queue for this tick's flush, as the original's does.
        // At most ADMISSIONS_PER_TICK logins a tick; the rest wait in the
        // channel for the next ticks, so a crowd logging in together
        // spreads over a few ticks instead of stalling one.
        for _ in 0..ADMISSIONS_PER_TICK {
            let Ok(join) = admissions.try_recv() else {
                break;
            };
            admit(live, join, next_session);
            next_session += 1;
        }
        read_input(live);
        tick(live);
        worker_checks(live);
        stats.tap(&live.inner.log, logged);
        stats.ticks.fetch_add(1, Ordering::Relaxed);
        stats
            .players
            .store(live.inner.players.len() as u64, Ordering::Relaxed);
        let work = start.elapsed();
        stats
            .work_micros
            .fetch_add(work.as_micros() as u64, Ordering::Relaxed);
        stats
            .max_work_micros
            .fetch_max(work.as_micros() as u64, Ordering::Relaxed);
        if !live.system.worker_running {
            break;
        }
        if let Some(rest) = TICK.checked_sub(work) {
            std::thread::sleep(rest);
        }
    }
}

/// The admission of one prepared login (`Login.proceedWith` and the rest of
/// the network-thread half).
fn admit(live: &mut Live, join: JoinRequest, id: SessionId) {
    let JoinRequest {
        prepared,
        address,
        reply,
    } = join;
    if reply.is_closed() {
        return;
    }
    let (incoming, input) = mpsc::channel(INPUT_FRAMES);
    let (output, outgoing) = mpsc::channel(OUTPUT_BATCHES);
    let username = prepared.login.username.clone();
    live.inner.sessions.insert(
        id,
        Session {
            active: true,
            object: None,
            username: Some(username),
            address: address.map(|a| a.to_string()),
            client: prepared.client,
            direct: Vec::new(),
            reading_queue: None,
            last_ping: now_millis(),
            game: false,
            closing: false,
            link: Link {
                output: Some(output),
                input: Some(input),
                pending: Some(Pending {
                    reply,
                    incoming,
                    outgoing,
                }),
            },
        },
    );
    let repository = live.repository.clone();
    let opcode = prepared.login.opcode;
    let admitted = login::admission::read(live, &repository, &id, prepared.details, opcode);
    match admitted {
        Ok(login::admission::Admitted::Submitted(_)) => {}
        Ok(other) => {
            live.inner.log_line(format!("admission ended: {other:?}"));
            refuse_pending(live, id, AuthResponse::UnexpectedError);
        }
        Err(error) => {
            live.inner.log_line(format!("admission failed: {error:?}"));
            refuse_pending(live, id, AuthResponse::UnexpectedError);
        }
    }
    social_end_of_step(live);
}

fn refuse_pending(live: &mut Live, id: SessionId, response: AuthResponse) {
    if let Some(session) = live.inner.sessions.get_mut(&id) {
        session.active = false;
        if let Some(pending) = session.link.pending.take() {
            let _ = pending.reply.send(Err(response));
        }
        session.closing = true;
    }
}

/// `IoReadEvent` for every session: the transport's frames as the bytes the
/// read event frames again; an ended stream is `IoSession.disconnect`.
fn read_input(live: &mut Live) {
    let ids: Vec<SessionId> = live.inner.sessions.keys().copied().collect();
    for id in ids {
        let mut bytes = Vec::new();
        let mut ended = false;
        // Why the input ended, for the log: a silent disconnect hides
        // whether the client left or the server dropped it.
        let mut cause = "";
        {
            let Some(session) = live.inner.sessions.get_mut(&id) else {
                continue;
            };
            if let Some(pending) = &session.link.pending {
                // The client left while its admission waited.
                if pending.reply.is_closed() {
                    session.link.pending = None;
                    ended = true;
                    cause = "the client left while its admission waited";
                }
            } else if let Some(input) = session.link.input.as_mut() {
                loop {
                    match input.try_recv() {
                        Ok(frame) => {
                            if frame
                                .write(Direction::ClientToServer, None, &mut bytes)
                                .is_err()
                            {
                                ended = true;
                                cause =
                                    "a client frame could not be framed again for the read event";
                                break;
                            }
                        }
                        Err(mpsc::error::TryRecvError::Empty) => break,
                        Err(mpsc::error::TryRecvError::Disconnected) => {
                            ended = true;
                            cause =
                                "the client closed the connection (or the transport dropped it)";
                            break;
                        }
                    }
                }
            }
            if ended {
                session.link.input = None;
            }
        }
        let driver = live.driver.clone();
        if !bytes.is_empty() {
            match driver.read(live, &id, &bytes) {
                Ok(_) => {}
                Err(error) => {
                    let line = format!("read event failed: {error:?}");
                    eprintln!("[live] {line}");
                    live.inner.log_line(line);
                }
            }
        }
        if ended {
            let session = live.inner.sessions.get(&id);
            let was_active = session.is_some_and(|s| s.active);
            let line = format!(
                "session {id:?} ({}) ended: {cause}",
                session
                    .and_then(|s| s.username.as_deref())
                    .unwrap_or("no player")
            );
            eprintln!("[live] {line}");
            live.inner.log_line(line);
            if was_active && let Err(error) = driver.close(live, &id) {
                let line = format!("disconnect failed: {error:?}");
                eprintln!("[live] {line}");
                live.inner.log_line(line);
            }
        }
    }
}

/// One tick: `handleTickActions`, then the hand-offs, the management
/// events and the delivery of every session's frames.
fn tick(live: &mut Live) {
    live.inner.ticks = live.driver.ticks().get();
    live.walk.animations.ticks = live.inner.ticks;
    live.inner.state.ticks = live.inner.ticks;
    live.inserted = 0;
    live.queue_quest_scripts();
    live.summon_quest_pets();
    live.replace_quest_scenery();
    live.barcrawl_pulses();
    live.lost_city_pulses();
    live.desert_treasure_tick();
    live.fremennik_trials_pulses();
    live.monks_friend_pulses();
    live.nature_spirit_pulses();
    live.nature_spirit_ghast_pulses();
    live.creature_of_fenkenstrain_pulses();
    live.clock_tower_tasks();
    live.witchs_house_tick();
    live.troll_stronghold_tick();
    live.family_crest_tick();
    live.scorpion_catcher_tick();
    live.tree_gnome_village_pulses();
    live.lost_tribe_pulses();
    live.harold_tasks();
    live.gertrudes_cat_pulses();
    live.sheep_pulses();
    live.familiar_dialogue_pulses();
    let driver = live.driver.clone();
    if let Err(error) = driver.tick(live, false) {
        eprintln!("[live] tick failed: {error:?}");
        live.inner.log_line(format!("tick failed: {error:?}"));
    }
    // HistoryOfTheGoblinRace's close events of this tick's packets.
    live.lost_tribe_closes();
    run_tasks(live);
    social_end_of_step(live);
    deliver(live);
    collect(live);
}

/// The management-event pump, then the social packet queue's flush.
fn social_end_of_step(live: &mut Live) {
    live.social.pump(&mut live.inner);
    if let Err(error) = live.social.flush(&mut live.inner) {
        live.inner
            .log_line(format!("social flush failed: {error:?}"));
    }
}

/// `TaskExecutor`'s blocks: saves and the autosave. The save text is built
/// here, on the world thread; the saver thread writes the file.
fn run_tasks(live: &mut Live) {
    while let Some(task) = live.tasks.pop_front() {
        let result = match task {
            Task::Save(task) => {
                let queue = live.repository.disconnection_queue();
                task.run(live, &queue).map(|_| ())
            }
            Task::Autosave(task) => {
                let repository = live.repository.clone();
                task.run(live, &repository)
            }
        };
        if let Err(error) = result {
            live.inner.log_line(format!("save task failed: {error:?}"));
        }
    }
}

/// Every session's frames of this tick: written at once, then the queue.
fn deliver(live: &mut Live) {
    let mut queued: std::collections::BTreeMap<SessionId, Vec<Frame>> = Default::default();
    for (session, frame) in std::mem::take(&mut live.inner.queue) {
        queued.entry(session).or_default().push(frame);
    }
    let mut stalled = Vec::new();
    for (id, session) in live.inner.sessions.iter_mut() {
        let mut frames = std::mem::take(&mut session.direct);
        frames.extend(queued.remove(id).unwrap_or_default());
        if !frames.is_empty()
            && let Some(output) = &session.link.output
        {
            match output.try_send(frames) {
                Ok(()) => {}
                Err(mpsc::error::TrySendError::Full(_)) => stalled.push(*id),
                Err(mpsc::error::TrySendError::Closed(_)) => {
                    session.link.output = None;
                }
            }
        }
        if session.closing {
            session.link.output = None;
            session.link.input = None;
        }
    }
    for id in stalled {
        live.inner.log_line(format!(
            "session {id} stopped reading its frames: disconnected"
        ));
        let driver = live.driver.clone();
        if live.inner.sessions.get(&id).is_some_and(|s| s.active) {
            let _ = driver.close(live, &id);
        }
        if let Some(session) = live.inner.sessions.get_mut(&id) {
            session.link.output = None;
        }
    }
}

/// Forgets players the repository no longer holds and sessions nothing
/// refers to.
fn collect(live: &mut Live) {
    let in_repository: HashSet<usize> = live
        .repository
        .players()
        .occupied()
        .into_iter()
        .map(|(_, p)| p.node())
        .collect();
    let pending_logins: HashSet<usize> = live.logins.iter().map(|(_, l)| l.player.node()).collect();
    let gone: Vec<usize> = live
        .inner
        .players
        .keys()
        .copied()
        .filter(|n| !in_repository.contains(n) && !pending_logins.contains(n))
        .filter(|n| {
            let p = live.player_of(*n);
            p.is_none_or(|p| !live.driver.renderable_players().contains(&p))
        })
        // A player still in the disconnection queue is read by its next
        // update (allowRemoval: combat, death, teleport): kept until it
        // leaves the queue.
        .filter(|n| {
            let name = live.inner.players.get(n).map(|s| s.name.clone());
            !live
                .repository
                .disconnection_queue()
                .contains(name.as_deref())
        })
        .collect();
    for node in gone {
        // A player that left on the welcome screen is still in the
        // repository's lobby list (the original keeps the Player object
        // there until the same name logs in again, and clears it then).
        // Nothing of it is left here to clear, and the next lobby login
        // would ask a name of a player without a slot: the entry goes with
        // the slot.
        if let Some(p) = live.player_of(node) {
            live.repository.lobby_players().remove(&p);
        }
        if let Some(slot) = live.inner.players.remove(&node) {
            // Vinesweeper's destinations and pulses that name the player
            // (super::items::vinesweeper), while its location is known.
            live.vinesweeper_logout(node, &slot);
            live.online
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&slot.name);
            live.walk.maps.players.remove(&node);
            live.inner.frames.remove(&node);
            live.regions.monitors.remove(&node);
            live.regions.viewports.remove(&node);
            live.round_logout(node);
            live.inner.log_line(format!("{} left the world", slot.name));
        }
    }
    let referenced: HashSet<SessionId> = live
        .inner
        .players
        .values()
        .filter_map(|s| s.session)
        .collect();
    live.inner.sessions.retain(|id, s| {
        referenced.contains(id)
            || s.link.pending.is_some()
            || (s.active && s.object.is_none() && s.link.output.is_some())
    });
    // The canonical state's collection (the native stand-in for the JVM's
    // garbage collector) traces every retained node, the ~22k joined NPCs
    // included: it runs every 100 ticks (a departed player's nodes are
    // released then).
    if live.inner.ticks % 100 == 0 {
        live.inner.state.collect();
    }
    live.pc_reclaim();
    live.vampire_slayer_reclaim();
    live.reclaim_transient_npcs();
}

/// The worker loop's checks after `handleTickActions`: the 20-second ping
/// timeout and the inactive-player failsafe. The daily restart is off in the
/// configuration (`daily_restart = false`) and its ServerStore clears are
/// store archive writes that are not ported: not run.
fn worker_checks(live: &mut Live) {
    let now = now_millis();
    let players: Vec<P> = live
        .repository
        .players()
        .occupied()
        .into_iter()
        .map(|(_, p)| p)
        .collect();
    for p in players {
        let Some(slot) = live.inner.players.get(&p.node()) else {
            continue;
        };
        let (name, active) = (slot.name.clone(), slot.active);
        let Some(id) = slot.session else { continue };
        let last_ping = live
            .inner
            .sessions
            .get(&id)
            .map_or(i64::MAX, |s| s.last_ping);
        let driver = live.driver.clone();
        if now.wrapping_sub(last_ping) > PING_TIMEOUT_MILLIS {
            if let Some(s) = live.inner.sessions.get_mut(&id) {
                s.last_ping = i64::MAX;
            }
            if let Err(error) = driver.close(live, &id) {
                live.inner
                    .log_line(format!("ping timeout disconnect failed: {error:?}"));
            }
        }
        let queued = live.repository.disconnection_queue().contains(Some(&name));
        let fully = live
            .inner
            .players
            .get(&p.node())
            .and_then(|s| {
                s.canonical
                    .player
                    .attributes()
                    .boolean("logged-in-fully", false)
                    .ok()
            })
            .unwrap_or(false);
        if !active && !queued && fully {
            let _ = driver.close(live, &id);
            live.inner.log_line(format!(
                "Manually disconnecting {name} because they were set as inactive without being disconnected. This is bad."
            ));
        }
    }
}

/// `PacketProcessor.process`'s branches bound to native handler libraries.
/// With the log tap on (super::log_tap), what the packet logs is copied for
/// its player, and so is the error it answers.
pub fn handle(
    live: &mut Live,
    handler: dispatch::Handler,
    packet: &dispatch::Packet<P>,
) -> driver::Result<()> {
    let tap = live.inner.not_ported.tap.clone();
    let previous = tap.enter(|| live.inner.slot(packet.player()).name.clone());
    let result = handle_packet(live, handler, packet);
    if let Err(error) = &result {
        tap.push(|| format!("packet error: {error:?}"));
    }
    tap.leave(previous);
    result
}

fn handle_packet(
    live: &mut Live,
    handler: dispatch::Handler,
    packet: &dispatch::Packet<P>,
) -> driver::Result<()> {
    use dispatch::Handler;
    // `::shutdown` or the updater terminated the world inside this tick:
    // the rest of the tick's packets are dropped (in the original the
    // world thread never returns from exitProcess).
    if live.system_terminated() {
        live.inner
            .not_ported
            .skip("a packet after the termination (dropped)");
        return Ok(());
    }
    match (handler, packet) {
        (Handler::Walk, dispatch::Packet::Action { player, action, .. }) => {
            let node = player.node();
            live.with_walk(|world| world.process(node, action).map(|_| ()))
                .map_err(super::host::fail)
        }
        (Handler::Social, dispatch::Packet::Social { player, packet, .. }) => live
            .social
            .process(&mut live.inner, player, packet)
            .map_err(super::host::fail),
        (
            Handler::DisplayUpdate,
            dispatch::Packet::Action {
                player,
                action:
                    rs09_protocol::game::ClientAction::TrackingDisplayUpdate {
                        window_mode,
                        screen_width,
                        screen_height,
                        display_mode,
                    },
                ..
            },
        ) => {
            {
                let client = &mut live.inner.slot_mut(player).canonical.client;
                client.screen_width = *screen_width;
                client.screen_height = *screen_height;
                client.display_mode = *display_mode;
            }
            live.inner.current = Some(player.clone());
            let manager = live.inner.canonical(player).player.manager();
            interfaces::switch_window_mode(&mut live.inner, &manager, *window_mode)
                .map_err(super::host::fail)
        }
        (
            Handler::IfAction,
            dispatch::Packet::Action {
                player,
                action:
                    rs09_protocol::game::ClientAction::IfAction {
                        opcode,
                        opt_index,
                        iface,
                        child,
                        slot,
                        item_id,
                    },
                ..
            },
        ) => live.if_action(
            player,
            crate::world::interface_packets::Action {
                iface: *iface,
                child: *child,
                slot: *slot,
                item: *item_id,
                opcode: *opcode,
                opt_index: *opt_index,
            },
        ),
        (Handler::CloseIface, dispatch::Packet::Action { player, .. }) => live.close_iface(player),
        (
            Handler::ContinueOption,
            dispatch::Packet::Action {
                player,
                action:
                    rs09_protocol::game::ClientAction::ContinueOption {
                        iface,
                        child,
                        slot,
                        opcode,
                    },
                ..
            },
        ) => live
            .continue_option(
                player,
                crate::world::interface_packets::Action {
                    iface: *iface,
                    child: *child,
                    slot: *slot,
                    item: -1,
                    opcode: *opcode,
                    opt_index: -1,
                },
            )
            .map_err(super::host::fail),
        (Handler::InputPrompt, dispatch::Packet::Action { player, action, .. }) => {
            let value = match action {
                rs09_protocol::game::ClientAction::InputIntResponse { response } => {
                    crate::world::input_prompt::Response::Int(*response)
                }
                rs09_protocol::game::ClientAction::InputStringResponse { response } => {
                    crate::world::input_prompt::Response::Text(response.encode_utf16().collect())
                }
                _ => {
                    return Err(super::host::fail(
                        "an input response without its decoded form",
                    ));
                }
            };
            live.input_response(player, value)
                .map_err(super::host::fail)
        }
        (
            Handler::GroundItemAction,
            dispatch::Packet::Action {
                player,
                action: action @ rs09_protocol::game::ClientAction::GroundItemAction { .. },
                ..
            },
        ) => live
            .ground_action(player.node(), action)
            .map_err(super::host::fail),
        (
            Handler::SceneryAction,
            dispatch::Packet::Action {
                player,
                action: action @ rs09_protocol::game::ClientAction::SceneryAction { .. },
                ..
            },
        ) => live
            .scenery_action(player.node(), action)
            .map_err(super::host::fail),
        (Handler::UseWith, dispatch::Packet::Action { player, action, .. }) => {
            match crate::world::packet_handlers::use_with::UseWith::from_action(action) {
                Some(request) => live.use_with(player, request).map_err(super::host::fail),
                None => Err(super::host::fail(
                    "a use-with packet without its decoded form",
                )),
            }
        }
        (Handler::ComponentUseWith, dispatch::Packet::Action { player, action, .. }) => live
            .component_use_with(player, action)
            .map_err(super::host::fail),
        (Handler::SlotSwitch, dispatch::Packet::Action { player, action, .. }) => {
            match crate::world::packet_handlers::slot_switch::SlotSwitch::from_action(action) {
                Some(request) => live.slot_switch(player, request).map_err(super::host::fail),
                None => Err(super::host::fail(
                    "a slot switch packet without its decoded form",
                )),
            }
        }
        (
            Handler::ItemAction
            | Handler::NpcAction
            | Handler::PlayerAction
            | Handler::Examine
            | Handler::TrackFinished,
            dispatch::Packet::Action { player, action, .. },
        ) => live.item_packet(player, action).map_err(super::host::fail),
        // PacketProcessor's GESetOfferItem branch (super::ge).
        (
            Handler::GrandExchange,
            dispatch::Packet::Action {
                player,
                action: rs09_protocol::game::ClientAction::GESetOfferItem { item_id },
                ..
            },
        ) => live
            .ge_set_offer_item(player, *item_id)
            .map_err(super::host::fail),
        // The Command branch: the COMMAND decoder on the undecoded payload,
        // PlayerMonitor.log and CommandSystem.parse (super::commands).
        (
            Handler::Command,
            dispatch::Packet::Undecoded {
                player, payload, ..
            },
        ) => live
            .command_packet(player, payload)
            .map_err(crate::world::commands::driver_error),
        (handler, packet) => {
            // A routed handler whose library is ported but not installed in
            // this world: refused, logged and recorded, never a success.
            live.inner.log_line(format!(
                "Not installed in the live world: {handler:?} for {} (opcode {}); the packet is dropped",
                packet.class(),
                packet.opcode()
            ));
            live.inner.not_ported.skip(match handler {
                Handler::SceneryAction => "SceneryAction handler (scenery_action not installed)",
                Handler::GroundItemAction => {
                    "GroundItemAction handler (ground_action not installed)"
                }
                Handler::IfAction => "IfAction handler (interface_packets not installed)",
                Handler::CloseIface => "CloseIface handler (interface_packets not installed)",
                Handler::ContinueOption => {
                    "ContinueOption handler (interface_packets not installed)"
                }
                Handler::InputPrompt => "InputPromptResponse handler (input_prompt not installed)",
                _ => "a routed packet without its expected decoded form",
            });
            Ok(())
        }
    }
}

/// `rs09-server --world`: the world, the transport, until Ctrl-C.
pub fn run(
    options: Options,
    tcp: std::net::SocketAddr,
    websocket: Option<std::net::SocketAddr>,
    cache: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "Booting the native world (start-up sequence over {})...",
        options.data.display()
    );
    let mut running = start(options)?;
    println!(
        "World booted in {} ms: start-up complete = {}, {} steps partly ported or refused, {} NPCs joined to the live world.",
        running.boot.millis,
        running.boot.complete,
        running.boot.partial_steps.len(),
        running.boot.npcs
    );
    let limits = rs09_cache::Limits::default();
    let catalog = Arc::new(crate::catalog::Catalog::new(
        rs09_cache::store::Store::open(cache, rs09_cache::store::StorageMode::Resident, limits)?,
        limits,
        4096,
        64 * 1024 * 1024,
    )?);
    let config = crate::runtime::Config {
        authenticator: Some(running.authenticator.clone()),
        world: Some(running.gate.clone()),
        ..crate::runtime::Config::default()
    };
    let seed = now_millis();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .thread_name("rs09-io")
        .enable_all()
        .build()?;
    let stats = running.stats.clone();
    let final_stats = stats.clone();
    let reported_stats = stats.clone();
    let terminate = running.terminate.clone();
    let ended = running.ended();
    let summary = runtime.block_on(async move {
        let service = crate::runtime::Service::new(catalog, config, seed)?;
        let server = service.start(tcp, websocket).await?;
        println!("Native world listening on TCP {}", server.tcp);
        if let Some(address) = server.websocket {
            println!("Binary WebSocket listener: ws://{address}/");
        }
        let report = {
            let stats = stats.clone();
            tokio::spawn(async move {
                let mut interval = tokio::time::interval(Duration::from_secs(60));
                interval.tick().await;
                loop {
                    interval.tick().await;
                    println!(
                        "ticks {}: mean work {:.2} ms, max {:.2} ms, mean interval {:.1} ms, {} players",
                        stats.ticks.load(Ordering::Relaxed),
                        stats.mean_work_millis(),
                        stats.max_work_micros.load(Ordering::Relaxed) as f64 / 1000.0,
                        stats.mean_interval_millis(),
                        stats.players.load(Ordering::Relaxed),
                    );
                }
            })
        };
        // A signal runs SystemShutdownHook on the worker thread; `::shutdown`
        // and the end of `::update` terminate the world from inside a tick.
        // Either way the transport closes once the worker has ended.
        let outcome =
            await_termination(&terminate, &ended, shutdown_signal, TERMINATION_LIMIT).await;
        match outcome {
            Ended::Terminated => {}
            Ended::SelfTerminated => println!("The world terminated itself."),
            Ended::TimedOut | Ended::Forced => {
                eprintln!(
                    "[live] {}: exiting WITHOUT waiting for the termination; saves since the last autosave may be lost",
                    if outcome == Ended::Forced {
                        "a second signal"
                    } else {
                        "the termination did not finish in 30 s"
                    }
                );
                std::process::exit(2);
            }
        }
        report.abort();
        // The worker has ended: what it queued is final. Closing the
        // transport and draining the saver are bounded as well, and a
        // second signal exits at once.
        let summary = running.finish_worker();
        let queued = summary.saves_queued;
        let finishing = async move {
            let _ = tokio::time::timeout(Duration::from_secs(10), server.shutdown()).await;
            tokio::task::spawn_blocking(move || running.join_saver(summary))
                .await
                .map_err(std::io::Error::other)
        };
        let summary = tokio::select! {
            summary = finishing => summary?,
            () = shutdown_signal() => {
                eprintln!(
                    "[live] a second signal while the saves were written: exiting now; {}",
                    unwritten_report(Some(queued), &reported_stats)
                );
                std::process::exit(2);
            }
            () = tokio::time::sleep(TERMINATION_LIMIT) => {
                eprintln!(
                    "[live] the saver did not finish in 30 s: exiting now; {}",
                    unwritten_report(Some(queued), &reported_stats)
                );
                std::process::exit(2);
            }
        };
        Ok::<_, std::io::Error>(summary)
    })?;
    println!(
        "Stopping: {} ticks, mean work {:.2} ms, mean interval {:.1} ms.",
        final_stats.ticks.load(Ordering::Relaxed),
        final_stats.mean_work_millis(),
        final_stats.mean_interval_millis()
    );
    println!(
        "Saves queued {}, written {}, failed {}.",
        summary.saves_queued, summary.saves_written, summary.saves_failed
    );
    let problems = summary.problems();
    if !problems.is_empty() {
        for problem in &problems {
            eprintln!("[live] PROGRESS MAY BE LOST: {problem}");
        }
        return Err(format!("the world ended with problems: {}", problems.join("; ")).into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    }

    /// A signal that fires `times` times, then never again.
    fn signals(
        times: usize,
    ) -> impl FnMut() -> std::pin::Pin<Box<dyn std::future::Future<Output = ()>>> {
        let mut left = times;
        move || {
            if left > 0 {
                left -= 1;
                Box::pin(async {})
            } else {
                Box::pin(std::future::pending())
            }
        }
    }

    /// A stuck worker (its end never notified): after the signal the wait
    /// gives up at the limit, with the terminate flag set.
    #[test]
    fn a_stuck_worker_times_out() {
        let terminate = AtomicBool::new(false);
        let ended = tokio::sync::Notify::new();
        let outcome = runtime().block_on(await_termination(
            &terminate,
            &ended,
            signals(1),
            Duration::from_millis(50),
        ));
        assert_eq!(outcome, Ended::TimedOut);
        assert!(terminate.load(Ordering::SeqCst));
    }

    /// A second signal while the termination runs forces the exit.
    #[test]
    fn a_second_signal_forces_the_exit() {
        let terminate = AtomicBool::new(false);
        let ended = tokio::sync::Notify::new();
        let outcome = runtime().block_on(await_termination(
            &terminate,
            &ended,
            signals(2),
            Duration::from_secs(60),
        ));
        assert_eq!(outcome, Ended::Forced);
    }

    /// The worker's end after one signal; the world's own end with none.
    #[test]
    fn the_worker_ending_ends_the_wait() {
        let terminate = AtomicBool::new(false);
        let ended = tokio::sync::Notify::new();
        ended.notify_one();
        let outcome = runtime().block_on(await_termination(
            &terminate,
            &ended,
            signals(0),
            Duration::from_secs(60),
        ));
        assert_eq!(outcome, Ended::SelfTerminated);
        assert!(!terminate.load(Ordering::SeqCst));
        let ended = Arc::new(tokio::sync::Notify::new());
        let notifier = ended.clone();
        let outcome = runtime().block_on(async {
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(20)).await;
                notifier.notify_one();
            });
            await_termination(&terminate, &ended, signals(1), Duration::from_secs(60)).await
        });
        assert_eq!(outcome, Ended::Terminated);
    }

    /// What a forced exit reports about the saves it did not wait for.
    #[test]
    fn the_unwritten_report_counts_what_is_lost() {
        let stats = Stats::default();
        stats.saves_written.store(3, Ordering::SeqCst);
        stats.saves_failed.store(1, Ordering::SeqCst);
        assert_eq!(
            unwritten_report(Some(6), &stats),
            "saves queued 6, written 3, failed 1: 3 not written"
        );
        assert!(unwritten_report(None, &stats).contains("the worker never finished"));
    }

    /// A forced exit's `.tmp` files are removed at the next start; saves
    /// are kept.
    #[test]
    fn stale_temporary_saves_are_removed() {
        let dir = std::env::temp_dir().join(format!("rs09-stale-saves-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("one.json"), "{}").unwrap();
        std::fs::write(dir.join("one.json.tmp"), "{").unwrap();
        let removed = remove_stale_saves(&dir);
        assert_eq!(removed, [dir.join("one.json.tmp")]);
        assert!(dir.join("one.json").exists());
        assert!(!dir.join("one.json.tmp").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Every problem `run()` fails on.
    #[test]
    fn summary_problems() {
        let clean = Summary {
            saves_queued: 2,
            saves_written: 2,
            ..Summary::default()
        };
        assert!(clean.problems().is_empty());
        let lost = Summary {
            saves_queued: 3,
            saves_written: 1,
            saves_failed: 1,
            saves_skipped: vec!["skip".into()],
            worker_panicked: true,
            termination: super::super::system::TerminationReport {
                players_left: 1,
                failures: 2,
                ..Default::default()
            },
            ..Summary::default()
        };
        assert_eq!(lost.problems().len(), 6, "{:?}", lost.problems());
    }
}
