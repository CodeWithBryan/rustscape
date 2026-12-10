//! Native replay of the Brimhaven dialogues corpus (CapnIzzyDialogue,
//! PirateJackieDialogue).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's stage and log must equal the original's.
use rs09_server::world::brimhaven_dialogues::{self as bd, Dialogue, Diary, Expr, Host, Result};
use serde_json::{Map, Value, json};

struct World {
    state: Map<String, Value>,
    stage: i32,
    trace: Vec<Value>,
}

impl World {
    fn flag(&self, key: &str) -> bool {
        self.state
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
    fn number(&self, key: &str) -> i64 {
        self.state.get(key).and_then(Value::as_i64).unwrap_or(0)
    }
}

impl Host for World {
    fn stage(&mut self) -> Result<i32> {
        Ok(self.stage)
    }
    fn set_stage(&mut self, stage: i32) -> Result<()> {
        self.stage = stage;
        Ok(())
    }
    fn playerl(&mut self, expr: Expr, msg: &str) -> Result<()> {
        self.trace.push(json!(["playerl", expr.name(), msg]));
        Ok(())
    }
    fn npcl(&mut self, id: Option<i32>, expr: Expr, msg: &str) -> Result<()> {
        self.trace.push(json!(["npcl", id, expr.name(), msg]));
        Ok(())
    }
    fn options(&mut self, options: &[&str]) -> Result<()> {
        self.trace
            .push(json!(["options", "Select an Option", options]));
        Ok(())
    }
    fn normal_dialogue(&mut self, npc: i32, expr: Expr, lines: &[&str]) -> Result<()> {
        self.trace
            .push(json!(["sendNormalDialogue", npc, expr.name(), lines]));
        Ok(())
    }
    fn end(&mut self) -> Result<()> {
        self.trace.push(json!(["end"]));
        Ok(())
    }
    fn attribute(&mut self, key: &str) -> Result<bool> {
        self.trace.push(json!(["getAttribute", key, false]));
        Ok(self.state["attributes"]
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(false))
    }
    fn set_attribute(&mut self, key: &str) -> Result<()> {
        self.trace.push(json!(["setAttribute", key, true]));
        let key = key.strip_prefix("/save:").unwrap_or(key);
        self.state["attributes"]
            .as_object_mut()
            .unwrap()
            .insert(key.into(), json!(true));
        Ok(())
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.trace.push(json!(["inInventory", id, amount]));
        Ok(self.number("coins") >= i64::from(amount))
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.trace.push(json!(["removeItem", id, amount]));
        if self.flag("removeFails") {
            return Ok(false);
        }
        let coins = self.number("coins") - i64::from(amount);
        self.state.insert("coins".into(), json!(coins));
        Ok(true)
    }
    fn item_dialogue(&mut self, id: i32, message: &str) -> Result<()> {
        self.trace.push(json!(["sendItemDialogue", id, message]));
        Ok(())
    }
    fn message(&mut self, message: &str) -> Result<()> {
        self.trace.push(json!(["sendMessage", message]));
        Ok(())
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.trace.push(json!(["freeSlots"]));
        Ok(self.number("freeSlots") as i32)
    }
    fn is_master(&mut self, skill: i32) -> Result<bool> {
        self.trace.push(json!(["isMaster", skill]));
        Ok(self.flag("master"))
    }
    fn purchase(&mut self, skill: i32) -> Result<()> {
        self.trace.push(json!(["purchase", skill]));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.trace.push(json!(["openInterface", id]));
        Ok(())
    }
    fn diary(&mut self, call: Diary) -> Result<bool> {
        self.trace.push(json!([call.name(), "KARAMJA", 0]));
        Ok(match call {
            Diary::CanClaim => self.flag("canClaim"),
            Diary::CanReplace => self.flag("canReplace"),
            Diary::FlagRewarded | Diary::GrantReplacement => true,
        })
    }
}

/// Replays one case: each operation's `{stage, trace}`.
pub fn replay(case: &Value) -> Value {
    let mut world = World {
        state: case["state"].as_object().unwrap().clone(),
        stage: 0,
        trace: Vec::new(),
    };
    let mut dialogue = None;
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        match op["op"].as_str().unwrap() {
            "open" => {
                dialogue = Some(match op.get("variant") {
                    Some(v) => Dialogue::Izzy(v.as_i64().unwrap() as i32),
                    None => Dialogue::Jackie,
                });
                world.stage = 0;
            }
            "handle" => {
                let button = op["button"].as_i64().unwrap() as i32;
                bd::handle(&mut world, dialogue.unwrap(), button).unwrap();
            }
            other => panic!("{other}"),
        }
        out.push(json!({"stage": world.stage, "trace": world.trace}));
    }
    Value::Array(out)
}
