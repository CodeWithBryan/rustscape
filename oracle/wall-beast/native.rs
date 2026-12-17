//! Native replay of the wall beast corpus (WallBeastBehavior and
//! WallBeastNTrigger).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::wall_beast::{self as wb, Error, Host, Result, Script};
use serde_json::{Value, json};
use std::collections::{BTreeMap, VecDeque};

struct Node {
    player: bool,
    id: i32,
    location: Option<[i32; 3]>,
    pulse: Option<String>,
    equipment: Vec<i32>,
}

struct World {
    nodes: BTreeMap<String, Node>,
    repository: Vec<String>,
    kints: VecDeque<i32>,
    queued: Vec<Script<String>>,
    trace: Vec<Value>,
}

fn int(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}

fn at(v: &Value) -> Option<[i32; 3]> {
    v.as_array().map(|a| [int(&a[0]), int(&a[1]), int(&a[2])])
}

impl World {
    fn new(state: &Value) -> Self {
        let mut nodes = BTreeMap::new();
        for (key, n) in state["nodes"].as_object().unwrap() {
            nodes.insert(
                key.clone(),
                Node {
                    player: n["kind"] == "player",
                    id: n.get("id").map_or(0, int),
                    location: at(&n["location"]),
                    pulse: n.get("pulse").and_then(|p| p.as_str()).map(str::to_owned),
                    equipment: n
                        .get("equipment")
                        .and_then(|e| e.as_array())
                        .map(|e| e.iter().map(int).collect())
                        .unwrap_or_default(),
                },
            );
        }
        World {
            nodes,
            repository: state["repository"]
                .as_array()
                .unwrap()
                .iter()
                .map(|k| k.as_str().unwrap().to_owned())
                .collect(),
            kints: state["kints"].as_array().unwrap().iter().map(int).collect(),
            queued: Vec::new(),
            trace: Vec::new(),
        }
    }
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn node(&self, key: &str) -> &Node {
        &self.nodes[key]
    }
}

impl Host for World {
    type N = String;
    fn is_player(&mut self, entity: &String) -> Result<bool> {
        Ok(self.node(entity).player)
    }
    fn npcs(&mut self) -> Result<Vec<String>> {
        Ok(self.repository.clone())
    }
    fn npc_id(&mut self, npc: &String) -> Result<i32> {
        Ok(self.node(npc).id)
    }
    fn location(&mut self, entity: &String) -> Result<Option<[i32; 3]>> {
        self.emit(json!(["location", entity]));
        Ok(self.node(entity).location)
    }
    fn set_walk_radius(&mut self, npc: &String, radius: i32) -> Result<()> {
        self.emit(json!(["walkRadius", npc, radius]));
        Ok(())
    }
    fn set_never_walks(&mut self, npc: &String, value: bool) -> Result<()> {
        self.emit(json!(["neverWalks", npc, value]));
        Ok(())
    }
    fn re_transform(&mut self, npc: &String) -> Result<()> {
        self.emit(json!(["reTransform", npc]));
        Ok(())
    }
    fn in_equipment(&mut self, player: &String, id: i32) -> Result<bool> {
        self.emit(json!(["inEquipment", player, id, 1]));
        Ok(self.node(player).equipment.contains(&id))
    }
    fn lock(&mut self, entity: &String, duration: i32) -> Result<()> {
        self.emit(json!(["lock", entity, duration]));
        Ok(())
    }
    fn stop_walk(&mut self, entity: &String) -> Result<()> {
        self.emit(json!(["stopWalk", entity]));
        Ok(())
    }
    fn current_is_movement(&mut self, entity: &String) -> Result<bool> {
        Ok(self.node(entity).pulse.as_deref() == Some("movement"))
    }
    fn stop_movement(&mut self, entity: &String) -> Result<()> {
        self.emit(json!(["pulseStop", entity, "MovementPulse"]));
        Ok(())
    }
    fn face(&mut self, entity: &String, at: [i32; 3]) -> Result<()> {
        self.emit(json!(["face", entity, at[0], at[1], at[2], -1]));
        Ok(())
    }
    fn queue_script(&mut self, entity: &String, delay: i32, script: Script<String>) -> Result<()> {
        self.emit(json!([
            "queueScript",
            entity,
            delay,
            "STRONG",
            false,
            script.lambda()
        ]));
        self.queued.push(script);
        Ok(())
    }
    fn animate(&mut self, entity: &String, id: i32) -> Result<()> {
        self.emit(json!(["animate", entity, id, false]));
        Ok(())
    }
    fn delay_script(&mut self, entity: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["delayScript", entity, ticks]));
        Ok(())
    }
    fn stop_executing(&mut self, entity: &String) -> Result<bool> {
        self.emit(json!(["stopExecuting", entity]));
        Ok(true)
    }
    fn transform_npc(&mut self, npc: &String, id: i32, restore: i32) -> Result<()> {
        self.emit(json!(["transformNpc", npc, id, restore]));
        Ok(())
    }
    fn random_int(&mut self, from: i32, until: i32) -> Result<i32> {
        self.emit(json!(["krandom", from, until]));
        self.kints
            .pop_front()
            .ok_or_else(|| Error::Binding("java.lang.IllegalStateException".into()))
    }
    fn impact(&mut self, entity: &String, amount: i32) -> Result<()> {
        self.emit(json!(["impact", entity, amount, "NORMAL"]));
        Ok(())
    }
}

fn key(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned)
}

/// Every operation's result and trace, in the oracle's form.
pub fn replay(case: &Value) -> Value {
    let mut w = World::new(&case["state"]);
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let outcome: Result<Value> = match op["op"].as_str().unwrap() {
            "ids" => Ok(json!(wb::IDS)),
            "borders" => Ok(json!(wb::BORDERS)),
            "create" => wb::on_creation(&mut w, &key(&op["self"]).unwrap()).map(|_| Value::Null),
            "death" => {
                wb::on_death_finished(&mut w, &key(&op["self"]).unwrap()).map(|_| Value::Null)
            }
            "enter" => wb::area_enter(&mut w, &key(&op["entity"]).unwrap()).map(|_| Value::Null),
            "find" => wb::find_nearest_npc(&mut w, at(&op["at"]).unwrap(), int(&op["id"]))
                .map(|found| json!(found)),
            "helmet" => match key(&op["player"]) {
                // isHelmetInEquipment's non-null parameter.
                None => Err(Error::Null),
                Some(p) => wb::is_helmet_in_equipment(&mut w, &p).map(|v| json!(v)),
            },
            "run" => {
                let script = w.queued[op["index"].as_u64().unwrap() as usize].clone();
                wb::run(&mut w, &script, int(&op["stage"])).map(|v| json!(v))
            }
            other => panic!("op {other}"),
        };
        let trace = Value::Array(std::mem::take(&mut w.trace));
        results.push(match outcome {
            Ok(v) => json!({"result": v, "trace": trace}),
            Err(Error::Null) => json!({"throws": "Null", "trace": trace}),
            Err(Error::Binding(e)) => json!({"throws": e, "trace": trace}),
        });
    }
    Value::Array(results)
}
