//! The native side of the Fist of Guthix corpus: replays one case's
//! operations over `world::fist_of_guthix` with a recording host that
//! answers from the case's declared state, as the oracle's adapters do
//! (oracle/fist-of-guthix).
use rs09_server::world::fist_of_guthix::{self as fog, Error, Reggie, Result};
use serde_json::{Value, json};
use std::collections::BTreeMap;

struct Player {
    name: String,
    held: BTreeMap<i32, i32>,
    dialogue: Option<Reggie>,
    /// The ClimbPulse the pulse manager runs: the ladder and its tile.
    pulse: Option<(i32, [i32; 3])>,
}

struct World<'a> {
    state: &'a Value,
    trace: Vec<Value>,
    players: Vec<Player>,
    rewards: bool,
    ladders: bool,
    reggie: bool,
    /// The ladder `ladder` is handling.
    ladder: Option<(i32, [i32; 3])>,
}

impl World<'_> {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn text(&self, table: &str, id: i32) -> String {
        self.state[table][id.to_string()]
            .as_str()
            .unwrap_or("null")
            .into()
    }
}

impl fog::Host for World<'_> {
    type P = usize;
    fn contains(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let has = *self.players[*p].held.get(&id).unwrap_or(&0) >= amount;
        let name = self.players[*p].name.clone();
        self.emit(json!(["containsItem", name, id, amount, has]));
        Ok(has)
    }
    fn has_space_for(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let space = self.state["space"].as_bool().unwrap_or(true);
        let name = self.players[*p].name.clone();
        self.emit(json!(["hasSpaceFor", name, id, amount, space]));
        Ok(space)
    }
    fn remove(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let player = &mut self.players[*p];
        let have = *player.held.get(&id).unwrap_or(&0);
        let ok = have >= amount;
        if ok {
            player.held.insert(id, have - amount);
        }
        let name = player.name.clone();
        self.emit(json!(["remove", name, id, amount, ok]));
        Ok(ok)
    }
    fn add(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let player = &mut self.players[*p];
        *player.held.entry(id).or_insert(0) += amount;
        let name = player.name.clone();
        self.emit(json!(["add", name, id, amount]));
        Ok(true)
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let name = self.players[*p].name.clone();
        self.emit(json!(["message", name, text]));
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Ok(self.text("names", id))
    }
    fn item_examine(&mut self, id: i32) -> Result<String> {
        Ok(self.text("examines", id))
    }
    fn warn(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["log", "FOGRewardsInterface", "WARN", text]));
        Ok(())
    }
    fn allow_token_purchase(&mut self) -> Result<bool> {
        Ok(self.state["allowTokens"].as_bool() == Some(true))
    }
    fn options(&mut self, p: &usize, options: &[&str]) -> Result<()> {
        self.options_titled(p, "Select an Option", options)
    }
    fn options_titled(&mut self, p: &usize, title: &str, options: &[&str]) -> Result<()> {
        let name = self.players[*p].name.clone();
        self.emit(json!(["options", name, title, options]));
        Ok(())
    }
    fn npc(&mut self, p: &usize, lines: &[&str]) -> Result<()> {
        let name = self.players[*p].name.clone();
        self.emit(json!(["npc", name, fog::REGGIE, "FRIENDLY", lines]));
        Ok(())
    }
    fn end(&mut self, p: &usize) -> Result<()> {
        let name = self.players[*p].name.clone();
        self.emit(json!(["close", name]));
        self.players[*p].dialogue = None;
        Ok(())
    }
    fn open_interface(&mut self, p: &usize, id: i32) -> Result<()> {
        let name = self.players[*p].name.clone();
        self.emit(json!(["openInterface", name, id]));
        Ok(())
    }
    fn register_rewards(&mut self) -> Result<()> {
        self.emit(json!([
            "componentPlugin",
            fog::COMPONENT,
            "FOGRewardsInterface"
        ]));
        self.rewards = true;
        Ok(())
    }
    fn run_climb_pulse(&mut self, p: &usize, ladder: i32) -> Result<()> {
        let name = self.players[*p].name.clone();
        self.emit(json!(["pulseRun", name, "ClimbPulse"]));
        let at = self.ladder.ok_or(Error::Null)?.1;
        self.players[*p].pulse = Some((ladder, at));
        Ok(())
    }
    fn face_location(&mut self, p: &usize, at: [i32; 3]) -> Result<()> {
        let name = self.players[*p].name.clone();
        self.emit(json!(["faceLocation", name, at]));
        Ok(())
    }
    fn climb_ladder(&mut self, p: &usize, option: &str) -> Result<bool> {
        let name = self.players[*p].name.clone();
        let (id, at) = self.players[*p].pulse.ok_or(Error::Null)?;
        self.emit(json!(["climbLadder", name, id, at, option]));
        Ok(true)
    }
}

fn int(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

fn step(w: &mut World<'_>, op: &Value) -> Result<Value> {
    let p = op["player"].as_u64().unwrap_or(0) as usize;
    match op["op"].as_str().unwrap() {
        "boot" => {
            // FOGRewardsInterface, FogInteractionHandler, ReggieDialogue.
            fog::Host::register_rewards(w)?;
            w.emit(json!([
                "pluginInteraction",
                "OBJECT",
                "FogInteractionHandler",
                fog::LADDERS
            ]));
            w.ladders = true;
            w.reggie = true;
            Ok(Value::Null)
        }
        "talk" => {
            if !w.reggie || int(op, "npc") != fog::REGGIE {
                return Ok(json!(false));
            }
            let mut d = fog::reggie_new_instance(w)?;
            w.players[p].dialogue = Some(d);
            let opened = fog::reggie_open(w, &p, &mut d)?;
            w.players[p].dialogue = Some(d);
            Ok(json!(opened))
        }
        "handle" => {
            let Some(mut d) = w.players[p].dialogue else {
                return Ok(json!("none"));
            };
            let handled = fog::reggie_handle(w, &p, &mut d, int(op, "button") - 1)?;
            if w.players[p].dialogue.is_some() {
                w.players[p].dialogue = Some(d);
            }
            Ok(json!(handled))
        }
        "button" => {
            if !w.rewards {
                return Ok(json!("none"));
            }
            Ok(json!(fog::rewards_handle(
                w,
                &p,
                int(op, "opcode"),
                int(op, "button")
            )?))
        }
        "ladder" => {
            let id = int(op, "id");
            if !w.ladders || !fog::LADDERS.contains(&id) {
                return Ok(json!("none"));
            }
            let a = &op["at"];
            let at = [
                a[0].as_i64().unwrap() as i32,
                a[1].as_i64().unwrap() as i32,
                a[2].as_i64().unwrap() as i32,
            ];
            w.ladder = Some((id, at));
            Ok(json!(fog::ladder_handle(w, &p, id)?))
        }
        "arrive" => {
            let Some((id, at)) = w.players[p].pulse else {
                return Ok(json!("none"));
            };
            Ok(json!(fog::climb_arrive(w, &p, id, at)?))
        }
        "player" => {
            let player = &w.players[p];
            let inventory: serde_json::Map<String, Value> = player
                .held
                .iter()
                .filter(|(_, v)| **v != 0)
                .map(|(k, v)| (k.to_string(), json!(v)))
                .collect();
            Ok(json!({
                "inventory": inventory,
                "dialogue": player.dialogue.map(|_| "ReggieDialogue"),
                "stage": player.dialogue.map(|d| d.stage),
            }))
        }
        other => panic!("unknown op {other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let state = &case["state"];
    let players = state["players"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| Player {
            name: s["name"].as_str().unwrap().into(),
            held: s["inventory"]
                .as_object()
                .map(|o| {
                    o.iter()
                        .map(|(k, v)| (k.parse().unwrap(), v.as_i64().unwrap() as i32))
                        .collect()
                })
                .unwrap_or_default(),
            dialogue: None,
            pulse: None,
        })
        .collect();
    let mut w = World {
        state,
        trace: vec![],
        players,
        rewards: false,
        ladders: false,
        reggie: false,
        ladder: None,
    };
    let mut out = vec![];
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let result = step(&mut w, op);
        let trace = std::mem::take(&mut w.trace);
        out.push(match result {
            Ok(v) => json!({"result": v, "trace": trace}),
            Err(Error::Null) => json!({"throws": "Null", "trace": trace}),
            Err(Error::Binding(e)) => json!({"throws": e, "trace": trace}),
        });
    }
    Value::Array(out)
}
