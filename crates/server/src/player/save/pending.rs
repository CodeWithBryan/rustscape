//! Saves handed to the live world's saver thread and not written yet.
//!
//! The world builds a save's text on its own thread and a separate thread
//! writes the file. A player who logs out and straight back in could
//! otherwise be loaded from the file of the session before (a rollback,
//! and a duplicate of anything given away in between). The original writes
//! the file inside `saveImmediately`, so its next login always reads the
//! newest save; reading the queued text first keeps that.
//!
//! Keyed by the save file's path, so worlds with different save
//! directories in one process do not meet.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc, LazyLock, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

/// Each path's newest queued generation and text.
type Pending = HashMap<PathBuf, (u64, Arc<str>)>;

static PENDING: LazyLock<Mutex<Pending>> = LazyLock::new(Default::default);
static NEXT: AtomicU64 = AtomicU64::new(1);

fn pending() -> std::sync::MutexGuard<'static, Pending> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner())
}

/// Records `text` as the newest save of `path`, before it goes to the
/// saver; the returned generation goes with it to [`written`].
pub fn queued(path: &Path, text: Arc<str>) -> u64 {
    let generation = NEXT.fetch_add(1, Ordering::Relaxed);
    pending().insert(path.to_owned(), (generation, text));
    generation
}

/// The saver wrote `generation` of `path`: forgotten unless a newer save
/// was queued since. A failed write keeps it, so a login still gets the
/// newest text.
pub fn written(path: &Path, generation: u64) {
    let mut pending = pending();
    if pending
        .get(path)
        .is_some_and(|(newest, _)| *newest == generation)
    {
        pending.remove(path);
    }
}

/// The newest save of `path` that is not on disk yet.
pub fn text(path: &Path) -> Option<Arc<str>> {
    pending().get(path).map(|(_, text)| text.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_queued_text_is_served_until_it_is_written() {
        let path = Path::new("/nonexistent/pending-test/a.json");
        assert!(text(path).is_none());
        let first = queued(path, "one".into());
        let second = queued(path, "two".into());
        assert_eq!(text(path).as_deref(), Some("two"));
        // The older write finishing does not forget the newer text.
        written(path, first);
        assert_eq!(text(path).as_deref(), Some("two"));
        written(path, second);
        assert!(text(path).is_none());
    }
}
