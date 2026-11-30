//! The dialogue explorer's search (docs/dialogue-explorer.md): every branch
//! of a dialogue, walked by replaying a prefix of option choices from a
//! fresh character each run, and how each branch ends.
//!
//! This module is the search and the report only. What a run does in a
//! world is a [`Driver`]: the live one (crates/headless/tests/
//! dialogue_explorer.rs) logs a fresh character in beside the NPC, sends
//! Talk-to, Continue and option clicks through [`crate::agent`] and reads
//! the world's log tap for refusals. The tests below drive scripted trees.
//!
//! The search is a depth-first walk over option choices. A run replays the
//! choices of its prefix at the options screens it meets, takes the first
//! option at every options screen past the prefix, and queues each other
//! option there as a new prefix. Continue screens have one way on. A run
//! ends where the dialogue ends ([`End`]); an options screen shown twice in
//! one run ends it as a loop back to that menu, whose other options the
//! run that first reached the menu has queued. Every run therefore walks a
//! new path, and the number of runs is the number of paths.
use serde_json::{Value, json};
use std::{collections::BTreeMap, future::Future};

/// A chatbox screen as the client drew it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    /// The chatbox interface (241-244 NPC, 64-67 player, 210-213 plain,
    /// 228-234 options).
    pub interface: i32,
    pub kind: ScreenKind,
    /// The speaker's name, or an options screen's title.
    pub title: Option<String>,
    /// Spoken lines, or the options in order.
    pub lines: Vec<String>,
    /// The screen shows Continue.
    pub can_continue: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenKind {
    Npc,
    Player,
    Plain,
    Options,
}
impl ScreenKind {
    fn name(self) -> &'static str {
        match self {
            Self::Npc => "npc",
            Self::Player => "player",
            Self::Plain => "plain",
            Self::Options => "options",
        }
    }
}

impl Screen {
    fn json(&self) -> Value {
        json!({
            "interface": self.interface,
            "kind": self.kind.name(),
            "title": self.title,
            "lines": self.lines,
            "canContinue": self.can_continue,
        })
    }
}

/// What a run sends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Move {
    /// Continue on the screen shown.
    Continue,
    /// The option at this zero-based index, with its text.
    Choose { index: usize, text: String },
}
impl Move {
    fn json(&self) -> Value {
        match self {
            Self::Continue => json!({"move": "continue"}),
            Self::Choose { index, text } => json!({"move": "choose", "index": index, "text": text}),
        }
    }
}

/// What the world answered to Talk-to or to a move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A new chatbox screen.
    Screen(Screen),
    /// The chatbox closed and nothing reopened it.
    Closed,
    /// An interface outside the chatbox opened (a shop, the bank, ...).
    Interface(i32),
    /// The step reached a named refusal (`content::REFUSED`): the lines,
    /// and whether the chatbox closed (the dead-end rule) or stayed open.
    Refused { refusals: Vec<String>, closed: bool },
    /// Nothing changed within the wait: the ticks waited and whether the
    /// chatbox is still open.
    Hang { ticks: u32, open: bool },
    /// Talk-to opened no dialogue at all.
    NoDialogue,
    /// A packet or tick error that is not a named refusal, a closed
    /// session, or a run that could not start.
    Error(String),
}

/// An outcome with the step's notes: not-ported answers the step reached,
/// game messages, anything else the driver saw.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Observed {
    pub outcome: Option<Outcome>,
    pub notes: Vec<String>,
}
impl Observed {
    pub fn new(outcome: Outcome) -> Self {
        Self {
            outcome: Some(outcome),
            notes: Vec::new(),
        }
    }
    pub fn with_notes(outcome: Outcome, notes: Vec<String>) -> Self {
        Self {
            outcome: Some(outcome),
            notes,
        }
    }
}

/// One run in a world.
pub trait Driver {
    /// A fresh character beside the NPC (state restored), then Talk-to.
    fn begin(&mut self, run: usize) -> impl Future<Output = Observed>;
    /// Sends `step` on `screen` and answers what followed.
    fn act(&mut self, step: &Move, screen: &Screen) -> impl Future<Output = Observed>;
    /// Ends the run (logs the character out) and answers its notes for the
    /// whole run (the inventory's change, for example).
    fn finish(&mut self) -> impl Future<Output = Vec<String>>;
}

/// How a path ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// The dialogue closed normally.
    Closed,
    /// An interface outside the chatbox opened.
    Interface(i32),
    /// A named refusal; `closed` is the dead-end rule's clean close.
    Refused {
        refusals: Vec<String>,
        closed: bool,
    },
    /// No packet changed the chatbox within the wait.
    Hang {
        ticks: u32,
        open: bool,
    },
    /// Talk-to opened nothing.
    NoDialogue,
    Error(String),
    /// The options screen at this step was shown before in the run (the
    /// dialogue went back to a menu already explored).
    Loop {
        to: usize,
    },
    /// A screen with neither Continue nor options.
    Stuck,
    /// The run reached the depth limit.
    DepthLimit,
}

/// How bad an end is, worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// A hang, a refusal that left the dialogue open, an error, or a dialogue
    /// that never opened: a dead end or a crash to fix.
    Problem,
    /// A named refusal closed by the dead-end rule: the gap is known.
    Refusal,
    /// The limits stopped the run: the rest of the branch is unexplored.
    Incomplete,
    /// A normal end.
    Ok,
}
impl Severity {
    pub fn name(self) -> &'static str {
        match self {
            Self::Problem => "problem",
            Self::Refusal => "refusal",
            Self::Incomplete => "incomplete",
            Self::Ok => "ok",
        }
    }
}

impl End {
    pub fn severity(&self) -> Severity {
        match self {
            Self::Hang { .. } | Self::Error(_) | Self::NoDialogue | Self::Stuck => {
                Severity::Problem
            }
            Self::Refused { closed: false, .. } => Severity::Problem,
            Self::Refused { closed: true, .. } => Severity::Refusal,
            Self::DepthLimit => Severity::Incomplete,
            Self::Closed | Self::Interface(_) | Self::Loop { .. } => Severity::Ok,
        }
    }
    /// A short name for summaries.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Closed => "closed",
            Self::Interface(_) => "interface",
            Self::Refused { closed: true, .. } => "refused-closed",
            Self::Refused { closed: false, .. } => "refused-open",
            Self::Hang { .. } => "hang",
            Self::NoDialogue => "no-dialogue",
            Self::Error(_) => "error",
            Self::Loop { .. } => "loop",
            Self::Stuck => "stuck",
            Self::DepthLimit => "depth-limit",
        }
    }
    fn describe(&self) -> String {
        match self {
            Self::Closed => "the dialogue closed".into(),
            Self::Interface(id) => format!("interface {id} opened"),
            Self::Refused { refusals, closed } => format!(
                "refused ({}), the chatbox {}",
                refusals.join("; "),
                if *closed {
                    "closed (dead-end rule)"
                } else {
                    "LEFT OPEN"
                }
            ),
            Self::Hang { ticks, open } => format!(
                "HANG: nothing for {ticks} ticks, the chatbox {}",
                if *open { "open" } else { "closed" }
            ),
            Self::NoDialogue => "Talk-to opened no dialogue".into(),
            Self::Error(e) => format!("ERROR: {e}"),
            Self::Loop { to } => format!("back to the menu of step {to}"),
            Self::Stuck => "a screen with neither Continue nor options".into(),
            Self::DepthLimit => "stopped at the depth limit".into(),
        }
    }
    fn json(&self) -> Value {
        let mut v = json!({"kind": self.kind(), "severity": self.severity().name()});
        match self {
            Self::Interface(id) => v["interface"] = json!(id),
            Self::Refused { refusals, closed } => {
                v["refusals"] = json!(refusals);
                v["closed"] = json!(closed);
            }
            Self::Hang { ticks, open } => {
                v["ticks"] = json!(ticks);
                v["open"] = json!(open);
            }
            Self::Error(e) => v["error"] = json!(e),
            Self::Loop { to } => v["to"] = json!(to),
            _ => {}
        }
        v
    }
}

impl From<Outcome> for End {
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Outcome::Closed => Self::Closed,
            Outcome::Interface(id) => Self::Interface(id),
            Outcome::Refused { refusals, closed } => Self::Refused { refusals, closed },
            Outcome::Hang { ticks, open } => Self::Hang { ticks, open },
            Outcome::NoDialogue => Self::NoDialogue,
            Outcome::Error(e) => Self::Error(e),
            Outcome::Screen(_) => unreachable!("a screen does not end a path"),
        }
    }
}

/// One step of a path: the screen shown, the move made on it (none on the
/// last screen of a path that ended there) and the notes of the step that
/// showed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub screen: Screen,
    pub took: Option<Move>,
    pub notes: Vec<String>,
}

/// One explored path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path {
    pub run: usize,
    /// The option indices chosen, in order.
    pub choices: Vec<usize>,
    pub steps: Vec<Step>,
    pub end: End,
    /// The notes of the step that ended the path and of the whole run.
    pub notes: Vec<String>,
    /// A replayed choice was out of range (the dialogue showed another
    /// menu than the run that queued the prefix: randomness or state).
    pub diverged: bool,
}
impl Path {
    /// "Talk-to > "Option" > ..." (Continue steps folded in counts).
    pub fn route(&self) -> String {
        let mut parts = vec!["Talk-to".to_owned()];
        let mut continues = 0;
        for step in &self.steps {
            match &step.took {
                Some(Move::Continue) => continues += 1,
                Some(Move::Choose { text, .. }) => {
                    if continues > 0 {
                        parts.push(format!("{continues}x Continue"));
                        continues = 0;
                    }
                    parts.push(format!("{text:?}"));
                }
                None => {}
            }
        }
        if continues > 0 {
            parts.push(format!("{continues}x Continue"));
        }
        parts.join(" > ")
    }
    /// The last line shown (a hint of where the path ended).
    pub fn last_line(&self) -> Option<&str> {
        self.steps
            .last()
            .and_then(|s| s.screen.lines.iter().rev().find(|l| !l.is_empty()))
            .map(String::as_str)
    }
    pub fn json(&self) -> Value {
        json!({
            "run": self.run,
            "route": self.route(),
            "choices": self.choices,
            "end": self.end.json(),
            "notes": self.notes,
            "diverged": self.diverged,
            "steps": self.steps.iter().map(|s| json!({
                "screen": s.screen.json(),
                "took": s.took.as_ref().map(Move::json),
                "notes": s.notes,
            })).collect::<Vec<_>>(),
        })
    }
}

/// Limits of one exploration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Screens in one run before it stops ([`End::DepthLimit`]).
    pub depth: usize,
    /// Runs (paths) before the exploration stops with branches queued.
    pub runs: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            depth: 80,
            runs: 150,
        }
    }
}

/// Every path of one dialogue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exploration {
    pub paths: Vec<Path>,
    /// Prefixes still queued when the run limit stopped the search.
    pub unexplored: usize,
}
impl Exploration {
    /// End kinds with their counts.
    pub fn counts(&self) -> BTreeMap<&'static str, usize> {
        let mut counts = BTreeMap::new();
        for p in &self.paths {
            *counts.entry(p.end.kind()).or_default() += 1;
        }
        counts
    }
    pub fn worst(&self) -> Severity {
        let paths = self.paths.iter().map(|p| p.end.severity());
        let limited = (self.unexplored > 0).then_some(Severity::Incomplete);
        paths.chain(limited).min().unwrap_or(Severity::Ok)
    }
}

/// Explores every path with `driver`, depth first, lower options first.
pub async fn explore<D: Driver>(driver: &mut D, limits: Limits) -> Exploration {
    let mut queue: Vec<Vec<usize>> = vec![Vec::new()];
    let mut paths = Vec::new();
    while let Some(prefix) = queue.pop() {
        if paths.len() >= limits.runs {
            queue.push(prefix);
            break;
        }
        let run = paths.len();
        let mut observed = driver.begin(run).await;
        let mut steps: Vec<Step> = Vec::new();
        let mut choices: Vec<usize> = Vec::new();
        let mut menus: Vec<(Option<String>, Vec<String>, usize)> = Vec::new();
        let mut diverged = false;
        let mut queued = Vec::new();
        let (end, mut notes) = loop {
            let notes = std::mem::take(&mut observed.notes);
            let screen = match observed.outcome.take() {
                Some(Outcome::Screen(screen)) => screen,
                Some(other) => break (End::from(other), notes),
                None => break (End::Error("the driver answered nothing".into()), notes),
            };
            if steps.len() >= limits.depth {
                steps.push(Step {
                    screen,
                    took: None,
                    notes,
                });
                break (End::DepthLimit, Vec::new());
            }
            let step = match screen.kind {
                ScreenKind::Options => {
                    if let Some(&(_, _, at)) = menus
                        .iter()
                        .find(|(t, o, _)| *t == screen.title && *o == screen.lines)
                    {
                        steps.push(Step {
                            screen,
                            took: None,
                            notes,
                        });
                        break (End::Loop { to: at }, Vec::new());
                    }
                    menus.push((screen.title.clone(), screen.lines.clone(), steps.len()));
                    let depth = choices.len();
                    let index = if let Some(&replayed) = prefix.get(depth) {
                        if replayed >= screen.lines.len() {
                            diverged = true;
                            0
                        } else {
                            replayed
                        }
                    } else {
                        for other in 1..screen.lines.len() {
                            let mut next = choices.clone();
                            next.push(other);
                            queued.push(next);
                        }
                        0
                    };
                    choices.push(index);
                    Move::Choose {
                        index,
                        text: screen.lines.get(index).cloned().unwrap_or_default(),
                    }
                }
                _ if screen.can_continue => Move::Continue,
                _ => {
                    steps.push(Step {
                        screen,
                        took: None,
                        notes,
                    });
                    break (End::Stuck, Vec::new());
                }
            };
            observed = driver.act(&step, &screen).await;
            steps.push(Step {
                screen,
                took: Some(step),
                notes,
            });
        };
        notes.extend(driver.finish().await);
        // Depth first, lower options first: the stack takes the last pushed,
        // so it is kept in descending order of choices (every prefix still
        // queued is greater than the ones this run adds).
        queued.sort_by(|a, b| b.cmp(a));
        queue.extend(queued);
        paths.push(Path {
            run,
            choices,
            steps,
            end,
            notes,
            diverged,
        });
    }
    Exploration {
        paths,
        unexplored: queue.len(),
    }
}

/// The report of one explored target, as JSON.
pub fn target_json(target: &Value, exploration: &Exploration) -> Value {
    json!({
        "target": target,
        "worst": exploration.worst().name(),
        "counts": exploration.counts(),
        "paths": exploration.paths.len(),
        "unexplored": exploration.unexplored,
        "pathList": exploration.paths.iter().map(Path::json).collect::<Vec<_>>(),
    })
}

/// A readable summary of one explored target: the counts, then every path
/// that is not a normal end, worst first.
pub fn summary(label: &str, exploration: &Exploration) -> String {
    let counts = exploration
        .counts()
        .iter()
        .map(|(k, n)| format!("{n} {k}"))
        .collect::<Vec<_>>()
        .join(", ");
    let mut out = format!(
        "{label}: {} paths ({counts}){}; worst: {}\n",
        exploration.paths.len(),
        if exploration.unexplored > 0 {
            format!(
                ", {} branches NOT explored (run limit)",
                exploration.unexplored
            )
        } else {
            String::new()
        },
        exploration.worst().name()
    );
    let mut flagged: Vec<&Path> = exploration
        .paths
        .iter()
        .filter(|p| p.end.severity() != Severity::Ok || p.diverged)
        .collect();
    flagged.sort_by_key(|p| (p.end.severity(), p.run));
    for p in flagged {
        out.push_str(&format!(
            "  [{}] {}: {}{}\n",
            p.end.severity().name(),
            p.route(),
            p.end.describe(),
            if p.diverged { " (replay diverged)" } else { "" }
        ));
        if let Some(line) = p.last_line() {
            out.push_str(&format!("      last line: {line:?}\n"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scripted dialogue: screens by index, each with what Continue or
    /// each option leads to.
    #[derive(Clone)]
    enum Node {
        Say(&'static str, Next),
        Menu(&'static [(&'static str, Next)]),
        Dumb(&'static str),
    }
    #[derive(Clone, Copy)]
    enum Next {
        To(usize),
        Close,
        Shop,
        Refuse(bool),
        Hang,
        Error,
    }
    struct Fake {
        nodes: Vec<Node>,
        at: usize,
        begun: usize,
        finished: usize,
        log: Vec<String>,
    }
    impl Fake {
        fn new(nodes: Vec<Node>) -> Self {
            Self {
                nodes,
                at: 0,
                begun: 0,
                finished: 0,
                log: vec![],
            }
        }
        fn show(&mut self, next: Next) -> Observed {
            Observed::new(match next {
                Next::To(i) => {
                    self.at = i;
                    Outcome::Screen(match &self.nodes[i] {
                        Node::Say(line, _) => Screen {
                            interface: 241,
                            kind: ScreenKind::Npc,
                            title: Some("Gee".into()),
                            lines: vec![(*line).into()],
                            can_continue: true,
                        },
                        Node::Menu(options) => Screen {
                            interface: 228 + 2 * (options.len() as i32 - 2),
                            kind: ScreenKind::Options,
                            title: Some("Select an Option".into()),
                            lines: options.iter().map(|(o, _)| (*o).into()).collect(),
                            can_continue: false,
                        },
                        Node::Dumb(line) => Screen {
                            interface: 245,
                            kind: ScreenKind::Npc,
                            title: None,
                            lines: vec![(*line).into()],
                            can_continue: false,
                        },
                    })
                }
                Next::Close => Outcome::Closed,
                Next::Shop => Outcome::Interface(620),
                Next::Refuse(closed) => Outcome::Refused {
                    refusals: vec!["not ported in the live world: X".into()],
                    closed,
                },
                Next::Hang => Outcome::Hang {
                    ticks: 10,
                    open: true,
                },
                Next::Error => Outcome::Error("boom".into()),
            })
        }
    }
    impl Driver for Fake {
        async fn begin(&mut self, _: usize) -> Observed {
            self.begun += 1;
            self.show(Next::To(0))
        }
        async fn act(&mut self, step: &Move, screen: &Screen) -> Observed {
            self.log.push(format!("{step:?}"));
            let next = match (&self.nodes[self.at], step) {
                (Node::Say(line, next), Move::Continue) => {
                    assert_eq!(screen.lines[0], *line);
                    *next
                }
                (Node::Menu(options), Move::Choose { index, text }) => {
                    assert_eq!(options[*index].0, text);
                    options[*index].1
                }
                _ => panic!("a move the screen does not offer"),
            };
            self.show(next)
        }
        async fn finish(&mut self) -> Vec<String> {
            self.finished += 1;
            vec![format!("run {} ended", self.finished)]
        }
    }

    fn block<F: Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(f)
    }

    #[test]
    fn every_option_is_walked_once_and_each_end_is_named() {
        // Greeting > menu: chat (a line, then a second menu), shop, a
        // refusal closed, a refusal left open; the second menu: a hang, an
        // error, back to the first menu.
        let menu: &'static [(&str, Next)] = &[
            ("Chat", Next::To(2)),
            ("Shop", Next::Shop),
            ("Quest", Next::Refuse(true)),
            ("Broken", Next::Refuse(false)),
        ];
        let sub: &'static [(&str, Next)] = &[
            ("Wait", Next::Hang),
            ("Crash", Next::Error),
            ("Back", Next::To(1)),
        ];
        let mut fake = Fake::new(vec![
            Node::Say("Hello", Next::To(1)),
            Node::Menu(menu),
            Node::Say("Chatting", Next::To(3)),
            Node::Menu(sub),
        ]);
        let e = block(explore(&mut fake, Limits::default()));
        let ends: Vec<(String, &str)> = e.paths.iter().map(|p| (p.route(), p.end.kind())).collect();
        let route = |s: &str| s.to_owned();
        assert_eq!(
            ends,
            vec![
                (
                    route("Talk-to > 1x Continue > \"Chat\" > 1x Continue > \"Wait\""),
                    "hang"
                ),
                (
                    route("Talk-to > 1x Continue > \"Chat\" > 1x Continue > \"Crash\""),
                    "error"
                ),
                (
                    route("Talk-to > 1x Continue > \"Chat\" > 1x Continue > \"Back\""),
                    "loop"
                ),
                (route("Talk-to > 1x Continue > \"Shop\""), "interface"),
                (route("Talk-to > 1x Continue > \"Quest\""), "refused-closed"),
                (route("Talk-to > 1x Continue > \"Broken\""), "refused-open"),
            ]
        );
        assert_eq!(fake.begun, 6, "one fresh character per path");
        assert_eq!(fake.finished, 6);
        assert_eq!(e.unexplored, 0);
        assert_eq!(e.worst(), Severity::Problem);
        assert_eq!(e.paths[2].end, End::Loop { to: 1 });
        assert_eq!(e.paths[0].notes, vec!["run 1 ended"]);
        let text = summary("gee", &e);
        assert!(text.starts_with("gee: 6 paths ("), "{text}");
        assert!(text.contains("[problem]"), "{text}");
        assert!(text.contains("LEFT OPEN"), "{text}");
        let json = target_json(&json!({"topic": "gee"}), &e);
        assert_eq!(json["paths"], 6);
        assert_eq!(json["pathList"][5]["end"]["closed"], false);
    }

    #[test]
    fn a_plain_dialogue_is_one_path_and_ok() {
        let mut fake = Fake::new(vec![
            Node::Say("One", Next::To(1)),
            Node::Say("Two", Next::Close),
        ]);
        let e = block(explore(&mut fake, Limits::default()));
        assert_eq!(e.paths.len(), 1);
        assert_eq!(e.paths[0].end, End::Closed);
        assert_eq!(e.paths[0].steps.len(), 2);
        assert_eq!(e.worst(), Severity::Ok);
        assert_eq!(fake.log, vec!["Continue", "Continue"]);
    }

    #[test]
    fn limits_stop_runs_and_depth() {
        let menu: &'static [(&str, Next)] =
            &[("A", Next::Close), ("B", Next::Close), ("C", Next::Close)];
        let mut fake = Fake::new(vec![Node::Menu(menu)]);
        let e = block(explore(&mut fake, Limits { depth: 80, runs: 2 }));
        assert_eq!(e.paths.len(), 2);
        assert_eq!(e.unexplored, 1);
        assert_eq!(e.worst(), Severity::Incomplete);
        // A Continue chain that never ends stops at the depth limit.
        let mut fake = Fake::new(vec![Node::Say("Again", Next::To(0))]);
        let e = block(explore(&mut fake, Limits { depth: 5, runs: 10 }));
        assert_eq!(e.paths.len(), 1);
        assert_eq!(e.paths[0].end, End::DepthLimit);
        assert_eq!(e.paths[0].steps.len(), 6);
    }

    #[test]
    fn a_screen_without_continue_or_options_is_stuck() {
        let mut fake = Fake::new(vec![Node::Dumb("...")]);
        let e = block(explore(&mut fake, Limits::default()));
        assert_eq!(e.paths[0].end, End::Stuck);
        assert_eq!(e.worst(), Severity::Problem);
    }
}
