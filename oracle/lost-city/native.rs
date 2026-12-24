//! The native side of the Lost City corpus: replays one case's operations
//! over `world::content::lumbridge::{lost_city_listeners, tree_spirit_npc}`
//! with a recording world that answers from the case's declared state, as
//! the oracle's adapters do (oracle/lost-city).
use rs09_server::world::content::lumbridge::{
    lost_city_listeners::{self as lcl, Error, Loc, Result},
    tree_spirit_npc::{self as tsn, Killer},
};
use serde_json::{Value, json};

struct Npc {
    at: Loc,
    target: bool,
}

struct World<'a> {
    state: &'a Value,
    trace: Vec<Value>,
    location: Loc,
    active: bool,
    npcs: Vec<Npc>,
    defined: bool,
    /// The submitted pulse's count, and whether a task is kept.
    pulse: Option<i32>,
    task: bool,
}

fn loc(v: &Value) -> Loc {
    let n = |k: usize| v[k].as_i64().unwrap() as i32;
    [n(0), n(1), n(2)]
}

impl World<'_> {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn get(&self, key: &str) -> &Value {
        &self.state["player"][key]
    }
    fn flag(&self, key: &str) -> bool {
        self.get(key) == &json!(true)
    }
    fn npc(n: usize) -> String {
        format!("npc#{n}")
    }
}

impl lcl::World for World<'_> {
    type P = ();
    fn on_scenery(&mut self, id: i32, options: &[&str], lambda: &'static str) -> Result<()> {
        let options = format!("[{}]", options.join(", "));
        self.emit(json!(["on", id, "SCENERY", options, lambda]));
        Ok(())
    }
    fn on_use_with_item(&mut self, used: i32, with: &[i32], lambda: &'static str) -> Result<()> {
        let with: Vec<String> = with.iter().map(i32::to_string).collect();
        let with = format!("[{}]", with.join(", "));
        self.emit(json!(["onUseWith", "ITEM", used, with, lambda]));
        Ok(())
    }
    fn handle_autowalk_door(&mut self, _: &(), door: i32, at: Loc) -> Result<bool> {
        self.emit(json!(["handleAutowalkDoor", "player", door, at]));
        Ok(true)
    }
    fn player_location(&mut self, _: &()) -> Result<Loc> {
        self.emit(json!(["location", "player"]));
        Ok(self.location)
    }
    fn in_equipment(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inEquipment", id, amount]));
        let held = self
            .get("equipment")
            .as_array()
            .cloned()
            .unwrap_or_default();
        Ok(held.iter().any(|v| v.as_i64() == Some(i64::from(id))))
    }
    fn quest_stage(&mut self, _: &()) -> Result<i32> {
        self.emit(json!(["getQuestStage", "LOST_CITY"]));
        Ok(self.get("stage").as_i64().unwrap_or(0) as i32)
    }
    fn submit_door_pulse(&mut self, _: &(), delay: i32) -> Result<()> {
        self.emit(json!(["submitPulse", delay]));
        self.pulse = Some(0);
        Ok(())
    }
    fn tele_blocked(&mut self, _: &()) -> Result<bool> {
        self.emit(json!(["isTeleBlocked", "player"]));
        Ok(self.flag("teleblocked"))
    }
    fn message(&mut self, _: &(), text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn teleport_fairy_ring(&mut self, _: &(), to: Loc) -> Result<bool> {
        self.emit(json!(["teleport", "player", to, "FAIRY_RING"]));
        Ok(true)
    }
    fn quest_complete(&mut self, _: &()) -> Result<bool> {
        self.emit(json!(["isQuestComplete", "LOST_CITY"]));
        Ok(self.flag("complete"))
    }
    fn finish_quest(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["finishQuest", "LOST_CITY"]));
        Ok(())
    }
    fn has_level(&mut self, _: &(), skill: i32, level: i32) -> Result<bool> {
        self.emit(json!(["hasLevel", skill, level]));
        let have = if skill == lcl::CRAFTING {
            self.get("crafting").as_i64().unwrap_or(1) as i32
        } else {
            1
        };
        Ok(have >= level)
    }
    fn send_dialogue(&mut self, _: &(), text: &str) -> Result<()> {
        self.emit(json!(["sendDialogue", text]));
        Ok(())
    }
    fn run_task(&mut self, _: &(), delay: i32, repeat: i32) -> Result<()> {
        self.emit(json!(["runTask", "player", delay, repeat]));
        self.task = true;
        Ok(())
    }
    fn remove_item(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["removeItem", id, amount, "INVENTORY"]));
        Ok(self.get("remove").is_null() || self.flag("remove"))
    }
    fn add_item(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["addItem", id, amount, "INVENTORY"]));
        Ok(true)
    }
}

impl tsn::World for World<'_> {
    type P = ();
    type N = usize;
    fn set_walks(&mut self, n: &usize, walks: bool) -> Result<()> {
        self.emit(json!(["npcWalks", Self::npc(*n), walks]));
        Ok(())
    }
    fn set_respawn(&mut self, n: &usize, respawn: bool) -> Result<()> {
        self.emit(json!(["npcRespawn", Self::npc(*n), respawn]));
        Ok(())
    }
    fn target(&mut self, n: &usize) -> Result<Option<()>> {
        Ok(self.npcs[*n].target.then_some(()))
    }
    fn clear(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["npcClear", Self::npc(*n)]));
        Ok(())
    }
    fn super_tick(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["super.handleTickActions", Self::npc(*n)]));
        Ok(())
    }
    fn in_combat(&mut self, n: &usize) -> Result<bool> {
        self.emit(json!(["inCombat", Self::npc(*n)]));
        Ok(self.state["inCombat"] == json!(true))
    }
    fn attack(&mut self, n: &usize, _: &()) -> Result<()> {
        self.emit(json!(["attack", Self::npc(*n), "player"]));
        Ok(())
    }
    fn player_active(&mut self, _: &()) -> Result<bool> {
        self.emit(json!(["isActive", "player"]));
        Ok(self.active)
    }
    fn player_location(&mut self, _: &()) -> Result<Loc> {
        self.emit(json!(["location", "player"]));
        Ok(self.location)
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        self.emit(json!(["location", Self::npc(*n)]));
        Ok(self.npcs[*n].at)
    }
    fn remove_attribute(&mut self, _: &(), key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", "player", key]));
        Ok(())
    }
    fn super_finalize_death(&mut self, n: &usize, killer: &Killer<(), usize>) -> Result<()> {
        let by = match killer {
            Killer::Player(()) => "player".to_string(),
            Killer::Npc(k) => Self::npc(*k),
        };
        self.emit(json!(["super.finalizeDeath", Self::npc(*n), by]));
        Ok(())
    }
    fn quest_stage(&mut self, p: &()) -> Result<i32> {
        lcl::World::quest_stage(self, p)
    }
    fn set_quest_stage(&mut self, _: &(), stage: i32) -> Result<()> {
        self.emit(json!(["setQuestStage", "LOST_CITY", stage]));
        Ok(())
    }
    fn send_dialogue(&mut self, p: &(), text: &str) -> Result<()> {
        lcl::World::send_dialogue(self, p, text)
    }
}

fn int(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

/// A TreeSpiritNPC constructed (`TreeSpiritNPC(id, at)`): its index.
fn spirit(w: &mut World<'_>, at: Loc) -> Result<Value> {
    w.npcs.push(Npc { at, target: false });
    let n = w.npcs.len() - 1;
    tsn::init_block(w, &n)?;
    Ok(json!(World::npc(n)))
}

fn step(w: &mut World<'_>, op: &Value) -> Result<Value> {
    Ok(match op["op"].as_str().unwrap() {
        "define" => {
            lcl::define(w)?;
            w.defined = true;
            Value::Null
        }
        "door" if !w.defined => json!("none"),
        "door" => json!(lcl::door(w, &(), lcl::DOOR, loc(&op["at"]))?),
        "use" if !w.defined => json!("none"),
        "use" => json!(lcl::knife(w, &())?),
        "pulse" => match w.pulse {
            None => json!("none"),
            Some(mut count) => {
                let done = lcl::door_pulse(w, &(), &mut count);
                w.pulse = Some(count);
                json!(done?)
            }
        },
        "task" if !w.task => json!("none"),
        "task" => {
            lcl::knife_task(w, &())?;
            Value::Null
        }
        "spirit" => spirit(w, loc(&op["at"]))?,
        "construct" => spirit(w, loc(&op["at"]))?,
        "ids" => json!(tsn::IDS),
        "target" => {
            w.npcs[int(op, "npc") as usize].target = op["player"] == json!(true);
            Value::Null
        }
        "tick" => {
            tsn::tick(w, &(int(op, "npc") as usize))?;
            Value::Null
        }
        "death" => {
            let killer = match op.get("by") {
                Some(by) => Killer::Npc(by.as_u64().unwrap() as usize),
                None => Killer::Player(()),
            };
            tsn::finalize_death(w, &(int(op, "npc") as usize), &killer)?;
            Value::Null
        }
        "move" => {
            w.location = loc(&op["at"]);
            Value::Null
        }
        "active" => {
            w.active = op["active"] == json!(true);
            Value::Null
        }
        other => panic!("unknown op {other}"),
    })
}

/// The case's expected list, made natively.
pub fn replay(case: &Value) -> Value {
    let state = &case["state"];
    let player = &state["player"];
    let mut w = World {
        state,
        trace: Vec::new(),
        location: player.get("location").map_or([2453, 4474, 0], loc),
        active: player["active"] != json!(false),
        npcs: Vec::new(),
        defined: false,
        pulse: None,
        task: false,
    };
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut row = serde_json::Map::new();
        match step(&mut w, op) {
            Ok(result) => {
                row.insert("result".into(), result);
            }
            Err(Error::Null) => {
                row.insert("throws".into(), json!("Null"));
            }
            Err(Error::Binding(e)) => panic!("binding failure {e}"),
        }
        row.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        out.push(Value::Object(row));
    }
    Value::Array(out)
}
