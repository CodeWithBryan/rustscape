//! The native side of the jobs corpus: replays one case's operations over
//! `world::jobs` with a recording host that answers from the case's
//! declared state and routes the dialogue buttons as the oracle's recording
//! interpreter does (oracle/jobs).
use rs09_server::world::content_api::ui::split_lines;
use rs09_server::world::jobs::{
    self as jobs, END_DIALOGUE, Error, Expr, FileKind, Job, JobType, Manager, Result, Topic,
};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// A ServerStore value as json-simple parsed it, or as the classes put it.
#[derive(Clone, Debug)]
enum Stored {
    Long(i64),
    Double(f64),
    Int(i32),
    Text,
}

struct World<'a> {
    state: &'a Value,
    trace: Vec<Value>,
    name: String,
    artificial: bool,
    at: [i32; 3],
    held: BTreeMap<i32, i32>,
    elsewhere: Vec<i32>,
    levels: BTreeMap<i32, i32>,
    room: i32,
    ints: BTreeMap<String, i32>,
    manager: Option<Manager>,
    hooks: Vec<&'static str>,
    store: Vec<(String, Stored)>,
    rolls: usize,
    kints: usize,
    defined: bool,
    /// The open file: its kind, stage and NPC.
    file: Option<(FileKind, i32, i32)>,
    topics: Vec<Topic>,
}

fn ints(v: &Value) -> Vec<i32> {
    v.as_array()
        .map(|a| a.iter().map(|x| x.as_i64().unwrap() as i32).collect())
        .unwrap_or_default()
}

fn lines(message: &str) -> Value {
    json!(split_lines(message, 54).unwrap())
}

fn err(e: Error) -> String {
    match e {
        Error::Null => "Null".into(),
        Error::Cast => "Cast".into(),
        Error::Binding(m) => m,
    }
}

impl<'a> World<'a> {
    fn new(state: &'a Value) -> Self {
        let p = &state["player"];
        let mut w = World {
            state,
            trace: Vec::new(),
            name: p["name"].as_str().unwrap().to_owned(),
            artificial: false,
            at: [0; 3],
            held: BTreeMap::new(),
            elsewhere: Vec::new(),
            levels: BTreeMap::new(),
            room: 0,
            ints: BTreeMap::new(),
            manager: None,
            hooks: Vec::new(),
            store: Vec::new(),
            rolls: 0,
            kints: 0,
            defined: false,
            file: None,
            topics: Vec::new(),
        };
        w.update(p);
        if let Some(store) = state["store"].as_object() {
            for (k, v) in store {
                let value = if let Some(i) = v.as_i64() {
                    Stored::Long(i)
                } else if let Some(d) = v.as_f64() {
                    Stored::Double(d)
                } else {
                    Stored::Text
                };
                w.store.push((k.clone(), value));
            }
        }
        w
    }
    fn update(&mut self, p: &Value) {
        if let Some(a) = p["artificial"].as_bool() {
            self.artificial = a;
        }
        if p["location"].is_array() {
            let l = ints(&p["location"]);
            self.at = [l[0], l[1], l[2]];
        }
        if let Some(inv) = p["inventory"].as_object() {
            self.held = inv
                .iter()
                .map(|(k, v)| (k.parse().unwrap(), v.as_i64().unwrap() as i32))
                .collect();
        }
        if p["elsewhere"].is_array() {
            self.elsewhere = ints(&p["elsewhere"]);
        }
        if let Some(lv) = p["levels"].as_object() {
            for (k, v) in lv {
                self.levels
                    .insert(k.parse().unwrap(), v.as_i64().unwrap() as i32);
            }
        }
        if let Some(r) = p["room"].as_i64() {
            self.room = r as i32;
        }
        if let Some(attrs) = p["attributes"].as_object() {
            for (k, v) in attrs {
                self.ints.insert(k.clone(), v.as_i64().unwrap() as i32);
            }
        }
    }
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn draw(&mut self, key: &str, event: &str, bound: i32) -> i32 {
        let index = if key == "rolls" {
            self.rolls += 1;
            self.rolls - 1
        } else {
            self.kints += 1;
            self.kints - 1
        };
        let r = self.state[key]
            .as_array()
            .and_then(|a| a.get(index))
            .map_or(0, |v| v.as_i64().unwrap() as i32);
        self.emit(json!([event, bound, r]));
        r
    }
    fn name_of(&self, key: &str, id: i32) -> String {
        self.state[key][id.to_string()]
            .as_str()
            .unwrap_or("null")
            .to_owned()
    }
    fn stored(&self, key: &str) -> Option<&Stored> {
        self.store.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// DialogueInterpreter.handle(componentId, buttonId): the component
    /// is only passed on (the files ignore it).
    fn handle(&mut self, _component: i32, b: i32) -> std::result::Result<Value, String> {
        let Some((kind, stage, npc)) = self.file else {
            return Ok(json!("none"));
        };
        if stage == END_DIALOGUE {
            self.emit(json!(["close"]));
            self.file = None;
            self.topics.clear();
            return Ok(Value::Null);
        }
        if !self.topics.is_empty() && b >= 2 {
            let Some(t) = self.topics.get((b - 2) as usize).cloned() else {
                return Err("Index".into());
            };
            if !t.skip_player {
                self.emit(json!(["player", t.expr.name(), [t.text]]));
            }
            if let Some(file) = self.file.as_mut() {
                file.1 = t.to_stage;
            }
            self.topics.clear();
            if t.skip_player {
                return self.handle(_component, b);
            }
            return Ok(Value::Null);
        }
        let mut stage = stage;
        let result = jobs::file_handle(self, &(), kind, Some(&npc), &mut stage);
        if let Some(file) = self.file.as_mut() {
            file.1 = stage;
        }
        result.map_err(err)?;
        Ok(Value::Null)
    }

    fn dispatch(&mut self, class: &str, f: impl Fn(&mut Self) -> Result<()>) -> Result<Value> {
        let count = self.hooks.iter().filter(|h| **h == class).count();
        for _ in 0..count {
            f(self)?;
        }
        Ok(json!(count))
    }

    fn observe(&self) -> std::result::Result<Value, String> {
        let manager = self.manager.map(|m| {
            json!({
                "job": m.job.map(|j| json!([j.job_type().name(), j.name()])),
                "amount": m.amount,
                "original": m.original,
            })
        });
        let mut store = Map::new();
        for (k, v) in &self.store {
            let n = match v {
                Stored::Long(i) => *i,
                Stored::Int(i) => *i as i64,
                Stored::Double(d) => *d as i64,
                Stored::Text => return Err("Cast".into()),
            };
            store.insert(k.clone(), json!(n));
        }
        let held: Map<String, Value> = self
            .held
            .iter()
            .filter(|(_, v)| **v != 0)
            .map(|(k, v)| (k.to_string(), json!(v)))
            .collect();
        let mut attrs = Map::new();
        for key in [
            "jobs:id",
            "jobs:type",
            "jobs:amount",
            "jobs:original_amount",
        ] {
            if let Some(v) = self.ints.get(key) {
                attrs.insert(key.into(), json!(v));
            }
        }
        let open = self
            .file
            .map(|(kind, stage, _)| format!("{}@{stage}", kind.class()));
        Ok(json!({"manager": manager, "store": store, "held": held, "attrs": attrs, "open": open}))
    }
}

impl jobs::Host for World<'_> {
    type P = ();
    type N = i32;
    fn artificial(&mut self, _: &()) -> Result<bool> {
        Ok(self.artificial)
    }
    fn stored_manager(&mut self, _: &()) -> Result<Option<Manager>> {
        Ok(self.manager)
    }
    fn put_manager(&mut self, _: &(), m: Manager) -> Result<()> {
        self.manager = Some(m);
        Ok(())
    }
    fn store_new_manager(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["setAttribute", "job-manager", "JobManager"]));
        self.manager = Some(Manager::default());
        Ok(())
    }
    fn hook_bone_buried(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["hook", "BoneBuryEvent"]));
        self.hooks.push("bone");
        Ok(())
    }
    fn hook_npc_killed(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["hook", "NPCKillEvent"]));
        self.hooks.push("npc");
        Ok(())
    }
    fn username(&mut self, _: &()) -> Result<String> {
        Ok(self.name.clone())
    }
    fn stat_level(&mut self, _: &(), skill: i32) -> Result<i32> {
        Ok(*self.levels.get(&skill).unwrap_or(&1))
    }
    fn store_int(&mut self, key: &str) -> Result<i32> {
        Ok(match self.stored(key) {
            Some(Stored::Long(i)) => *i as i32,
            Some(Stored::Double(d)) => *d as i32,
            Some(Stored::Int(i)) => *i,
            _ => 0,
        })
    }
    fn store_put(&mut self, key: &str, value: i32) -> Result<()> {
        self.emit(json!(["storePut", key, value]));
        match self.store.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = Stored::Int(value),
            None => self.store.push((key.to_owned(), Stored::Int(value))),
        }
        Ok(())
    }
    fn kotlin_random(&mut self, bound: i32) -> Result<i32> {
        Ok(self.draw("kints", "krandom", bound))
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        if max <= 0 {
            return Ok(0);
        }
        Ok(self.draw("rolls", "random", max))
    }
    fn npc_id(&mut self, npc: &i32) -> Result<i32> {
        Ok(*npc)
    }
    fn dispatch_assignment(&mut self, _: &(), job_type: JobType, npc: &i32) -> Result<()> {
        self.emit(json!([
            "dispatch",
            "JobAssignmentEvent",
            job_type.name(),
            npc
        ]));
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Ok(self.name_of("names", id))
    }
    fn npc_name(&mut self, id: i32) -> Result<String> {
        Ok(self.name_of("npcNames", id))
    }
    fn amount_in_inventory(&mut self, _: &(), id: i32) -> Result<i32> {
        Ok(*self.held.get(&id).unwrap_or(&0))
    }
    fn remove_item(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let have = *self.held.get(&id).unwrap_or(&0);
        let ok = have >= amount;
        if ok {
            self.held.insert(id, have - amount);
        }
        self.emit(json!(["removeItem", id, amount, ok]));
        Ok(ok)
    }
    fn add_item(&mut self, _: &(), id: i32) -> Result<bool> {
        let ok = self.room > 0;
        if ok {
            self.room -= 1;
            *self.held.entry(id).or_default() += 1;
        }
        self.emit(json!(["addItem", id, ok]));
        Ok(ok)
    }
    fn add_item_or_drop(&mut self, _: &(), id: i32, amount: i32) -> Result<()> {
        let slot = self.held.entry(id).or_default();
        *slot = slot.wrapping_add(amount);
        self.emit(json!(["addItemOrDrop", id, amount]));
        Ok(())
    }
    fn has_an_item(&mut self, _: &(), id: i32) -> Result<bool> {
        Ok(*self.held.get(&id).unwrap_or(&0) > 0 || self.elsewhere.contains(&id))
    }
    fn in_borders(&mut self, _: &(), b: [i32; 4]) -> Result<bool> {
        let [x, y, _] = self.at;
        Ok(
            b[0].min(b[2]) <= x
                && b[1].min(b[3]) <= y
                && b[0].max(b[2]) >= x
                && b[1].max(b[3]) >= y,
        )
    }
    fn set_attribute_int(&mut self, _: &(), key: &str, value: i32) -> Result<()> {
        self.emit(json!(["setAttribute", key, format!("int:{value}")]));
        let key = key.strip_prefix("/save:").unwrap_or(key);
        self.ints.insert(key.to_owned(), value);
        Ok(())
    }
    fn attribute_int(&mut self, _: &(), key: &str, default: i32) -> Result<i32> {
        Ok(*self.ints.get(key).unwrap_or(&default))
    }
    fn send_dialogue(&mut self, _: &(), message: &str) -> Result<()> {
        self.emit(json!(["sendDialogue", lines(message)]));
        Ok(())
    }
    fn send_item_dialogue(&mut self, _: &(), id: i32, message: &str) -> Result<()> {
        self.emit(json!(["sendItemDialogue", id, lines(message)]));
        Ok(())
    }
    fn send_npc_dialogue(&mut self, _: &(), npc: i32, message: &str) -> Result<()> {
        self.emit(json!([
            "sendNPCDialogue",
            npc,
            "NEUTRAL",
            false,
            lines(message)
        ]));
        Ok(())
    }
    fn open_dialogue(&mut self, _: &(), file: FileKind, npc: &i32) -> Result<()> {
        self.emit(json!(["openDialogue", file.class(), npc]));
        if self.file.is_some() {
            self.emit(json!(["close"]));
        }
        self.file = Some((file, 0, *npc));
        self.topics.clear();
        // EmptyPlugin.open: handle(0, 0). Its failure is the caller's.
        let Some((kind, mut stage, npc)) = self.file else {
            return Ok(());
        };
        let result = jobs::file_handle(self, &(), kind, Some(&npc), &mut stage);
        if let Some(f) = self.file.as_mut() {
            f.1 = stage;
        }
        result
    }
    fn npcl(&mut self, _: &(), message: &str) -> Result<()> {
        let lines = lines(message);
        if let Some((_, _, npc)) = self.file {
            let expr = if npc > 8591 { "OLD_NORMAL" } else { "FRIENDLY" };
            self.emit(json!(["npc", npc, expr, lines]));
        }
        Ok(())
    }
    fn playerl(&mut self, _: &(), expr: Option<Expr>, message: &str) -> Result<()> {
        let lines = lines(message);
        self.emit(json!(["player", expr.map(Expr::name), lines]));
        Ok(())
    }
    fn file_dialogue(&mut self, _: &(), message: &str) -> Result<()> {
        self.emit(json!(["dialogue", [message]]));
        Ok(())
    }
    fn show_topics(&mut self, _: &(), topics: &[Topic]) -> Result<Option<i32>> {
        let mut valid = Vec::new();
        for t in topics.iter().filter(|t| t.show != Some(false)) {
            self.topics.push(t.clone());
            valid.push(t.text);
        }
        match valid.len() {
            0 => Ok(None),
            1 => {
                let t = topics.iter().find(|t| t.text == valid[0]).unwrap().clone();
                self.emit(json!(["player", null, [t.text]]));
                self.topics.clear();
                Ok(Some(t.to_stage))
            }
            _ => {
                self.emit(json!(["options", "Select an Option", valid]));
                Ok(None)
            }
        }
    }
}

fn job_of(v: &Value) -> Job {
    let index = v[1].as_u64().unwrap() as usize;
    match v[0].as_str().unwrap() {
        "PRODUCTION" => Job::Production(index),
        "COMBAT" => Job::Combat(index),
        _ => Job::BoneBurying(index),
    }
}

fn step(w: &mut World<'_>, op: &Value) -> std::result::Result<Value, String> {
    let int = |k: &str| op[k].as_i64().unwrap() as i32;
    let unit = |r: Result<()>| r.map(|_| Value::Null).map_err(err);
    match op["op"].as_str().unwrap() {
        "login" => unit(jobs::login(w, &())),
        "define" => {
            w.emit(json!([
                "on",
                jobs::employer_ids(),
                "NPC",
                ["work-for"],
                jobs::WORK_FOR_LAMBDA
            ]));
            w.emit(json!([
                "on",
                [jobs::TASK_LIST],
                "ITEM",
                ["read"],
                jobs::READ_LAMBDA
            ]));
            w.defined = true;
            Ok(Value::Null)
        }
        "workFor" => {
            if !w.defined {
                return Ok(json!("none"));
            }
            jobs::work_for(w, &(), &int("npc"))
                .map(|b| json!(b))
                .map_err(err)
        }
        "read" => {
            if !w.defined {
                return Ok(json!("none"));
            }
            jobs::read_task_list(w, &()).map(|b| json!(b)).map_err(err)
        }
        "button" => {
            let c = op["c"].as_i64().map_or(228, |c| c as i32);
            w.handle(c, int("b"))
        }
        "bury" => {
            let bone = int("bone");
            w.dispatch("bone", |w| jobs::bone_buried(w, &(), bone))
                .map_err(err)
        }
        "kill" => {
            let npc = int("npc");
            w.dispatch("npc", |w| jobs::npc_killed(w, &(), npc))
                .map_err(err)
        }
        "save" => unit(jobs::save_player(w, &())),
        "parse" => unit(jobs::parse_player(w, &())),
        "generate" => {
            let mut this = jobs::get_instance(w, &()).map_err(err)?;
            unit(jobs::generate(w, &(), &mut this, &int("npc")))
        }
        "generateFresh" => {
            let mut this = jobs::Inst::Fresh(Manager::default());
            unit(jobs::generate(w, &(), &mut this, &int("npc")))
        }
        "message" => {
            let this = jobs::get_instance(w, &()).map_err(err)?;
            jobs::assignment_message(w, &(), &this)
                .map(|m| json!(m))
                .map_err(err)
        }
        "turnIn" => unit(jobs::turn_in_items(w, &())),
        "reward" => unit(jobs::reward_player(w, &())),
        "limit" => jobs::has_reached_job_limit(w, &())
            .map(|b| json!(b))
            .map_err(err),
        "assign" => {
            if w.manager.is_none() {
                return Ok(json!("none"));
            }
            w.manager = Some(Manager {
                job: (!op["job"].is_null()).then(|| job_of(&op["job"])),
                amount: int("amount"),
                original: int("original"),
            });
            Ok(Value::Null)
        }
        "set" => {
            w.update(&op["state"]);
            Ok(Value::Null)
        }
        "state" => w.observe(),
        other => panic!("unknown op {other}"),
    }
}

/// One case's results: each operation's result (or failure) and trace.
pub fn replay(case: &Value) -> Value {
    let mut w = World::new(&case["state"]);
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut row = Map::new();
        match step(&mut w, op) {
            Ok(v) => {
                row.insert("result".into(), v);
            }
            Err(e) => {
                row.insert("throws".into(), json!(e));
            }
        }
        row.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        out.push(Value::Object(row));
    }
    Value::Array(out)
}
