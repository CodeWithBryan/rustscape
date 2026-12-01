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
//! option there as a new prefix. Continue screens have one way on.
//!
//! An options screen is a **node**: its title and options, the screen shown
//! just before it (what led to it) and the state the driver can see (the
//! inventory and equipment). Menu text alone is not a node: a generic
//! Yes/No asked after two different questions is two nodes, and a menu
//! shown again after a purchase changed the inventory is a new node, so
//! neither cuts the other's branches. A run that meets a node it showed
//! earlier in the same run ends as a [`End::Loop`]; one that meets a node
//! another run expanded ends as [`End::Joined`] (that run queued its
//! options). Both are normal ends only when the driver proves the state
//! whole ([`Observed::state_proven`]: the live driver adds the server's
//! digest of every attribute and varp); a loop or join reached after an
//! option choice without that proof is graded incomplete, never silently
//! ok, since a choice may have changed state the key does not hold.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
    /// Nothing changed within the wait: the world ticks waited and whether
    /// the chatbox is still open.
    Hang { ticks: u32, open: bool },
    /// Talk-to opened no dialogue at all.
    NoDialogue,
    /// A packet, tick or pulse error that is not a named refusal, a closed
    /// session, or a run that could not start.
    Error(String),
}

/// An outcome with the step's notes (not-ported answers the step reached,
/// game messages), the state the driver sees after it, and when it ran.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Observed {
    pub outcome: Option<Outcome>,
    pub notes: Vec<String>,
    /// What the driver can see of the character's state after the step
    /// (the live driver: inventory and equipment): part of a node's key.
    pub state: String,
    /// When the step ran, in milliseconds since the driver's epoch (the
    /// live driver matches world log lines to steps with it).
    pub window: Option<(u64, u64)>,
    /// `state` holds every state the dialogue can branch on (the live
    /// driver: inventory, equipment and the server's attribute and varp
    /// digest). Without it a loop or join after a choice is incomplete.
    pub state_proven: bool,
}
impl Observed {
    pub fn new(outcome: Outcome) -> Self {
        Self {
            outcome: Some(outcome),
            ..Self::default()
        }
    }
    pub fn with_notes(outcome: Outcome, notes: Vec<String>) -> Self {
        Self {
            outcome: Some(outcome),
            notes,
            ..Self::default()
        }
    }
}

/// What a run left when it ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Finished {
    pub notes: Vec<String>,
    /// The inventory's change over the run: (item id, amount gained or lost).
    pub inventory: Vec<(i32, i64)>,
}

/// One run in a world.
pub trait Driver {
    /// A fresh character beside the NPC (state restored), then Talk-to.
    fn begin(&mut self, run: usize) -> impl Future<Output = Observed>;
    /// Sends `step` on `screen` and answers what followed.
    fn act(&mut self, step: &Move, screen: &Screen) -> impl Future<Output = Observed>;
    /// Ends the run (logs the character out).
    fn finish(&mut self) -> impl Future<Output = Finished>;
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
    /// The node at this step was shown before in the same run: the same
    /// menu, led to by the same screen, with the same state.
    Loop {
        to: usize,
    },
    /// The node was expanded by an earlier run, which queued its options.
    Joined {
        run: usize,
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
    /// The rest of a branch is unexplored or uncertain: the depth limit, the
    /// run limit, a replay that met another menu than the one queued, a
    /// target's expectation not met. It fails the run too.
    Incomplete,
    /// A named refusal closed by the dead-end rule: the gap is known.
    Refusal,
    /// A normal end.
    Ok,
}
impl Severity {
    pub fn name(self) -> &'static str {
        match self {
            Self::Problem => "problem",
            Self::Incomplete => "incomplete",
            Self::Refusal => "refusal",
            Self::Ok => "ok",
        }
    }
    /// Whether this grade fails an exploration.
    pub fn fails(self) -> bool {
        self <= Self::Incomplete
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
            Self::Closed | Self::Interface(_) | Self::Loop { .. } | Self::Joined { .. } => {
                Severity::Ok
            }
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
            Self::Joined { .. } => "joined",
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
                "HANG: nothing for {ticks} world ticks, the chatbox {}",
                if *open { "open" } else { "closed" }
            ),
            Self::NoDialogue => "Talk-to opened no dialogue".into(),
            Self::Error(e) => format!("ERROR: {e}"),
            Self::Loop { to } => format!("back to the menu of step {to}"),
            Self::Joined { run } => format!("joins the menu run {run} explored"),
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
            Self::Joined { run } => v["run"] = json!(run),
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
/// last screen of a path that ended there), the notes of the step that
/// showed it and when that step ran.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub screen: Screen,
    pub took: Option<Move>,
    pub notes: Vec<String>,
    pub window: Option<(u64, u64)>,
}

/// One option choice of a prefix, with the menu it was made on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub index: usize,
    pub title: Option<String>,
    pub options: Vec<String>,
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
    /// The end step's window.
    pub end_window: Option<(u64, u64)>,
    /// The inventory's change over the run.
    pub inventory: Vec<(i32, i64)>,
    /// A replayed choice met another menu than the run that queued it
    /// (randomness, or state the node key cannot see): what differed.
    pub divergence: Option<String>,
    /// The path ended as a loop or join after an option choice, at a node
    /// whose state the driver did not prove whole.
    pub unproven: bool,
}
impl Path {
    /// The path's grade: its end's, or incomplete when the replay diverged
    /// or a loop or join's state is not proven.
    pub fn severity(&self) -> Severity {
        let end = self.end.severity();
        if self.divergence.is_some() || self.unproven {
            end.min(Severity::Incomplete)
        } else {
            end
        }
    }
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
    /// Every text shown on the path (titles, lines and options).
    pub fn texts(&self) -> impl Iterator<Item = &str> {
        self.steps.iter().flat_map(|s| {
            s.screen
                .title
                .iter()
                .chain(s.screen.lines.iter())
                .map(String::as_str)
        })
    }
    pub fn json(&self) -> Value {
        json!({
            "run": self.run,
            "route": self.route(),
            "choices": self.choices,
            "end": self.end.json(),
            "severity": self.severity().name(),
            "notes": self.notes,
            "inventory": self.inventory,
            "divergence": self.divergence,
            "unproven": self.unproven,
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
    /// Expectations of the target that no path met
    /// ([`Exploration::expect`]).
    pub unmet: Vec<String>,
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
        let paths = self.paths.iter().map(Path::severity);
        let limited =
            (self.unexplored > 0 || !self.unmet.is_empty()).then_some(Severity::Incomplete);
        paths.chain(limited).min().unwrap_or(Severity::Ok)
    }
    /// Checks a target's expectations: every text in `reach` is shown on
    /// some path (a substring of a title, line or option), and every
    /// `(item, amount)` in `gains` is some path's inventory change for that
    /// item. Each one no path meets is kept in [`Exploration::unmet`].
    pub fn expect(&mut self, reach: &[String], gains: &[(i32, i64)]) {
        for text in reach {
            if !self
                .paths
                .iter()
                .any(|p| p.texts().any(|t| t.contains(text.as_str())))
            {
                self.unmet.push(format!("no path shows {text:?}"));
            }
        }
        for gain in gains {
            if !self.paths.iter().any(|p| p.inventory.contains(gain)) {
                self.unmet
                    .push(format!("no path changes item {} by {:+}", gain.0, gain.1));
            }
        }
    }
    /// The distinct inventory changes with how many paths made each.
    pub fn inventory_changes(&self) -> BTreeMap<Vec<(i32, i64)>, usize> {
        let mut changes = BTreeMap::new();
        for p in self.paths.iter().filter(|p| !p.inventory.is_empty()) {
            *changes.entry(p.inventory.clone()).or_default() += 1;
        }
        changes
    }
}

/// A node: an options screen, the screen before it and the visible state.
type Node = (
    Option<String>,
    Vec<String>,
    Option<(ScreenKind, Vec<String>)>,
    String,
);

/// A path that ends on a screen keeps it as its last step.
fn ended(
    steps: &mut Vec<Step>,
    window: Option<(u64, u64)>,
    end: End,
    screen: Screen,
    notes: Vec<String>,
) -> (End, Vec<String>, Option<(u64, u64)>) {
    steps.push(Step {
        screen,
        took: None,
        notes,
        window,
    });
    (end, Vec::new(), None)
}

/// Explores every path with `driver`, depth first, lower options first.
pub async fn explore<D: Driver>(driver: &mut D, limits: Limits) -> Exploration {
    let mut queue: Vec<Vec<Choice>> = vec![Vec::new()];
    let mut paths = Vec::new();
    // Every node a run expanded (queued the other options of), by run.
    let mut expanded: BTreeMap<Node, usize> = BTreeMap::new();
    while let Some(prefix) = queue.pop() {
        if paths.len() >= limits.runs {
            queue.push(prefix);
            break;
        }
        let run = paths.len();
        let mut observed = driver.begin(run).await;
        let mut steps: Vec<Step> = Vec::new();
        let mut choices: Vec<Choice> = Vec::new();
        let mut seen: Vec<(Node, usize)> = Vec::new();
        let mut divergence = None;
        let mut unproven = false;
        let mut queued: Vec<Vec<Choice>> = Vec::new();
        let (end, mut notes, end_window) = loop {
            let notes = std::mem::take(&mut observed.notes);
            let window = observed.window;
            let state = std::mem::take(&mut observed.state);
            let proven = observed.state_proven;
            let screen = match observed.outcome.take() {
                Some(Outcome::Screen(screen)) => screen,
                Some(other) => break (End::from(other), notes, window),
                None => {
                    break (
                        End::Error("the driver answered nothing".into()),
                        notes,
                        window,
                    );
                }
            };
            if steps.len() >= limits.depth {
                break ended(&mut steps, window, End::DepthLimit, screen, notes);
            }
            let step = match screen.kind {
                ScreenKind::Options => {
                    let before = steps
                        .last()
                        .map(|s| (s.screen.kind, s.screen.lines.clone()));
                    let node: Node = (screen.title.clone(), screen.lines.clone(), before, state);
                    if let Some(&(_, at)) = seen.iter().find(|(n, _)| *n == node) {
                        unproven = !proven && !choices.is_empty();
                        break ended(&mut steps, window, End::Loop { to: at }, screen, notes);
                    }
                    seen.push((node.clone(), steps.len()));
                    let depth = choices.len();
                    let index = if let Some(replayed) = prefix.get(depth) {
                        if replayed.title != screen.title || replayed.options != screen.lines {
                            divergence.get_or_insert(format!(
                                "choice {depth}: queued on {:?} {:?}, met {:?} {:?}",
                                replayed.title, replayed.options, screen.title, screen.lines
                            ));
                        }
                        // The same option by its text where it is offered.
                        let wanted = replayed.options.get(replayed.index);
                        match wanted.and_then(|w| screen.lines.iter().position(|l| l == w)) {
                            Some(i) => i,
                            None if replayed.index < screen.lines.len() => replayed.index,
                            None => {
                                divergence.get_or_insert(format!(
                                    "choice {depth}: option {} is not offered",
                                    replayed.index
                                ));
                                0
                            }
                        }
                    } else {
                        if let Some(&by) = expanded.get(&node) {
                            unproven = !proven && !choices.is_empty();
                            break ended(
                                &mut steps,
                                window,
                                End::Joined { run: by },
                                screen,
                                notes,
                            );
                        }
                        expanded.insert(node, run);
                        for other in 1..screen.lines.len() {
                            let mut next = choices.clone();
                            next.push(Choice {
                                index: other,
                                title: screen.title.clone(),
                                options: screen.lines.clone(),
                            });
                            queued.push(next);
                        }
                        0
                    };
                    choices.push(Choice {
                        index,
                        title: screen.title.clone(),
                        options: screen.lines.clone(),
                    });
                    Move::Choose {
                        index,
                        text: screen.lines.get(index).cloned().unwrap_or_default(),
                    }
                }
                _ if screen.can_continue => Move::Continue,
                _ => break ended(&mut steps, window, End::Stuck, screen, notes),
            };
            observed = driver.act(&step, &screen).await;
            steps.push(Step {
                screen,
                took: Some(step),
                notes,
                window,
            });
        };
        let finished = driver.finish().await;
        notes.extend(finished.notes);
        // Depth first, lower options first: the stack takes the last pushed,
        // so it is kept in descending order of choices (every prefix still
        // queued is greater than the ones this run adds).
        let key = |c: &Vec<Choice>| c.iter().map(|c| c.index).collect::<Vec<_>>();
        queued.sort_by_key(|c| std::cmp::Reverse(key(c)));
        queue.extend(queued);
        paths.push(Path {
            run,
            choices: choices.iter().map(|c| c.index).collect(),
            steps,
            end,
            notes,
            end_window,
            inventory: finished.inventory,
            divergence,
            unproven,
        });
    }
    Exploration {
        paths,
        unexplored: queue.len(),
        unmet: Vec::new(),
    }
}

fn change_text(change: &[(i32, i64)]) -> String {
    change
        .iter()
        .map(|(id, n)| format!("item {id} {n:+}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The report of one explored target, as JSON.
pub fn target_json(target: &Value, exploration: &Exploration) -> Value {
    json!({
        "target": target,
        "worst": exploration.worst().name(),
        "counts": exploration.counts(),
        "paths": exploration.paths.len(),
        "unexplored": exploration.unexplored,
        "unmet": exploration.unmet,
        "inventoryChanges": exploration
            .inventory_changes()
            .iter()
            .map(|(c, n)| json!({"change": c, "paths": n}))
            .collect::<Vec<_>>(),
        "pathList": exploration.paths.iter().map(Path::json).collect::<Vec<_>>(),
    })
}

/// A readable summary of one explored target: the counts, the inventory
/// changes, the expectations not met, then every path that is not a normal
/// end, worst first.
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
    for (change, n) in exploration.inventory_changes() {
        out.push_str(&format!(
            "  inventory: {} ({n} path{})\n",
            change_text(&change),
            if n == 1 { "" } else { "s" }
        ));
    }
    for unmet in &exploration.unmet {
        out.push_str(&format!("  [incomplete] expectation not met: {unmet}\n"));
    }
    let mut flagged: Vec<&Path> = exploration
        .paths
        .iter()
        .filter(|p| p.severity() != Severity::Ok)
        .collect();
    flagged.sort_by_key(|p| (p.severity(), p.run));
    for p in flagged {
        out.push_str(&format!(
            "  [{}] {}: {}\n",
            p.severity().name(),
            p.route(),
            p.end.describe(),
        ));
        if let Some(d) = &p.divergence {
            out.push_str(&format!("      replay diverged: {d}\n"));
        }
        if p.unproven {
            out.push_str(
                "      the state at that menu is not proven the same (attributes and varps unseen)\n",
            );
        }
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
        /// Gains an item (the visible state changes), then goes on.
        Gain(usize),
        Close,
        Shop,
        Refuse(bool),
        Hang,
        Error,
    }
    type Menu = &'static [(&'static str, Next)];
    struct Fake {
        nodes: Vec<Node>,
        at: usize,
        held: i64,
        begun: usize,
        finished: usize,
        log: Vec<String>,
        /// From the run after this many, the menu at this index shows
        /// these options instead.
        shifts: Option<(usize, usize, Menu)>,
        /// The fake's state is the whole state (proven).
        proven: bool,
    }
    impl Fake {
        fn new(nodes: Vec<Node>) -> Self {
            Self {
                nodes,
                at: 0,
                held: 0,
                begun: 0,
                finished: 0,
                log: vec![],
                shifts: None,
                proven: true,
            }
        }
        fn node(&self, i: usize) -> Node {
            match self.shifts {
                Some((at, after, menu)) if at == i && self.begun > after => Node::Menu(menu),
                _ => self.nodes[i].clone(),
            }
        }
        fn show(&mut self, next: Next) -> Observed {
            let outcome = match next {
                Next::To(i) | Next::Gain(i) => {
                    if matches!(next, Next::Gain(_)) {
                        self.held += 1;
                    }
                    self.at = i;
                    Outcome::Screen(match self.node(i) {
                        Node::Say(line, _) => Screen {
                            interface: 241,
                            kind: ScreenKind::Npc,
                            title: Some("Gee".into()),
                            lines: vec![line.into()],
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
                            lines: vec![line.into()],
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
                    ticks: 12,
                    open: true,
                },
                Next::Error => Outcome::Error("boom".into()),
            };
            Observed {
                outcome: Some(outcome),
                state: format!("held {}", self.held),
                state_proven: self.proven,
                ..Observed::default()
            }
        }
    }
    impl Driver for Fake {
        async fn begin(&mut self, _: usize) -> Observed {
            self.begun += 1;
            self.held = 0;
            self.show(Next::To(0))
        }
        async fn act(&mut self, step: &Move, screen: &Screen) -> Observed {
            self.log.push(format!("{step:?}"));
            let next = match (self.node(self.at), step) {
                (Node::Say(line, next), Move::Continue) => {
                    assert_eq!(screen.lines[0], line);
                    next
                }
                (Node::Menu(options), Move::Choose { index, text }) => {
                    assert_eq!(options[*index].0, text);
                    options[*index].1
                }
                _ => panic!("a move the screen does not offer"),
            };
            self.show(next)
        }
        async fn finish(&mut self) -> Finished {
            self.finished += 1;
            Finished {
                notes: vec![format!("run {} ended", self.finished)],
                inventory: if self.held > 0 {
                    vec![(33, self.held)]
                } else {
                    vec![]
                },
            }
        }
    }

    fn block<F: Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(f)
    }

    fn ends(e: &Exploration) -> Vec<(String, &'static str)> {
        e.paths.iter().map(|p| (p.route(), p.end.kind())).collect()
    }
    fn kinds(e: &Exploration) -> Vec<&'static str> {
        e.paths.iter().map(|p| p.end.kind()).collect()
    }

    #[test]
    fn every_option_is_walked_once_and_each_end_is_named() {
        // Greeting > menu: chat (a line, then a second menu), shop, a
        // refusal closed, a refusal left open; the second menu: a hang, an
        // error, back through the greeting to the first menu (the same
        // node: a loop).
        let menu: Menu = &[
            ("Chat", Next::To(2)),
            ("Shop", Next::Shop),
            ("Quest", Next::Refuse(true)),
            ("Broken", Next::Refuse(false)),
        ];
        let sub: Menu = &[
            ("Wait", Next::Hang),
            ("Crash", Next::Error),
            ("Back", Next::To(0)),
        ];
        let mut fake = Fake::new(vec![
            Node::Say("Hello", Next::To(1)),
            Node::Menu(menu),
            Node::Say("Chatting", Next::To(3)),
            Node::Menu(sub),
        ]);
        let e = block(explore(&mut fake, Limits::default()));
        let r = |s: &str| s.to_owned();
        assert_eq!(
            ends(&e),
            vec![
                (
                    r("Talk-to > 1x Continue > \"Chat\" > 1x Continue > \"Wait\""),
                    "hang"
                ),
                (
                    r("Talk-to > 1x Continue > \"Chat\" > 1x Continue > \"Crash\""),
                    "error"
                ),
                (
                    r("Talk-to > 1x Continue > \"Chat\" > 1x Continue > \"Back\" > 1x Continue"),
                    "loop"
                ),
                (r("Talk-to > 1x Continue > \"Shop\""), "interface"),
                (r("Talk-to > 1x Continue > \"Quest\""), "refused-closed"),
                (r("Talk-to > 1x Continue > \"Broken\""), "refused-open"),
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
    fn the_same_menu_after_another_screen_is_a_node_of_its_own() {
        // Two questions each end in a Yes/No menu with the same title and
        // options: the second is not cut as a loop or a join of the first,
        // and both of its options run.
        let first: Menu = &[("Yes", Next::To(2)), ("No", Next::Close)];
        let second: Menu = &[("Yes", Next::Close), ("No", Next::Shop)];
        let mut fake = Fake::new(vec![
            Node::Say("Do you want a candle?", Next::To(1)),
            Node::Menu(first),
            Node::Say("Do you want a lantern?", Next::To(3)),
            Node::Menu(second),
        ]);
        let e = block(explore(&mut fake, Limits::default()));
        assert_eq!(kinds(&e), vec!["closed", "interface", "closed"]);
        assert_eq!(e.worst(), Severity::Ok);
    }

    #[test]
    fn a_menu_shown_again_after_the_state_changed_is_expanded_again() {
        // Buying (an item gained) leads back to the same menu through the
        // same screen: the state differs, so the menu's options run again
        // (each purchase is a new state, until the depth limit).
        let menu: Menu = &[("Buy", Next::Gain(0)), ("Leave", Next::Close)];
        let mut fake = Fake::new(vec![Node::Say("Welcome", Next::To(1)), Node::Menu(menu)]);
        let e = block(explore(&mut fake, Limits { depth: 7, runs: 20 }));
        assert!(
            e.paths
                .iter()
                .any(|p| p.inventory == vec![(33, 1)] && p.end == End::Closed),
            "buying once then leaving: {:?}",
            ends(&e)
        );
        assert!(
            e.paths
                .iter()
                .any(|p| p.inventory == vec![(33, 2)] && p.end == End::Closed),
            "buying twice then leaving: {:?}",
            ends(&e)
        );
        // Depth first: the first run buys until the depth limit.
        assert_eq!(e.paths[0].end, End::DepthLimit);
    }

    #[test]
    fn a_menu_another_run_expanded_is_joined() {
        // Both options lead to the same screen and menu: the second run
        // joins the node the first run expanded instead of walking it again.
        let top: Menu = &[("A", Next::To(2)), ("B", Next::To(2))];
        let shared: Menu = &[("X", Next::Close), ("Y", Next::Close)];
        let mut fake = Fake::new(vec![
            Node::Say("Hi", Next::To(1)),
            Node::Menu(top),
            Node::Say("Then", Next::To(3)),
            Node::Menu(shared),
        ]);
        let e = block(explore(&mut fake, Limits::default()));
        assert_eq!(kinds(&e), vec!["closed", "closed", "joined"]);
        assert_eq!(e.paths[2].end, End::Joined { run: 0 });
    }

    #[test]
    fn a_loop_or_join_after_a_choice_without_proven_state_is_incomplete() {
        // The same tree as the join test, with a driver that cannot see the
        // whole state: the join after a choice fails as incomplete.
        let top: Menu = &[("A", Next::To(2)), ("B", Next::To(2))];
        let shared: Menu = &[("X", Next::Close), ("Y", Next::Close)];
        let mut fake = Fake::new(vec![
            Node::Say("Hi", Next::To(1)),
            Node::Menu(top),
            Node::Say("Then", Next::To(3)),
            Node::Menu(shared),
        ]);
        fake.proven = false;
        let e = block(explore(&mut fake, Limits::default()));
        assert_eq!(kinds(&e), vec!["closed", "closed", "joined"]);
        assert!(e.paths[2].unproven);
        assert_eq!(e.paths[2].severity(), Severity::Incomplete);
        assert_eq!(e.worst(), Severity::Incomplete);
        assert!(summary("t", &e).contains("not proven the same"));
        // A loop back to the first menu after choosing Again is unproven
        // too; with the state proven, the same loop is ok.
        let menu: Menu = &[("Again", Next::To(0)), ("Stop", Next::Close)];
        let mut fake = Fake::new(vec![Node::Say("Hi", Next::To(1)), Node::Menu(menu)]);
        fake.proven = false;
        let e = block(explore(&mut fake, Limits::default()));
        assert_eq!(kinds(&e), vec!["loop", "closed"]);
        assert!(e.paths[0].unproven);
        let mut fake = Fake::new(vec![Node::Say("Hi", Next::To(1)), Node::Menu(menu)]);
        let e = block(explore(&mut fake, Limits::default()));
        assert!(!e.paths[0].unproven);
        assert_eq!(e.worst(), Severity::Ok);
    }

    #[test]
    fn a_replay_that_meets_another_menu_diverges_and_fails() {
        let top: Menu = &[("A", Next::Close), ("B", Next::Close)];
        let other: Menu = &[("C", Next::Close), ("D", Next::Close)];
        let mut fake = Fake::new(vec![Node::Say("Hi", Next::To(1)), Node::Menu(top)]);
        fake.shifts = Some((1, 1, other));
        let e = block(explore(&mut fake, Limits::default()));
        assert_eq!(e.paths.len(), 2);
        assert!(e.paths[1].divergence.is_some());
        assert_eq!(e.paths[1].severity(), Severity::Incomplete);
        assert_eq!(e.worst(), Severity::Incomplete);
        assert!(e.worst().fails());
        assert!(summary("t", &e).contains("replay diverged"));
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
        assert!(!e.worst().fails());
        assert_eq!(fake.log, vec!["Continue", "Continue"]);
    }

    #[test]
    fn limits_and_unmet_expectations_fail() {
        let menu: Menu = &[("A", Next::Close), ("B", Next::Close), ("C", Next::Close)];
        let mut fake = Fake::new(vec![Node::Menu(menu)]);
        let e = block(explore(&mut fake, Limits { depth: 80, runs: 2 }));
        assert_eq!(e.paths.len(), 2);
        assert_eq!(e.unexplored, 1);
        assert_eq!(e.worst(), Severity::Incomplete);
        assert!(e.worst().fails());
        // A Continue chain that never ends stops at the depth limit.
        let mut fake = Fake::new(vec![Node::Say("Again", Next::To(0))]);
        let e = block(explore(&mut fake, Limits { depth: 5, runs: 10 }));
        assert_eq!(e.paths.len(), 1);
        assert_eq!(e.paths[0].end, End::DepthLimit);
        assert_eq!(e.paths[0].steps.len(), 6);
        assert!(e.worst().fails());
        // Expectations: a text shown and an inventory change.
        let menu: Menu = &[("Buy", Next::Gain(2)), ("No", Next::Close)];
        let mut fake = Fake::new(vec![
            Node::Say("Hello", Next::To(1)),
            Node::Menu(menu),
            Node::Say("Thanks!", Next::Close),
        ]);
        let mut e = block(explore(&mut fake, Limits::default()));
        e.expect(&["Thanks!".into()], &[(33, 1)]);
        assert!(e.unmet.is_empty(), "{:?}", e.unmet);
        assert_eq!(e.worst(), Severity::Ok);
        assert!(summary("t", &e).contains("inventory: item 33 +1 (1 path)"));
        e.expect(&["Never said".into()], &[(995, -5)]);
        assert_eq!(e.unmet.len(), 2);
        assert_eq!(e.worst(), Severity::Incomplete);
    }

    #[test]
    fn a_screen_without_continue_or_options_is_stuck() {
        let mut fake = Fake::new(vec![Node::Dumb("...")]);
        let e = block(explore(&mut fake, Limits::default()));
        assert_eq!(e.paths[0].end, End::Stuck);
        assert_eq!(e.worst(), Severity::Problem);
    }
}
