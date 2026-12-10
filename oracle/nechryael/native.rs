//! Native replay of the nechryael corpus (NechryaelBehavior and
//! DeathspawnBehavior).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result, the attributes of every node and the log must
//! equal the original's.
use rs09_server::world::nechryael::{self as nb, Error, Host, Result};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
enum Attr {
    Int(i32),
    Node(String),
    List(Vec<String>),
}

struct Node {
    player: bool,
    behaviour: String,
    location: Option<[i32; 3]>,
    direction: Option<(i32, i32)>,
    active: bool,
    dead: bool,
    victim: Option<String>,
    attributes: BTreeMap<String, Attr>,
}

struct World {
    nodes: BTreeMap<String, Node>,
    created: usize,
    ticks: i32,
    rolls: Vec<bool>,
    trace: Vec<Value>,
}

fn step(direction: &str) -> (i32, i32) {
    match direction {
        "NORTH_WEST" => (-1, 1),
        "NORTH" => (0, 1),
        "NORTH_EAST" => (1, 1),
        "WEST" => (-1, 0),
        "EAST" => (1, 0),
        "SOUTH_WEST" => (-1, -1),
        "SOUTH" => (0, -1),
        "SOUTH_EAST" => (1, -1),
        other => panic!("direction {other}"),
    }
}

fn attr(v: &Value) -> Attr {
    match v {
        Value::Number(n) => Attr::Int(n.as_i64().unwrap() as i32),
        Value::String(s) => Attr::Node(s.strip_prefix('@').unwrap().to_owned()),
        Value::Array(a) => Attr::List(
            a.iter()
                .map(|v| v.as_str().unwrap().strip_prefix('@').unwrap().to_owned())
                .collect(),
        ),
        other => panic!("attribute {other}"),
    }
}

fn render(a: &Attr) -> Value {
    match a {
        Attr::Int(v) => json!(v),
        Attr::Node(k) => json!(format!("@{k}")),
        Attr::List(l) => json!(l.iter().map(|k| format!("@{k}")).collect::<Vec<_>>()),
    }
}

impl World {
    fn new(state: &Value) -> Self {
        let mut nodes = BTreeMap::new();
        for (key, n) in state["nodes"].as_object().unwrap() {
            nodes.insert(
                key.clone(),
                Node {
                    player: n["kind"] == "player",
                    behaviour: n["behavior"].as_str().unwrap_or("").to_owned(),
                    location: n["location"]
                        .as_array()
                        .map(|a| [0, 1, 2].map(|i| a[i].as_i64().unwrap() as i32)),
                    direction: n["direction"].as_str().map(step),
                    active: n["active"].as_bool().unwrap_or(true),
                    dead: n["dead"].as_bool().unwrap_or(false),
                    victim: n["victim"].as_str().map(str::to_owned),
                    attributes: n["attributes"]
                        .as_object()
                        .map(|m| m.iter().map(|(k, v)| (k.clone(), attr(v))).collect())
                        .unwrap_or_default(),
                },
            );
        }
        Self {
            nodes,
            created: 0,
            ticks: state["ticks"].as_i64().unwrap() as i32,
            rolls: state["rolls"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_bool().unwrap())
                .collect(),
            trace: Vec::new(),
        }
    }
    fn log(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn get(&mut self, n: &String, key: &str) -> Option<Attr> {
        self.log(json!(["getAttribute", n, key]));
        self.nodes[n].attributes.get(key).cloned()
    }
    fn set(&mut self, n: &String, key: &str, value: Attr) {
        self.log(json!(["setAttribute", n, key, render(&value)]));
        self.nodes
            .get_mut(n)
            .unwrap()
            .attributes
            .insert(key.to_owned(), value);
    }
    fn snapshot(&self) -> Value {
        let mut out = Map::new();
        for (k, n) in &self.nodes {
            let attrs: Map<String, Value> = n
                .attributes
                .iter()
                .map(|(k, a)| (k.clone(), render(a)))
                .collect();
            out.insert(k.clone(), Value::Object(attrs));
        }
        Value::Object(out)
    }
}

impl Host for World {
    type N = String;
    fn is_player(&self, entity: &String) -> bool {
        self.nodes[entity].player
    }
    fn same(&self, a: &String, b: &String) -> bool {
        a == b
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.ticks)
    }
    fn int_attribute(&mut self, entity: &String, key: &str, default: i32) -> Result<i32> {
        match self.get(entity, key) {
            None => Ok(default),
            Some(Attr::Int(v)) => Ok(v),
            Some(other) => panic!("not an int: {other:?}"),
        }
    }
    fn set_int_attribute(&mut self, entity: &String, key: &str, value: i32) -> Result<()> {
        self.set(entity, key, Attr::Int(value));
        Ok(())
    }
    fn node_attribute(&mut self, entity: &String, key: &str) -> Result<Option<String>> {
        match self.get(entity, key) {
            None => Ok(None),
            Some(Attr::Node(k)) => Ok(Some(k)),
            Some(other) => panic!("not a node: {other:?}"),
        }
    }
    fn set_node_attribute(&mut self, entity: &String, key: &str, value: &String) -> Result<()> {
        self.set(entity, key, Attr::Node(value.clone()));
        Ok(())
    }
    fn spawns(&mut self, nechryael: &String) -> Result<Vec<String>> {
        match self.get(nechryael, nb::ATTR_SPAWNS) {
            None => Ok(Vec::new()),
            Some(Attr::List(l)) => Ok(l),
            Some(other) => panic!("not a list: {other:?}"),
        }
    }
    fn set_spawns(&mut self, nechryael: &String, list: Vec<String>) -> Result<()> {
        self.set(nechryael, nb::ATTR_SPAWNS, Attr::List(list));
        Ok(())
    }
    fn roll(&mut self, chance: i32) -> Result<bool> {
        self.log(json!(["roll", chance]));
        Ok(self.rolls.remove(0))
    }
    fn location(&mut self, entity: &String) -> Result<Option<[i32; 3]>> {
        self.log(json!(["location", entity]));
        Ok(self.nodes[entity].location)
    }
    fn direction(&mut self, entity: &String) -> Result<Option<(i32, i32)>> {
        self.log(json!(["direction", entity]));
        Ok(self.nodes[entity].direction)
    }
    fn create(&mut self, id: i32, [x, y, z]: [i32; 3]) -> Result<String> {
        self.log(json!(["create", id, x, y, z]));
        let key = format!("c{}", self.created);
        self.created += 1;
        self.nodes.insert(
            key.clone(),
            Node {
                player: false,
                behaviour: if id == nb::DEATH_SPAWN {
                    "deathspawn".into()
                } else {
                    "default".into()
                },
                location: Some([x, y, z]),
                direction: None,
                active: true,
                dead: false,
                victim: None,
                attributes: BTreeMap::new(),
            },
        );
        Ok(key)
    }
    fn set_respawn(&mut self, npc: &String, value: bool) -> Result<()> {
        self.log(json!(["setRespawn", npc, value]));
        Ok(())
    }
    fn init(&mut self, npc: &String) -> Result<()> {
        self.log(json!(["init", npc]));
        Ok(())
    }
    fn animate(&mut self, entity: &String, id: i32) -> Result<()> {
        self.log(json!(["animate", entity, id, false]));
        Ok(())
    }
    fn victim(&mut self, entity: &String) -> Result<Option<String>> {
        self.log(json!(["victim", entity]));
        Ok(self.nodes[entity].victim.clone())
    }
    fn attack(&mut self, npc: &String, target: &String) -> Result<()> {
        self.log(json!(["attack", npc, target]));
        Ok(())
    }
    fn is_active(&mut self, entity: &String) -> Result<bool> {
        self.log(json!(["isActive", entity]));
        Ok(self.nodes[entity].active)
    }
    fn is_dead(&mut self, entity: &String) -> Result<bool> {
        self.log(json!(["isDead", entity]));
        Ok(self.nodes[entity].dead)
    }
    fn clear(&mut self, npc: &String) -> Result<()> {
        self.log(json!(["clear", npc]));
        Ok(())
    }
    fn is_nechryael(&mut self, npc: &String) -> Result<bool> {
        self.log(json!(["behavior", npc]));
        Ok(self.nodes[npc].behaviour == "nechryael")
    }
}

/// Every operation's expected record, replayed natively.
pub fn replay(case: &Value) -> Value {
    let mut w = World::new(&case["state"]);
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let s = |k: &str| op[k].as_str().map(str::to_owned);
        let this = s("self").unwrap_or_default();
        let result: Result<Value> = match op["op"].as_str().unwrap() {
            "afterDamage" => nb::after_damage_received(&mut w, &this, &s("attacker").unwrap())
                .map(|_| Value::Null),
            "spawn" => {
                nb::spawn_death_spawn(&mut w, &this, &s("player").unwrap()).map(|_| Value::Null)
            }
            "canSpawn" => nb::can_spawn(&mut w, &this).map(|v| json!(v)),
            "nechryaelIgnores" => {
                nb::nechryael_ignores_multi(&mut w, &this, &s("victim").unwrap()).map(|v| json!(v))
            }
            "created" => nb::deathspawn_created(&mut w, &this).map(|_| Value::Null),
            "removed" => nb::deathspawn_removed(&mut w, &this).map(|_| Value::Null),
            "tick" => nb::deathspawn_tick(&mut w, &this).map(|v| json!(v)),
            "deathspawnIgnores" => {
                nb::deathspawn_ignores_multi(&mut w, &this, &s("victim").unwrap()).map(|v| json!(v))
            }
            "attackable" => nb::deathspawn_attackable_by(&mut w, &this, &s("attacker").unwrap())
                .map(|v| json!(v)),
            "ticks" => {
                w.ticks = op["value"].as_i64().unwrap() as i32;
                Ok(Value::Null)
            }
            "set" => {
                let node = w.nodes.get_mut(&s("node").unwrap()).unwrap();
                match op["field"].as_str().unwrap() {
                    "active" => node.active = op["value"].as_bool().unwrap(),
                    "dead" => node.dead = op["value"].as_bool().unwrap(),
                    "victim" => node.victim = op["value"].as_str().map(str::to_owned),
                    other => panic!("field {other}"),
                }
                Ok(Value::Null)
            }
            other => panic!("op {other}"),
        };
        let mut record = Map::new();
        match result {
            Ok(v) => {
                record.insert("result".into(), v);
            }
            Err(Error::Null) => {
                record.insert("throws".into(), json!("Null"));
            }
            Err(e) => panic!("{e:?}"),
        }
        record.insert("trace".into(), Value::Array(w.trace.clone()));
        record.insert("nodes".into(), w.snapshot());
        out.push(Value::Object(record));
    }
    Value::Array(out)
}
