//! An opt-in copy of the live world's log lines and not-ported answers, by
//! player, for the dialogue explorer (docs/dialogue-explorer.md).
//!
//! The world logs a refused call (`content::REFUSED`), a packet error and
//! every [`super::not_ported`] answer inside its worker thread, where a
//! client cannot see them. A test that runs the world in-process enables
//! the tap ([`super::server::Running::log_tap`]) and reads, per player, the
//! lines written while that player's packets were handled or its tick ran.
//!
//! Off (the default, and always in `rs09-server`), recording costs one
//! atomic load and nothing is kept. The tap changes nothing the world does
//! or sends: it only copies text.
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

/// Lines kept for a player before the oldest are dropped (a client that
/// never reads them must not grow the world's memory without bound).
const PLAYER_LIMIT: usize = 4096;
/// Lines written outside any player's packet or tick that are kept. The
/// world's context gets every entity's movement answers (ZoneMonitor.move,
/// about 1,100 lines a tick an hour into the live_world run), so this holds
/// many ticks of them: a line a test waits for (a refusal at a walk's
/// arrival, which the movement pulses run in the world's context) must not
/// be pushed out before the test's next read.
const WORLD_LIMIT: usize = 1 << 16;

#[derive(Default)]
struct State {
    /// The player whose packet or tick runs now (lower-case name).
    context: Option<String>,
    /// The kept lines by context (None: the world's), oldest first, apart
    /// so that a push costs the same however many lines the other contexts
    /// hold (a player that never reads its lines keeps up to its limit).
    lines: std::collections::HashMap<Option<String>, std::collections::VecDeque<String>>,
    /// Each player's server state digest after its last tick ([`digest`]).
    states: std::collections::HashMap<String, String>,
}

#[derive(Default)]
struct Shared {
    on: AtomicBool,
    state: Mutex<State>,
}

/// The tap. Clones share one record.
#[derive(Clone, Default)]
pub struct LogTap(Arc<Shared>);

impl LogTap {
    /// Starts copying lines (until the world ends).
    pub fn enable(&self) {
        self.0.on.store(true, Ordering::SeqCst);
    }
    /// Stops copying lines (a test that wanted them for one part only);
    /// what was copied stays readable.
    pub fn disable(&self) {
        self.0.on.store(false, Ordering::SeqCst);
    }
    pub fn is_on(&self) -> bool {
        self.0.on.load(Ordering::Relaxed)
    }
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        // A panic while the lock was held leaves plain text: keep using it.
        self.0
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
    /// Copies a line when the tap is on, for the player in context.
    pub fn push(&self, line: impl FnOnce() -> String) {
        if !self.is_on() {
            return;
        }
        let line = line();
        let mut state = self.state();
        let player = state.context.clone();
        let limit = if player.is_some() {
            PLAYER_LIMIT
        } else {
            WORLD_LIMIT
        };
        let kept = state.lines.entry(player).or_default();
        if kept.len() >= limit {
            kept.pop_front();
        }
        kept.push_back(line);
    }
    /// Names the player whose packet, tick or pulse runs now (an empty name:
    /// none, the world's); answers the previous context for
    /// [`LogTap::leave`]. Nothing is done while the tap is off.
    pub fn enter(&self, player: impl FnOnce() -> String) -> Option<String> {
        if !self.is_on() {
            return None;
        }
        let name = player().to_ascii_lowercase();
        let context = (!name.is_empty()).then_some(name);
        std::mem::replace(&mut self.state().context, context)
    }
    /// Restores the context [`LogTap::enter`] answered.
    pub fn leave(&self, previous: Option<String>) {
        if !self.is_on() {
            return;
        }
        self.state().context = previous;
    }
    /// Removes and answers the lines written for `player` (any case), oldest
    /// first.
    pub fn take_for(&self, player: &str) -> Vec<String> {
        self.take(Some(player.to_ascii_lowercase()))
    }
    /// Removes and answers the lines written outside any player's context.
    pub fn take_world(&self) -> Vec<String> {
        self.take(None)
    }
    /// Records `player`'s state digest ([`digest`]) when the tap is on.
    pub fn set_state(&self, player: &str, digest: impl FnOnce() -> String) {
        if !self.is_on() {
            return;
        }
        let digest = digest();
        self.state()
            .states
            .insert(player.to_ascii_lowercase(), digest);
    }
    /// `player`'s state digest after its last tick, if the tap recorded one.
    pub fn state_of(&self, player: &str) -> Option<String> {
        self.state()
            .states
            .get(&player.to_ascii_lowercase())
            .cloned()
    }
    fn take(&self, context: Option<String>) -> Vec<String> {
        self.state()
            .lines
            .remove(&context)
            .map(Vec::from)
            .unwrap_or_default()
    }
}

/// A digest of the server state a dialogue can branch on that the client
/// does not see: every game attribute (key, type and value, saved or not)
/// and every varp. Two equal digests mean the same attributes and varps;
/// the explorer keys its nodes on it (docs/dialogue-explorer.md).
pub fn digest(inner: &super::inner::Inner, p: &super::P) -> String {
    use std::hash::{Hash, Hasher};
    let attributes = inner.canonical(p).player.attributes().entries();
    let mut varps: Vec<(i32, i32)> = inner
        .canonical(p)
        .player
        .variables()
        .values()
        .map(|values| {
            values
                .snapshot()
                .into_iter()
                .filter_map(|(id, v)| v.map(|v| (id, v)))
                .collect()
        })
        .unwrap_or_default();
    varps.sort_unstable();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    attributes.hash(&mut hasher);
    varps.hash(&mut hasher);
    format!(
        "{:016x} ({} attributes, {} varps)",
        hasher.finish(),
        attributes.len(),
        varps.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_keeps_nothing_and_on_keeps_lines_by_player() {
        let tap = LogTap::default();
        tap.push(|| "before".into());
        assert_eq!(tap.enter(|| "One".into()), None);
        assert!(tap.take_world().is_empty());
        tap.enable();
        tap.push(|| "world".into());
        let previous = tap.enter(|| "One".into());
        tap.push(|| "for one".into());
        let inner = tap.enter(|| "two".into());
        tap.push(|| "for two".into());
        tap.leave(inner);
        tap.push(|| "one again".into());
        tap.leave(previous);
        assert_eq!(tap.take_for("ONE"), vec!["for one", "one again"]);
        assert_eq!(tap.take_for("one"), Vec::<String>::new());
        assert_eq!(tap.take_world(), vec!["world"]);
        assert_eq!(tap.take_for("two"), vec!["for two"]);
        // An empty name is the world's context, inside a player's too.
        let previous = tap.enter(|| "one".into());
        let inner = tap.enter(String::new);
        tap.push(|| "a pulse with no player".into());
        tap.leave(inner);
        tap.leave(previous);
        assert_eq!(tap.take_world(), vec!["a pulse with no player"]);
        // A state digest is kept per player, by any case.
        tap.set_state("One", || "abc".into());
        assert_eq!(tap.state_of("ONE").as_deref(), Some("abc"));
        assert_eq!(tap.state_of("two"), None);
    }

    #[test]
    fn a_player_keeps_at_most_its_limit() {
        let tap = LogTap::default();
        tap.enable();
        tap.enter(|| "p".into());
        for i in 0..PLAYER_LIMIT + 3 {
            tap.push(|| i.to_string());
        }
        let lines = tap.take_for("p");
        assert_eq!(lines.len(), PLAYER_LIMIT);
        assert_eq!(lines[0], "3");
    }
}
