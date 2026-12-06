//! Native replay of the slayer corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_game_core::java_json::{self, Json};
use rs09_server::world::slayer::{
    Error, Flags, Manager, Master, Result, Task,
    data::{MASTERS, TASKS},
    manager::{self as m, Host},
};
use serde_json::{Map, Value, json};

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
}

impl Host for World {
    fn instance(&mut self) -> Result<()> {
        self.emit(json!(["getAttribute", "slayer-manager"]));
        Ok(())
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        let draws = self.state["draws"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Index);
        }
        let declared = draws.remove(0).as_i64().unwrap() as i32;
        let v = declared.rem_euclid(bound);
        self.emit(json!(["random", bound, v]));
        Ok(v)
    }
    fn slayer_level(&mut self) -> Result<i32> {
        self.emit(json!(["level", 18]));
        Ok(self.state["levels"]
            .get("18")
            .and_then(Value::as_i64)
            .unwrap_or(1) as i32)
    }
    fn combat_level(&mut self) -> Result<i32> {
        self.emit(json!(["combatLevel"]));
        Ok(self.number("combat"))
    }
    fn quest_requirement(&mut self, quest: &str) -> Result<bool> {
        self.emit(json!(["hasRequirement", quest, false]));
        Ok(self.state["quests"]
            .as_array()
            .unwrap()
            .iter()
            .any(|q| q == quest))
    }
    fn finish_diary_task(&mut self, diary: &str, level: i32, task: i32) -> Result<()> {
        self.emit(json!(["finishTask", diary, level, task]));
        Ok(())
    }
    fn set_varp(&mut self, varp: i32, value: i32) -> Result<()> {
        self.emit(json!(["setVarp", varp, value, false]));
        Ok(())
    }
    fn npc_name(&mut self, id: i32) -> Result<Option<String>> {
        self.emit(json!(["npcName", id]));
        let names = self.state["npcNames"].as_object().unwrap();
        let name = names.get(&id.to_string()).or_else(|| names.get("*"));
        Ok(name.and_then(Value::as_str).map(str::to_owned))
    }
    fn in_equipment(&mut self, id: i32) -> Result<bool> {
        self.emit(json!(["inEquipment", id, 1]));
        Ok(self.state["equipment"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_i64() == Some(id as i64)))
    }
    fn update_fog_charges(&mut self) -> Result<()> {
        self.emit(json!(["fogCharges", 1]));
        Ok(())
    }
    fn npc_max_lifepoints(&mut self) -> Result<i32> {
        self.emit(json!(["maxLifepoints"]));
        Ok(self.number("npcLifepoints"))
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        self.emit(json!(["rewardXP", skill, bits(xp)]));
        Ok(())
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn send_messages(&mut self, lines: &[String]) -> Result<()> {
        self.emit(json!(["messages", lines]));
        Ok(())
    }
    fn spell_book(&mut self) -> Result<i32> {
        self.emit(json!(["spellBook"]));
        Ok(self.number("spellBook"))
    }
}

fn error_name(e: &Error) -> &'static str {
    match e {
        Error::Null => "Null",
        Error::Index => "Index",
        Error::Number => "Number",
        Error::Cast => "Cast",
        Error::Host(_) => "Host",
    }
}

fn to_json(value: &Value) -> Json {
    java_json::parse(&serde_json::to_string(value).unwrap()).unwrap()
}

fn master_of(op: &Value) -> Master {
    Master::by_name(op["master"].as_str().unwrap()).unwrap()
}

fn state_of(f: &Flags) -> Value {
    json!({
        "taskFlags": f.task_flags,
        "rewardFlags": f.reward_flags,
        "equipmentFlags": f.equipment_flags,
        "completedTasks": f.completed_tasks,
        "taskStreak": f.task_streak,
        "removed": f.removed.iter().map(|t| t.name()).collect::<Vec<_>>(),
    })
}

fn flag(f: &mut Flags, call: &str, arg: &Value) -> Result<Value> {
    let n = || arg.as_i64().unwrap() as i32;
    let name = || arg.as_str().unwrap();
    Ok(match call {
        "getMaster" => json!(f.master()?.name()),
        "setMaster" => {
            f.set_master(Master::by_name(name()).unwrap());
            Value::Null
        }
        "getTask" => json!(f.task()?.name()),
        "setTask" => {
            f.set_task(Task::by_name(name()).unwrap())?;
            Value::Null
        }
        "getTaskAmount" => json!(f.task_amount()),
        "setTaskAmount" => {
            f.set_task_amount(n());
            Value::Null
        }
        "decrementTaskAmount" => {
            f.decrement_task_amount(n());
            Value::Null
        }
        "canEarnPoints" => json!(f.can_earn_points()),
        "flagCanEarnPoints" => {
            f.flag_can_earn_points();
            Value::Null
        }
        "isBroadsUnlocked" => json!(f.is_broads_unlocked()),
        "unlockBroads" => {
            f.unlock_broads();
            Value::Null
        }
        "isRingUnlocked" => json!(f.is_ring_unlocked()),
        "unlockRing" => {
            f.unlock_ring();
            Value::Null
        }
        "isHelmUnlocked" => json!(f.is_helm_unlocked()),
        "unlockHelm" => {
            f.unlock_helm();
            Value::Null
        }
        "setPoints" => {
            f.set_points(n());
            Value::Null
        }
        "getPoints" => json!(f.points()),
        "incrementPoints" => {
            f.increment_points(n());
            Value::Null
        }
        "clearTask" => {
            f.clear_task()?;
            Value::Null
        }
        "hasTask" => json!(f.has_task()),
        "fullClear" => {
            f.full_clear();
            Value::Null
        }
        "setTaskFlags" => {
            f.task_flags = n();
            Value::Null
        }
        "setRewardFlags" => {
            f.reward_flags = n();
            Value::Null
        }
        other => panic!("flag {other}"),
    })
}

fn data() -> Value {
    let tasks: Vec<Value> = TASKS
        .iter()
        .map(|t| {
            json!({"name": t.name, "combatCheck": t.combat_check, "ids": t.ids, "info": t.info,
                   "levelReq": t.level_req, "undead": t.undead, "dragon": t.dragon, "quest": t.quest})
        })
        .collect();
    let masters: Vec<Value> = MASTERS
        .iter()
        .map(|m| {
            let list: Vec<Value> = m
                .tasks
                .iter()
                .map(|(t, w, r)| json!([t.name(), w, r]))
                .collect();
            json!({"name": m.name, "npc": m.npc, "requiredCombat": m.required_combat,
                   "requiredSlayer": m.required_slayer, "range": m.default_range,
                   "points": m.streak_points, "tasks": list})
        })
        .collect();
    json!({"tasks": tasks, "masters": masters})
}

/// One case: the manager stored by `login` (none before it: getInstance
/// then answers a fresh manager every time, and no kill hook is held).
pub fn replay(case: &Value) -> Value {
    let mut world = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
    };
    let mut stored: Option<Manager> = None;
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let result = if op["op"] == "login" {
            world.emit(json!(["hook", "NPCKillEvent"]));
            world.emit(json!(["setAttribute", "slayer-manager"]));
            stored = Some(Manager::default());
            Ok(Value::Null)
        } else {
            let logged_in = stored.is_some();
            let mut scratch = Manager::default();
            let manager = stored.as_mut().unwrap_or(&mut scratch);
            step(&mut world, manager, logged_in, op)
        };
        let mut row = Map::new();
        match result {
            Ok(v) => {
                row.insert("result".into(), v);
            }
            Err(e) => {
                row.insert("throws".into(), json!(error_name(&e)));
            }
        }
        row.insert("trace".into(), Value::Array(world.trace.clone()));
        out.push(Value::Object(row));
    }
    Value::Array(out)
}

fn step(w: &mut World, mgr: &mut Manager, logged_in: bool, op: &Value) -> Result<Value> {
    let kind = op["op"].as_str().unwrap();
    // The oracle's `manager()`: one getInstance before the call.
    let instance = |w: &mut World| w.instance();
    Ok(match kind {
        "set" => {
            for (k, v) in op["state"].as_object().unwrap() {
                w.state.insert(k.clone(), v.clone());
            }
            Value::Null
        }
        "parse" => {
            mgr.parse(w, &to_json(&op["data"]))?;
            Value::Null
        }
        "save" => {
            let mut root = if op.get("root").is_some() {
                to_json(&op["root"])
            } else {
                Json::object()
            };
            mgr.save(w, &mut root)?;
            json!(root.text())
        }
        "kill" => {
            // The hook the login registered: none without it.
            if !logged_in {
                return Err(Error::Null);
            }
            mgr.process(w, op["npc"].as_i64().unwrap() as i32)?;
            Value::Null
        }
        "generate" => {
            instance(w)?;
            mgr.generate(w, master_of(op))?;
            Value::Null
        }
        "utilsGenerate" => json!(m::generate(mgr, w, master_of(op))?),
        "assign" => {
            let master = master_of(op);
            let index = op["index"].as_u64().unwrap() as usize;
            if index >= master.row().tasks.len() {
                return Err(Error::Index);
            }
            m::assign(mgr, w, index, master)?;
            Value::Null
        }
        "canBeAssigned" => json!(m::can_be_assigned(
            mgr,
            w,
            Task::by_name(op["task"].as_str().unwrap()).unwrap()
        )?),
        "hasRequirements" => json!(m::has_requirements(w, master_of(op))?),
        "hasSameTask" => json!(m::has_same_task(mgr, w, master_of(op))?),
        "pluralise" => json!(m::pluralise(op["text"].as_str().unwrap())),
        "taskName" => {
            instance(w)?;
            json!(mgr.task_name(w)?)
        }
        "hasStarted" => {
            instance(w)?;
            json!(mgr.has_started())
        }
        "hasTask" => {
            instance(w)?;
            json!(mgr.has_task())
        }
        "isCompleted" => {
            instance(w)?;
            json!(mgr.is_completed())
        }
        "amount" => {
            instance(w)?;
            json!(mgr.amount())
        }
        "activeTask" => {
            instance(w)?;
            json!(mgr.active_task()?.map(|t| t.name()))
        }
        "clear" => {
            instance(w)?;
            mgr.clear();
            Value::Null
        }
        "decrement" => {
            instance(w)?;
            mgr.decrement_amount(w, op["amount"].as_i64().unwrap() as i32)?;
            Value::Null
        }
        "flag" => {
            instance(w)?;
            flag(&mut mgr.flags, op["call"].as_str().unwrap(), &op["arg"])?
        }
        "state" => {
            instance(w)?;
            state_of(&mgr.flags)
        }
        "broad" => {
            let id = |key: &str| op.get(key).and_then(Value::as_i64).map(|v| v as i32);
            json!(m::has_broad_weapon_equipped(
                w,
                id("weapon"),
                id("ammo"),
                id("spell")
            )?)
        }
        "forId" => json!(
            op["ids"]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| Task::for_id(id.as_i64().unwrap() as i32).map(|t| t.name()))
                .collect::<Vec<_>>()
        ),
        "masterForId" => json!(
            op["ids"]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| Master::for_id(id.as_i64().unwrap() as i32).map(|m| m.name()))
                .collect::<Vec<_>>()
        ),
        "data" => data(),
        other => panic!("op {other}"),
    })
}
