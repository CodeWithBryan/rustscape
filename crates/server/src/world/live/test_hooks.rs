//! Faults the live world's termination tests inject. Compiled only with the
//! `test-hooks` feature, which `rs09-server` is never built with: nothing
//! here is reachable from the server binary.

/// The faults of one world (`server::start_with_faults`).
#[derive(Clone, Debug, Default)]
pub struct Faults {
    /// Panic inside the termination, right before the save at this index
    /// (0 for the first save after the worker stopped) is handed to the
    /// saver thread.
    pub panic_before_termination_save: Option<usize>,
    termination_saves: usize,
}

impl Faults {
    /// A panic right before the termination's save at `index`.
    pub fn panic_before_termination_save(index: usize) -> Self {
        Self {
            panic_before_termination_save: Some(index),
            termination_saves: 0,
        }
    }
    /// Called by `saveImmediately` once the worker has been stopped.
    pub fn before_termination_save(&mut self, name: &str) {
        let at = self.termination_saves;
        self.termination_saves += 1;
        if self.panic_before_termination_save == Some(at) {
            // Fired once: the emergency save that follows must succeed.
            self.panic_before_termination_save = None;
            panic!("test-hooks: injected panic before the termination save of {name}");
        }
    }
}
