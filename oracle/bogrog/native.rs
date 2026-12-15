//! Native replay of the Bogrog corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does (the 28-slot inventory model included), and every
//! recorded call is logged in the same form; each operation's result or
//! failure, log, the dialogue's stage and the inventory must equal the
//! original's.
use rs09_server::world::summoning::bogrog::{self, Arg, Dialogue, Error, Host, Input, Result};
use serde_json::{Map, Value, json};

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    counts: std::collections::HashMap<String, i64>,
    fail: Option<(String, i64)>,
    slots: Vec<Option<(i32, i32)>>,
    /// The stored callbacks: the item select (for the player) and the
    /// input handler's item.
    select: bool,
    input: Option<i32>,
}

impl World {
    fn emit(&mut self, name: &str, args: Vec<Value>) -> Result<()> {
        let mut row = vec![json!(name)];
        row.extend(args);
        self.trace.push(Value::Array(row));
        let n = self.counts.entry(name.to_owned()).or_insert(0);
        *n += 1;
        if self
            .fail
            .as_ref()
            .is_some_and(|(f, at)| f == name && *at == *n)
        {
            return Err(Error::Binding(format!("injected {name}")));
        }
        Ok(())
    }
    fn held(&self, id: i32) -> i32 {
        self.slots
            .iter()
            .flatten()
            .filter(|(i, _)| *i == id)
            .map(|(_, a)| *a)
            .sum()
    }
    fn inventory(&self) -> Value {
        Value::Array(
            self.slots
                .iter()
                .enumerate()
                .filter_map(|(i, s)| s.map(|(id, amount)| json!([i, id, amount])))
                .collect(),
        )
    }
}

fn lines(lines: &[&str]) -> Value {
    json!(lines)
}

impl Host for World {
    type Node = i32;
    fn static_level(&mut self, _: &i32, skill: i32) -> Result<i32> {
        self.emit("staticLevel", vec![json!(skill)])?;
        Ok(self.state["level"].as_i64().unwrap() as i32)
    }
    fn message(&mut self, _: &i32, text: &str) -> Result<()> {
        self.emit("message", vec![json!(text)])
    }
    fn send_item_select(&mut self, _: &i32, options: &[&str], keep_alive: bool) -> Result<()> {
        self.emit("sendItemSelect", vec![lines(options), json!(keep_alive)])?;
        self.select = true;
        Ok(())
    }
    fn send_input_amount(&mut self, _: &i32, prompt: &str, item: i32) -> Result<()> {
        self.emit("sendInputDialogue", vec![json!("AMOUNT"), json!(prompt)])?;
        self.input = Some(item);
        Ok(())
    }
    fn inventory_get(&mut self, _: &i32, slot: i32) -> Result<Option<i32>> {
        self.emit("invGet", vec![json!(slot)])?;
        Ok(usize::try_from(slot)
            .ok()
            .and_then(|s| self.slots.get(s).copied().flatten())
            .map(|(id, _)| id))
    }
    fn inventory_amount(&mut self, _: &i32, id: i32) -> Result<i32> {
        self.emit("invAmount", vec![json!(id)])?;
        Ok(self.held(id))
    }
    fn inventory_remove(&mut self, _: &i32, id: i32, amount: i32) -> Result<bool> {
        self.emit("invRemove", vec![json!(id), json!(amount)])?;
        if amount <= 0 || self.held(id) < amount {
            return Ok(false);
        }
        let mut left = amount;
        for slot in self.slots.iter_mut() {
            if left == 0 {
                break;
            }
            if let Some((i, a)) = slot
                && *i == id
            {
                let take = left.min(*a);
                *a -= take;
                left -= take;
                if *a == 0 {
                    *slot = None;
                }
            }
        }
        Ok(true)
    }
    fn inventory_add(&mut self, _: &i32, id: i32, amount: i32) -> Result<bool> {
        self.emit("invAdd", vec![json!(id), json!(amount)])?;
        if amount <= 0 {
            return Ok(false);
        }
        if let Some((_, a)) = self.slots.iter_mut().flatten().find(|(i, _)| *i == id) {
            *a += amount;
            return Ok(true);
        }
        if let Some(slot) = self.slots.iter_mut().find(|s| s.is_none()) {
            *slot = Some((id, amount));
            return Ok(true);
        }
        Ok(false)
    }
    fn note_change(&mut self, id: i32) -> Result<i32> {
        self.emit("noteId", vec![json!(id)])?;
        let note = self.state["notes"]
            .get(id.to_string())
            .and_then(Value::as_i64)
            .map_or(-1, |n| n as i32);
        Ok(if note > -1 { note } else { id })
    }
    fn open_shop(&mut self, _: &i32, _: &i32) -> Result<()> {
        self.emit("openShop", vec![])
    }
    fn npc_id(&mut self, npc: &i32) -> Result<i32> {
        self.emit("npcId", vec![])?;
        Ok(*npc)
    }
    fn npc_dialogue(&mut self, _: &i32, expression: &str, text: &[&str]) -> Result<()> {
        self.emit("npcDialogue", vec![json!(expression), lines(text)])
    }
    fn npc_id_dialogue(&mut self, id: i32, expression: &str, text: &[&str]) -> Result<()> {
        self.emit(
            "npcIdDialogue",
            vec![json!(id), json!(expression), lines(text)],
        )
    }
    fn player_dialogue(&mut self, _: &i32, text: &[&str]) -> Result<()> {
        self.emit("playerDialogue", vec![lines(text)])
    }
    fn options(&mut self, _: &i32, options: &[&str]) -> Result<()> {
        self.emit("options", vec![lines(options)])
    }
    fn end(&mut self, _: &i32) -> Result<()> {
        self.emit("end", vec![])
    }
    fn put_npc_handler(&mut self, npc: i32, key: &str) -> Result<()> {
        self.emit("npcDefinition", vec![json!(npc)])?;
        self.emit(
            "handlerPut",
            vec![json!(npc), json!(key), json!(bogrog::PLUGIN_CLASS)],
        )
    }
    fn define_dialogue(&mut self) -> Result<()> {
        self.emit("definePlugin", vec![json!(bogrog::DIALOGUE_CLASS)])
    }
}

fn kind(e: &Error) -> &'static str {
    match e {
        Error::Null => "Null",
        Error::ClassCast => "ClassCast",
        Error::Index => "Index",
        Error::Binding(m) if m.starts_with("injected ") => "Injected",
        Error::Binding(_) => "Binding",
    }
}

/// Replays one case: the expected rows in the oracle's form.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let fail = state.get("fail").map(|f| {
        (
            f["name"].as_str().unwrap().to_owned(),
            f["at"].as_i64().unwrap(),
        )
    });
    let mut slots = vec![None; 28];
    for s in state["inventory"].as_array().unwrap() {
        let n = |i: usize| s[i].as_i64().unwrap() as i32;
        slots[n(0) as usize] = Some((n(1), n(2)));
    }
    let mut w = World {
        state,
        trace: vec![],
        counts: Default::default(),
        fail,
        slots,
        select: false,
        input: None,
    };
    const PLAYER: i32 = 0;
    // The plugin (assigned before newInstance runs), whether
    // ClassScanner.definePlugin kept the dialogue, and the case's dialogue.
    let mut plugin = false;
    let mut proto = false;
    let mut defined = false;
    let mut dialogue: Option<Dialogue<i32>> = None;
    let mut out = vec![];
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let result: Result<Value> = match op["op"].as_str().unwrap() {
            "register" => {
                plugin = true;
                // ClassScanner.definePlugin keeps the dialogue once its
                // recorded call returns: the last call of newInstance.
                let r = bogrog::new_instance(&mut w);
                defined = r.is_ok();
                r.map(|_| json!(true))
            }
            "proto" => {
                proto = defined;
                Ok(if proto {
                    json!(bogrog::DIALOGUE_CLASS)
                } else {
                    Value::Null
                })
            }
            "option" => {
                if plugin {
                    bogrog::handle(&mut w, &PLAYER, op["name"].as_str().unwrap()).map(|b| json!(b))
                } else {
                    Err(Error::Null)
                }
            }
            "select" => {
                if w.select {
                    let slot = op["slot"].as_i64().unwrap() as i32;
                    let index = op["index"].as_i64().unwrap() as i32;
                    bogrog::select(&mut w, &PLAYER, slot, index).map(|_| Value::Null)
                } else {
                    Ok(json!("none"))
                }
            }
            "input" => match w.input {
                None => Ok(json!("none")),
                Some(item) => {
                    let value = match &op["value"] {
                        Value::Number(n) => Input::Int(n.as_i64().unwrap() as i32),
                        other => Input::Text(other.as_str().unwrap_or_default().to_owned()),
                    };
                    bogrog::swap_input(&mut w, &PLAYER, item, &value).map(|_| Value::Null)
                }
            },
            "dOpen" => {
                if proto {
                    let d = dialogue.insert(Dialogue::new(PLAYER));
                    let args = match op["arg"].as_str().unwrap() {
                        "none" => vec![],
                        "other" => vec![Arg::Other],
                        _ => vec![Arg::Npc(op["npc"].as_i64().unwrap() as i32)],
                    };
                    bogrog::dialogue_open(&mut w, d, &args).map(|b| json!(b))
                } else {
                    Err(Error::Null)
                }
            }
            "dHandle" => match dialogue.as_mut() {
                None => Err(Error::Null),
                Some(d) => {
                    bogrog::dialogue_handle(&mut w, d, op["button"].as_i64().unwrap() as i32)
                        .map(|b| json!(b))
                }
            },
            other => panic!("unknown op {other}"),
        };
        let mut row = Map::new();
        match result {
            Ok(v) => {
                row.insert("result".into(), v);
            }
            Err(e) => {
                row.insert("throws".into(), json!(kind(&e)));
            }
        }
        row.insert("trace".into(), Value::Array(w.trace.clone()));
        row.insert(
            "stage".into(),
            dialogue.as_ref().map_or(Value::Null, |d| json!(d.stage)),
        );
        row.insert("inventory".into(), w.inventory());
        out.push(Value::Object(row));
    }
    Value::Array(out)
}
