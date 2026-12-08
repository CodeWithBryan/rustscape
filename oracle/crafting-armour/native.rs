//! Native replay of the crafting armour corpus (studded armour, snakeskin
//! and the needle on leather).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::crafting_armour::{
    self as armour, ArmourPulse, CRAFTING, Error, Host, Kind, LEATHER, LEATHER_ID, NEEDLE, Result,
    SKINS, SNAKESKIN, SNAKESKIN_CLASS, SNAKESKIN_DIALOGUE_CLASS, STITCH_CLASS, STUDDED,
    STUDDED_CLASS, STUDDED_DIALOGUE_CLASS, STUDS, Studded, THREAD, YAK_BODY, YAK_CLASS,
    YAK_DIALOGUE_CLASS, YAK_LEGS,
};
use rs09_server::world::crafting_tanning::{self as tanning, PRODUCTS, Product};
use serde_json::{Map, Value, json};

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

/// The corpus's declared names (oracle/crafting-armour/cases.py); the
/// first case of the corpus compares them with the oracle's.
const NAMES: [(i32, &str); 14] = [
    (1095, "Leather chaps"),
    (1129, "Leather body"),
    (1097, "Studded chaps"),
    (1133, "Studded body"),
    (2370, "Steel studs"),
    (6289, "Snakeskin"),
    (1733, "Needle"),
    (1734, "Thread"),
    (1741, "Leather"),
    (6328, "Snakeskin boots"),
    (6330, "Snakeskin v'brace"),
    (6326, "Snakeskin bandana"),
    (6324, "Snakeskin chaps"),
    (6322, "Snakeskin body"),
];

/// The yak and tanning cases' declared names (oracle/crafting-armour/cases.py
/// `NAMES2`).
const NAMES2: [(i32, &str); 15] = [
    (10820, "Cured yak-hide"),
    (10822, "Yak-hide armour"),
    (10824, "Yak-hide armour"),
    (1739, "Cowhide"),
    (6287, "Snake hide"),
    (7801, "Snake hide"),
    (1753, "Green dragonhide"),
    (1751, "Blue dragonhide"),
    (1749, "Red dragonhide"),
    (1747, "Black dragonhide"),
    (1743, "Hard leather"),
    (1745, "Green d-leather"),
    (2505, "Blue dragon leather"),
    (2507, "Red dragon leather"),
    (2509, "Black dragon leather"),
];

/// The SkillDialogueHandler the last open kept.
#[derive(Clone, Copy)]
enum Dialogue {
    Studs(&'static Studded, i32),
    Skin(Option<i32>),
    Yak(Option<i32>),
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    /// The attribute store's thread charges.
    charges: Option<i32>,
    handler: Option<Dialogue>,
    pulse: Option<ArmourPulse>,
    /// The kept input dialogue: its product.
    input: Option<Option<&'static Product>>,
}
impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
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
    fn take(&mut self, id: i32, amount: i32) -> bool {
        let held = self.held(id);
        if held < i64::from(amount) {
            return false;
        }
        self.set_held(id, held - i64::from(amount));
        true
    }
    /// The case's own name or null for the id, else the declared table.
    fn declared(&self, id: i32) -> Option<String> {
        if let Some(renamed) = self.state["renamed"].get(id.to_string()) {
            return renamed.as_str().map(str::to_string);
        }
        NAMES
            .iter()
            .chain(NAMES2.iter())
            .find(|(other, _)| *other == id)
            .map(|(_, name)| name.to_string())
    }
}

impl Host for World {
    fn open_studded_dialogue(&mut self, armour: &'static Studded, base: i32) -> Result<()> {
        self.emit(json!([
            "open",
            STUDDED_DIALOGUE_CLASS,
            true,
            "ONE_OPTION",
            [armour.studded]
        ]));
        self.handler = Some(Dialogue::Studs(armour, base));
        Ok(())
    }
    fn open_skin_dialogue(&mut self, used: Option<i32>) -> Result<()> {
        let products: Vec<i32> = SKINS.iter().map(|s| s.product).collect();
        self.emit(json!([
            "open",
            SNAKESKIN_DIALOGUE_CLASS,
            true,
            "FIVE_OPTION",
            products
        ]));
        self.handler = Some(Dialogue::Skin(used));
        Ok(())
    }
    fn open_yak_dialogue(&mut self, used: Option<i32>) -> Result<()> {
        self.emit(json!([
            "open",
            YAK_DIALOGUE_CLASS,
            true,
            "TWO_OPTION",
            [YAK_LEGS, YAK_BODY]
        ]));
        self.handler = Some(Dialogue::Yak(used));
        Ok(())
    }
    fn amount_of(&mut self, id: Option<i32>) -> Result<i32> {
        match id {
            Some(id) => self.amount(id),
            None => {
                // Container.getAmount(null): 0.
                self.emit(json!(["getAmount", null]));
                Ok(0)
            }
        }
    }
    fn player_message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["playerMessage", message]));
        Ok(())
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", id, amount]));
        Ok(self.held(id) >= i64::from(amount))
    }
    fn amount(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["getAmount", id]));
        Ok(self.held(id) as i32)
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let removed = self.take(id, amount);
        self.emit(json!(["remove", id, amount, removed]));
        Ok(removed)
    }
    fn remove_both(&mut self, first: i32, second: i32) -> Result<bool> {
        let mut all = true;
        for id in [first, second] {
            let removed = self.take(id, 1);
            self.emit(json!(["removeEach", id, 1, removed]));
            all &= removed;
        }
        Ok(all)
    }
    fn add(&mut self, id: i32) -> Result<()> {
        let held = self.held(id);
        self.set_held(id, held + 1);
        self.emit(json!(["add", id, 1]));
        Ok(())
    }
    fn remove_item(&mut self, id: i32) -> Result<bool> {
        let removed = self.take(id, 1);
        self.emit(json!(["removeItem", id, 1, "INVENTORY", removed]));
        Ok(removed)
    }
    fn level(&mut self) -> Result<i32> {
        self.emit(json!(["level", CRAFTING]));
        Ok(self.state["level"].as_i64().unwrap() as i32)
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        // Item.getName(): not recorded.
        Ok(self.declared(id))
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["message", message]));
        Ok(())
    }
    fn api_send_message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["sendMessage", message]));
        Ok(())
    }
    fn send_dialogue(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["dialogue", [message]]));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["open", id]));
        Ok(())
    }
    fn close_interface(&mut self) -> Result<()> {
        self.emit(json!(["close"]));
        Ok(())
    }
    fn put_leather_id(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["putAttribute", LEATHER_ID, id]));
        Ok(())
    }
    fn thread_charges(&mut self) -> Result<i32> {
        self.emit(json!([
            "getAttribute",
            "threadCharges",
            self.charges.is_none()
        ]));
        Ok(self.charges.unwrap_or(5))
    }
    fn set_thread_charges(&mut self, charges: i32) -> Result<()> {
        self.emit(json!(["setAttribute", "/save:threadCharges", charges]));
        self.charges = Some(charges);
        Ok(())
    }
    fn add_experience(&mut self, xp: f64) -> Result<()> {
        self.emit(json!(["xp", CRAFTING, bits(xp), true]));
        Ok(())
    }
    fn run_pulse(&mut self, mut pulse: ArmourPulse) -> Result<()> {
        // The pulse as constructed, then its start(), as the manager calls
        // it; the pulse is kept whether or not it is running.
        let (kind, of) = match pulse.kind {
            Kind::Studs(armour) => ("studs", armour.name.to_string()),
            Kind::Skin(skin) => ("skin", skin.name.to_string()),
            Kind::Yak(index) => ("yak", index.to_string()),
        };
        self.emit(json!([
            "run",
            kind,
            of,
            pulse.amount,
            pulse.ticks,
            pulse.node,
            1,
            pulse.running
        ]));
        pulse.start(self)?;
        self.emit(json!(["started", pulse.running]));
        self.pulse = Some(pulse);
        Ok(())
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["playerAnimate", id, 0, "MID"]));
        Ok(())
    }
    fn reset_animation(&mut self) -> Result<()> {
        self.emit(json!(["playerAnimate", -1, 0, "HIGH"]));
        Ok(())
    }
}

impl tanning::Host for World {
    fn open_interface(&mut self, id: i32) -> Result<()> {
        Host::open_interface(self, id)
    }
    fn close_interface(&mut self) -> Result<()> {
        Host::close_interface(self)
    }
    fn amount(&mut self, id: i32) -> Result<i32> {
        Host::amount(self, id)
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        Host::contains(self, id, amount)
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        Host::remove(self, id, amount)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<()> {
        let held = self.held(id);
        self.set_held(id, held + i64::from(amount));
        self.emit(json!(["add", id, amount]));
        Ok(())
    }
    fn definition_name(&mut self, id: i32) -> Result<Option<String>> {
        self.emit(json!(["name", id]));
        Ok(self.declared(id))
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        Host::send_message(self, message)
    }
    fn finish_task(&mut self, diary: &str, level: i32, task: i32) -> Result<()> {
        self.emit(json!(["finishTask", true, diary, level, task]));
        Ok(())
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["amountInInventory", id]));
        Ok(self.held(id) as i32)
    }
    fn send_input_dialogue(
        &mut self,
        prompt: &str,
        product: Option<&'static Product>,
    ) -> Result<()> {
        self.emit(json!(["inputDialogue", true, prompt]));
        self.input = Some(product);
        Ok(())
    }
}

fn tan_tables() -> Value {
    let mut rows: Vec<Value> = PRODUCTS
        .iter()
        .map(|p| json!([p.name, p.button, p.item, p.product]))
        .collect();
    rows.push(json!(
        (-1..11)
            .map(|id| tanning::for_id(id).map(|p| p.name))
            .collect::<Vec<_>>()
    ));
    rows.push(json!(
        [1739, 6287, 7801, 1753, 1751, 1749, 1747, 6289, 0]
            .iter()
            .map(|id| tanning::for_item_id(*id).map(|p| p.name))
            .collect::<Vec<_>>()
    ));
    Value::Array(rows)
}

fn registrations() -> Value {
    let mut rows = vec![
        json!(["allowed", STUDDED_CLASS, [STUDS]]),
        json!(["allowed", SNAKESKIN_CLASS, [NEEDLE]]),
        json!(["allowed", STITCH_CLASS, [LEATHER]]),
    ];
    rows.extend(
        STUDDED
            .iter()
            .map(|s| json!(["addHandler", STUDDED_CLASS, s.item, 0])),
    );
    rows.push(json!(["addHandler", SNAKESKIN_CLASS, SNAKESKIN, 0]));
    rows.push(json!(["addHandler", STITCH_CLASS, NEEDLE, 0]));
    Value::Array(rows)
}

fn tables() -> Value {
    let mut rows: Vec<Value> = STUDDED
        .iter()
        .map(|s| {
            let first = armour::studded_for(s.item).unwrap();
            json!([
                s.name,
                s.item,
                1,
                s.studded,
                1,
                s.level,
                bits(s.experience),
                first.name
            ])
        })
        .collect();
    rows.extend(SKINS.iter().map(|s| {
        json!([
            s.name,
            s.product,
            1,
            s.level,
            bits(s.experience),
            s.required
        ])
    }));
    rows.push(json!(SKINS.iter().map(|s| s.product).collect::<Vec<_>>()));
    rows.push(json!([
        armour::studded_for(STUDS).is_none(),
        NEEDLE,
        THREAD,
        1
    ]));
    Value::Array(rows)
}

fn number(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}
fn item(op: &Value, key: &str) -> Option<i32> {
    op[key].as_i64().map(|v| v as i32)
}

fn step(world: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "registrations" => Ok(registrations()),
        "tables" => Ok(tables()),
        "names" => Ok(NAMES.iter().map(|(id, name)| json!([id, name])).collect()),
        "names2" => Ok(NAMES2.iter().map(|(id, name)| json!([id, name])).collect()),
        "yak_registrations" => Ok(json!([
            ["allowed", YAK_CLASS, [NEEDLE]],
            ["addHandler", YAK_CLASS, armour::CURED_YAK_HIDE, 0],
            ["interface", tanning::INTERFACE]
        ])),
        "tan_tables" => Ok(tan_tables()),
        "tan" => tanning::tan(
            world,
            number(op, "amount"),
            tanning::for_id(number(op, "button")),
        )
        .map(|()| Value::Null),
        "tan_open" => tanning::open(world, number(op, "npc")).map(|()| Value::Null),
        "iface" => {
            tanning::interface(world, number(op, "opcode"), number(op, "button")).map(|b| json!(b))
        }
        "input" => {
            let Some(product) = world.input else {
                return Ok(json!("no input"));
            };
            // `value as Int`: the driver passes a number as an Int (a
            // fraction truncated); null is a NullPointerException, anything
            // else a ClassCastException.
            let value = match &op["value"] {
                Value::Null => return Err(Error::Null),
                Value::Number(n) => Some(n.as_f64().unwrap() as i32),
                _ => None,
            };
            tanning::input(world, value, product).map(|()| Value::Null)
        }
        "set" => {
            for (key, value) in op["state"].as_object().unwrap() {
                world.state.insert(key.clone(), value.clone());
            }
            Ok(Value::Null)
        }
        "handle" => {
            // The event's base item is the one used with.
            let (used, with) = (item(op, "used"), item(op, "with"));
            match op["plugin"].as_str().unwrap() {
                "studs" => armour::studded_handle(world, with),
                "skin" => armour::skin_handle(world, used),
                "yak" => armour::yak_handle(world, used),
                _ => armour::stitch_handle(world, used),
            }
            .map(|b| json!(b))
        }
        "create" => {
            let (amount, index) = (number(op, "amount"), number(op, "index"));
            match world.handler {
                None => Ok(json!("no handler")),
                Some(Dialogue::Studs(row, base)) => {
                    armour::studded_create(world, row, base, amount).map(|()| Value::Null)
                }
                Some(Dialogue::Skin(used)) => {
                    armour::skin_create(world, used, amount, index).map(|()| Value::Null)
                }
                Some(Dialogue::Yak(_)) => {
                    armour::yak_create(world, amount, index).map(|()| Value::Null)
                }
            }
        }
        "all" => match world.handler {
            None => Ok(json!("no handler")),
            Some(Dialogue::Studs(..)) => armour::studded_get_all(world).map(|n| json!(n)),
            Some(Dialogue::Skin(_)) => armour::skin_get_all(world).map(|n| json!(n)),
            Some(Dialogue::Yak(used)) => armour::yak_get_all(world, used).map(|n| json!(n)),
        },
        "label" => match world.handler {
            None => Ok(json!("no handler")),
            Some(Dialogue::Skin(_)) => {
                let id = item(op, "item").ok_or(Error::Null)?;
                Ok(json!(armour::skin_label(id)))
            }
            Some(Dialogue::Studs(..) | Dialogue::Yak(_)) => panic!("the corpus asks no such label"),
        },
        "decay" => armour::decay_thread(world).map(|()| Value::Null),
        "pulse" => {
            let Some(mut pulse) = world.pulse.take() else {
                return Ok(json!("no pulse"));
            };
            let result = pulse
                .pulse(world)
                .map(|done| json!([done, 1, pulse.running]));
            world.pulse = Some(pulse);
            result
        }
        "stop" => {
            let Some(mut pulse) = world.pulse.take() else {
                return Ok(json!("no pulse"));
            };
            let result = pulse.stop(world).map(|()| json!(pulse.running));
            world.pulse = Some(pulse);
            result
        }
        other => panic!("unknown operation {other}"),
    }
}

/// Replays one case and returns its results in the corpus's form.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let charges = state["charges"].as_i64().map(|v| v as i32);
    let mut world = World {
        state,
        trace: Vec::new(),
        charges,
        handler: None,
        pulse: None,
        input: None,
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut result = Map::new();
        match step(&mut world, op) {
            Ok(value) => result.insert("result".into(), value),
            Err(Error::Null) => result.insert("throws".into(), json!("Null")),
            Err(Error::Cast) => result.insert("throws".into(), json!("Cast")),
            Err(Error::Index) => result.insert("throws".into(), json!("Index")),
            Err(other) => panic!("binding failure: {other:?}"),
        };
        result.insert("trace".into(), Value::Array(world.trace.clone()));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
