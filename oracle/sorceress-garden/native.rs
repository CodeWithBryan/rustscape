//! Native replay of the Sorceress's Garden corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
//!
//! The world pulser's rounds, the interpreter's open dialogue of each player
//! and the class scan's registrations are modelled here as the oracle's
//! driver and adapters run them.
use rs09_server::world::sorceress_garden::{
    self as sg, Actor, Arg, Dialogue, Direction, Error, Expr, Handler, Kind, Loc, Logout, Pulse,
    Result, Speaker, Talk,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

/// What an option or use key holds.
#[derive(Clone, Copy)]
enum Registered {
    Gate,
    Apprentice,
    Juice,
}

struct Elemental {
    id: i32,
    location: Option<Loc>,
    direction: Option<Direction>,
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    drawn: usize,
    handlers: HashMap<String, Handler>,
    options: HashMap<String, Registered>,
    registry: HashMap<i32, Dialogue>,
    dialogues: HashMap<usize, Talk<i32>>,
    /// The player whose dialogue is being run, and whether it closed.
    handling: Option<(usize, bool)>,
    pulses: Vec<Pulse<usize, i32>>,
    logout: HashMap<usize, Vec<(String, Logout)>>,
    elemental: Option<Elemental>,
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
    fn flag(&self, p: usize, key: &str) -> Option<bool> {
        self.player(p).get(key).and_then(Value::as_bool)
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
    fn npc_who(id: i32) -> Value {
        json!(["npc", id])
    }
    fn actor(a: &Actor<usize, i32>) -> Value {
        match a {
            Actor::Player(p) => json!(p),
            Actor::Npc(_, id) => Self::npc_who(*id),
        }
    }

    fn define(&mut self, class: &str) -> Result<()> {
        match class {
            "GardenObjectsPlugin" => sg::define_listeners(self),
            "SorceressApprenticePlugin" => sg::apprentice_new_instance(self),
            "SorceressElementalNPC" => {
                let ids = sg::elemental_ids();
                self.abstract_npc_named(&ids);
                Ok(())
            }
            "DelMontyDialogue" => sg::init_dialogue(self, Dialogue::DelMonty),
            "SorcceresDialouge" => sg::init_dialogue(self, Dialogue::Sorceress),
            "OsmanDialogue" => sg::init_dialogue(self, Dialogue::Osman),
            other => panic!("{other}"),
        }
    }
    fn abstract_npc_named(&mut self, ids: &[i32]) {
        self.emit(json!(["abstractNpc", "SorceressElementalNPC", ids]));
    }

    /// `Oracle.open(player, key, args)`.
    fn open(&mut self, p: usize, key: i32, args: Vec<Arg<i32>>) -> Result<bool> {
        self.emit(json!(["openDialogue", p, key]));
        let args = if args.is_empty() {
            vec![Arg::Int(key)]
        } else {
            args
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
        Ok(result.unwrap())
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
}

impl sg::Host for World {
    type P = usize;
    type N = i32;
    fn use_handler(&mut self, id: i32, kind: i32, allowed: &[i32]) -> Result<()> {
        self.emit(json!(["useHandler", id, kind, "SqirkJuicePlugin", allowed]));
        self.options
            .insert(format!("use:{id}:{kind}"), Registered::Juice);
        Ok(())
    }
    fn add_dialogue(&mut self, id: i32, dialogue: Dialogue) -> Result<()> {
        self.emit(json!(["dialogue", id, dialogue.simple_name()]));
        self.registry.insert(id, dialogue);
        Ok(())
    }
    fn define_plugin(&mut self, simple_name: &str) -> Result<()> {
        self.emit(json!(["definePlugin", simple_name]));
        Ok(())
    }
    fn scenery_handler(&mut self, id: i32, key: &str, simple_name: &str) -> Result<()> {
        self.emit(json!(["sceneryHandler", id, key, simple_name]));
        let r = if simple_name == "SorceressGardenObject" {
            Registered::Gate
        } else {
            Registered::Apprentice
        };
        self.options.insert(format!("scenery:{id}:{key}"), r);
        Ok(())
    }
    fn npc_handler(&mut self, id: i32, key: &str, simple_name: &str) -> Result<()> {
        self.emit(json!(["npcHandler", id, key, simple_name]));
        self.options
            .insert(format!("npc:{id}:{key}"), Registered::Apprentice);
        Ok(())
    }
    fn on(&mut self, id: i32, kind: Kind, option: &str, handler: Handler) -> Result<()> {
        let Kind::Scenery = kind;
        self.emit(json!(["on", id, "SCENERY", option]));
        self.handlers
            .insert(format!("{id}:1:{}", option.to_lowercase()), handler);
        Ok(())
    }
    fn abstract_npc(&mut self, ids: &[i32]) -> Result<()> {
        self.abstract_npc_named(ids);
        Ok(())
    }

    fn location(&mut self, p: &usize) -> Result<Loc> {
        self.emit(json!(["location", p]));
        let l = self.player(*p)["location"].as_array().unwrap();
        Ok([0, 1, 2].map(|i| l[i].as_i64().unwrap() as i32))
    }
    fn set_location(&mut self, p: &usize, location: Loc) -> Result<()> {
        self.emit(json!(["setLocation", p, location]));
        self.player_mut(*p)
            .insert("location".into(), json!(location));
        Ok(())
    }
    fn active(&mut self, p: &usize) -> Result<bool> {
        self.emit(json!(["active", p]));
        Ok(self.flag(*p, "active") != Some(false))
    }
    fn lock(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["lock", p]));
        Ok(())
    }
    fn unlock(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["unlock", p]));
        Ok(())
    }
    fn logout_listener(&mut self, p: &usize, key: &str, listener: Logout) -> Result<()> {
        self.emit(json!(["logoutListener", p, key]));
        let list = self.logout.entry(*p).or_default();
        list.retain(|(k, _)| k != key);
        list.push((key.to_owned(), listener));
        Ok(())
    }
    fn remove_logout_listener(&mut self, p: &usize, key: &str) -> Result<()> {
        self.emit(json!(["removeLogoutListener", p, key]));
        if let Some(list) = self.logout.get_mut(p) {
            list.retain(|(k, _)| k != key);
        }
        Ok(())
    }
    fn static_level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        self.emit(json!(["staticLevel", p, skill]));
        Ok(self.player(*p)["static"]
            .get(skill.to_string())
            .map_or(1, |v| v.as_i64().unwrap() as i32))
    }
    fn add_experience(&mut self, p: &usize, skill: i32, experience: f64) -> Result<()> {
        self.emit(json!(["addExperience", p, skill, bits(experience), true]));
        Ok(())
    }
    fn add(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["add", p, id, amount]));
        if self.flag(*p, "full") == Some(true) {
            return Ok(false);
        }
        let have = self.held(*p, id);
        self.set_held(*p, id, have + amount);
        Ok(true)
    }
    fn remove(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["remove", p, id, amount]));
        let have = self.held(*p, id);
        if have < amount {
            return Ok(false);
        }
        self.set_held(*p, id, have - amount);
        Ok(true)
    }
    fn contains_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["containsItem", p, id, amount]));
        Ok(self.held(*p, id) >= amount)
    }
    fn contains(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", p, id, amount]));
        Ok(self.held(*p, id) >= amount)
    }
    fn contain_items(&mut self, p: &usize, ids: &[i32]) -> Result<bool> {
        self.emit(json!(["containItems", p, ids]));
        Ok(ids.iter().all(|id| self.held(*p, *id) >= 1))
    }
    fn amount(&mut self, p: &usize, id: i32) -> Result<i32> {
        self.emit(json!(["getAmount", p, id]));
        Ok(self.held(*p, id))
    }
    fn free_slots(&mut self, p: &usize) -> Result<i32> {
        self.emit(json!(["freeSlots", p]));
        Ok(self.player(*p)["freeSlots"].as_i64().unwrap() as i32)
    }
    fn refresh(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["refresh", p]));
        Ok(())
    }
    fn open_overlay(&mut self, p: &usize, id: i32) -> Result<()> {
        self.emit(json!(["openOverlay", p, id]));
        Ok(())
    }
    fn close_overlay(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["closeOverlay", p]));
        Ok(())
    }
    fn close_interfaces(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["closeInterfaces", p]));
        Ok(())
    }
    fn minimap_state(&mut self, p: &usize, state: i32) -> Result<()> {
        self.emit(json!(["minimapState", p, state]));
        Ok(())
    }
    fn teleport(&mut self, p: &usize, location: Loc) -> Result<()> {
        self.emit(json!(["teleport", p, location]));
        Ok(())
    }
    fn dispatch_message(&mut self, p: &usize, text: &str) -> Result<()> {
        self.emit(json!(["dispatchMessage", p, text]));
        Ok(())
    }
    fn send_message(&mut self, p: &usize, text: &str) -> Result<()> {
        self.emit(json!(["sendMessage", p, text]));
        Ok(())
    }
    fn interaction_locked(&mut self, p: &usize) -> Result<bool> {
        self.emit(json!(["interactionLocked", p]));
        Ok(self.flag(*p, "locked") == Some(true))
    }
    fn is_dead(&mut self, p: &usize) -> Result<bool> {
        self.emit(json!(["isDead", p]));
        Ok(self.flag(*p, "dead") == Some(true))
    }
    fn spoken_to_apprentice(&mut self, p: &usize) -> Result<bool> {
        self.emit(json!(["spokenToApprentice", p]));
        Ok(self.flag(*p, "apprentice") == Some(true))
    }
    fn set_apprentice(&mut self, p: &usize, value: bool) -> Result<()> {
        self.emit(json!(["setApprentice", p, value]));
        self.player_mut(*p)
            .insert("apprentice".into(), json!(value));
        Ok(())
    }
    fn quest_stage(&mut self, p: &usize) -> Result<i32> {
        self.emit(json!(["questStage", p, sg::PRINCE_ALI_RESCUE]));
        Ok(self
            .player(*p)
            .get("questStage")
            .map_or(0, |v| v.as_i64().unwrap() as i32))
    }
    fn set_quest_stage(&mut self, p: &usize, stage: i32) -> Result<()> {
        self.emit(json!(["setQuestStage", p, sg::PRINCE_ALI_RESCUE, stage]));
        self.player_mut(*p)
            .insert("questStage".into(), json!(stage));
        Ok(())
    }
    fn has_requirement(&mut self, p: &usize) -> Result<bool> {
        self.emit(json!(["hasRequirement", p, sg::PRINCE_ALI_RESCUE, true]));
        Ok(self.flag(*p, "requirement") == Some(true))
    }
    fn autowalk_door(&mut self, p: &usize, gate: i32, at: Loc) -> Result<()> {
        self.emit(json!(["autowalkDoor", p, gate, at]));
        Ok(())
    }

    fn animate(&mut self, who: &Actor<usize, i32>, id: i32) -> Result<()> {
        self.emit(json!(["animate", Self::actor(who), id]));
        Ok(())
    }
    fn graphics(&mut self, who: &Actor<usize, i32>, graphic: [i32; 3]) -> Result<()> {
        self.emit(json!(["graphics", Self::actor(who), graphic]));
        Ok(())
    }
    fn face(&mut self, who: &Actor<usize, i32>, target: Option<&Actor<usize, i32>>) -> Result<()> {
        self.emit(json!(["face", Self::actor(who), target.map(Self::actor)]));
        Ok(())
    }
    fn face_temporary(
        &mut self,
        who: &Actor<usize, i32>,
        target: &Actor<usize, i32>,
        ticks: i32,
    ) -> Result<()> {
        self.emit(json!([
            "faceTemporary",
            Self::actor(who),
            Self::actor(target),
            ticks
        ]));
        Ok(())
    }
    fn send_chat(&mut self, who: &Actor<usize, i32>, text: &str) -> Result<()> {
        self.emit(json!(["sendChat", Self::actor(who), text]));
        Ok(())
    }
    fn projectile(&mut self, _: &i32, id: i32, p: &usize, graphic: i32) -> Result<()> {
        self.emit(json!(["projectile", Self::npc_who(id), p, graphic]));
        Ok(())
    }
    fn submit(&mut self, pulse: Pulse<usize, i32>) -> Result<()> {
        self.emit(json!(["submit", pulse.delay]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.emit(json!(["nextInt", bound]));
        let value = self.state["draws"]
            .as_array()
            .unwrap()
            .get(self.drawn)
            .ok_or(Error::Index)?
            .as_i64()
            .unwrap() as i32;
        self.drawn += 1;
        Ok(value)
    }

    fn local_players(&mut self, at: Loc) -> Result<Vec<usize>> {
        self.emit(json!(["localPlayers", at]));
        Ok(self
            .state
            .get("local")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|v| v.as_u64().unwrap() as usize).collect())
            .unwrap_or_default())
    }
    fn projectile_clipped(&mut self, _: &i32, id: i32, p: &usize) -> Result<bool> {
        self.emit(json!(["projectileClipped", Self::npc_who(id), p, false]));
        Ok(self.flag(*p, "clipped") != Some(false))
    }
    fn base_configure(&mut self, _: &i32, id: i32) -> Result<()> {
        self.emit(json!(["baseConfigure", id]));
        Ok(())
    }
    fn movement_path(&mut self, _: &i32, id: i32, path: &[Loc]) -> Result<()> {
        self.emit(json!(["movementPath", id, path]));
        Ok(())
    }
    fn set_walks(&mut self, _: &i32, id: i32, walks: bool) -> Result<()> {
        self.emit(json!(["setWalks", id, walks]));
        Ok(())
    }
    fn base_tick(&mut self, _: &i32, id: i32) -> Result<()> {
        self.emit(json!(["baseTick", id]));
        Ok(())
    }
    fn npc_location(&mut self, _: &i32) -> Result<Option<Loc>> {
        Ok(self.elemental.as_ref().and_then(|e| e.location))
    }
    fn npc_direction(&mut self, _: &i32) -> Result<Option<Direction>> {
        Ok(self.elemental.as_ref().and_then(|e| e.direction))
    }

    fn open_dialogue(&mut self, p: &usize, key: i32, args: &[i32]) -> Result<bool> {
        self.open(*p, key, args.iter().map(|a| Arg::Int(*a)).collect())
    }
    fn send_dialogues(
        &mut self,
        p: &usize,
        who: Speaker,
        expression: Option<Expr>,
        lines: &[&str],
    ) -> Result<()> {
        let speaker = match who {
            Speaker::Player => json!(p),
            Speaker::Npc(id) => Self::npc_who(id),
            Speaker::Id(id) => json!(id),
        };
        self.emit(json!([
            "sendDialogues",
            speaker,
            expression.map(Expr::name),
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
    fn send_item_message(&mut self, _: &usize, item: i32, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendItemMessage", item, lines]));
        Ok(())
    }
    fn close(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["close", p]));
        self.dialogues.remove(p);
        if let Some((who, closed)) = &mut self.handling
            && *who == *p
        {
            *closed = true;
        }
        Ok(())
    }
}

fn failure(e: Error) -> Value {
    match e {
        Error::Null => json!("Null"),
        Error::Index => json!("Index"),
        Error::Cast => json!("Cast"),
        Error::Binding(m) => panic!("binding failure in a replay: {m}"),
    }
}

fn loc(v: &Value) -> Loc {
    let a = v.as_array().unwrap();
    [0, 1, 2].map(|i| a[i].as_i64().unwrap() as i32)
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let p = op.get("player").map_or(0, |v| v.as_u64().unwrap() as usize);
    let node = op.get("node").map(|n| {
        let a = n.as_array().unwrap();
        (a[0].as_i64().unwrap() as i32, loc(&json!(a[1..4])))
    });
    match op["op"].as_str().unwrap() {
        "setup" => {
            for c in [
                "GardenObjectsPlugin",
                "SorceressApprenticePlugin",
                "SorceressElementalNPC",
                "DelMontyDialogue",
                "SorcceresDialouge",
                "OsmanDialogue",
            ] {
                w.define(c)?;
            }
            w.trace.clear();
            Ok(Value::Null)
        }
        "define" => w.define(op["class"].as_str().unwrap()).map(|_| Value::Null),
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
        "interact" => {
            let key = format!(
                "{}:1:{}",
                op["id"],
                op["option"].as_str().unwrap().to_lowercase()
            );
            let Some(&handler) = w.handlers.get(&key) else {
                return Ok(json!("none"));
            };
            sg::handle(w, handler, &p, node.unwrap().0).map(|b| json!(b))
        }
        "option" => {
            let option = op["option"].as_str().unwrap();
            let key = format!(
                "{}:{}:option:{option}",
                op["kind"].as_str().unwrap(),
                op["id"]
            );
            let Some(&r) = w.options.get(&key) else {
                return Ok(json!("none"));
            };
            let (id, at) = node.unwrap();
            let npc = op.get("npc").is_some();
            match r {
                Registered::Gate => sg::gate(w, &p, id, at),
                Registered::Apprentice => {
                    let n = if npc { Some((&id, id)) } else { None };
                    sg::apprentice_option(w, &p, n, option)
                }
                Registered::Juice => unreachable!(),
            }
            .map(|b| json!(b))
        }
        "use" => {
            let key = format!("use:{}:0", op["with"]);
            if !w.options.contains_key(&key) {
                return Ok(json!("none"));
            }
            sg::juice(w, &p, op["used"].as_i64().unwrap() as i32).map(|b| json!(b))
        }
        "open" => {
            let args = op["args"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| match a {
                    Value::Object(o) => {
                        let id = o["npc"].as_i64().unwrap() as i32;
                        Arg::Npc(id, id)
                    }
                    Value::Number(n) => Arg::Int(n.as_i64().unwrap() as i32),
                    _ => Arg::Other,
                })
                .collect();
            w.open(p, op["key"].as_i64().unwrap() as i32, args)
                .map(|b| json!(b))
        }
        "dialogue" => w.handle_dialogue(p, op["button"].as_i64().unwrap() as i32),
        "pulses" => {
            let pending = std::mem::take(&mut w.pulses);
            let mut done = Vec::new();
            let mut kept = Vec::new();
            for mut pulse in pending {
                let (finished, _) = pulse.update(w);
                let gone = finished || !pulse.running;
                done.push(gone);
                if !gone {
                    kept.push(pulse);
                }
            }
            kept.append(&mut w.pulses);
            w.pulses = kept;
            Ok(json!(done))
        }
        "logout" => {
            let listeners = w.logout.get(&p).cloned().unwrap_or_default();
            for (_, l) in listeners {
                sg::logout(w, &p, l)?;
            }
            Ok(Value::Null)
        }
        "elemental" => {
            let id = op["id"].as_i64().unwrap() as i32;
            let location = op.get("at").filter(|v| !v.is_null()).map(loc);
            w.elemental = Some(Elemental {
                id,
                location,
                direction: None,
            });
            sg::configure(w, &id, id).map(|_| Value::Null)
        }
        "place" => {
            let e = w.elemental.as_mut().unwrap();
            e.location = Some(loc(&op["at"]));
            e.direction = op
                .get("direction")
                .and_then(Value::as_str)
                .map(|d| Direction::named(d).unwrap());
            Ok(Value::Null)
        }
        "tick" => {
            let id = w.elemental.as_ref().unwrap().id;
            sg::tick(w, &id, id).map(|_| Value::Null)
        }
        "canTeleport" => {
            let id = w.elemental.as_ref().unwrap().id;
            sg::can_teleport(w, &id, &p).map(|b| json!(b))
        }
        "respawn" => {
            let id = w.elemental.as_ref().unwrap().id;
            Ok(json!(sg::respawn_location(id)))
        }
        other => panic!("{other}"),
    }
}

/// Replays one case: each operation's result (or failure) and trace.
pub fn replay(case: &Value) -> Value {
    let mut w = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
        drawn: 0,
        handlers: HashMap::new(),
        options: HashMap::new(),
        registry: HashMap::new(),
        dialogues: HashMap::new(),
        handling: None,
        pulses: Vec::new(),
        logout: HashMap::new(),
        elemental: None,
    };
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(v) => {
                result.insert("result".into(), v);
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
