//! Native replay of the Gnome Restaurant corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
//!
//! The world pulser's rounds, the interpreter's open dialogue of each player
//! and the class scan's registrations are modelled here as the oracle's
//! driver and adapters run them.
use rs09_server::world::gnome_restaurant::{
    self as gr, Attr, Class, Dialogue, Error, Expr, Iface, Level, OptionClass, Pulse, Result,
    Speaker, Talk, UseClass,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

fn simple(class: &str) -> &str {
    class.rsplit(['.', '$']).next().unwrap()
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    drawn: usize,
    kdrawn: usize,
    tipped: usize,
    uses: HashMap<String, UseClass>,
    options: HashMap<String, OptionClass>,
    components: HashMap<i32, Iface>,
    registry: HashMap<i32, Dialogue>,
    dialogues: HashMap<usize, Talk>,
    attributes: Vec<HashMap<String, Attr>>,
    /// The player whose dialogue is being run, and whether it closed.
    handling: Option<(usize, bool)>,
    pulses: Vec<Pulse<usize>>,
}

fn attr_of(v: &Value) -> Attr {
    match v {
        Value::Bool(b) => Attr::Bool(*b),
        Value::Number(n) => Attr::Int(n.as_i64().unwrap() as i32),
        Value::Array(a) => Attr::Item(a[1].as_i64().unwrap() as i32, a[2].as_i64().unwrap() as i32),
        other => panic!("{other}"),
    }
}
fn attr_json(a: Attr) -> Value {
    match a {
        Attr::Int(v) => json!(v),
        Attr::Bool(v) => json!(v),
        Attr::Item(id, amount) => json!(["item", id, amount]),
    }
}
fn items_json(items: &[(i32, i32)]) -> Value {
    json!(items.iter().map(|(i, a)| json!([i, a])).collect::<Vec<_>>())
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn player(&self, p: usize) -> &Map<String, Value> {
        self.state["players"][p].as_object().unwrap()
    }
    fn player_mut(&mut self, p: usize) -> &mut Map<String, Value> {
        self.state.get_mut("players").unwrap()[p]
            .as_object_mut()
            .unwrap()
    }
    fn flag(&self, p: usize, key: &str) -> Option<bool> {
        self.player(p).get(key).and_then(Value::as_bool)
    }
    fn held_in(&self, p: usize, which: &str, id: i32) -> i32 {
        self.player(p)[which]
            .get(id.to_string())
            .map_or(0, |v| v.as_i64().unwrap() as i32)
    }
    fn set_held(&mut self, p: usize, id: i32, amount: i32) {
        let inv = self
            .player_mut(p)
            .get_mut("inventory")
            .unwrap()
            .as_object_mut()
            .unwrap();
        if amount == 0 {
            inv.remove(&id.to_string());
        } else {
            inv.insert(id.to_string(), json!(amount));
        }
    }
    fn put(&mut self, p: usize, id: i32, amount: i32) -> bool {
        if self.flag(p, "full") == Some(true) {
            return false;
        }
        let have = self.held_in(p, "inventory", id);
        self.set_held(p, id, have + amount);
        true
    }
    fn take(&mut self, p: usize, id: i32, amount: i32) -> bool {
        let have = self.held_in(p, "inventory", id);
        if have < amount {
            return false;
        }
        self.set_held(p, id, have - amount);
        true
    }
    fn name(&self, map: &str, id: i32) -> String {
        self.state
            .get(map)
            .and_then(|m| m.get(id.to_string()))
            .and_then(Value::as_str)
            .unwrap_or("null")
            .to_owned()
    }

    /// `Oracle.open(player, key)`.
    fn open(&mut self, p: usize, key: i32) -> Result<bool> {
        self.emit(json!(["openDialogue", p, key]));
        let Some(&dialogue) = self.registry.get(&key) else {
            return Ok(false);
        };
        let mut talk = Talk::new(dialogue);
        self.dialogues.remove(&p);
        let outer = self.handling.replace((p, false));
        let result = talk.open(self, &p);
        let (_, closed) = self.handling.take().unwrap();
        self.handling = outer;
        match result {
            Ok(true) if !closed => {
                self.dialogues.insert(p, talk);
            }
            Ok(_) => {}
            Err(e) => {
                if !closed {
                    self.dialogues.insert(p, talk);
                }
                return Err(e);
            }
        }
        Ok(result.unwrap())
    }

    fn handle_dialogue(&mut self, p: usize, button: i32) -> Result<Value> {
        let Some(mut talk) = self.dialogues.remove(&p) else {
            return Ok(json!("closed"));
        };
        let outer = self.handling.replace((p, false));
        let result = talk.handle(self, &p, button);
        let (_, closed) = self.handling.take().unwrap();
        self.handling = outer;
        if !closed && !self.dialogues.contains_key(&p) {
            self.dialogues.insert(p, talk.clone());
        }
        result.map(|_| json!(talk.stage))
    }
}

impl gr::Host for World {
    type P = usize;
    fn use_handler(&mut self, id: i32, kind: i32, class: UseClass) -> Result<()> {
        self.emit(json!([
            "useHandler",
            id,
            kind,
            class.simple_name(),
            class.allowed()
        ]));
        self.uses.insert(format!("use:{id}:{kind}"), class);
        Ok(())
    }
    fn item_handler(&mut self, id: i32, key: &str, class: OptionClass) -> Result<()> {
        self.emit(json!(["itemHandler", id, key, simple(class.class_name())]));
        self.options.insert(format!("item:{id}:{key}"), class);
        Ok(())
    }
    fn component(&mut self, id: i32, iface: Iface) -> Result<()> {
        self.emit(json!(["component", id, simple(iface.class_name())]));
        self.components.insert(id, iface);
        Ok(())
    }
    fn add_dialogue(&mut self, id: i32, dialogue: Dialogue) -> Result<()> {
        self.emit(json!(["dialogue", id, dialogue.simple_name()]));
        self.registry.insert(id, dialogue);
        Ok(())
    }

    fn lock(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["lock", p]));
        Ok(())
    }
    fn unlock(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["unlock", p]));
        Ok(())
    }
    fn animate(&mut self, p: &usize, id: i32) -> Result<()> {
        self.emit(json!(["animate", p, id]));
        Ok(())
    }
    fn level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        self.emit(json!(["level", p, skill]));
        Ok(self
            .player(*p)
            .get("levels")
            .and_then(|l| l.get(skill.to_string()))
            .map_or(1, |v| v.as_i64().unwrap() as i32))
    }
    fn add_experience(&mut self, p: &usize, skill: i32, experience: f64) -> Result<()> {
        self.emit(json!(["addExperience", p, skill, bits(experience)]));
        Ok(())
    }
    fn add(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["add", p, id, amount]));
        Ok(self.put(*p, id, amount))
    }
    fn remove(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["remove", p, id, amount]));
        Ok(self.take(*p, id, amount))
    }
    fn contains_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["containsItem", p, id, amount]));
        Ok(self.held_in(*p, "inventory", id) >= amount)
    }
    fn add_all(&mut self, p: &usize, items: &[(i32, i32)]) -> Result<bool> {
        self.emit(json!(["addAll", p, items_json(items)]));
        for &(id, amount) in items {
            if !self.put(*p, id, amount) {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn remove_all(&mut self, p: &usize, items: &[(i32, i32)]) -> Result<bool> {
        self.emit(json!(["removeAll", p, items_json(items)]));
        let mut all = true;
        for &(id, amount) in items {
            if !self.take(*p, id, amount) {
                all = false;
            }
        }
        Ok(all)
    }
    fn has_space_for(&mut self, p: &usize, items: &[(i32, i32)]) -> Result<bool> {
        self.emit(json!(["hasSpaceFor", p, items_json(items)]));
        Ok(self.flag(*p, "space") != Some(false))
    }
    fn free_slots(&mut self, p: &usize) -> Result<i32> {
        self.emit(json!(["freeSlots", p]));
        Ok(self.player(*p)["freeSlots"].as_i64().unwrap() as i32)
    }
    fn bank_contains_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["bank:containsItem", p, id, amount]));
        Ok(self.held_in(*p, "bank", id) >= amount)
    }
    fn open_interface(&mut self, p: &usize, id: i32) -> Result<()> {
        self.emit(json!(["openInterface", p, id]));
        Ok(())
    }
    fn close_interfaces(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["closeInterfaces", p]));
        Ok(())
    }
    fn send_item_on_interface(
        &mut self,
        p: &usize,
        item: i32,
        amount: i32,
        iface: i32,
        child: i32,
    ) -> Result<()> {
        self.emit(json!([
            "sendItemOnInterface",
            p,
            item,
            amount,
            iface,
            child
        ]));
        Ok(())
    }
    fn send_message(&mut self, p: &usize, text: &str) -> Result<()> {
        self.emit(json!(["sendMessage", p, text]));
        Ok(())
    }
    fn get_attribute(&mut self, p: &usize, key: &str) -> Result<Option<Attr>> {
        self.emit(json!(["getAttribute", p, key]));
        Ok(self.attributes[*p].get(&key.replace("/save:", "")).copied())
    }
    fn set_attribute(&mut self, p: &usize, key: &str, value: Attr) -> Result<()> {
        self.emit(json!(["setAttribute", p, key, attr_json(value)]));
        let key = key.strip_prefix("/save:").unwrap_or(key).to_owned();
        self.attributes[*p].insert(key, value);
        Ok(())
    }
    fn remove_attribute(&mut self, p: &usize, key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", p, key]));
        self.attributes[*p].remove(key);
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.emit(json!(["itemName", id]));
        Ok(self.name("itemNames", id))
    }
    fn npc_name(&mut self, id: i32) -> Result<String> {
        self.emit(json!(["npcName", id]));
        Ok(self.name("npcNames", id))
    }

    fn submit(&mut self, pulse: Pulse<usize>) -> Result<()> {
        self.emit(json!(["submit", pulse.delay]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn now(&mut self) -> Result<i64> {
        self.emit(json!(["now"]));
        Ok(self.state["now"].as_i64().unwrap())
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.emit(json!(["nextInt", bound]));
        let v = self.state["draws"][self.drawn].as_i64().unwrap() as i32;
        self.drawn += 1;
        Ok(v)
    }
    fn kotlin_random(&mut self, size: i32) -> Result<i32> {
        self.emit(json!(["kotlinRandom", size]));
        let v = self.state["kdraws"]
            .get(self.kdrawn)
            .ok_or(Error::Index)?
            .as_i64()
            .unwrap() as i32;
        self.kdrawn += 1;
        Ok(v)
    }
    fn roll_tip(&mut self, level: Level) -> Result<(i32, i32)> {
        let table = gr::tips(level);
        let rows: Vec<Value> = table.iter().map(|r| json!([r.0, r.1, r.2, r.3])).collect();
        self.emit(json!(["rollWeightedChanceTable", rows]));
        let id = self.state["tips"][self.tipped].as_i64().unwrap() as i32;
        self.tipped += 1;
        let &(id, min, max, _) = table.iter().find(|r| r.0 == id).unwrap();
        // getItem(): RandomFunction.random(min, max).
        let n = (max - min).abs();
        let amount = min.min(max) + if n == 0 { 0 } else { self.next_int(n)? };
        Ok((id, amount))
    }
    fn launch(&mut self) -> Result<()> {
        self.emit(json!(["launch"]));
        Ok(())
    }
    fn launch_failed(&mut self, error: &Error) -> Result<()> {
        self.emit(json!(["launchFailed", failure(error.clone())]));
        Ok(())
    }

    fn open_dialogue(&mut self, p: &usize, key: i32) -> Result<bool> {
        self.open(*p, key)
    }
    fn send_dialogues(
        &mut self,
        p: &usize,
        who: Speaker,
        expression: Option<Expr>,
        lines: &[&str],
    ) -> Result<()> {
        let speaker = match who {
            Speaker::Player => json!(p),
            Speaker::Id(id) => json!(id),
        };
        self.emit(json!([
            "sendDialogues",
            speaker,
            expression.map(Expr::name),
            lines
        ]));
        Ok(())
    }
    fn send_dialogue(&mut self, _: &usize, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogue", lines]));
        Ok(())
    }
    fn send_options(&mut self, _: &usize, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["sendOptions", title, options]));
        Ok(())
    }
    fn close(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["close", p]));
        self.dialogues.remove(p);
        if let Some((who, closed)) = &mut self.handling
            && *who == *p
        {
            *closed = true;
        }
        Ok(())
    }
}

fn failure(e: Error) -> Value {
    match e {
        Error::Null => json!("Null"),
        Error::Index => json!("Index"),
        Error::Cast => json!("Cast"),
        Error::Binding(m) => panic!("binding failure in a replay: {m}"),
    }
}

fn pair(v: &Value) -> (i32, i32) {
    (v[0].as_i64().unwrap() as i32, v[1].as_i64().unwrap() as i32)
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let p = op.get("player").map_or(0, |v| v.as_u64().unwrap() as usize);
    let class_of = |name: &str| -> Class {
        gr::scan()
            .into_iter()
            .find(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("{name}"))
            .1
    };
    match op["op"].as_str().unwrap() {
        "setup" => {
            for (_, c) in gr::scan() {
                gr::define(w, c)?;
            }
            w.trace.clear();
            Ok(Value::Null)
        }
        "define" => gr::define(w, class_of(op["class"].as_str().unwrap())).map(|_| Value::Null),
        "set" => {
            let changes = op["state"].as_object().unwrap().clone();
            let target = if op.get("player").is_some() {
                w.player_mut(p)
            } else {
                &mut w.state
            };
            for (k, v) in changes {
                target.insert(k, v);
            }
            Ok(Value::Null)
        }
        "attr" => {
            let key = op["key"].as_str().unwrap().to_owned();
            match &op["value"] {
                Value::Null => {
                    w.attributes[p].remove(&key);
                }
                v => {
                    w.attributes[p].insert(key, attr_of(v));
                }
            }
            Ok(Value::Null)
        }
        "use" => {
            let kind = op.get("type").map_or(0, |v| v.as_i64().unwrap());
            let with = pair(&op["with"]);
            let Some(&class) = w.uses.get(&format!("use:{}:{kind}", with.0)) else {
                return Ok(json!("none"));
            };
            gr::use_with(w, class, &p, pair(&op["used"]), with).map(|b| json!(b))
        }
        "option" => {
            let item = pair(&op["item"]);
            let option = op["option"].as_str().unwrap();
            let Some(&class) = w.options.get(&format!("item:{}:option:{option}", item.0)) else {
                return Ok(json!("none"));
            };
            gr::option(w, class, &p, item, option).map(|b| json!(b))
        }
        "componentOpen" => {
            let id = op["component"].as_i64().unwrap() as i32;
            let Some(&iface) = w.components.get(&id) else {
                return Ok(json!("none"));
            };
            gr::interface_open(w, iface, &p).map(|_| Value::Null)
        }
        "button" => {
            let id = op["component"].as_i64().unwrap() as i32;
            let Some(&iface) = w.components.get(&id) else {
                return Ok(json!("none"));
            };
            let button = op["button"].as_i64().unwrap() as i32;
            gr::interface_button(w, iface, &p, button).map(|b| json!(b))
        }
        "open" => w
            .open(p, op["key"].as_i64().unwrap() as i32)
            .map(|b| json!(b)),
        "dialogue" => w.handle_dialogue(p, op["button"].as_i64().unwrap() as i32),
        "file" => {
            let job = gr::job_ordinal(op["job"].as_str().unwrap()).unwrap();
            let stage = op.get("stage").map_or(0, |v| v.as_i64().unwrap() as i32);
            gr::completion(w, &p, job, stage).map(|s| json!(s))
        }
        "pulses" => {
            let pending = std::mem::take(&mut w.pulses);
            let mut done = Vec::new();
            let mut kept = Vec::new();
            for mut pulse in pending {
                let (finished, _) = pulse.update(w);
                let gone = finished || !pulse.running;
                done.push(gone);
                if !gone {
                    kept.push(pulse);
                }
            }
            kept.append(&mut w.pulses);
            w.pulses = kept;
            Ok(json!(done))
        }
        other => panic!("{other}"),
    }
}

/// Replays one case: each operation's result (or failure) and trace.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let attributes = state["players"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            p.get("attributes")
                .and_then(Value::as_object)
                .map(|a| a.iter().map(|(k, v)| (k.clone(), attr_of(v))).collect())
                .unwrap_or_default()
        })
        .collect();
    let mut w = World {
        state,
        trace: Vec::new(),
        drawn: 0,
        kdrawn: 0,
        tipped: 0,
        uses: HashMap::new(),
        options: HashMap::new(),
        components: HashMap::new(),
        registry: HashMap::new(),
        dialogues: HashMap::new(),
        attributes,
        handling: None,
        pulses: Vec::new(),
    };
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(e) => {
                result.insert("throws".into(), failure(e));
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
