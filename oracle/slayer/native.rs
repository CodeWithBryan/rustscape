//! Native replay of the slayer corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_game_core::java_json::{self, Json};
use rs09_server::world::slayer::{
    Error, Flags, Manager, Master, Result, Task,
    combat::{self as c, Hits, Protection},
    data::{MASTERS, TASKS},
    manager::{self as m, Host},
    rewards as r,
};
use serde_json::{Map, Value, json};

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    /// The player's and NPC's attribute map (`W.attributes`).
    attributes: Map<String, Value>,
    /// SlayerRewardPlugin.newInstance ran: its components, masters and helm
    /// handlers are registered.
    defined: bool,
    /// BuglanternPlugin.newInstance ran: the extinguish handler is in the
    /// lit lantern's definition.
    lantern: bool,
    /// InterfaceManager's opened component.
    opened: Option<i32>,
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

impl World {
    fn flag_of(&self, key: &str) -> bool {
        self.state.get(key) == Some(&Value::Bool(true))
    }
}

impl r::Registrar for World {
    fn set_component_plugin(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["setPlugin", id]));
        Ok(())
    }
    fn define_plugin(&mut self, name: &str) -> Result<()> {
        self.emit(json!(["definePlugin", name]));
        Ok(())
    }
    fn put_npc_handler(&mut self, id: i32, key: &str) -> Result<()> {
        self.emit(json!(["putHandler", "npc", id, key, "SlayerMasterPlugin"]));
        Ok(())
    }
    fn add_use_handler(&mut self, id: i32, kind: i32) -> Result<()> {
        // The recording addHandler also logs the first allowed node.
        self.emit(json!(["addHandler", id, kind, r::INGREDIENTS[0]]));
        Ok(())
    }
    fn put_item_handler(&mut self, id: i32, key: &str) -> Result<()> {
        self.emit(json!(["putHandler", "item", id, key, ""]));
        Ok(())
    }
}

impl r::Host for World {
    fn instance(&mut self) -> Result<()> {
        self.emit(json!(["getAttribute", "slayer-manager"]));
        Ok(())
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn send_messages(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["messages", lines]));
        Ok(())
    }
    fn is_admin(&mut self) -> Result<bool> {
        self.emit(json!(["isAdmin"]));
        Ok(self.flag_of("admin"))
    }
    fn available_quest_points(&mut self) -> Result<i32> {
        self.emit(json!(["questPoints"]));
        Ok(self.number("qp"))
    }
    fn opened(&mut self) -> Result<Option<i32>> {
        self.emit(json!(["opened"]));
        Ok(self.opened)
    }
    fn open(&mut self, id: i32) -> Result<bool> {
        self.emit(json!(["openInterface", id]));
        self.opened = Some(id);
        Ok(self.defined && [r::ASSIGNMENT, r::LEARN, r::BUY].contains(&id))
    }
    fn send_string(&mut self, text: Option<&str>, interface: i32, child: i32) -> Result<()> {
        self.emit(json!(["sendString", text, interface, child]));
        Ok(())
    }
    fn send_interface_config(&mut self, interface: i32, child: i32, hidden: bool) -> Result<()> {
        self.emit(json!(["interfaceConfig", interface, child, hidden]));
        Ok(())
    }
    fn npc_name(&mut self, id: i32) -> Result<Option<String>> {
        Host::npc_name(self, id)
    }
    fn add_experience(&mut self, skill: i32, experience: f64, multiply: bool) -> Result<()> {
        self.emit(json!(["addExperience", skill, bits(experience), multiply]));
        Ok(())
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.emit(json!(["freeSlots"]));
        Ok(self.number("freeSlots"))
    }
    fn add_or_drop(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventoryAdd", id, amount, true]));
        Ok(self.flag_of("adds"))
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventoryAdd", id, amount, false]));
        Ok(self.flag_of("adds"))
    }
    fn remove(&mut self, id: i32, _: i32) -> Result<bool> {
        self.emit(json!(["inventoryRemove", id]));
        let fails = self
            .state
            .get("removeFails")
            .and_then(Value::as_array)
            .is_some_and(|f| f.iter().any(|v| v.as_i64() == Some(id as i64)));
        Ok(!fails && self.flag_of("removes"))
    }
    fn remove_node(&mut self) -> Result<bool> {
        r::Host::remove(self, r::SLAYER_HELM, 1)
    }
    fn contains_items(&mut self, ids: &[i32]) -> Result<bool> {
        self.emit(json!(["containItems", ids]));
        Ok(self.flag_of("contains"))
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["staticLevel", skill]));
        Ok(self.state["levels"]
            .get(skill.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(1) as i32)
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", ticks]));
        Ok(())
    }
    fn has_requirement(&mut self, quest: &str, message: bool) -> Result<bool> {
        self.emit(json!(["hasRequirement", quest, message]));
        Ok(self.state["quests"]
            .as_array()
            .unwrap()
            .iter()
            .any(|q| q.as_str() == Some(quest)))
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
    let state = case["state"].as_object().unwrap().clone();
    let attributes = state
        .get("attributes")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let opened = state
        .get("opened")
        .and_then(Value::as_i64)
        .map(|v| v as i32);
    let mut world = World {
        state,
        trace: Vec::new(),
        attributes,
        defined: false,
        lantern: false,
        opened,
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
        "rewardsDefine" => {
            r::define(w)?;
            w.defined = true;
            Value::Null
        }
        "rewardsOpen" => {
            r::open(w, mgr, op["component"].as_i64().unwrap() as i32)?;
            Value::Null
        }
        "rewardsHandle" => {
            let component = op["component"].as_i64().unwrap() as i32;
            let button = op["button"].as_i64().unwrap() as i32;
            json!(r::handle(w, mgr, component, button)?)
        }
        "rewardsOption" => {
            let npc = op["npc"].as_i64().unwrap() as i32;
            // The handler map holds the masters' ids once defined.
            if !w.defined || !MASTERS.iter().any(|m| m.npc == npc) {
                return Err(Error::Null);
            }
            json!(r::master_rewards(w, mgr)?)
        }
        "helmCraft" => json!(r::craft_helm(w, mgr)?),
        "helmDisassemble" => {
            if !w.defined {
                return Err(Error::Null);
            }
            json!(r::disassemble(w)?)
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
        other => return combat_step(&mut Combat { w, mgr }, other, op),
    })
}

/// The two nodes of a combat case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    Player,
    Npc,
}

/// The recording world as `combat::Host`, over the case's manager.
struct Combat<'a> {
    w: &'a mut World,
    mgr: &'a mut Manager,
}

impl c::Host for Combat<'_> {
    type Node = Who;
    fn is_player(&self, node: &Who) -> bool {
        *node == Who::Player
    }
    fn equipment_flags(&mut self, _: &Who) -> Result<i32> {
        self.w.instance()?;
        Ok(self.mgr.flags.equipment_flags)
    }
    fn set_equipment_flags(&mut self, _: &Who, flags: i32) -> Result<()> {
        self.w.instance()?;
        self.mgr.flags.equipment_flags = flags;
        Ok(())
    }
    fn tott_active(&mut self, _: &Who) -> Result<bool> {
        self.w.emit(json!(["perk", "TRICKS_OF_THE_TRADE"]));
        Ok(self.w.state.get("tott") == Some(&json!(true)))
    }
    fn attribute(&mut self, _: &Who, key: &str, default: bool) -> Result<bool> {
        self.w.emit(json!(["getAttribute", key]));
        Ok(self
            .w
            .attributes
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(default))
    }
    fn set_attribute(&mut self, _: &Who, key: &str, value: bool) -> Result<()> {
        self.w.emit(json!(["setAttribute", key, value]));
        self.w.attributes.insert(key.into(), json!(value));
        Ok(())
    }
    fn remove_attribute(&mut self, _: &Who, key: &str) -> Result<()> {
        self.w.emit(json!(["removeAttribute", key]));
        self.w.attributes.remove(key);
        Ok(())
    }
    fn equipment(&mut self, _: &Who, slot: i32) -> Result<Option<i32>> {
        self.w.emit(json!(["equipment", slot]));
        Ok(self
            .w
            .state
            .get("slots")
            .and_then(|s| s.get(slot.to_string()))
            .and_then(Value::as_i64)
            .map(|v| v as i32))
    }
    fn spell_book(&mut self, _: &Who) -> Result<i32> {
        Host::spell_book(self.w)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        if bound <= 0 {
            return Ok(0);
        }
        self.w.next_int(bound)
    }
    fn ticks(&mut self) -> Result<i32> {
        self.w.emit(json!(["ticks"]));
        Ok(self.w.number("ticks"))
    }
    fn next_attack(&mut self, _: &Who) -> Result<i32> {
        self.w.emit(json!(["nextAttack"]));
        Ok(self.w.number("nextAttack"))
    }
    fn set_next_attack(&mut self, _: &Who, ticks: i32) -> Result<()> {
        self.w.emit(json!(["setNextAttack", ticks]));
        Ok(())
    }
    fn stop_combat(&mut self, _: &Who) -> Result<()> {
        self.w.emit(json!(["stopCombat"]));
        Ok(())
    }
    fn reset_walking(&mut self, _: &Who) -> Result<()> {
        self.w.emit(json!(["resetWalking"]));
        Ok(())
    }
    fn lock_movement(&mut self, _: &Who, ticks: i32) -> Result<()> {
        self.w.emit(json!(["lockMovement", ticks]));
        Ok(())
    }
    fn animate_high(&mut self, _: &Who, id: i32) -> Result<()> {
        self.w.emit(json!(["animate", id, "HIGH"]));
        Ok(())
    }
    fn static_level(&mut self, _: &Who, skill: i32) -> Result<i32> {
        self.w.emit(json!(["staticLevel", skill]));
        Ok(self.level_of(skill))
    }
    fn level(&mut self, _: &Who, skill: i32) -> Result<i32> {
        self.w.emit(json!(["level", skill]));
        Ok(self.level_of(skill))
    }
    fn update_level(&mut self, _: &Who, skill: i32, amount: i32, maximum: i32) -> Result<()> {
        self.w.emit(json!(["updateLevel", skill, amount, maximum]));
        Ok(())
    }
    fn lifepoints(&mut self, _: &Who) -> Result<i32> {
        self.w.emit(json!(["lifepoints"]));
        Ok(self.w.number("lp"))
    }
    fn set_lifepoints(&mut self, _: &Who, value: i32) -> Result<()> {
        self.w.emit(json!(["setLifepoints", value]));
        self.w.state.insert("lp".into(), json!(value));
        Ok(())
    }
    fn heal(&mut self, _: &Who, amount: i32) -> Result<()> {
        self.w.emit(json!(["heal", amount]));
        Ok(())
    }
    fn walk_to_spawn(&mut self, _: &Who) -> Result<()> {
        self.w.emit(json!(["spawnLocation"]));
        self.w.emit(json!(["forceWalk", "smart"]));
        Ok(())
    }
    fn remove_item(&mut self, _: &Who, id: i32) -> Result<bool> {
        self.w.emit(json!(["removeItem", id]));
        Ok(self.w.state.get("removes") == Some(&json!(true)))
    }
    fn inventory_remove(&mut self, _: &Who, id: i32) -> Result<bool> {
        self.w.emit(json!(["inventoryRemove", id]));
        Ok(self.w.state.get("removes") == Some(&json!(true)))
    }
    fn send_message(&mut self, _: &Who, text: &str) -> Result<()> {
        self.w.emit(json!(["message", text]));
        Ok(())
    }
    fn manual_hit(&mut self, _: &Who, _: &Who, amount: i32) -> Result<()> {
        self.w.emit(json!(["manualHit", amount, "NORMAL"]));
        Ok(())
    }
    fn equipment_contains(&mut self, _: &Who, id: i32) -> Result<bool> {
        self.w.emit(json!(["equipmentContains", id]));
        Ok(self.w.state["equipment"]
            .as_array()
            .is_some_and(|all| all.contains(&json!(id))))
    }
    fn decrement_prayer_points(&mut self, _: &Who, amount: f64) -> Result<()> {
        self.w.emit(json!(["decrementPrayer", bits(amount)]));
        Ok(())
    }
    fn inventory_replace(&mut self, _: &Who, id: i32, slot: i32) -> Result<()> {
        self.w.emit(json!(["inventoryReplace", id, slot]));
        Ok(())
    }
    fn inventory_add(&mut self, _: &Who, id: i32) -> Result<bool> {
        self.w.emit(json!(["inventoryAdd", id, 1, false]));
        Ok(self.w.state.get("adds") == Some(&json!(true)))
    }
    fn location(&mut self, node: &Who) -> Result<[i32; 3]> {
        self.w.emit(json!(["location", who(*node)]));
        Ok(location_of(*node))
    }
    fn pathable_random(&mut self, target: &Who, radius: i32, center: [i32; 3]) -> Result<[i32; 3]> {
        self.w.emit(json!([
            "pathableRandom",
            who(*target),
            radius,
            center[0],
            center[1],
            center[2],
            3
        ]));
        Ok([center[0] + radius, center[1], center[2]])
    }
    fn graphics(&mut self, node: &Who, id: i32) -> Result<()> {
        self.w.emit(json!(["graphics", who(*node), id, 0, 0]));
        Ok(())
    }
    fn teleport_after(&mut self, node: &Who, at: [i32; 3], ticks: i32) -> Result<()> {
        self.w
            .emit(json!(["teleport", who(*node), at[0], at[1], at[2], ticks]));
        Ok(())
    }
}

/// The adapters' label of a node.
fn who(node: Who) -> &'static str {
    match node {
        Who::Player => "player",
        Who::Npc => "npc",
    }
}

/// The adapters' locations: the player at (3200, 3200, 0), every NPC at
/// (3205, 3200, 0).
fn location_of(node: Who) -> [i32; 3] {
    match node {
        Who::Player => [3200, 3200, 0],
        Who::Npc => [3205, 3200, 0],
    }
}

impl Combat<'_> {
    fn level_of(&self, skill: i32) -> i32 {
        self.w.state["levels"]
            .get(skill.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(1) as i32
    }
}

/// The oracle's `battle(op)`: the declared hits and weapons, and the attacker.
fn battle(op: &Value) -> (Hits, Option<Who>) {
    let id = |key: &str| op.get(key).and_then(Value::as_i64).map(|v| v as i32);
    let hits = Hits {
        estimated: id("hit").unwrap_or(-1),
        secondary: id("secondary").unwrap_or(-1),
        weapon: id("weapon"),
        ammunition: id("ammo"),
        spell: id("spell"),
    };
    let attacker = match op.get("attacker").and_then(Value::as_str) {
        Some("player") => Some(Who::Player),
        Some("npc") => Some(Who::Npc),
        _ => None,
    };
    (hits, attacker)
}

fn pair(hits: &Hits) -> Value {
    json!([hits.estimated, hits.secondary])
}

fn add_handlers(h: &mut Combat<'_>, class: &str, ids: &[i32], item: i32, outer: bool) {
    h.w.emit(json!(["definePlugin", class]));
    for id in ids {
        h.w.emit(json!(["addHandler", id, 1, item]));
    }
    if outer {
        h.w.emit(json!(["super.newInstance"]));
    }
}

fn combat_step(h: &mut Combat<'_>, kind: &str, op: &Value) -> Result<Value> {
    let protection = |call: &str| match call {
        "hasNosePeg" => Protection::NosePeg,
        "hasEarmuffs" => Protection::Earmuffs,
        "hasFaceMask" => Protection::FaceMask,
        "hasBlackMask" => Protection::BlackMask,
        "hasSpinyHelmet" => Protection::SpinyHelmet,
        "hasWitchwoodIcon" => Protection::WitchwoodIcon,
        "hasMirrorShield" => Protection::MirrorShield,
        other => panic!("{other}"),
    };
    Ok(match kind {
        "equip" => {
            c::update_flags(h, &Who::Player)?;
            Value::Null
        }
        "hasFlag" => json!(c::has_flag(
            h,
            &Who::Player,
            protection(op["call"].as_str().unwrap())
        )?),
        "bonus" => json!(bits(c::dam_acc_bonus(h, &Who::Player)?)),
        "isSlayerEq" => json!(
            op["ids"]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| c::is_slayer_equipment(id.as_i64().unwrap() as i32))
                .collect::<Vec<_>>()
        ),
        "banshee" => {
            let (mut hits, _) = battle(op);
            let victim = if op.get("victim").and_then(Value::as_str) == Some("npc") {
                Who::Npc
            } else {
                Who::Player
            };
            c::banshee_impact(h, Some(&victim), &mut hits)?;
            h.w.emit(json!(["melee.impact", hits.estimated]));
            pair(&hits)
        }
        "bansheeAttackable" => {
            h.w.emit(json!(["magic.isAttackable"]));
            json!("MOVE_INTERACT")
        }
        "bansheeOnImpact" => {
            let (mut hits, attacker) = battle(op);
            h.w.emit(json!(["super.onImpact"]));
            c::banshee_on_impact(h, &Who::Npc, attacker.as_ref(), &mut hits)?;
            pair(&hits)
        }
        "checkImpact" => {
            let (mut hits, attacker) = battle(op);
            h.w.emit(json!(["super.checkImpact"]));
            match op["class"].as_str().unwrap() {
                "gargoyle" => c::gargoyle_check_impact(h, &Who::Npc, &mut hits)?,
                "kurask" => c::kurask_check_impact(h, attacker.as_ref(), &mut hits)?,
                _ => c::lizard_check_impact(h, &Who::Npc, &mut hits)?,
            }
            pair(&hits)
        }
        "turoth" | "rockslugBefore" => {
            let (mut hits, attacker) = battle(op);
            // Kotlin's non-null `attacker` parameter.
            let attacker = attacker.ok_or(Error::Null)?;
            if kind == "turoth" {
                c::turoth_before_damage(h, &attacker, &mut hits)?;
            } else {
                c::rockslug_before_damage(h, &Who::Npc, &mut hits)?;
            }
            pair(&hits)
        }
        "rockslugTick" => json!(c::rockslug_tick(h, &Who::Npc)?),
        "salt" => {
            let ids = Task::ROCK_SLUGS.row().ids;
            h.w.emit(json!(["onUseWith", "NPC", c::BAG_OF_SALT, ids]));
            let with = if op.get("with").and_then(Value::as_str) == Some("player") {
                None
            } else {
                Some(Who::Npc)
            };
            let used = op["used"].as_i64().unwrap() as i32;
            json!(c::salt(h, &Who::Player, used, with.as_ref())?)
        }
        "hammerDefine" => {
            add_handlers(
                h,
                "RockHammerHandler",
                Task::GARGOYLES.row().ids,
                c::ROCK_HAMMER,
                true,
            );
            Value::Null
        }
        "hammer" => json!(c::rock_hammer(h, &Who::Player, &Who::Npc)?),
        "iceDefine" => {
            for id in c::DESERT_LIZARDS {
                h.w.emit(json!(["addHandler", id, 1, c::ICE_COOLER]));
            }
            Value::Null
        }
        "ice" => json!(c::ice_cooler(h, &Who::Player, &Who::Npc)?),
        "monsterImpact" => {
            let (mut hits, _) = battle(op);
            let victim = if op.get("victim").and_then(Value::as_str) == Some("npc") {
                Who::Npc
            } else {
                Who::Player
            };
            let base = match op["class"].as_str().unwrap() {
                "aberrant" => {
                    c::aberrant_impact(h, Some(&victim))?;
                    "magic.impact"
                }
                "basilisk" | "cockatrice" => {
                    c::mirror_impact(h, Some(&victim), &mut hits)?;
                    "melee.impact"
                }
                "cavehorror" => {
                    c::cave_horror_impact(h, Some(&victim), &mut hits)?;
                    "melee.impact"
                }
                "dustdevil" => {
                    c::dust_devil_impact(h, Some(&victim), &mut hits)?;
                    "melee.impact"
                }
                other => panic!("{other}"),
            };
            h.w.emit(json!([base, hits.estimated]));
            pair(&hits)
        }
        "monsterSwing" => {
            // AbyssalDemonNPC's handler: the teleport, then MeleeSwingHandler.swing.
            let victim = match op.get("victim").and_then(Value::as_str) {
                Some("npc") => Some(Who::Npc),
                Some("player") => Some(Who::Player),
                _ => None,
            };
            c::abyssal_swing(h, &Who::Npc, victim.as_ref())?;
            h.w.emit(json!(["melee.swing"]));
            json!(4)
        }
        "monsterAttackable" => {
            // MirrorShieldHandler and the spectre's handler keep their base
            // isAttackable; CaveHorrorNPC's is MELEE's, DustDevilNPC's MAGIC's.
            let (call, answer) = match op["class"].as_str().unwrap() {
                "aberrant" => ("magic.isAttackable", "STILL_INTERACT"),
                "basilisk" | "cockatrice" => ("melee.isAttackable", "STILL_INTERACT"),
                "cavehorror" => ("melee.isAttackable", "MOVE_INTERACT"),
                _ => ("magic.isAttackable", "MOVE_INTERACT"),
            };
            h.w.emit(json!([call]));
            json!(answer)
        }
        "monsterCheckImpact" => {
            let (mut hits, attacker) = battle(op);
            h.w.emit(json!(["super.checkImpact"]));
            let attacker = attacker.as_ref();
            match op["class"].as_str().unwrap() {
                "aberrant" => c::aberrant_check_impact(h, attacker, &mut hits)?,
                "basilisk" | "cockatrice" => c::mirror_check_impact(h, attacker, &mut hits)?,
                "bugswarm" => c::bug_swarm_check_impact(h, attacker, &mut hits)?,
                "dustdevil" => c::dust_devil_check_impact(h, attacker, &mut hits)?,
                other => panic!("{other}"),
            }
            pair(&hits)
        }
        // BasiliskNPC and CockatriceNPC answer the one MirrorShieldHandler.
        "sameHandler" => json!(true),
        "dustDevilConstruct" => {
            h.w.emit(json!([
                "setHandler",
                "content.global.skill.slayer.DustDevilNPC$1"
            ]));
            Value::Null
        }
        "ids" => {
            let ids: Vec<i32> = match op["class"].as_str().unwrap() {
                "aberrant" => Task::ABERRANT_SPECTRES.row().ids.to_vec(),
                "basilisk" => c::BASILISKS.to_vec(),
                "cockatrice" => c::COCKATRICES.to_vec(),
                "bugswarm" => vec![c::BUG_SWARM],
                "cavehorror" => c::CAVE_HORRORS.to_vec(),
                "abyssal" => Task::ABYSSAL_DEMONS.row().ids.to_vec(),
                _ => Task::DUST_DEVILS.row().ids.to_vec(),
            };
            json!(ids)
        }
        "lanternDefine" => {
            h.w.emit(json!(["addHandler", c::UNLIT_LANTERN, 0, c::TINDERBOX]));
            h.w.emit(json!([
                "putHandler",
                "item",
                c::LIT_LANTERN,
                "option:extinguish",
                ""
            ]));
            h.w.lantern = true;
            Value::Null
        }
        "lanternLight" => {
            let slot = op["slot"].as_i64().unwrap() as i32;
            json!(c::lantern_light(h, &Who::Player, slot)?)
        }
        "lanternExtinguish" | "lanternWalk" => {
            if !h.w.lantern {
                return Err(Error::Null);
            }
            if kind == "lanternWalk" {
                // The handler's isWalk.
                json!(false)
            } else {
                json!(c::lantern_extinguish(h, &Who::Player)?)
            }
        }
        other => panic!("op {other}"),
    })
}
