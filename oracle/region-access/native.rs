//! Native replay of the region access corpus (TaverlyDungeonPlugin,
//! ArmourSuitNPC, GnomeStrongholdPlugin, GnomeStrongholdLadderListener).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's. The harness
//! keeps what the original's statics and core keep: the NPCs in creation
//! order (ArmourSuitNPC's registered prototype is one), the AbstractNPC
//! mapping, the submitted pulses and TaverlyDungeonPlugin's `ARMOUR_SUITS`.
use rs09_server::world::region_access::{
    self as ra, Class, Error, Host, LadderClimb, LadderHost, Node, Result, Suits,
};
use serde_json::{Map, Value, json};

struct Npc {
    at: [i32; 3],
    suit: bool,
    active: bool,
}

/// A pulse submitted to the world pulser.
enum Submitted {
    Suit(usize),
    Charge(Node),
    Ladder(LadderClimb),
}

struct World {
    interaction_locked: bool,
    movement_locked: bool,
    levels: Map<String, Value>,
    /// Each clicked scenery's charge (1000 until set), by id, tile and rotation.
    charges: std::collections::HashMap<(i32, [i32; 3], i32), i32>,
    objects: Map<String, Value>,
    attributes: Map<String, Value>,
    player: [i32; 3],
    attacking: Vec<bool>,
    in_combat: Vec<bool>,
    suit_registered: bool,
    npcs: Vec<Npc>,
    pulses: Vec<Submitted>,
    suits: Suits<usize>,
    trace: Vec<Value>,
}

fn key([x, y, z]: [i32; 3]) -> String {
    format!("{x},{y},{z}")
}

fn flag(list: &[bool], index: usize) -> bool {
    list.get(index).copied().unwrap_or(false)
}

impl Host for World {
    type Npc = usize;
    fn player_location(&mut self) -> Result<[i32; 3]> {
        Ok(self.player)
    }
    fn attribute_bool(&mut self, key: &str) -> Result<bool> {
        self.trace.push(json!(["getAttribute", key]));
        Ok(self
            .attributes
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(false))
    }
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()> {
        self.trace.push(json!(["setAttribute", key, value]));
        self.attributes.insert(key.into(), json!(value));
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.trace.push(json!(["removeAttribute", key]));
        self.attributes.remove(key);
        Ok(())
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.trace.push(json!(["message", text]));
        Ok(())
    }
    fn autowalk(&mut self, door: &Node) -> Result<()> {
        self.trace.push(json!(["autowalk", door.id, door.location]));
        Ok(())
    }
    fn npc_active(&mut self, npc: &usize) -> Result<bool> {
        self.trace.push(json!(["isActive", npc]));
        Ok(self.npcs[*npc].active)
    }
    fn npc_create(&mut self, id: i32, at: [i32; 3]) -> Result<usize> {
        let index = self.npcs.len();
        let suit = self.suit_registered && id == ra::SUIT;
        if suit {
            // AbstractNPC(id, location): super.setWalks(true).
            self.trace.push(json!(["setWalks", index, true]));
        }
        self.npcs.push(Npc {
            at,
            suit,
            active: true,
        });
        let class = if suit { "ArmourSuitNPC" } else { "NPC" };
        self.trace.push(json!(["create", id, at, index, class]));
        Ok(index)
    }
    fn npc_init(&mut self, npc: &usize) -> Result<()> {
        if self.npcs[*npc].suit {
            ra::suit_init(self, npc)
        } else {
            self.npc_init_base(npc)
        }
    }
    fn npc_init_base(&mut self, npc: &usize) -> Result<()> {
        self.trace.push(json!(["init", npc]));
        Ok(())
    }
    fn npc_set_respawn(&mut self, npc: &usize, value: bool) -> Result<()> {
        self.trace.push(json!(["setRespawn", npc, value]));
        Ok(())
    }
    fn submit_suit_pulse(&mut self, npc: &usize) -> Result<()> {
        self.pulses.push(Submitted::Suit(*npc));
        self.trace
            .push(json!(["submit", ra::SUIT_PULSE_DELAY, npc]));
        Ok(())
    }
    fn npc_attack_player(&mut self, npc: &usize) -> Result<()> {
        self.trace.push(json!(["attack", npc]));
        Ok(())
    }
    fn npc_attacking(&mut self, npc: &usize) -> Result<bool> {
        self.trace.push(json!(["isAttacking", npc]));
        Ok(flag(&self.attacking, *npc))
    }
    fn npc_in_combat(&mut self, npc: &usize) -> Result<bool> {
        self.trace.push(json!(["inCombat", npc]));
        Ok(flag(&self.in_combat, *npc))
    }
    fn npc_clear_base(&mut self, npc: &usize) -> Result<()> {
        self.trace.push(json!(["clear", npc]));
        self.npcs[*npc].active = false;
        Ok(())
    }
    fn npc_spawn_location(&mut self, npc: &usize) -> Result<[i32; 3]> {
        Ok(self.npcs[*npc].at)
    }
    fn object_at(&mut self, at: [i32; 3]) -> Result<Option<i32>> {
        self.trace.push(json!(["getObject", at]));
        Ok(self
            .objects
            .get(&key(at))
            .map(|v| v.as_i64().unwrap() as i32))
    }
    fn remove_object(&mut self, at: [i32; 3]) -> Result<()> {
        let id = self.objects.remove(&key(at)).ok_or(Error::Null)?;
        self.trace.push(json!(["remove", id, at]));
        Ok(())
    }
    fn add_object(&mut self, id: i32, at: [i32; 3], rotation: i32) -> Result<()> {
        self.trace.push(json!(["add", id, at, 10, rotation]));
        self.objects.insert(key(at), json!(id));
        Ok(())
    }
    fn charge(&mut self, node: &Node) -> Result<i32> {
        self.trace.push(json!(["getCharge", node.id]));
        Ok(*self
            .charges
            .get(&(node.id, node.location, node.rotation))
            .unwrap_or(&1000))
    }
    fn set_charge(&mut self, node: &Node, charge: i32) -> Result<()> {
        self.trace.push(json!(["setCharge", node.id, charge]));
        self.charges
            .insert((node.id, node.location, node.rotation), charge);
        Ok(())
    }
    fn submit_charge_pulse(&mut self, node: &Node, _: &'static str) -> Result<()> {
        self.pulses.push(Submitted::Charge(*node));
        self.trace.push(json!(["submit", 4, -1]));
        Ok(())
    }
    fn replace_for(&mut self, node: &Node, id: i32, ticks: i32) -> Result<()> {
        self.trace
            .push(json!(["replaceFor", node.id, node.location, id, ticks]));
        Ok(())
    }
    fn add_for(&mut self, id: i32, at: [i32; 3], ticks: i32) -> Result<()> {
        self.trace.push(json!(["addFor", id, at, 10, 0, ticks]));
        Ok(())
    }
    fn find_walk(&mut self, end: [i32; 3]) -> Result<()> {
        self.trace.push(json!(["find", end]));
        self.trace.push(json!(["walk"]));
        Ok(())
    }
    fn agility_walk(
        &mut self,
        course_index: i32,
        start: [i32; 3],
        end: [i32; 3],
        animation: i32,
        experience: f64,
    ) -> Result<()> {
        self.trace.push(json!([
            "agilityWalk",
            course_index,
            start,
            end,
            animation,
            experience,
            null
        ]));
        Ok(())
    }
    fn has_level(&mut self, skill: i32, level: i32) -> Result<bool> {
        self.trace.push(json!(["hasLevel", skill, level]));
        let have = self
            .levels
            .get(&skill.to_string())
            .map_or(1, |v| v.as_i64().unwrap() as i32);
        Ok(have >= level)
    }
    fn force_move_south(
        &mut self,
        start: [i32; 3],
        end: [i32; 3],
        animation: i32,
        path_speed: i32,
    ) -> Result<()> {
        // ForceMovement.WALKING_SPEED is 10.
        self.trace.push(json!([
            "forceMove",
            start,
            end,
            animation,
            animation,
            "SOUTH",
            10,
            path_speed
        ]));
        self.trace.push(json!(["endAnimation", -1]));
        Ok(())
    }
}

impl LadderHost for World {
    fn interaction_locked(&mut self) -> Result<bool> {
        self.trace.push(json!(["isInteractionLocked"]));
        Ok(self.interaction_locked)
    }
    fn movement_locked(&mut self) -> Result<bool> {
        self.trace.push(json!(["isMovementLocked"]));
        Ok(self.movement_locked)
    }
    fn run_movement_pulse(
        &mut self,
        node: &Node,
        approach: [i32; 3],
        climb: LadderClimb,
    ) -> Result<()> {
        self.trace
            .push(json!(["movementPulse", node.id, null, approach]));
        self.pulses.push(Submitted::Ladder(climb));
        self.trace.push(json!(["run"]));
        Ok(())
    }
    fn face_location(&mut self, at: [i32; 3]) -> Result<()> {
        self.trace.push(json!(["faceLocation", at]));
        Ok(())
    }
    fn climb(&mut self, animation: i32, destination: [i32; 3]) -> Result<()> {
        self.trace
            .push(json!(["climb", animation, destination, []]));
        Ok(())
    }
}

fn tile(v: &Value) -> [i32; 3] {
    let at = v.as_array().unwrap();
    [0, 1, 2].map(|i| at[i].as_i64().unwrap() as i32)
}

fn bools(v: &Value) -> Vec<bool> {
    v.as_array().map_or(Vec::new(), |a| {
        a.iter().map(|b| b.as_bool().unwrap()).collect()
    })
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let index = || op["index"].as_u64().unwrap() as usize;
    match op["op"].as_str().unwrap() {
        "register" => {
            let name = op["class"].as_str().unwrap();
            if name == ra::SUIT_CLASS {
                // ClassScanner's prototype (AbstractNPC(453, null)), then
                // newInstance: the mapping of getIds().
                w.trace.push(json!(["setWalks", w.npcs.len(), true]));
                w.npcs.push(Npc {
                    at: [0, 0, 0],
                    suit: true,
                    active: true,
                });
                w.suit_registered = true;
                return Ok(json!([["npc", ra::SUIT]]));
            }
            if name == ra::LADDER_CLASS {
                // PluginInteractionManager.register(this, OBJECT).
                w.trace
                    .push(json!(["registerInteraction", "OBJECT", ra::LADDERS]));
                return Ok(json!([]));
            }
            let class = Class::of_class(name).unwrap();
            Ok(Value::Array(
                class
                    .keys()
                    .iter()
                    .map(|(id, key)| json!([id, key]))
                    .collect(),
            ))
        }
        "handle" => {
            if !op["player"].is_null() {
                w.player = tile(&op["player"]);
            }
            let class = Class::of_class(op["class"].as_str().unwrap()).unwrap();
            let node = Node {
                id: op["node"].as_i64().unwrap() as i32,
                location: tile(&op["at"]),
                rotation: op["rotation"].as_i64().unwrap_or(0) as i32,
            };
            let mut suits = std::mem::take(&mut w.suits);
            let handled = ra::handle(w, class, &mut suits, &node);
            w.suits = suits;
            handled.map(Value::from)
        }
        "pulse" => match w.pulses[index()] {
            Submitted::Suit(npc) => ra::suit_pulse(w, &npc).map(Value::from),
            Submitted::Charge(node) => ra::charge_pulse(w, &node).map(Value::from),
            Submitted::Ladder(climb) => ra::ladder_pulse(w, &climb).map(Value::from),
        },
        "interact" => {
            w.player = tile(&op["player"]);
            let node = Node {
                id: op["node"].as_i64().unwrap() as i32,
                location: tile(&op["at"]),
                rotation: 0,
            };
            ra::ladder_handle(w, &node).map(Value::from)
        }
        "destination" => {
            let class = Class::of_class(op["class"].as_str().unwrap()).unwrap();
            let node = Node {
                id: op["node"].as_i64().unwrap() as i32,
                location: tile(&op["at"]),
                rotation: op["rotation"].as_i64().unwrap_or(0) as i32,
            };
            Ok(ra::destination(class, &node, Some(tile(&op["player"])))
                .map_or(Value::Null, |at| json!(at)))
        }
        "clear" => {
            // npc.clear(): ArmourSuitNPC's override, else NPC.clear.
            let npc = index();
            if w.npcs[npc].suit {
                ra::suit_clear(w, &npc)?;
            } else {
                w.npc_clear_base(&npc)?;
            }
            Ok(Value::Null)
        }
        "deactivate" => {
            let npc = index();
            w.npcs[npc].active = false;
            Ok(Value::Null)
        }
        other => panic!("unknown op {other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let state = &case["state"];
    let mut w = World {
        interaction_locked: state["interactionLocked"].as_bool().unwrap_or(false),
        movement_locked: state["movementLocked"].as_bool().unwrap_or(false),
        levels: state["levels"].as_object().unwrap().clone(),
        charges: Default::default(),
        objects: state["objects"].as_object().unwrap().clone(),
        attributes: state["attributes"].as_object().unwrap().clone(),
        player: tile(&state["player"]),
        attacking: bools(&state["attacking"]),
        in_combat: bools(&state["inCombat"]),
        suit_registered: false,
        npcs: Vec::new(),
        pulses: Vec::new(),
        suits: Suits::default(),
        trace: Vec::new(),
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(value) => {
                result.insert("result".into(), value);
            }
            Err(Error::Null) => {
                result.insert("throws".into(), json!("Null"));
            }
            Err(e) => panic!("{e:?}"),
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
