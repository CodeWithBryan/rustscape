//! Wrapping of dialogue lines too wide for the chatbox: an intentional
//! difference from the original, on by default (the owner's decision of
//! 2026-11-30; `world.wrap_long_dialogue_lines`, docs/dialogue-line-wrap.md).
//!
//! The original picks a chatbox interface from the number of strings it is
//! given (`sendItemMessage`: 240 + n, `sendDialogues`: 240/63 + n,
//! `sendDialogue`: 209 + n) and puts each string on one line unsplit. RT4
//! wraps a paragraph only in a component at least two lines tall, so a
//! single string wider than the line runs off the chatbox (the Woodsman
//! tutor's Bronze axe line, for one). With a [`LineWrap`] installed on the
//! interpreter, a dialogue with a line wider than DialUtils.splitLines'
//! default limit of 54 visible units is reflowed with that same splitter:
//! its lines are joined with a space and split again, as the original's own
//! `npcl`/ContentAPI `sendDialogue` split one string. The interface is then
//! chosen for the resulting count, as if the author had passed those lines.
//! A dialogue that would need more than four lines, or that holds a null
//! line, is sent exactly as the original sends it (the first logged once per
//! text).
//!
//! Every dialogue line component of the chatbox interfaces (64-71, 210-213,
//! 241-248) is one line tall, so RT4 never wraps it; they are 350 pixels wide
//! (441 for 210-213) in font 497, which 54 visible units fill (a 55-unit
//! line measured 351 pixels). The limit counts characters as DialUtils does,
//! not pixels.
//!
//! An interpreter made with [`super::Interpreter::new`] has no `LineWrap`:
//! every sender then runs the original body on the original line object.
//! The JVM corpora replay that path only.
use super::{Lines, Text};
use crate::world::plain_dialogue::{split_lines_untruncated, visible};
use std::{collections::HashSet, sync::Mutex};

/// DialUtils.splitLines' default `perLineLimit`, the width the original's own
/// dialogue helpers (ContentAPI sendDialogue, DialogueFile) split at.
pub const LINE_LIMIT: i32 = 54;
/// The most lines any chatbox dialogue interface holds.
pub const MAX_LINES: usize = 4;

/// The world's wrap policy, shared by every interpreter of that world.
#[derive(Default)]
pub struct LineWrap {
    /// Texts already logged as too long to wrap, so each is logged once.
    logged: Mutex<HashSet<Vec<Option<Text>>>>,
}

/// What [`LineWrap::apply`] decided for one dialogue.
pub enum Wrapped {
    /// No line is too wide: send the caller's own line object.
    Unchanged,
    /// The wrapped lines, at most [`MAX_LINES`].
    Lines(Lines),
    /// Wrapping would need more than [`MAX_LINES`] lines: send the caller's
    /// own line object. `log` is the message to log, `None` once logged.
    TooLong { log: Option<String> },
}

impl LineWrap {
    pub fn new() -> Self {
        Self::default()
    }
    /// Reflows a dialogue with a line wider than [`LINE_LIMIT`]. A splitter
    /// failure (a non-progressing tagged text) leaves it unchanged.
    pub fn apply(&self, lines: &Lines) -> Wrapped {
        let current = lines.read().clone();
        match wrap_lines(&current) {
            None => Wrapped::Unchanged,
            Some(Ok(wrapped)) => Wrapped::Lines(Lines::new(wrapped)),
            Some(Err(count)) => {
                let first = self
                    .logged
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(current.clone());
                let log = first.then(|| {
                    let text = current
                        .iter()
                        .map(|l| l.as_deref().map(String::from_utf16_lossy).unwrap_or_default())
                        .collect::<Vec<_>>()
                        .join(" | ");
                    format!(
                        "dialogue too long to wrap ({count} lines > {MAX_LINES}), sent unwrapped: {text}"
                    )
                });
                Wrapped::TooLong { log }
            }
        }
    }
}

/// `None` when the lines are sent as they are: no line is wider than
/// [`LINE_LIMIT`], a line is null, or the splitter refuses the text.
/// Otherwise the lines joined with a space and split again, or `Err(count)`
/// when that would need more than [`MAX_LINES`].
pub fn wrap_lines(lines: &[Option<Text>]) -> Option<Result<Vec<Option<Text>>, usize>> {
    let wide = |l: &Option<Text>| l.as_ref().is_some_and(|t| visible(t) > LINE_LIMIT as usize);
    if !lines.iter().any(wide) || lines.iter().any(Option::is_none) {
        return None;
    }
    let mut joined = Text::new();
    for (i, line) in lines.iter().flatten().enumerate() {
        if i > 0 {
            joined.push(u16::from(b' '));
        }
        joined.extend_from_slice(line);
    }
    let parts = split_lines_untruncated(&joined, LINE_LIMIT).ok()?;
    if parts.len() > MAX_LINES {
        Some(Err(parts.len()))
    } else {
        Some(Ok(parts.into_iter().map(Some).collect()))
    }
}
