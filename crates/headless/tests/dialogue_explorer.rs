//! The dialogue explorer (docs/dialogue-explorer.md): every branch of a
//! ported dialogue, walked in the live world, and how each one ends.
//!
//! The world is started in-process exactly as `live_agent.rs` (and the
//! server's `live_world.rs`) start it, with the log tap on
//! (`world::live::log_tap`). Each run makes a fresh character from a seed
//! save, with the target's location, inventory, skills, attributes and
//! quest stages, logs it in beside the NPC through the headless agent, and
//! [`rs09_headless::explore`] walks the tree: Talk-to, then every Continue
//! and option, one path per run, until the dialogue closes, a named
//! refusal is logged, an interface opens, nothing happens for the hang
//! wait, or a limit is hit.
//!
//! It runs only on request, so `cargo test` stays as fast as before:
//!
//! ```text
//! RS09_EXPLORE=all cargo test -p rs09-headless --test dialogue_explorer -- --nocapture
//! RS09_EXPLORE=gee-dialogue,donie-dialogue ...   # topics (crates/headless/explore/<topic>.toml)
//! RS09_EXPLORE=npc:2237 ...                       # any NPC id, at its first spawn
//! ```
//!
//! The report goes to `target/dialogue-explorer/report.json` and
//! `summary.txt` (or `RS09_EXPLORE_OUT`). The test fails when a path hangs,
//! leaves a refused dialogue open, errors or never opens, unless
//! `RS09_EXPLORE_REPORT_ONLY=1`. Without `RS09_EXPLORE` it checks only that
//! the target files are well formed.
//!
//! Needs the pinned cache (`assets/cache`) and the world data
//! (`runs/startup-loaders-oracle/template`, or `RS09_STARTUP_WORLD`).
use rs09_headless::{
    agent::{Action, Agent, DialogueKind, EQUIPMENT, Event, INVENTORY},
    explore::{self, Driver, Finished, Limits, Move, Observed, Outcome, Screen, ScreenKind},
    session::Session,
};
use rs09_server::{
    auth::storage::AccountStorage,
    runtime::{Config, Service},
    world::live::{boot::Options, log_tap::LogTap, not_ported, server},
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::time::{Instant, timeout_at};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn targets_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("explore")
}

fn inputs() -> Option<(PathBuf, PathBuf)> {
    let cache = std::env::var_os("RS09_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("assets/cache"));
    let data = std::env::var_os("RS09_STARTUP_WORLD")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("runs/startup-loaders-oracle/template"));
    (cache.join("main_file_cache.dat2").exists()
        && data.join("worldprops/default.conf").exists()
        && data.join("data/configs/npc_spawns.json").exists())
    .then_some((cache, data))
}

const PASSWORD: &str = "explorer";
const LIMIT: Duration = Duration::from_secs(20);
/// The chat interface the interpreter reopens in the chatbox when a
/// dialogue ends (`open_chatbox(manager, 137)`): not an interface the
/// dialogue opened.
const CHAT: i32 = 137;

// ------------------------------------------------------------------ targets

/// One dialogue to explore: an NPC and the character's state.
#[derive(Clone, Debug)]
struct Target {
    /// The file's topic (or `npc:<id>`).
    topic: String,
    label: Option<String>,
    npc: i32,
    at: [i32; 3],
    /// The NPC option slot that opens the dialogue (0, Talk-to).
    option: u8,
    inventory: Vec<(i32, i32, i32)>,
    skills: Vec<(usize, i32)>,
    attributes: Vec<(String, toml::Value)>,
    quests: Vec<(i32, i32)>,
    /// The save's `ironManMode` (0 none, 1 standard, 2 hardcore, 3 ultimate).
    ironman: Option<i32>,
    /// The account's rights (0 a regular player, 1 a moderator, 2 an
    /// administrator), stored before the login; default: what the world
    /// gives a new account.
    rights: Option<i32>,
    /// The NPC is the character's familiar: the save's `familiarManager`
    /// holds it (`originalId` the NPC), so the login spawns it beside the
    /// player.
    familiar: bool,
    /// Alfred Grimhand's Barcrawl in the save (`barCrawl`): started, and
    /// how many of the first bars are done (docs/barcrawl.md).
    barcrawl: Option<(bool, usize)>,
    /// Texts some path must show (substrings of a line, title or option).
    reach: Vec<String>,
    /// `(item, amount)`: an inventory change some path must make.
    gains: Vec<(i32, i64)>,
}
impl Target {
    fn name(&self) -> String {
        match &self.label {
            Some(label) => format!("{} ({label}, npc {})", self.topic, self.npc),
            None => format!("{} (npc {})", self.topic, self.npc),
        }
    }
    fn json(&self) -> Value {
        json!({
            "topic": self.topic,
            "label": self.label,
            "npc": self.npc,
            "at": self.at,
            "option": self.option,
            "inventory": self.inventory,
            "skills": self.skills,
            "attributes": self
                .attributes
                .iter()
                .map(|(k, v)| (k.clone(), format!("{v:?}")))
                .collect::<BTreeMap<_, _>>(),
            "quests": self.quests,
            "ironman": self.ironman,
            "rights": self.rights,
            "familiar": self.familiar,
            "barcrawl": self.barcrawl,
            "reach": self.reach,
            "gains": self.gains,
        })
    }
}

/// The first spawn tile of every NPC id (data/configs/npc_spawns.json).
fn spawns(data: &Path) -> BTreeMap<i32, [i32; 3]> {
    let text = std::fs::read_to_string(data.join("data/configs/npc_spawns.json")).unwrap();
    let rows: Vec<Value> = serde_json::from_str(&text).unwrap();
    let mut out = BTreeMap::new();
    for row in rows {
        let (Some(id), Some(loc)) = (row["npc_id"].as_str(), row["loc_data"].as_str()) else {
            continue;
        };
        let Ok(id) = id.parse::<i32>() else { continue };
        let Some(first) = loc.split('-').next() else {
            continue;
        };
        let parts: Vec<i32> = first
            .trim_matches(|c| c == '{' || c == '}')
            .split(',')
            .filter_map(|p| p.trim().parse().ok())
            .collect();
        if parts.len() >= 3 {
            out.entry(id).or_insert([parts[0], parts[1], parts[2]]);
        }
    }
    out
}

/// Every target file's topic, in name order.
fn topics() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(targets_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Reads explore/<topic>.toml. Unknown keys are refused (a typo must not
/// silently drop the state a branch needs). `spawns` gives the default
/// location when `at` is absent; without it any `at` is accepted.
fn read_targets(topic: &str, spawns: Option<&BTreeMap<i32, [i32; 3]>>) -> Vec<Target> {
    let path = targets_dir().join(format!("{topic}.toml"));
    let text = std::fs::read_to_string(&path).unwrap();
    let file: toml::Table =
        toml::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let known = |table: &toml::Table, keys: &[&str], what: &str| {
        for key in table.keys() {
            assert!(
                keys.contains(&key.as_str()),
                "{}: {what} has an unknown key {key:?} (known: {keys:?}; docs/dialogue-explorer.md)",
                path.display()
            );
        }
    };
    known(&file, &["target"], "the file");
    let rows = file
        .get("target")
        .and_then(|t| t.as_array())
        .unwrap_or_else(|| panic!("{}: no [[target]] tables", path.display()));
    let int = |v: &toml::Value| {
        v.as_integer()
            .unwrap_or_else(|| panic!("{}: {v:?} is not an integer", path.display())) as i32
    };
    let ints = |v: &toml::Value| -> Vec<i32> {
        v.as_array()
            .unwrap_or_else(|| panic!("{}: {v:?} is not an array", path.display()))
            .iter()
            .map(int)
            .collect()
    };
    rows.iter()
        .enumerate()
        .map(|(i, row)| {
            let row = row
                .as_table()
                .unwrap_or_else(|| panic!("{}: target {i} is not a table", path.display()));
            known(
                row,
                &[
                    "npc",
                    "label",
                    "at",
                    "option",
                    "inventory",
                    "skills",
                    "attributes",
                    "quests",
                    "ironman",
                    "rights",
                    "familiar",
                    "barcrawl",
                    "reach",
                    "gains",
                ],
                &format!("target {i}"),
            );
            let npc = int(row
                .get("npc")
                .unwrap_or_else(|| panic!("{}: target {i} has no npc", path.display())));
            let at = match row.get("at") {
                Some(at) => {
                    let at = ints(at);
                    assert_eq!(
                        at.len(),
                        3,
                        "{}: target {i}: at = [x, y, plane]",
                        path.display()
                    );
                    [at[0], at[1], at[2]]
                }
                None => spawns.map_or([0, 0, 0], |s| {
                    *s.get(&npc).unwrap_or_else(|| {
                        panic!(
                            "{}: target {i}: npc {npc} has no spawn; give `at`",
                            path.display()
                        )
                    })
                }),
            };
            let rows_of = |key: &str| -> Vec<Vec<i32>> {
                row.get(key)
                    .and_then(|v| v.as_array())
                    .map_or(Vec::new(), |rows| rows.iter().map(ints).collect())
            };
            let inventory = rows_of("inventory")
                .into_iter()
                .map(|r| {
                    assert_eq!(
                        r.len(),
                        3,
                        "{}: inventory rows are [slot, id, amount]",
                        path.display()
                    );
                    (r[0], r[1], r[2])
                })
                .collect();
            let skills = rows_of("skills")
                .into_iter()
                .map(|r| {
                    assert!(
                        r.len() == 2 && (0..25).contains(&r[0]) && (1..=99).contains(&r[1]),
                        "{}: skills rows are [skill 0-24, level 1-99]",
                        path.display()
                    );
                    (r[0] as usize, r[1])
                })
                .collect();
            let quests = rows_of("quests")
                .into_iter()
                .map(|r| {
                    assert_eq!(
                        r.len(),
                        2,
                        "{}: quests rows are [quest id, stage]",
                        path.display()
                    );
                    (r[0], r[1])
                })
                .collect();
            let attributes =
                row.get("attributes")
                    .and_then(|v| v.as_table())
                    .map_or(Vec::new(), |t| {
                        t.iter()
                            .map(|(k, v)| {
                                assert!(
                                    v.is_integer() || v.is_str() || v.is_bool(),
                                    "{}: attribute {k:?}: an integer, a string or a boolean",
                                    path.display()
                                );
                                (k.clone(), v.clone())
                            })
                            .collect()
                    });
            Target {
                topic: topic.to_owned(),
                label: row.get("label").and_then(|v| v.as_str()).map(str::to_owned),
                npc,
                at,
                option: row.get("option").map_or(0, |o| int(o) as u8),
                inventory,
                skills,
                attributes,
                quests,
                barcrawl: row.get("barcrawl").map(|v| {
                    let t = v.as_table().unwrap_or_else(|| {
                        panic!("{}: target {i}: barcrawl is a table", path.display())
                    });
                    known(t, &["started", "bars"], &format!("target {i} barcrawl"));
                    let started = t
                        .get("started")
                        .is_some_and(|b| b.as_bool().expect("barcrawl started is a boolean"));
                    let bars = t.get("bars").map_or(0, int) as usize;
                    assert!(
                        bars <= 10,
                        "{}: target {i}: barcrawl bars is 0-10",
                        path.display()
                    );
                    (started, bars)
                }),
                familiar: row
                    .get("familiar")
                    .map(|v| v.as_bool().expect("familiar is a boolean"))
                    .unwrap_or(false),
                rights: row.get("rights").map(|v| {
                    let rights = int(v);
                    assert!(
                        (0..=2).contains(&rights),
                        "{}: target {i}: rights is 0-2",
                        path.display()
                    );
                    rights
                }),
                reach: row
                    .get("reach")
                    .and_then(|v| v.as_array())
                    .map_or(Vec::new(), |texts| {
                        texts
                            .iter()
                            .map(|t| {
                                t.as_str()
                                    .unwrap_or_else(|| {
                                        panic!("{}: reach holds texts", path.display())
                                    })
                                    .to_owned()
                            })
                            .collect()
                    }),
                gains: rows_of("gains")
                    .into_iter()
                    .map(|r| {
                        assert_eq!(
                            r.len(),
                            2,
                            "{}: gains rows are [item, amount]",
                            path.display()
                        );
                        (r[0], i64::from(r[1]))
                    })
                    .collect(),
                ironman: row.get("ironman").map(|v| {
                    let mode = int(v);
                    assert!(
                        (0..=3).contains(&mode),
                        "{}: target {i}: ironman is 0-3",
                        path.display()
                    );
                    mode
                }),
            }
        })
        .collect()
}

/// The targets `RS09_EXPLORE` names: `all`, topics, or `npc:<id>`.
fn selected(request: &str, spawns: &BTreeMap<i32, [i32; 3]>) -> Vec<Target> {
    let mut out = Vec::new();
    for item in request.split(',').map(str::trim).filter(|i| !i.is_empty()) {
        if item == "all" {
            for topic in topics() {
                out.extend(read_targets(&topic, Some(spawns)));
            }
        } else if let Some(id) = item.strip_prefix("npc:") {
            let npc: i32 = id.parse().unwrap_or_else(|_| panic!("{item}: npc:<id>"));
            let at = *spawns
                .get(&npc)
                .unwrap_or_else(|| panic!("npc {npc} has no spawn in npc_spawns.json"));
            out.push(Target {
                topic: item.to_owned(),
                label: None,
                npc,
                at,
                option: 0,
                inventory: vec![],
                skills: vec![],
                attributes: vec![],
                quests: vec![],
                ironman: None,
                rights: None,
                familiar: false,
                barcrawl: None,
                reach: vec![],
                gains: vec![],
            });
        } else {
            assert!(
                targets_dir().join(format!("{item}.toml")).exists(),
                "{item}: no crates/headless/explore/{item}.toml (topics: {:?})",
                topics()
            );
            out.extend(read_targets(item, Some(spawns)));
        }
    }
    out
}

/// Every target file parses with known keys only and names no NPC twice
/// with the same label: checked without the world.
#[test]
fn explore_target_files_are_well_formed() {
    let names = topics();
    assert!(!names.is_empty(), "no crates/headless/explore/*.toml");
    for topic in names {
        let targets = read_targets(&topic, None);
        assert!(!targets.is_empty(), "{topic}: no targets");
        let mut seen = BTreeSet::new();
        for t in &targets {
            assert!(
                seen.insert((t.npc, t.label.clone())),
                "{topic}: npc {} with label {:?} twice",
                t.npc,
                t.label
            );
        }
    }
}

// ------------------------------------------------------------------- saves

/// The experience of the first point of a level (Skills.getExperienceByLevel).
fn experience_for(level: i32) -> f64 {
    let mut points = 0.0f64;
    for lvl in 1..level {
        points += (f64::from(lvl) + 300.0 * 2f64.powf(f64::from(lvl) / 7.0)).floor();
    }
    (points / 4.0).floor()
}

#[test]
fn experience_matches_the_level_table() {
    assert_eq!(experience_for(1), 0.0);
    assert_eq!(experience_for(2), 83.0);
    assert_eq!(experience_for(40), 37224.0);
    assert_eq!(experience_for(99), 13034431.0);
}

/// The seed character's save edited into `name`'s with the target's state.
fn write_save(players: &Path, seed: &str, name: &str, t: &Target) {
    let mut save: Value = serde_json::from_str(
        &std::fs::read_to_string(players.join(format!("{seed}.json"))).unwrap(),
    )
    .unwrap();
    save["core_data"]["location"] = Value::String(format!("{},{},{}", t.at[0], t.at[1], t.at[2]));
    save["core_data"]["inventory"] = t
        .inventory
        .iter()
        .map(|(slot, id, amount)| {
            json!({"slot": slot.to_string(), "id": id.to_string(),
                "amount": amount.to_string(), "charge": "1000"})
        })
        .collect();
    for &(skill, level) in &t.skills {
        let s = &mut save["skills"][skill];
        s["static"] = Value::String(level.to_string());
        s["dynamic"] = Value::String(level.to_string());
        s["experience"] = Value::String(format!("{:.1}", experience_for(level)));
    }
    if !t.attributes.is_empty() {
        let rows = save
            .as_object_mut()
            .unwrap()
            .entry("attributes")
            .or_insert_with(|| Value::Array(vec![]));
        let rows = rows.as_array_mut().unwrap();
        for (key, value) in &t.attributes {
            rows.retain(|r| r["key"].as_str() != Some(key.as_str()));
            let (kind, value) = match value {
                toml::Value::Integer(i) => ("int", Value::String(i.to_string())),
                toml::Value::Boolean(b) => ("bool", Value::Bool(*b)),
                other => ("str", Value::String(other.as_str().unwrap().to_owned())),
            };
            rows.push(json!({"type": kind, "key": key, "value": value}));
        }
    }
    if let Some(mode) = t.ironman {
        save["ironManMode"] = Value::String(mode.to_string());
    }
    if let Some((started, done)) = t.barcrawl {
        let bars: Vec<bool> = (0..10).map(|i| i < done).collect();
        save["barCrawl"] = json!({"started": started, "bars": bars});
    }
    if t.familiar {
        save["familiarManager"] = json!({"petDetails": {}, "familiar": {
            "originalId": t.npc.to_string(), "ticks": "3000", "specialPoints": "60",
            "lifepoints": 30}});
    }
    if !t.quests.is_empty() {
        let stages = save["quests"]["questStages"].as_array_mut().unwrap();
        for &(id, stage) in &t.quests {
            stages.retain(|q| q["questId"].as_str() != Some(id.to_string().as_str()));
            stages.push(json!({"questId": id.to_string(), "questStage": stage.to_string()}));
        }
    }
    std::fs::write(
        players.join(format!("{name}.json")),
        serde_json::to_string(&save).unwrap(),
    )
    .unwrap();
}

// ------------------------------------------------------------------ driver

/// Tunables from the environment.
#[derive(Clone, Copy)]
struct Tuning {
    limits: Limits,
    /// Ticks without a change before a step is a hang.
    hang_ticks: u32,
}
impl Tuning {
    fn from_env() -> Self {
        let num = |name: &str, default: usize| {
            std::env::var(name).ok().map_or(default, |v| {
                v.parse().unwrap_or_else(|_| panic!("{name}={v}"))
            })
        };
        Self {
            limits: Limits {
                depth: num("RS09_EXPLORE_DEPTH", Limits::default().depth),
                runs: num("RS09_EXPLORE_RUNS", Limits::default().runs),
            },
            hang_ticks: num("RS09_EXPLORE_HANG_TICKS", 12) as u32,
        }
    }
}

struct LiveDriver {
    address: SocketAddr,
    /// The world's account storage (a target's `rights`).
    accounts: Arc<dyn AccountStorage>,
    /// Step windows are milliseconds since this instant.
    epoch: std::time::Instant,
    players: PathBuf,
    seed: String,
    tap: LogTap,
    target: Target,
    tuning: Tuning,
    /// Character names are this prefix and the run number.
    prefix: String,
    name: String,
    agent: Option<Agent>,
    /// Lines the character's tap holds before Talk-to (every tick's own
    /// not-ported answers): left out of the steps' notes.
    baseline: BTreeSet<String>,
    start_inventory: BTreeMap<i32, i64>,
    /// Every not-ported answer noted in this run, so a step notes only what
    /// is new.
    noted: BTreeSet<String>,
}

fn inventory_of(agent: &Agent) -> BTreeMap<i32, i64> {
    let mut held = BTreeMap::new();
    for item in agent.view.inventory().iter().flatten() {
        *held.entry(item.id).or_default() += i64::from(item.amount);
    }
    held
}

fn screen_of(agent: &Agent) -> Option<Screen> {
    let d = agent.view.dialogue()?;
    Some(Screen {
        interface: d.interface,
        kind: match d.kind {
            DialogueKind::Npc { .. } => ScreenKind::Npc,
            DialogueKind::Player => ScreenKind::Player,
            DialogueKind::Plain => ScreenKind::Plain,
            DialogueKind::Options => ScreenKind::Options,
        },
        title: d.title.clone(),
        can_continue: d.resume().is_some(),
        lines: d.lines,
    })
}

/// "[NPC INTERACT]-----": the start of a development-mode debug block.
fn is_debug_header(message: &str) -> bool {
    message.starts_with('[') && message.ends_with("---") && message.contains("]-")
}

fn is_error(line: &str) -> bool {
    line.starts_with("packet error:")
        || line.starts_with("tick error:")
        || line.starts_with("pulse error:")
}

/// What the driver can see of the character's state: the inventory and
/// the equipment (part of a node's key, explore.rs).
fn state_of(agent: &Agent) -> String {
    let items = |id| {
        agent
            .view
            .container(id)
            .iter()
            .map(|i| i.map(|i| (i.id, i.amount)))
            .collect::<Vec<_>>()
    };
    format!("{:?} {:?}", items(INVENTORY), items(EQUIPMENT))
}

/// A wall-clock cap per world tick: a world that stopped ticking is an
/// error, not a hang the tick count would never reach.
const TICK_CAP: Duration = Duration::from_secs(5);

impl LiveDriver {
    fn agent(&mut self) -> &mut Agent {
        self.agent.as_mut().expect("a run in progress")
    }

    /// Frames until the world has ticked `ticks` more times (its player
    /// updates, one a tick), then the rest of that tick's frames.
    async fn pump_ticks(&mut self, ticks: u32) -> Result<(), String> {
        let target = self.agent().view.player_updates() + ticks as i32;
        let deadline = Instant::now() + TICK_CAP * ticks;
        while self.agent().view.player_updates() < target {
            match timeout_at(deadline, self.agent().next_frame()).await {
                Err(_) => return Err(format!("the world did not tick {ticks} times")),
                Ok(Err(e)) => return Err(format!("the session ended: {e}")),
                Ok(Ok(_)) => {}
            }
        }
        self.drain().await
    }

    /// The frames already on their way (the rest of a tick's flush).
    async fn drain(&mut self) -> Result<(), String> {
        loop {
            let deadline = Instant::now() + Duration::from_millis(60);
            match timeout_at(deadline, self.agent().next_frame()).await {
                Err(_) => return Ok(()),
                Ok(Err(e)) => return Err(format!("the session ended: {e}")),
                Ok(Ok(_)) => {}
            }
        }
    }

    fn millis(&self) -> u64 {
        self.epoch.elapsed().as_millis() as u64
    }

    /// Waits for what the last packet sent caused and classifies it.
    async fn observe(&mut self) -> Observed {
        let started = self.millis();
        let mut observed = self.classify().await;
        observed.window = Some((started, self.millis()));
        if let Some(agent) = &self.agent {
            // The server's digest of every attribute and varp (the tap
            // records it after each of the player's ticks) proves the state
            // whole; without it a loop or join after a choice is incomplete.
            let digest = self.tap.state_of(&self.name);
            observed.state_proven = digest.is_some();
            observed.state = format!("{} {}", state_of(agent), digest.unwrap_or_default());
        }
        observed
    }

    async fn classify(&mut self) -> Observed {
        let before = screen_of(self.agent());
        let ticks = self.tuning.hang_ticks;
        // The wait counts world ticks (player updates), not wall time: a
        // loaded machine slows the ticks, not the count.
        let last_tick = self.agent().view.player_updates() + ticks as i32;
        let deadline = Instant::now() + TICK_CAP * ticks;
        let mut lines: Vec<String> = Vec::new();
        let mut changed = false;
        while !changed && self.agent().view.player_updates() < last_tick {
            match timeout_at(deadline, self.agent().next_frame()).await {
                Err(_) => {
                    return Observed::new(Outcome::Error(format!(
                        "the world did not tick {ticks} times in {} s",
                        (TICK_CAP * ticks).as_secs()
                    )));
                }
                Ok(Err(e)) => {
                    return Observed::new(Outcome::Error(format!("the session ended: {e}")));
                }
                Ok(Ok(_)) => {}
            }
            let agent = self.agent.as_ref().unwrap();
            changed = agent.view.events().any(|e| {
                matches!(
                    e,
                    Event::DialogueOpened(_) | Event::DialogueClosed(_) | Event::InterfaceOpened(_)
                )
            }) || screen_of(agent) != before;
            lines.extend(self.tap.take_for(&self.name));
            changed |= lines.iter().any(|l| is_error(l));
        }
        if changed {
            // The rest of the tick, then, with the chatbox closed, three more
            // ticks for a dialogue that opens after the close.
            if let Err(e) = self.pump_ticks(1).await {
                return Observed::new(Outcome::Error(e));
            }
            if screen_of(self.agent()).is_none()
                && let Err(e) = self.pump_ticks(3).await
            {
                return Observed::new(Outcome::Error(e));
            }
        }
        lines.extend(self.tap.take_for(&self.name));
        let (events, _) = self.agent().view.drain_events();
        let mut notes = Vec::new();
        let mut refusals = Vec::new();
        let mut errors = Vec::new();
        for line in &lines {
            if let Some(at) = line.find(rs09_server::world::content::REFUSED) {
                // The message ends where the error's Debug quoting starts
                // (trimming `)` would cut the message's own parenthesis).
                let what = line[at..]
                    .split(['"', '\\'])
                    .next()
                    .unwrap_or_default()
                    .to_owned();
                if !refusals.contains(&what) {
                    refusals.push(what);
                }
            } else if is_error(line) {
                errors.push(line.clone());
            } else if (line.starts_with(not_ported::SKIPPED_PREFIX)
                || line.starts_with(not_ported::DEFAULT_PREFIX))
                && !self.baseline.contains(line)
                && self.noted.insert(line.clone())
            {
                notes.push(line.trim_start_matches("[live] ").to_owned());
            }
        }
        let mut opened = Vec::new();
        let mut debug_block = false;
        for event in &events {
            match event {
                // The development mode's debug blocks ("[NPC INTERACT]---",
                // "[CONTINUE OPT]---" ... "---") and "Dialogue opening - "
                // are not the dialogue's messages.
                Event::Message(m) if debug_block || is_debug_header(m) => {
                    debug_block = !m.chars().all(|c| c == '-') || is_debug_header(m);
                }
                Event::Message(m) if m.starts_with("Dialogue opening - ") => {}
                Event::Message(m) => notes.push(format!("message: {m}")),
                Event::InterfaceOpened(i) if *i != CHAT => opened.push(*i),
                _ => {}
            }
        }
        let screen = screen_of(self.agent());
        let outcome = if !errors.is_empty() {
            Outcome::Error(errors.join(" | "))
        } else if !refusals.is_empty() {
            Outcome::Refused {
                refusals,
                closed: screen.is_none(),
            }
        } else if let Some(&id) = opened.first() {
            Outcome::Interface(id)
        } else if let Some(screen) = screen {
            if changed {
                Outcome::Screen(screen)
            } else {
                Outcome::Hang { ticks, open: true }
            }
        } else if changed {
            Outcome::Closed
        } else {
            Outcome::Hang { ticks, open: false }
        };
        Observed::with_notes(outcome, notes)
    }

    async fn start(&mut self, run: usize) -> Result<Observed, String> {
        let login_started = self.millis();
        let observed = self.talk(run).await;
        // The first step's window covers the login, so a world line written
        // while the character logged in lists this target as a candidate.
        observed.map(|mut o| {
            if let Some((_, end)) = o.window {
                o.window = Some((login_started, end));
            }
            o
        })
    }

    async fn talk(&mut self, run: usize) -> Result<Observed, String> {
        self.name = format!("{}{run}", self.prefix);
        self.noted.clear();
        write_save(&self.players, &self.seed, &self.name, &self.target);
        if let Some(rights) = self.target.rights {
            let mut account = rs09_server::auth::account::UserAccountInfo::create_default(0);
            account.username = self.name.clone();
            account.rights = rights;
            self.accounts
                .store(account.shared())
                .map_err(|e| format!("{}'s account: {e:?}", self.name))?;
        }
        let session = Session::connect(self.address, false, &self.name, PASSWORD)
            .await
            .map_err(|e| format!("{}'s login: {e}", self.name))?;
        self.agent = Some(Agent::new(session.into_managed()));
        let npc = self.target.npc;
        let at = self.target.at;
        let agent = self.agent();
        agent
            .until(LIMIT, "the scene", |v| v.position().is_some())
            .await
            .map_err(|e| format!("{e}"))?;
        agent
            .until(LIMIT, "the NPC in view", |v| v.nearest_npc(npc).is_some())
            .await
            .map_err(|_| format!("npc {npc} is not in view at {at:?}"))?;
        // Two ticks alone: what every tick answers is not the dialogue's.
        self.pump_ticks(2).await?;
        self.baseline = self.tap.take_for(&self.name).into_iter().collect();
        self.agent().view.drain_events();
        self.start_inventory = inventory_of(self.agent());
        // The NPC may wander off while the player walks to it: Talk-to is
        // sent again to where it stands now, three times at most.
        let mut last = None;
        for _ in 0..3 {
            let index = self
                .agent()
                .view
                .nearest_npc(npc)
                .map(|n| n.index)
                .ok_or_else(|| format!("npc {npc} left the view"))?;
            let action = Action::NpcOption {
                option: self.target.option,
                index,
            };
            self.agent()
                .act(&action)
                .await
                .map_err(|e| format!("Talk-to: {e}"))?;
            let mut observed = self.observe().await;
            if !matches!(observed.outcome, Some(Outcome::Hang { open: false, .. })) {
                return Ok(observed);
            }
            observed.outcome = Some(Outcome::NoDialogue);
            last = Some(observed);
        }
        Ok(last.unwrap_or_else(|| Observed::new(Outcome::NoDialogue)))
    }
}

impl Driver for LiveDriver {
    async fn begin(&mut self, run: usize) -> Observed {
        match self.start(run).await {
            Ok(observed) => observed,
            Err(e) => Observed::new(Outcome::Error(e)),
        }
    }
    async fn act(&mut self, step: &Move, screen: &Screen) -> Observed {
        let component = match step {
            Move::Continue => match self.agent().view.dialogue().and_then(|d| d.resume()) {
                Some(Action::Resume { component }) => component,
                _ => {
                    return Observed::new(Outcome::Error(format!(
                        "no Continue on {:?}",
                        screen.lines
                    )));
                }
            },
            Move::Choose { index, .. } => {
                match self.agent().view.dialogue().and_then(|d| d.choose(*index)) {
                    Some(Action::Resume { component }) => component,
                    _ => {
                        return Observed::new(Outcome::Error(format!(
                            "no option {index} on {:?}",
                            screen.lines
                        )));
                    }
                }
            }
        };
        if let Err(e) = self.agent().act(&Action::Resume { component }).await {
            return Observed::new(Outcome::Error(format!("sending {step:?}: {e}")));
        }
        self.observe().await
    }
    async fn finish(&mut self) -> Finished {
        let Some(agent) = self.agent.take() else {
            return Finished::default();
        };
        let after = inventory_of(&agent);
        let mut inventory = Vec::new();
        let ids: BTreeSet<i32> = after
            .keys()
            .chain(self.start_inventory.keys())
            .copied()
            .collect();
        for id in ids {
            let delta = after.get(&id).copied().unwrap_or(0)
                - self.start_inventory.get(&id).copied().unwrap_or(0);
            if delta != 0 {
                inventory.push((id, delta));
            }
        }
        let _ = agent.close().await;
        // What the logout logs is not the next run's.
        tokio::time::sleep(Duration::from_millis(300)).await;
        let _ = self.tap.take_for(&self.name);
        Finished {
            notes: Vec::new(),
            inventory,
        }
    }
}

// --------------------------------------------------------------------- run

/// An absolute path the world's configuration can carry (live_agent.rs).
fn full_path(path: PathBuf) -> PathBuf {
    if cfg!(windows) {
        std::path::absolute(path).unwrap()
    } else {
        path.canonicalize().unwrap()
    }
}

/// The live ports (`content::PORTS` marked live) with no target file.
fn unexplorable_ports() -> Vec<&'static str> {
    let have = topics();
    rs09_server::world::content::PORTS
        .iter()
        .filter(|p| p.live && !have.iter().any(|t| t == p.topic))
        .map(|p| p.topic)
        .collect()
}

type Explored = (usize, Target, explore::Exploration);

/// Explores every target against the world at `address`, `jobs` targets at
/// a time, each in a thread of its own with a current-thread runtime.
/// A world log line written outside any player's packet, tick or pulse:
/// milliseconds since the epoch and the line.
type WorldLine = (u64, String);

/// Whether a world line is worth reporting: a refusal or an error.
///
/// The PacketProcessor's own "Error Processing" line is left out: it is
/// logged after the packet's handler returned, outside the player's
/// context, and the tap has already copied that error for the packet's
/// player ("packet error: ...").
fn notable(line: &str) -> bool {
    if line.starts_with("PacketProcessor ") && line.contains("Error Processing") {
        return false;
    }
    line.contains(rs09_server::world::content::REFUSED)
        || is_error(line)
        || line.contains("printStackTrace")
        || line.contains(" failed")
}

#[allow(clippy::too_many_arguments)]
fn explore_all(
    address: SocketAddr,
    accounts: &Arc<dyn AccountStorage>,
    players: &Path,
    seed: &str,
    tap: &LogTap,
    targets: &[Target],
    tuning: Tuning,
    jobs: usize,
) -> (Vec<Explored>, Vec<WorldLine>) {
    let epoch = std::time::Instant::now();
    let done = std::sync::atomic::AtomicBool::new(false);
    let world = std::sync::Mutex::new(Vec::<WorldLine>::new());
    let queue = std::sync::Mutex::new(
        targets
            .iter()
            .cloned()
            .enumerate()
            .rev()
            .collect::<Vec<_>>(),
    );
    let results = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        // The world's lines no player owns (an NPC's tick, a world pulse),
        // collected while the targets run, with their time.
        scope.spawn(|| {
            loop {
                let finished = done.load(std::sync::atomic::Ordering::SeqCst);
                let now = epoch.elapsed().as_millis() as u64;
                world.lock().unwrap().extend(
                    tap.take_world()
                        .into_iter()
                        .filter(|l| notable(l))
                        .map(|l| (now, l)),
                );
                if finished {
                    break;
                }
                std::thread::sleep(Duration::from_millis(200));
            }
        });
        let mut workers = Vec::new();
        for _ in 0..jobs.min(targets.len()) {
            workers.push(scope.spawn(|| {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                loop {
                    let next = queue.lock().unwrap().pop();
                    let Some((i, target)) = next else { break };
                    let name = target.name();
                    let begun = std::time::Instant::now();
                    eprintln!("exploring {name}");
                    let mut driver = LiveDriver {
                        address,
                        accounts: accounts.clone(),
                        epoch,
                        players: players.to_owned(),
                        seed: seed.to_owned(),
                        tap: tap.clone(),
                        target: target.clone(),
                        tuning,
                        prefix: format!("ex{i}r"),
                        name: String::new(),
                        agent: None,
                        baseline: BTreeSet::new(),
                        start_inventory: BTreeMap::new(),
                        noted: BTreeSet::new(),
                    };
                    let mut exploration =
                        runtime.block_on(explore::explore(&mut driver, tuning.limits));
                    exploration.expect(&target.reach, &target.gains);
                    eprintln!(
                        "explored {name}: {} paths in {} s (worst: {})",
                        exploration.paths.len(),
                        begun.elapsed().as_secs(),
                        exploration.worst().name()
                    );
                    results.lock().unwrap().push((i, target, exploration));
                }
            }));
        }
        for worker in workers {
            worker.join().expect("an explorer thread panicked");
        }
        done.store(true, std::sync::atomic::Ordering::SeqCst);
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|(i, _, _)| *i);
    let world = world.into_inner().unwrap();
    // A world line is noted on every step whose window holds it (the
    // collector reads every 200 ms, so a window is widened by that much).
    for (_, _, exploration) in &mut results {
        for path in &mut exploration.paths {
            for step in &mut path.steps {
                let Some((from, to)) = step.window else {
                    continue;
                };
                for (at, line) in &world {
                    if *at >= from && *at <= to + 250 {
                        step.notes.push(format!("world (not attributed): {line}"));
                    }
                }
            }
        }
    }
    (results, world)
}

#[test]
fn explore_dialogues() {
    let Ok(request) = std::env::var("RS09_EXPLORE") else {
        eprintln!(
            "SKIPPED: set RS09_EXPLORE=all (or topics, or npc:<id>) to explore dialogues (docs/dialogue-explorer.md)"
        );
        return;
    };
    let Some((cache, data)) = inputs() else {
        panic!(
            "the explorer needs assets/cache and runs/startup-loaders-oracle/template (or RS09_CACHE / RS09_STARTUP_WORLD)"
        );
    };
    // The config's parsePath drops a path's leading separator (live_agent.rs).
    #[cfg(unix)]
    std::env::set_current_dir("/").unwrap();
    let cache = full_path(root().join(cache));
    let data = full_path(root().join(data));
    let spawns = spawns(&data);
    let targets = selected(&request, &spawns);
    assert!(
        !targets.is_empty(),
        "RS09_EXPLORE={request} names no target"
    );
    let tuning = Tuning::from_env();
    let jobs: usize = std::env::var("RS09_EXPLORE_JOBS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8)
        .max(1);
    let out = std::env::var_os("RS09_EXPLORE_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("target/dialogue-explorer"));
    std::fs::create_dir_all(&out).unwrap();

    let saves = std::env::temp_dir().join(format!("rs09-explorer-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&saves);
    let running = server::start(Options {
        data,
        cache: cache.clone(),
        saves: saves.clone(),
        verbose: std::env::var_os("RS09_LIVE_VERBOSE").is_some(),
        event_probe: Vec::new(),
        quest_probe: false,
        skip_tutorial_login: true,
        content_probe: None,
    })
    .expect("the live world boots");
    let tap = running.log_tap();
    tap.enable();
    let limits = rs09_cache::Limits::default();
    let catalog = Arc::new(
        rs09_server::catalog::Catalog::new(
            rs09_cache::store::Store::open(
                &cache,
                rs09_cache::store::StorageMode::Resident,
                limits,
            )
            .unwrap(),
            limits,
            1024,
            16 * 1024 * 1024,
        )
        .unwrap(),
    );
    let service = Service::new(
        catalog,
        Config {
            authenticator: Some(running.authenticator.clone()),
            world: Some(running.gate.clone()),
            ..Config::default()
        },
        530,
    )
    .unwrap();
    let tokio = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    let started = std::time::Instant::now();
    let seed = "exseed";
    let (server, address) = tokio.block_on(async {
        let server = service
            .start("127.0.0.1:0".parse().unwrap(), None)
            .await
            .unwrap();
        let address = server.tcp;
        // A new character, whose save every run's character is made from.
        let session = Session::connect(address, false, seed, PASSWORD)
            .await
            .expect("the seed character's login");
        let mut agent = Agent::new(session.into_managed());
        agent
            .until(LIMIT, "the seed's scene", |v| v.position().is_some())
            .await
            .unwrap();
        agent.close().await.unwrap();
        let saved = saves.join("players").join(format!("{seed}.json"));
        for _ in 0..100 {
            if saved.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(saved.exists(), "the seed character's save");
        (server, address)
    });
    let _ = tap.take_for(seed);
    let _ = tap.take_world();
    let (results, world) = explore_all(
        address,
        &running.accounts,
        &saves.join("players"),
        seed,
        &tap,
        &targets,
        tuning,
        jobs,
    );
    tokio.block_on(server.shutdown()).unwrap();
    running.stop();
    let _ = std::fs::remove_dir_all(&saves);

    // The report.
    let missing = unexplorable_ports();
    let seconds = started.elapsed().as_secs();
    let mut text = format!(
        "Dialogue explorer: {} targets, {} paths, {seconds} s (RS09_EXPLORE={request}; depth {}, runs {}, hang {} ticks)\n\n",
        results.len(),
        results.iter().map(|(_, _, e)| e.paths.len()).sum::<usize>(),
        tuning.limits.depth,
        tuning.limits.runs,
        tuning.hang_ticks,
    );
    let mut ordered: Vec<&Explored> = results.iter().collect();
    ordered.sort_by_key(|(i, _, e)| (e.worst(), *i));
    for (_, target, exploration) in ordered {
        text.push_str(&explore::summary(&target.name(), exploration));
    }
    // The world bucket, grouped by line: how often, when, and the targets
    // whose runs were in progress then (the candidates; with
    // RS09_EXPLORE_JOBS=1 there is one).
    let groups = world_groups(&world, &results);
    if !groups.is_empty() {
        text.push_str(&format!(
            "\nWorld lines outside any player's packet, tick or pulse: {} (FAILS the run; RS09_EXPLORE_JOBS=1 attributes each to one target):\n",
            world.len()
        ));
        for g in &groups {
            text.push_str(&format!(
                "  [problem] {}x, {:.1}-{:.1} s: {}\n      candidate targets: {}\n",
                g.count,
                g.first as f64 / 1000.0,
                g.last as f64 / 1000.0,
                g.line,
                if g.candidates.is_empty() {
                    "none running".to_owned()
                } else {
                    g.candidates.join(", ")
                }
            ));
        }
    }
    if !missing.is_empty() {
        text.push_str(&format!(
            "\nLive ports with no crates/headless/explore/<topic>.toml (not explored): {}\n",
            missing.join(", ")
        ));
    }
    let report = json!({
        "request": request,
        "seconds": seconds,
        "limits": {
            "depth": tuning.limits.depth,
            "runs": tuning.limits.runs,
            "hangTicks": tuning.hang_ticks,
        },
        "unexplorablePorts": missing,
        "worldLines": groups
            .iter()
            .map(|g| json!({
                "line": g.line,
                "count": g.count,
                "firstMillis": g.first,
                "lastMillis": g.last,
                "candidates": g.candidates,
            }))
            .collect::<Vec<_>>(),
        "targets": results
            .iter()
            .map(|(_, t, e)| explore::target_json(&t.json(), e))
            .collect::<Vec<_>>(),
    });
    std::fs::write(
        out.join("report.json"),
        serde_json::to_string_pretty(&report).unwrap(),
    )
    .unwrap();
    std::fs::write(out.join("summary.txt"), &text).unwrap();
    eprintln!("{text}");
    eprintln!("report: {}", out.join("report.json").display());
    let mut problems: Vec<String> = results
        .iter()
        .filter(|(_, _, e)| e.worst().fails())
        .map(|(_, t, e)| format!("{} ({})", t.name(), e.worst().name()))
        .collect();
    problems.extend(
        groups
            .iter()
            .map(|g| format!("world line x{}: {}", g.count, g.line)),
    );
    if std::env::var_os("RS09_EXPLORE_REPORT_ONLY").is_none() {
        assert!(
            problems.is_empty(),
            "a problem path (a hang, an error, no dialogue, a refused dialogue left open), an incomplete one (a limit hit, a replay that diverged, an unproven loop, an expectation not met) or a refusal or error outside any player: {problems:?} (summary.txt)"
        );
    }
}

/// World lines with the same text, with when they were read and the
/// targets whose runs were in progress then.
struct WorldGroup {
    line: String,
    count: usize,
    first: u64,
    last: u64,
    candidates: Vec<String>,
}

/// The milliseconds a path's run spans: from its first step's window (the
/// login included) to its end.
fn run_span(path: &explore::Path) -> Option<(u64, u64)> {
    let windows = path
        .steps
        .iter()
        .filter_map(|s| s.window)
        .chain(path.end_window);
    let from = windows.clone().map(|w| w.0).min()?;
    let to = windows.map(|w| w.1).max()?;
    Some((from, to))
}

fn world_groups(world: &[WorldLine], results: &[Explored]) -> Vec<WorldGroup> {
    let mut groups: Vec<WorldGroup> = Vec::new();
    for (at, line) in world {
        // The collector reads every 200 ms: a line read at `at` was written
        // up to that much earlier.
        let candidates = results.iter().filter(|(_, _, e)| {
            e.paths
                .iter()
                .filter_map(run_span)
                .any(|(from, to)| at.saturating_sub(250) <= to && *at >= from)
        });
        let names: Vec<String> = candidates.map(|(_, t, _)| t.name()).collect();
        match groups.iter_mut().find(|g| g.line == *line) {
            Some(g) => {
                g.count += 1;
                g.last = *at;
                for n in names {
                    if !g.candidates.contains(&n) {
                        g.candidates.push(n);
                    }
                }
            }
            None => groups.push(WorldGroup {
                line: line.clone(),
                count: 1,
                first: *at,
                last: *at,
                candidates: names,
            }),
        }
    }
    groups
}
