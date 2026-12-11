//! Native replay of the Ranging Guild corpus (RangingGuildPlugin's
//! dialogues, WarningInterface and ArcheryCompetitionPulse).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::ranging_guild::{
    self as rg, CompetitionPulse, Dialogue, Error, Expr, Held, Host, OpenArg, Result, Speaker, Talk,
};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    dialogues: BTreeMap<i32, Dialogue>,
    warning: bool,
}

impl World {
    fn flag(&self, key: &str) -> bool {
        self.state
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
    fn number(&self, key: &str) -> i32 {
        self.state.get(key).and_then(Value::as_i64).unwrap_or(0) as i32
    }
    fn entry(&self, map: &str, key: i32) -> i32 {
        self.state
            .get(map)
            .and_then(|m| m.get(key.to_string()))
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32
    }
    fn set_entry(&mut self, map: &str, key: i32, value: i32) {
        let m = self
            .state
            .entry(map)
            .or_insert_with(|| Value::Object(Map::new()));
        m.as_object_mut()
            .unwrap()
            .insert(key.to_string(), json!(value));
    }
    fn next(&mut self, list: &str) -> Result<Value> {
        match self.state.get_mut(list).and_then(Value::as_array_mut) {
            Some(l) if !l.is_empty() => Ok(l.remove(0)),
            _ => Err(Error::Binding(format!("no {list} left"))),
        }
    }
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
}

impl Host for World {
    type Npc = i32;
    fn scenery_handler(&mut self, id: i32, key: &str) -> Result<()> {
        self.emit(json!(["sceneryHandler", id, key, "RangingGuildPlugin"]));
        Ok(())
    }
    fn add_dialogue(&mut self, id: i32, dialogue: Dialogue) -> Result<()> {
        self.emit(json!(["dialogue", id, dialogue.class_name()]));
        self.dialogues.insert(id, dialogue);
        Ok(())
    }
    fn warning_plugin(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["componentPlugin", id, "WarningInterface"]));
        self.warning = true;
        Ok(())
    }
    fn define_tower_archer(&mut self, ids: &[i32]) -> Result<()> {
        self.emit(json!(["definePlugin", "TowerArcher", ids]));
        Ok(())
    }
    fn send_dialogues(&mut self, who: Speaker, expr: Option<Expr>, lines: &[&str]) -> Result<()> {
        let who = match who {
            Speaker::Player => json!("player"),
            Speaker::Npc(id) => json!(["npc", id]),
            Speaker::Id(id) => json!(id),
        };
        self.emit(json!(["sendDialogues", who, expr.map(Expr::name), lines]));
        Ok(())
    }
    fn send_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["sendOptions", title, options]));
        Ok(())
    }
    fn close(&mut self) -> Result<()> {
        self.emit(json!(["close"]));
        Ok(())
    }
    fn open_shop(&mut self, npc: i32) -> Result<()> {
        self.emit(json!(["openShop", npc]));
        Ok(())
    }
    fn tanning_open(&mut self, npc: i32) -> Result<()> {
        self.emit(json!(["tanningOpen", npc]));
        Ok(())
    }
    fn is_master(&mut self, skill: i32) -> Result<bool> {
        self.emit(json!(["isMaster", skill]));
        Ok(self.flag("master"))
    }
    fn purchase(&mut self, skill: i32) -> Result<bool> {
        self.emit(json!(["purchase", skill]));
        Ok(self.flag("purchase"))
    }
    fn amount(&mut self, held: Held, id: i32) -> Result<i32> {
        self.emit(json!(["getAmount", held.name(), id]));
        Ok(self.entry(held.name(), id))
    }
    fn add(&mut self, held: Held, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["add", held.name(), id, amount]));
        if self.flag(&format!("{}AddFails", held.name())) {
            return Ok(false);
        }
        let now = self.entry(held.name(), id) + amount;
        self.set_entry(held.name(), id, now);
        Ok(true)
    }
    fn remove(&mut self, held: Held, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["remove", held.name(), id, amount]));
        let now = self.entry(held.name(), id);
        if now < amount {
            return Ok(false);
        }
        self.set_entry(held.name(), id, now - amount);
        Ok(true)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn dispatch_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["dispatchMessage", text]));
        Ok(())
    }
    fn archery_targets(&mut self) -> Result<i32> {
        self.emit(json!(["archeryTargets"]));
        Ok(self.number("archeryTargets"))
    }
    fn set_archery_targets(&mut self, value: i32) -> Result<()> {
        self.emit(json!(["setArcheryTargets", value]));
        self.state.insert("archeryTargets".into(), json!(value));
        Ok(())
    }
    fn archery_total(&mut self) -> Result<i32> {
        self.emit(json!(["archeryTotal"]));
        Ok(self.number("archeryTotal"))
    }
    fn set_archery_total(&mut self, value: i32) -> Result<()> {
        self.emit(json!(["setArcheryTotal", value]));
        self.state.insert("archeryTotal".into(), json!(value));
        Ok(())
    }
    fn diary_completed(&mut self, level: i32, task: i32) -> Result<bool> {
        self.emit(json!(["diaryCompleted", "SEERS_VILLAGE", level, task]));
        Ok(self.flag("diaryDone"))
    }
    fn diary_finish(&mut self, level: i32, task: i32) -> Result<()> {
        self.emit(json!(["diaryFinish", "SEERS_VILLAGE", level, task]));
        self.state.insert("diaryDone".into(), json!(true));
        Ok(())
    }
    fn level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["level", skill]));
        Ok(self.entry("levels", skill))
    }
    fn climb(&mut self, d: [i32; 3]) -> Result<()> {
        self.emit(json!(["climb", null, d[0], d[1], d[2]]));
        Ok(())
    }
    fn close_interface(&mut self) -> Result<()> {
        self.emit(json!(["closeInterface"]));
        Ok(())
    }
    fn local_npcs(&mut self, at: [i32; 3]) -> Result<Vec<(i32, i32)>> {
        self.emit(json!(["localNpcs", at[0], at[1], at[2]]));
        Ok(self
            .state
            .get("localNpcs")
            .and_then(Value::as_array)
            .map(|l| {
                l.iter()
                    .map(|v| {
                        let id = v.as_i64().unwrap() as i32;
                        (id, id)
                    })
                    .collect()
            })
            .unwrap_or_default())
    }
    fn npc_chat(&mut self, npc: &i32, text: &str) -> Result<()> {
        self.emit(json!(["npcChat", npc, text]));
        Ok(())
    }
    fn attack_speed(&mut self) -> Result<i32> {
        self.emit(json!(["attackSpeed"]));
        Ok(self.number("attackSpeed"))
    }
    fn range_strength(&mut self) -> Result<i32> {
        self.emit(json!(["bonuses"]));
        Ok(self.number("rangeStrength"))
    }
    fn prayer_bonus(&mut self, skill: i32) -> Result<f64> {
        self.emit(json!(["prayerBonus", skill]));
        Ok(self
            .state
            .get("prayerBonus")
            .and_then(Value::as_f64)
            .unwrap_or(0.0))
    }
    fn fire_projectile(&mut self, ammo: i32, at: [i32; 3], height: i32) -> Result<()> {
        self.emit(json!(["ammunition", ammo]));
        self.emit(json!(["projectileTransform", ammo, at[0], at[1], at[2]]));
        self.emit(json!(["projectileEnd", at[0], at[1], at[2]]));
        self.emit(json!(["projectileEndHeight", height]));
        self.emit(json!(["projectileSend"]));
        Ok(())
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["animate", id]));
        Ok(())
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", ticks]));
        Ok(())
    }
    fn add_experience(&mut self, skill: i32, experience: f64) -> Result<()> {
        self.emit(json!(["addExperience", skill, experience, true]));
        Ok(())
    }
    fn debug(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["debug", text]));
        Ok(())
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        self.emit(json!(["random", max]));
        if max <= 0 {
            return Ok(0);
        }
        Ok(self.next("randoms")?.as_i64().unwrap() as i32)
    }
    fn random_sign(&mut self, value: i32) -> Result<i32> {
        self.emit(json!(["randomSign", value]));
        Ok(if self.next("signs")?.as_bool() == Some(true) {
            value
        } else {
            -value
        })
    }
    fn open_component(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["openComponent", id]));
        Ok(())
    }
    fn set_varp(&mut self, index: i32, value: i32) -> Result<()> {
        self.emit(json!(["setVarp", index, value, false]));
        Ok(())
    }
    fn send_string(&mut self, text: &str, interface: i32, child: i32) -> Result<()> {
        self.emit(json!(["sendString", text, interface, child]));
        Ok(())
    }
}

fn throws(e: &Error) -> &'static str {
    match e {
        Error::Cast => "java.lang.ClassCastException",
        Error::Null => "Null",
        Error::Binding(b) => panic!("binding error in a replay: {b}"),
    }
}

/// Replays one case: each operation's result and trace.
pub fn replay(case: &Value) -> Value {
    let mut world = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
        dialogues: BTreeMap::new(),
        warning: false,
    };
    let mut talk: Option<Talk> = None;
    let mut pulse: Option<CompetitionPulse> = None;
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut result = Map::new();
        let int = |k: &str| op[k].as_i64().unwrap() as i32;
        let outcome: Result<()> = (|| {
            match op["op"].as_str().unwrap() {
                "register" => rg::new_instance(&mut world)?,
                "open" => match world.dialogues.get(&int("key")).copied() {
                    None => {
                        result.insert("none".into(), json!(true));
                    }
                    Some(d) => {
                        let mut t = Talk::new(d);
                        let arg = match op["npc"].as_i64() {
                            Some(n) => OpenArg::Npc(n as i32),
                            None => OpenArg::Key(int("key")),
                        };
                        let opened = t.open(&mut world, arg);
                        talk = Some(t);
                        result.insert("open".into(), json!(opened?));
                        result.insert("stage".into(), json!(t.stage));
                        talk = Some(t);
                    }
                },
                "advisor" => {
                    let mut t = Talk::new(Dialogue::Advisor);
                    let opened = t.open(&mut world, OpenArg::Npc(int("npc")))?;
                    result.insert("open".into(), json!(opened));
                    result.insert("ids".into(), json!(Dialogue::Advisor.ids().len()));
                    result.insert("stage".into(), json!(t.stage));
                    talk = Some(t);
                }
                "handle" => {
                    let t = talk.as_mut().unwrap();
                    let handled = t.handle(&mut world, int("button"));
                    let stage = t.stage;
                    result.insert("handled".into(), json!(handled?));
                    result.insert("stage".into(), json!(stage));
                }
                "component" => {
                    if world.warning && int("iface") == rg::WARNING {
                        let handled = rg::warning_button(&mut world, int("button"))?;
                        result.insert("handled".into(), json!(handled));
                    } else {
                        result.insert("none".into(), json!(true));
                    }
                }
                "startPulse" => {
                    let at = op["at"].as_array().unwrap();
                    let at = [0, 1, 2].map(|i| at[i].as_i64().unwrap() as i32);
                    world.emit(json!(["pulseRun", "ArcheryCompetitionPulse"]));
                    pulse = Some(CompetitionPulse::new(at));
                }
                "pulse" => {
                    let p = pulse.as_mut().unwrap();
                    let done = p.pulse(&mut world)?;
                    result.insert("done".into(), json!(done));
                    result.insert("delay".into(), json!(p.delay));
                }
                other => panic!("{other}"),
            }
            Ok(())
        })();
        if let Err(e) = outcome {
            result.retain(|_, _| false);
            result.insert("throws".into(), json!(throws(&e)));
        }
        result.insert("trace".into(), Value::Array(world.trace.clone()));
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
