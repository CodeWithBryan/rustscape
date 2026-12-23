//! Native replay of the Prince Ali Rescue content corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
//!
//! The world pulser's rounds, the interpreter's open dialogue of each player
//! and the class scan's registrations are modelled here as the oracle's
//! driver and adapters run them.
use rs09_server::world::prince_ali_rescue::{
    self as par, Arg, Attr, Class, Dialogue, Error, Expr, Loc, Node, Pulse, Result, Speaker, Talk,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

/// A scenery of the replay: its id and location.
type Obj = (i32, Loc);

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    /// The NPCs' current ids (a transform changes one).
    npc_ids: Vec<i32>,
    options: HashMap<String, Class>,
    listeners: HashMap<String, Class>,
    registry: HashMap<i32, Dialogue>,
    dialogues: HashMap<usize, Talk<usize, Obj>>,
    /// The player whose dialogue is being run, and whether it closed.
    handling: Option<(usize, bool)>,
    pulses: Vec<Pulse<usize>>,
}

fn loc(v: &Value) -> Option<Loc> {
    let a = v.as_array()?;
    Some([
        a[0].as_i64().unwrap() as i32,
        a[1].as_i64().unwrap() as i32,
        a[2].as_i64().unwrap() as i32,
    ])
}

fn failure(e: Error) -> Value {
    match e {
        Error::Null => json!("Null"),
        Error::Index => json!("Index"),
        Error::Cast => json!("Cast"),
        Error::Binding(m) => panic!("binding failure in a replay: {m}"),
    }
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
    fn held(&self, p: usize, id: i32) -> i32 {
        self.player(p)["inventory"]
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
    fn stage(&self, p: usize) -> i32 {
        self.player(p)
            .get("questStage")
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32
    }
    fn set_stage_monotonic(&mut self, p: usize, stage: i32) {
        if self.stage(p) < stage {
            self.player_mut(p).insert("questStage".into(), json!(stage));
        }
    }
    fn attrs(&mut self, p: usize) -> &mut Map<String, Value> {
        self.player_mut(p)
            .entry("attrs")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .unwrap()
    }
    fn npc_who(n: usize) -> Value {
        json!(["npc", n])
    }
    fn npc_location(&self, n: usize) -> Option<Loc> {
        loc(&self.state["npcs"][n]["location"])
    }

    /// `Oracle.open(player, key, args)`.
    fn open(&mut self, p: usize, key: i32, args: Vec<Arg<usize, Obj>>) -> Result<bool> {
        self.emit(json!(["openDialogue", p, key]));
        let args = match args.first() {
            Some(Arg::Npc(n)) => {
                let who = Self::npc_who(*n);
                self.emit(json!(["dialogueNpc", who, p]));
                args
            }
            None => vec![Arg::Int(key)],
            Some(_) => args,
        };
        let Some(&dialogue) = self.registry.get(&key) else {
            return Ok(false);
        };
        let mut talk = Talk::new(dialogue);
        self.dialogues.remove(&p);
        let outer = self.handling.replace((p, false));
        let result = talk.open(self, &p, &args);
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
        result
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

    /// An op's node: {"scenery": [id, x, y, z]}, {"npc": index}, an int, or null.
    /// (An NPC index the state does not have: the oracle's list read throws.)
    fn arg(&self, v: &Value) -> Result<Arg<usize, Obj>> {
        if v.is_null() {
            return Ok(Arg::Null);
        }
        if let Some(i) = v.as_i64() {
            return Ok(Arg::Int(i as i32));
        }
        if let Some(s) = v.get("scenery") {
            let a = s.as_array().unwrap();
            let n = |i: usize| a[i].as_i64().unwrap() as i32;
            return Ok(Arg::Scenery((n(0), [n(1), n(2), n(3)])));
        }
        if let Some(n) = v.get("npc") {
            let n = n.as_u64().unwrap() as usize;
            if n >= self.npc_ids.len() {
                return Err(Error::Index);
            }
            return Ok(Arg::Npc(n));
        }
        Ok(Arg::Other)
    }
    fn node(&self, v: &Value) -> Result<Node<usize, Obj>> {
        match self.arg(v)? {
            Arg::Npc(n) => Ok(Node::Npc(n)),
            Arg::Scenery(o) => Ok(Node::Scenery(o)),
            _ => panic!("no node: {v}"),
        }
    }
}

fn speaker(p: usize, who: &Speaker<usize>) -> Value {
    match who {
        Speaker::Player => json!(p),
        Speaker::Npc(n) => World::npc_who(*n),
        Speaker::Id(id) => json!(id),
    }
}

impl par::Host for World {
    type P = usize;
    type N = usize;
    type O = Obj;

    fn scenery_handler(&mut self, id: i32, key: &str, class: Class) -> Result<()> {
        self.emit(json!(["sceneryHandler", id, key, class.simple_name()]));
        self.options.insert(format!("scenery:{id}:{key}"), class);
        Ok(())
    }
    fn npc_handler(&mut self, id: i32, key: &str, class: Class) -> Result<()> {
        self.emit(json!(["npcHandler", id, key, class.simple_name()]));
        self.options.insert(format!("npc:{id}:{key}"), class);
        Ok(())
    }
    fn add_dialogue(&mut self, id: i32, dialogue: Dialogue) -> Result<()> {
        self.emit(json!(["dialogue", id, dialogue.class().simple_name()]));
        self.registry.insert(id, dialogue);
        Ok(())
    }
    fn abstract_npc(&mut self, class: Class, ids: &[i32]) -> Result<()> {
        self.emit(json!(["abstractNpc", class.simple_name(), ids]));
        Ok(())
    }
    fn use_handler(&mut self, id: i32, kind: i32, class: Class, allowed: &[i32]) -> Result<()> {
        self.emit(json!([
            "useHandler",
            id,
            kind,
            class.simple_name(),
            allowed
        ]));
        self.options.insert(format!("use:{id}:{kind}"), class);
        Ok(())
    }
    fn on_use_with_npc(&mut self, used: i32, with: i32) -> Result<()> {
        self.emit(json!(["onUseWith", "NPC", used, with]));
        self.listeners
            .insert(format!("2:{used}:{with}"), Class::Rope);
        Ok(())
    }

    fn location(&mut self, p: &usize) -> Result<Option<Loc>> {
        self.emit(json!(["location", p]));
        Ok(loc(&self.player(*p)["location"]))
    }
    fn quest_stage(&mut self, p: &usize) -> Result<i32> {
        self.emit(json!(["questStage", p, par::PRINCE_ALI_RESCUE]));
        Ok(self.stage(*p))
    }
    fn set_quest_stage(&mut self, p: &usize, stage: i32) -> Result<()> {
        self.emit(json!(["setQuestStage", p, par::PRINCE_ALI_RESCUE, stage]));
        self.set_stage_monotonic(*p, stage);
        Ok(())
    }
    fn api_quest_stage(&mut self, p: &usize) -> Result<i32> {
        self.emit(json!(["apiQuestStage", p, par::PRINCE_ALI_RESCUE]));
        Ok(self.stage(*p))
    }
    fn api_set_quest_stage(&mut self, p: &usize, stage: i32) -> Result<()> {
        self.emit(json!([
            "apiSetQuestStage",
            p,
            par::PRINCE_ALI_RESCUE,
            stage
        ]));
        self.set_stage_monotonic(*p, stage);
        Ok(())
    }
    fn contains(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", p, id, amount]));
        Ok(self.held(*p, id) >= amount)
    }
    fn contains_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["containsItem", p, id, amount]));
        Ok(self.held(*p, id) >= amount)
    }
    fn remove(&mut self, p: &usize, id: i32, amount: i32, fire: bool) -> Result<bool> {
        self.emit(json!(["remove", p, id, amount, fire]));
        let have = self.held(*p, id);
        if have < amount {
            return Ok(false);
        }
        self.set_held(*p, id, have - amount);
        Ok(true)
    }
    fn update(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["update", p]));
        Ok(())
    }
    fn add(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["add", p, id, amount]));
        if self.player(*p).get("full") == Some(&json!(true)) {
            return Ok(false);
        }
        let have = self.held(*p, id);
        self.set_held(*p, id, have + amount);
        Ok(true)
    }
    fn ground_create(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["groundCreate", p, id, amount]));
        Ok(())
    }
    fn dispatch_message(&mut self, p: &usize, text: &str) -> Result<()> {
        self.emit(json!(["dispatchMessage", p, text]));
        Ok(())
    }
    fn api_send_message(&mut self, p: &usize, text: &str) -> Result<()> {
        self.emit(json!(["apiSendMessage", p, text]));
        Ok(())
    }
    fn api_send_dialogue(&mut self, p: &usize, text: &str) -> Result<()> {
        self.emit(json!(["apiSendDialogue", p, text]));
        Ok(())
    }
    fn attribute(&mut self, p: &usize, key: &str) -> Result<Option<Attr>> {
        self.emit(json!(["getAttribute", p, key]));
        let bare = key.replace("/save:", "");
        Ok(self.attrs(*p).get(&bare).map(|v| match v {
            Value::Bool(b) => Attr::Bool(*b),
            Value::Number(n) => Attr::Int(n.as_i64().unwrap() as i32),
            _ => Attr::Other,
        }))
    }
    fn set_attribute(&mut self, p: &usize, key: &str, value: Attr) -> Result<()> {
        let v = match value {
            Attr::Int(v) => json!(v),
            Attr::Bool(v) => json!(v),
            Attr::Other => panic!("no other attribute values here"),
        };
        self.emit(json!(["setAttribute", p, key, v]));
        let key = key.strip_prefix("/save:").unwrap_or(key).to_owned();
        self.attrs(*p).insert(key, v);
        Ok(())
    }
    fn remove_attribute(&mut self, p: &usize, key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", p, key]));
        self.attrs(*p).remove(key);
        Ok(())
    }
    fn game_attributes_remove(&mut self, p: &usize, key: &str) -> Result<()> {
        self.emit(json!(["gameAttributesRemove", p, key]));
        self.attrs(*p).remove(key);
        Ok(())
    }
    fn increment_attribute(&mut self, p: &usize, key: &str, amount: i32) -> Result<()> {
        self.emit(json!(["incrementAttribute", p, key, amount]));
        let bare = key.replace("/save:", "");
        let now = self
            .attrs(*p)
            .get(&bare)
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32;
        let key = key.strip_prefix("/save:").unwrap_or(key).to_owned();
        self.attrs(*p).insert(key, json!(now + amount));
        Ok(())
    }
    fn autowalk_door(&mut self, p: &usize, door: &Obj) -> Result<()> {
        self.emit(json!(["autowalkDoor", p, door.0, door.1]));
        Ok(())
    }

    fn ticks(&mut self) -> Result<i32> {
        self.emit(json!(["ticks"]));
        Ok(self.state.get("ticks").and_then(Value::as_i64).unwrap_or(0) as i32)
    }
    fn settings_name(&mut self) -> Result<String> {
        self.emit(json!(["settings"]));
        Ok(self.state["name"].as_str().unwrap().to_owned())
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<usize>> {
        self.emit(json!(["findNpc", id]));
        Ok(self.npc_ids.iter().position(|&n| n == id))
    }
    fn get_object(&mut self, at: Loc) -> Result<Option<Obj>> {
        self.emit(json!(["getObject", at]));
        let key = format!("{},{},{}", at[0], at[1], at[2]);
        Ok(self
            .state
            .get("objects")
            .and_then(|o| o.get(&key))
            .map(|id| (id.as_i64().unwrap() as i32, at)))
    }
    fn local_npcs(&mut self, at: Loc) -> Result<Vec<usize>> {
        self.emit(json!(["localNpcs", at]));
        Ok(self
            .state
            .get("local")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|i| i.as_u64().unwrap() as usize).collect())
            .unwrap_or_default())
    }
    fn submit(&mut self, pulse: Pulse<usize>) -> Result<()> {
        self.emit(json!(["submit", pulse.delay]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn object_id(&mut self, o: &Obj) -> Result<i32> {
        Ok(o.0)
    }

    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        Ok(self.npc_ids[*n])
    }
    fn npc_location(&mut self, n: &usize) -> Result<Option<Loc>> {
        Ok(World::npc_location(self, *n))
    }
    fn transform(&mut self, n: &usize, id: i32) -> Result<()> {
        self.emit(json!(["transform", World::npc_who(*n), id]));
        self.npc_ids[*n] = id;
        Ok(())
    }
    fn set_invisible(&mut self, n: &usize, invisible: bool) -> Result<()> {
        self.emit(json!(["setInvisible", World::npc_who(*n), invisible]));
        Ok(())
    }
    fn send_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        self.emit(json!(["sendChat", World::npc_who(*n), text]));
        Ok(())
    }
    fn attack(&mut self, n: &usize, p: &usize) -> Result<()> {
        self.emit(json!(["attack", World::npc_who(*n), p]));
        Ok(())
    }
    fn animate(&mut self, n: &usize, id: i32) -> Result<()> {
        self.emit(json!(["animate", World::npc_who(*n), id]));
        Ok(())
    }
    fn face_location(&mut self, n: &usize, at: Loc) -> Result<()> {
        self.emit(json!(["faceLocation", World::npc_who(*n), at]));
        Ok(())
    }

    fn open_dialogue(&mut self, p: &usize, key: i32, args: &[Arg<usize, Obj>]) -> Result<bool> {
        self.open(*p, key, args.to_vec())
    }
    fn send_dialogues(
        &mut self,
        p: &usize,
        who: Speaker<usize>,
        expr: Option<Expr>,
        lines: &[&str],
    ) -> Result<()> {
        self.emit(json!([
            "sendDialogues",
            speaker(*p, &who),
            expr.map(Expr::name),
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
    fn send_item_message(&mut self, _: &usize, id: i32, amount: i32, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendItemMessage", id, amount, lines]));
        Ok(())
    }
    fn close(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["close", p]));
        self.dialogues.remove(p);
        if let Some((who, closed)) = self.handling.as_mut()
            && who == p
        {
            *closed = true;
        }
        Ok(())
    }
}

fn int(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let p = op.get("player").and_then(Value::as_u64).unwrap_or(0) as usize;
    match op["op"].as_str().unwrap() {
        "setup" => {
            for class in Class::ALL {
                par::define(w, class)?;
                if class == Class::KeliNpc {
                    // PrinceAliRescue's definePlugins defines PrinceAliRescuePlugin again.
                    par::define(w, Class::Plugin)?;
                }
            }
            w.trace.clear();
            Ok(Value::Null)
        }
        "define" => {
            let name = op["class"].as_str().unwrap();
            match Class::of_simple_name(name) {
                Some(class) => par::define(w, class).map(|_| Value::Null),
                None => Ok(json!({"__throws": "java.lang.IllegalArgumentException"})),
            }
        }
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
        "option" => {
            let key = format!(
                "{}:{}:option:{}",
                op["kind"].as_str().unwrap(),
                op["id"],
                op["option"].as_str().unwrap()
            );
            let Some(&class) = w.options.get(&key) else {
                return Ok(json!("none"));
            };
            let node = w.node(&op["node"])?;
            let option = op["option"].as_str().unwrap();
            match class {
                Class::TollGate => match node {
                    Node::Scenery(o) => par::toll_gate(w, &p, &o, option).map(Value::Bool),
                    Node::Npc(_) => Err(Error::Cast),
                },
                Class::Plugin => par::plugin(w, &p, &node).map(Value::Bool),
                other => panic!("{other:?} is no option handler"),
            }
        }
        "destination" => {
            let key = format!(
                "{}:{}:option:{}",
                op["kind"].as_str().unwrap(),
                op["id"],
                op["option"].as_str().unwrap()
            );
            let Some(&class) = w.options.get(&key) else {
                return Ok(json!("none"));
            };
            let node = w.node(&op["node"])?;
            match class {
                Class::Plugin => par::destination(w, &node).map(|l| json!(l)),
                // OptionHandler's null.
                _ => Ok(Value::Null),
            }
        }
        "use" => {
            let key = format!("use:{}:0", op["with"]);
            if !w.options.contains_key(&key) {
                return Ok(json!("none"));
            }
            par::wig_dye(w, &p).map(Value::Bool)
        }
        "useWith" => {
            let ordinal = match op["type"].as_str().unwrap() {
                "ITEM" => 0,
                "SCENERY" => 1,
                "NPC" => 2,
                "GROUNDITEM" => 3,
                _ => 4,
            };
            let key = format!("{ordinal}:{}:{}", op["used"], op["with"]);
            if !w.listeners.contains_key(&key) {
                return Ok(json!("none"));
            }
            w.node(&op["node"])?;
            par::rope(w, &p).map(Value::Bool)
        }
        "open" => {
            let args = op["args"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| w.arg(a))
                .collect::<Result<Vec<_>>>()?;
            w.open(p, int(op, "key"), args).map(Value::Bool)
        }
        "dialogue" => w.handle_dialogue(p, int(op, "button")),
        "pulses" => {
            let rounds = op.get("rounds").and_then(Value::as_i64).unwrap_or(1);
            let mut out = Vec::new();
            for _ in 0..rounds {
                let mut done = Vec::new();
                let pending = std::mem::take(&mut w.pulses);
                let mut kept = Vec::new();
                for mut pulse in pending {
                    let (finished, _) = pulse.update(w);
                    let gone = finished || !pulse.running;
                    done.push(gone);
                    if !gone {
                        kept.push(pulse);
                    }
                }
                // Pulses submitted during the round run from the next one.
                kept.append(&mut w.pulses);
                w.pulses = kept;
                out.push(json!(done));
            }
            Ok(json!(out))
        }
        "keli" => {
            let member = op["member"].as_str().unwrap();
            match member {
                "hidden" => par::keli_hidden(w, &p).map(Value::Bool),
                "walkRadius" => Ok(json!(par::KELI_WALK_RADIUS)),
                "ids" => Ok(json!(par::KELI_IDS)),
                "id" => Ok(json!(int(op, "id"))),
                other => panic!("{other}"),
            }
        }
        other => panic!("{other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let npc_ids = state
        .get("npcs")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|n| n["id"].as_i64().unwrap() as i32).collect())
        .unwrap_or_default();
    let mut w = World {
        state,
        trace: Vec::new(),
        npc_ids,
        options: HashMap::new(),
        listeners: HashMap::new(),
        registry: HashMap::new(),
        dialogues: HashMap::new(),
        handling: None,
        pulses: Vec::new(),
    };
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(v) => {
                if let Some(t) = v.get("__throws") {
                    result.insert("throws".into(), t.clone());
                } else {
                    result.insert("result".into(), v);
                }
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
