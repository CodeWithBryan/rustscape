//! The Grand Exchange dashboard (docs/ge-dashboard.md): a sampler that reads
//! the world's GE database read-only into the dashboard's own history file,
//! and a small HTTP server with a JSON API and an embedded web UI.
pub mod api;
pub mod ge;
pub mod history;
pub mod http;
pub mod names;

use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// What the last sampling attempts found.
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub last_attempt: Option<i64>,
    pub last_ok: Option<i64>,
    pub last_error: Option<String>,
    pub samples_taken: u64,
}

pub struct App {
    /// The GE database file (`<paths.eco_data>grandexchange.db`).
    pub ge_path: PathBuf,
    pub history: Mutex<Connection>,
    pub names: names::Names,
    /// `user:pass` for HTTP basic auth, if set.
    pub auth: Option<String>,
    pub interval_secs: u64,
    /// 0 keeps everything.
    pub retention_days: u64,
    pub status: Mutex<Status>,
}

impl App {
    pub fn new(ge_path: PathBuf, history: Connection, names: names::Names) -> Self {
        Self {
            ge_path,
            history: Mutex::new(history),
            names,
            auth: None,
            interval_secs: 60,
            retention_days: 90,
            status: Mutex::new(Status::default()),
        }
    }

    pub fn history(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.history.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Takes one sample at `ts`: reads the GE database and appends to the
    /// history, then prunes past the retention.
    pub fn sample(&self, ts: i64) -> Result<history::SampleResult, String> {
        let read = ge::read(&self.ge_path).map_err(|e| e.to_string());
        let result = read.and_then(|snapshot| {
            let mut conn = self.history();
            let result =
                history::record(&mut conn, &snapshot, ts).map_err(|e| format!("history: {e}"))?;
            if self.retention_days > 0 {
                let cutoff = ts - (self.retention_days as i64) * 86_400;
                history::prune(&mut conn, cutoff).map_err(|e| format!("history prune: {e}"))?;
            }
            Ok(result)
        });
        let mut status = self.status.lock().unwrap_or_else(|e| e.into_inner());
        status.last_attempt = Some(ts);
        match &result {
            Ok(_) => {
                status.last_ok = Some(ts);
                status.last_error = None;
                status.samples_taken += 1;
            }
            Err(e) => status.last_error = Some(e.clone()),
        }
        result
    }

    /// Samples every `interval_secs` forever (run on its own thread).
    pub fn run_sampler(&self) {
        let interval = self.interval_secs.max(1);
        loop {
            let started = std::time::Instant::now();
            match self.sample(unix_now()) {
                Ok(r) => {
                    if r.baseline {
                        eprintln!("ge-dashboard: baseline sample {} recorded", r.sample_id);
                    }
                }
                Err(e) => eprintln!("ge-dashboard: sample failed: {e}"),
            }
            let elapsed = started.elapsed();
            let period = std::time::Duration::from_secs(interval);
            std::thread::sleep(period.saturating_sub(elapsed));
        }
    }
}
