//! Native replay of the ingredients corpus (SoftclayPlugin,
//! FieldPickingPlugin, MillingListener).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::ingredients::{
    self as ing, ClayEvent, ClayPulse, Error, Mill, PickPulse, Result,
};
use serde_json::{Map, Value, json};

/// The corpus's declared names (oracle/ingredients/cases.py); the first
/// case compares them with the oracle's.
const NAMES: [(i32, &str); 37] = [
    (0, "Dwarf remains"),
    (1942, "Potato"),
    (5318, "Potato seed"),
    (1947, "Grain"),
    (1965, "Cabbage"),
    (1967, "Cabbage"),
    (4241, "Nettles"),
    (2114, "Pineapple"),
    (1963, "Banana"),
    (1779, "Flax"),
    (1957, "Onion"),
    (2970, "Mort myre fungus"),
    (2972, "Mort myre stem"),
    (2974, "Mort myre pear"),
    (4075, "Glowing fungus"),
    (4620, "Black mushroom"),
    (7516, "Kelp"),
    (7572, "Red banana"),
    (7573, "Tchiki monkey nuts"),
    (8938, "Red flowers"),
    (8936, "Blue flowers"),
    (3261, "Goutweed"),
    (199, "Grimy guam"),
    (201, "Grimy marrentill"),
    (203, "Grimy tarromin"),
    (205, "Grimy harralander"),
    (12574, "Fever grass"),
    (12572, "Lavender"),
    (12576, "Tansymum"),
    (12588, "Primweed"),
    (12590, "Stinkbloom"),
    (4086, "Trollweiss"),
    (10968, "Hollow log"),
    (5986, "Sweetcorn"),
    (1059, "Leather gloves"),
    (776, "Goldsmith gauntlets"),
    (2902, "Grey gloves"),
];

/// A scenery node of the case: its id, activity and charge.
#[derive(Debug)]
struct Node {
    id: i32,
    active: bool,
    charge: i32,
}

enum Kept {
    Clay(ClayPulse),
    Pick(PickPulse<usize>),
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    attributes: Map<String, Value>,
    nodes: Vec<Node>,
    /// The case's scenery (an index into `nodes`).
    scenery: Option<usize>,
    handler: Option<ClayEvent>,
    pulse: Option<Kept>,
}
impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn flag(&self, key: &str) -> bool {
        self.state.get(key) == Some(&Value::Bool(true))
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    fn held(&self, id: i32) -> i64 {
        self.state["held"]
            .get(id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0)
    }
    fn set_held(&mut self, id: i32, amount: i64) {
        let held = self.state["held"].as_object_mut().unwrap();
        held.insert(id.to_string(), json!(amount));
    }
    fn scenery(&mut self, id: i32) -> usize {
        match self.scenery {
            Some(n) if self.nodes[n].id == id => n,
            _ => {
                let active = self.state.get("active").is_none_or(|v| v == &json!(true));
                let charge = self
                    .state
                    .get("charge")
                    .and_then(Value::as_i64)
                    .unwrap_or(1000) as i32;
                self.nodes.push(Node { id, active, charge });
                self.scenery = Some(self.nodes.len() - 1);
                self.nodes.len() - 1
            }
        }
    }
}

impl ing::Host for World {
    type Scenery = usize;

    fn amount(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["getAmount", id]));
        Ok(self.held(id) as i32)
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", id, amount]));
        Ok(self.held(id) >= i64::from(amount))
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let held = self.held(id);
        let removed = held >= i64::from(amount);
        if removed {
            self.set_held(id, held - i64::from(amount));
        }
        self.emit(json!(["remove", id, amount, removed]));
        Ok(removed)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<bool> {
        let added = !self.flag("refuseAdd");
        if added {
            let held = self.held(id);
            self.set_held(id, held + i64::from(amount));
        }
        self.emit(json!(["add", id, amount, added]));
        Ok(added)
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["hasSpaceFor", id, amount]));
        Ok(!self.flag("noSpace"))
    }
    fn free_slot(&mut self) -> Result<i32> {
        self.emit(json!(["freeSlot"]));
        Ok(self.number("freeSlot"))
    }
    fn equipment_get(&mut self, slot: i32) -> Result<Option<i32>> {
        self.emit(json!(["equipmentGet", slot]));
        Ok(self
            .state
            .get("hands")
            .and_then(Value::as_i64)
            .map(|v| v as i32))
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        Ok(NAMES
            .iter()
            .find(|(n, _)| *n == id)
            .map(|(_, name)| (*name).to_owned()))
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn audio(&mut self, id: i32, delay: i32, loops: i32) -> Result<()> {
        self.emit(json!(["audio", id, delay, loops]));
        Ok(())
    }
    fn varp(&mut self, index: i32, value: i32, save: bool) -> Result<()> {
        self.emit(json!(["varp", index, value, save]));
        Ok(())
    }
    fn attribute(&mut self, key: &str, default: i32) -> Result<i32> {
        let value = self.attributes.get(key).cloned();
        self.emit(json!(["getAttribute", key, value]));
        Ok(value.and_then(|v| v.as_i64()).map_or(default, |v| v as i32))
    }
    fn set_attribute(&mut self, key: &str, value: i32) -> Result<()> {
        self.emit(json!(["setAttribute", key, value]));
        self.attributes
            .insert(key.replace("/save:", ""), json!(value));
        Ok(())
    }
    fn has_completed_task(&mut self, diary: i32, level: i32, index: i32) -> Result<bool> {
        self.emit(json!(["hasCompletedTask", diary, level, index]));
        Ok(self.flag("diaryDone"))
    }
    fn finish_task(&mut self, diary: i32, level: i32, index: i32) -> Result<()> {
        assert_eq!(diary, ing::LUMBRIDGE);
        self.emit(json!([
            "finishTask",
            true,
            diary,
            "LUMBRIDGE",
            level,
            index
        ]));
        Ok(())
    }
    fn region_id(&mut self) -> Result<i32> {
        self.emit(json!(["regionId"]));
        Ok(self.number("region"))
    }
    fn open_clay_dialogue(&mut self, event: ClayEvent) -> Result<()> {
        self.emit(json!([
            "open",
            ing::SOFTCLAY_DIALOGUE_CLASS,
            true,
            "ONE_OPTION",
            [ing::SOFT_CLAY]
        ]));
        self.handler = Some(event);
        Ok(())
    }
    fn run_clay_pulse(&mut self, pulse: ClayPulse) -> Result<()> {
        self.emit(json!(["run", ing::SOFTCLAY_PULSE_CLASS, ClayPulse::DELAY]));
        self.pulse = Some(Kept::Clay(pulse));
        Ok(())
    }
    fn ticks(&mut self) -> Result<i32> {
        self.emit(json!(["ticks"]));
        Ok(self.number("ticks"))
    }
    fn scenery_id(&mut self, node: &usize) -> i32 {
        self.nodes[*node].id
    }
    fn is_active(&mut self, node: &usize) -> Result<bool> {
        let id = self.nodes[*node].id;
        self.emit(json!(["isActive", id]));
        Ok(self.nodes[*node].active)
    }
    fn set_active(&mut self, node: &usize, active: bool) -> Result<()> {
        let id = self.nodes[*node].id;
        self.emit(json!(["setActive", id, active]));
        self.nodes[*node].active = active;
        Ok(())
    }
    fn charge(&mut self, node: &usize) -> Result<i32> {
        let id = self.nodes[*node].id;
        self.emit(json!(["getCharge", id]));
        Ok(self.nodes[*node].charge)
    }
    fn set_charge(&mut self, node: &usize, charge: i32) -> Result<()> {
        let id = self.nodes[*node].id;
        self.emit(json!(["setCharge", id, charge]));
        self.nodes[*node].charge = charge;
        Ok(())
    }
    fn transform(&mut self, node: &usize, id: i32) -> Result<usize> {
        let from = self.nodes[*node].id;
        self.emit(json!(["transform", from, id]));
        self.nodes.push(Node {
            id,
            active: true,
            charge: 1000,
        });
        Ok(self.nodes.len() - 1)
    }
    fn replace(&mut self, remove: &usize, construct: &usize, ticks: Option<i32>) -> Result<()> {
        let (a, b) = (self.nodes[*remove].id, self.nodes[*construct].id);
        self.emit(json!(["replace", a, b, ticks]));
        Ok(())
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", ticks]));
        Ok(())
    }
    fn player_animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["playerAnimate", id, 0, "MID"]));
        Ok(())
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["animate", id, 0, "MID"]));
        Ok(())
    }
    fn resource_produced(&mut self, id: i32, amount: i32, node: &usize) -> Result<()> {
        let source = self.nodes[*node].id;
        self.emit(json!(["resourceProduced", id, amount, source, -1]));
        Ok(())
    }
    fn poison_hit(&mut self, hit: i32) -> Result<()> {
        self.emit(json!(["manualHit", true, hit, "POISON"]));
        Ok(())
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.emit(json!(["random", bound]));
        let draws = self.state.get_mut("draws").and_then(Value::as_array_mut);
        Ok(match draws {
            Some(d) if !d.is_empty() => d.remove(0).as_i64().unwrap() as i32,
            _ => 0,
        })
    }
    fn submit_pick(&mut self, pulse: PickPulse<usize>) -> Result<()> {
        self.emit(json!([
            "submit",
            ing::PICKING_PULSE_CLASS,
            PickPulse::<usize>::DELAY,
            true
        ]));
        self.pulse = Some(Kept::Pick(pulse));
        Ok(())
    }
}

fn registrations() -> Value {
    let mut all = vec![json!(["allowed", ing::SOFTCLAY_CLASS, [ing::CLAY]])];
    for (water, _) in ing::WATERS {
        all.push(json!(["addHandler", ing::SOFTCLAY_CLASS, water, 0]));
    }
    for (id, key) in ing::picking_options() {
        all.push(json!(["option", id, key, ing::PICKING_CLASS]));
    }
    all.push(json!(["destination", true]));
    for (mill, ids, options, persistent, distance) in ing::MILL_INTERACTIONS {
        all.push(json!([
            "interaction",
            "SCENERY",
            ids,
            options,
            persistent,
            distance,
            mill.class()
        ]));
    }
    for (mill, used, with) in ing::MILL_USES {
        all.push(json!(["useWith", "SCENERY", used, with, mill.class()]));
    }
    Value::Array(all)
}

fn int(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    Ok(match op["op"].as_str().unwrap() {
        "registrations" => registrations(),
        "names" => json!(
            NAMES
                .iter()
                .map(|(id, n)| json!([id, n]))
                .collect::<Vec<_>>()
        ),
        "set" => {
            for (k, v) in op["state"].as_object().unwrap() {
                w.state.insert(k.clone(), v.clone());
            }
            Value::Null
        }
        "clay" => {
            let item = |key| op[key].as_i64().map(|v| v as i32);
            let event = ClayEvent {
                used: item("used"),
                with: item("with"),
            };
            json!(ing::softclay_handle(w, event)?)
        }
        "create" => match w.handler {
            None => json!("no handler"),
            Some(event) => {
                ing::softclay_dialogue_create(w, event, int(op, "amount"))?;
                Value::Null
            }
        },
        "getAll" => match w.handler {
            None => json!("no handler"),
            Some(_) => json!(ing::softclay_dialogue_get_all(w)?),
        },
        "pulse" => match w.pulse.take() {
            None => json!("no pulse"),
            Some(Kept::Clay(mut pulse)) => {
                let done = pulse.pulse(w);
                w.pulse = Some(Kept::Clay(pulse));
                json!(done?)
            }
            Some(Kept::Pick(pulse)) => {
                let done = pulse.pulse(w);
                w.pulse = Some(Kept::Pick(pulse));
                json!(done?)
            }
        },
        "pick" => {
            let node = w.scenery(int(op, "id"));
            json!(ing::pick(w, &node)?)
        }
        "interact" => {
            w.scenery(int(op, "id"));
            let mill = [Mill::Controls, Mill::Bin][int(op, "which") as usize];
            json!(ing::mill(w, mill, None)?)
        }
        "use" => {
            w.scenery(int(op, "id"));
            let mill = [Mill::Hopper, Mill::PotOnBin][int(op, "which") as usize];
            json!(ing::mill(w, mill, Some(int(op, "used")))?)
        }
        other => panic!("{other}"),
    })
}

pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let attributes = state["attributes"].as_object().unwrap().clone();
    let mut w = World {
        state,
        trace: Vec::new(),
        attributes,
        nodes: Vec::new(),
        scenery: None,
        handler: None,
        pulse: None,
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
            Err(Error::Binding(e)) => panic!("binding: {e}"),
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
