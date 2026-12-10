//! Native replay of the guild door corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::guild_doors::{self as doors, Arg, Error, Guild, Key, Node, Result};
use serde_json::{Map, Value, json};

fn tile(value: &Value) -> [i32; 3] {
    let at = value.as_array().unwrap();
    [0, 1, 2].map(|n| at[n].as_i64().unwrap() as i32)
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
}
impl World {
    fn flag(&self, key: &str) -> bool {
        self.state[key] == Value::Bool(true)
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    fn level_of(&self, kind: &str, skill: i32) -> i32 {
        self.state
            .get(kind)
            .and_then(|levels| levels.get(skill.to_string()))
            .map_or(1, |v| v.as_i64().unwrap() as i32)
    }
    fn worn(&self, id: i32) -> bool {
        self.state["worn"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_i64() == Some(i64::from(id)))
    }
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
}

impl doors::Host for World {
    /// The NPC's id and location.
    type Npc = (i32, [i32; 3]);
    fn location(&mut self) -> Result<[i32; 3]> {
        self.emit(json!(["location"]));
        Ok(tile(&self.state["player"]))
    }
    fn dyn_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["dynLevel", skill]));
        Ok(self.level_of("dynamic", skill))
    }
    fn level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["level", skill]));
        Ok(self.level_of("dynamic", skill))
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["staticLevel", skill]));
        Ok(self.level_of("static", skill))
    }
    fn dynamic_levels(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["dynamicLevels"]));
        Ok(self.level_of("dynamic", skill))
    }
    fn contains_at_least_one(&mut self, ids: &[i32]) -> Result<bool> {
        self.emit(json!(["containsAtLeastOneItem", ids]));
        Ok(ids.iter().any(|id| self.worn(*id)))
    }
    fn equipment_contains(&mut self, id: i32) -> Result<bool> {
        self.emit(json!(["containsItem", id]));
        Ok(self.worn(id))
    }
    fn equipment_get(&mut self, slot: i32) -> Result<Option<i32>> {
        self.emit(json!(["equipmentGet", slot]));
        let weapon = self.state["weapon"].as_i64().map(|w| w as i32);
        Ok(weapon.filter(|_| slot == doors::SLOT_WEAPON))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.emit(json!(["itemName", id]));
        Ok(self.state["weaponName"].as_str().unwrap().to_owned())
    }
    fn send_dialogues(&mut self, npc: i32, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogues", npc, null, lines]));
        Ok(())
    }
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogue", lines]));
        Ok(())
    }
    fn npc_create(&mut self, id: i32, location: [i32; 3]) -> Result<Self::Npc> {
        self.emit(json!(["npcCreate", id, location]));
        Ok((id, location))
    }
    fn open_dialogue(&mut self, key: Key, args: &[Arg<Self::Npc>]) -> Result<()> {
        let key = match key {
            Key::Id(id) => json!(id),
            Key::Name(name) => json!(name),
        };
        let args: Vec<Value> = args
            .iter()
            .map(|a| match a {
                Arg::Npc((id, at)) => json!(["npc", id, at]),
                Arg::Scenery(node) => json!(["scenery", node.id]),
                Arg::Int(v) => json!(v),
                Arg::Bool(v) => json!(v),
                Arg::Text(v) => json!(v),
            })
            .collect();
        self.emit(json!(["open", key, args]));
        Ok(())
    }
    fn autowalk(&mut self, door: &Node) -> Result<()> {
        self.emit(json!(["autowalk", door.id]));
        Ok(())
    }
    fn autowalk_with(&mut self, door: &Node, end: [i32; 3]) -> Result<()> {
        self.emit(json!(["autowalkWith", door.id, end]));
        Ok(())
    }
    fn handle_door(&mut self, door: &Node) -> Result<()> {
        self.emit(json!(["handleDoor", door.id]));
        Ok(())
    }
    fn door_destination(&mut self, door: &Node) -> Result<[i32; 3]> {
        self.emit(json!(["doorDestination", door.id]));
        Ok(tile(&self.state["destination"]))
    }
    fn has_action(&mut self, door: &Node, action: &str) -> Result<bool> {
        self.emit(json!(["hasAction", door.id, action]));
        Ok(self.flag("hasAction"))
    }
    fn climb(&mut self, animation: Option<i32>, destination: [i32; 3]) -> Result<()> {
        self.emit(json!(["climb", animation, destination, 0]));
        Ok(())
    }
    fn climb_ladder(&mut self, ladder: &Node, option: &str) -> Result<()> {
        self.emit(json!(["climbLadder", ladder.id, option]));
        Ok(())
    }
    fn music_unlock(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["musicUnlock", id]));
        Ok(())
    }
    fn quest_points(&mut self) -> Result<i32> {
        self.emit(json!(["questPoints"]));
        Ok(self.number("questPoints"))
    }
    fn is_quest_complete(&mut self, quest: &str) -> Result<bool> {
        self.emit(json!(["isComplete", quest]));
        Ok(self.flag("complete"))
    }
    fn has_requirement(&mut self, quest: &str) -> Result<bool> {
        self.emit(json!(["hasRequirement", quest, true]));
        Ok(self.flag("requirement"))
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn archery_targets(&mut self) -> Result<i32> {
        self.emit(json!(["archeryTargets"]));
        Ok(self.number("archeryTargets"))
    }
    fn run_archery_pulse(&mut self, _: &Node) -> Result<()> {
        self.emit(json!(["pulseRun", "ArcheryCompetitionPulse"]));
        Ok(())
    }
    fn set_ladder_attribute(&mut self, ladder: &Node) -> Result<()> {
        self.emit(json!(["setAttribute", "ladder", ladder.id]));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["openInterface", id]));
        Ok(())
    }
}

fn node(op: &Value) -> Node {
    Node {
        id: op["node"].as_i64().unwrap() as i32,
        location: tile(&op["at"]),
    }
}

fn guild(op: &Value) -> Guild {
    Guild::of_class(op["class"].as_str().unwrap()).unwrap()
}

fn step(world: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "register" => {
            let class = op["class"].as_str().unwrap();
            if class == doors::CHAMPIONS_CLASS {
                return Ok(json!([[doors::CHAMPIONS_DOOR, "SCENERY", ["open"]]]));
            }
            Ok(guild(op)
                .keys()
                .iter()
                .map(|(id, key)| json!([id, key]))
                .collect())
        }
        "set" => {
            for (key, value) in op["state"].as_object().unwrap() {
                world.state.insert(key.clone(), value.clone());
            }
            Ok(Value::Null)
        }
        "handle" => doors::handle(world, guild(op), &node(op), op["option"].as_str().unwrap())
            .map(|b| json!(b)),
        "listener" => doors::champions(world, &node(op)).map(|b| json!(b)),
        "destination" => Ok(
            doors::destination(world, guild(op), &node(op))?.map_or(Value::Null, |at| json!(at))
        ),
        other => panic!("unknown operation {other}"),
    }
}

/// Replays one case and returns its results in the corpus's form.
pub fn replay(case: &Value) -> Value {
    let mut world = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut result = Map::new();
        match step(&mut world, op) {
            Ok(value) => result.insert("result".into(), value),
            Err(Error::Null) => result.insert("throws".into(), json!("Null")),
            Err(Error::Cast) => result.insert("throws".into(), json!("Cast")),
            Err(other) => panic!("binding failure: {other:?}"),
        };
        result.insert("trace".into(), Value::Array(world.trace.clone()));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
