//! Replays fixtures/rc-guild over `world::rc_guild` with a recording host
//! that answers as the oracle's adapters do (oracle/rc-guild).
use rs09_server::world::rc_guild::{
    self as rc, Attr, Container, Error, Host, Loc, Registration, Result, ShopItem,
};
use serde_json::{Value, json};

struct World {
    state: Value,
    trace: Vec<Value>,
    input: Option<ShopItem>,
}

fn int(v: &Value) -> i32 {
    v.as_i64()
        .map(|n| n as i32)
        .unwrap_or_else(|| v.as_f64().unwrap() as i32)
}

fn attr_json(a: Attr) -> Value {
    match a {
        Attr::Bool(b) => json!(b),
        Attr::Int(n) => json!(n),
    }
}

impl World {
    fn emit(&mut self, v: Value) {
        self.trace.push(v);
    }
    fn player(&mut self, p: &str) -> &mut Value {
        &mut self.state["players"][p]
    }
    fn slots(&mut self, p: &str) -> &mut Vec<Value> {
        let inv = &mut self.player(p)["inv"];
        if inv.is_null() {
            *inv = json!([]);
        }
        let slots = inv.as_array_mut().unwrap();
        while slots.len() < 28 {
            slots.push(Value::Null);
        }
        slots
    }
    fn stackable(&self, id: i32) -> bool {
        self.state["stackable"]
            .as_array()
            .is_some_and(|s| s.iter().any(|v| int(v) == id))
    }
    fn total(&mut self, p: &str, id: i32) -> i32 {
        self.slots(p)
            .iter()
            .filter(|s| !s.is_null() && int(&s[0]) == id)
            .map(|s| int(&s[1]))
            .sum()
    }
    fn free(&mut self, p: &str) -> i32 {
        self.slots(p).iter().filter(|s| s.is_null()).count() as i32
    }
    fn inv_remove(&mut self, p: &str, id: i32, amount: i32) -> bool {
        if self.total(p, id) < amount {
            return false;
        }
        let mut left = amount;
        for slot in self.slots(p).iter_mut() {
            if left == 0 {
                break;
            }
            if slot.is_null() || int(&slot[0]) != id {
                continue;
            }
            let have = int(&slot[1]);
            let take = have.min(left);
            left -= take;
            if have - take == 0 {
                *slot = Value::Null;
            } else {
                slot[1] = json!(have - take);
            }
        }
        true
    }
    fn inv_add(&mut self, p: &str, id: i32, amount: i32) -> bool {
        if self.stackable(id) {
            let slots = self.slots(p);
            if let Some(slot) = slots.iter_mut().find(|s| !s.is_null() && int(&s[0]) == id) {
                slot[1] = json!(int(&slot[1]) + amount);
                return true;
            }
            if let Some(slot) = slots.iter_mut().find(|s| s.is_null()) {
                *slot = json!([id, amount]);
                return true;
            }
            return false;
        }
        if self.free(p) < amount {
            return false;
        }
        let mut left = amount;
        for slot in self.slots(p).iter_mut() {
            if left > 0 && slot.is_null() {
                *slot = json!([id, 1]);
                left -= 1;
            }
        }
        true
    }
    fn attrs(&mut self, p: &str) -> &mut serde_json::Map<String, Value> {
        let player = self.player(p);
        if !player["attrs"].is_object() {
            player["attrs"] = json!({});
        }
        player["attrs"].as_object_mut().unwrap()
    }
}

impl Host for World {
    type P = String;
    fn location(&mut self, p: &String) -> Result<Loc> {
        let l = &self.player(p)["loc"];
        Ok([int(&l[0]), int(&l[1]), int(&l[2])])
    }
    fn static_level(&mut self, p: &String, skill: i32) -> Result<i32> {
        Ok(self.player(p)["static"]
            .get(skill.to_string())
            .map_or(1, int))
    }
    fn message(&mut self, p: &String, text: &str) -> Result<()> {
        self.emit(json!(["message", p, text]));
        Ok(())
    }
    fn send_dialogue(&mut self, p: &String, text: &str) -> Result<()> {
        self.emit(json!(["dialogue", p, text]));
        Ok(())
    }
    fn face_scenery(&mut self, p: &String, id: i32) -> Result<()> {
        self.emit(json!(["face", p, ["scenery", id], -1]));
        Ok(())
    }
    fn teleport_rc_guild(&mut self, p: &String, to: Loc) -> Result<()> {
        self.emit(json!(["teleport", p, to, "RC_GUILD"]));
        Ok(())
    }
    fn animate_scenery(&mut self, id: i32, at: Option<Loc>, anim: i32) -> Result<()> {
        self.emit(json!(["animateScenery", id, at, anim]));
        Ok(())
    }
    fn open_interface(&mut self, p: &String, id: i32) -> Result<()> {
        self.emit(json!(["openInterface", p, id]));
        Ok(())
    }
    fn open_single_tab(&mut self, p: &String, id: i32) -> Result<()> {
        self.emit(json!(["openSingleTab", p, id]));
        Ok(())
    }
    fn close_single_tab(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["closeSingleTab", p]));
        Ok(())
    }
    fn interface_text(&mut self, p: &String, iface: i32, child: i32, text: &str) -> Result<()> {
        self.emit(json!(["ifaceText", p, iface, child, text]));
        Ok(())
    }
    fn set_component_hidden(
        &mut self,
        p: &String,
        iface: i32,
        child: i32,
        hide: bool,
    ) -> Result<()> {
        self.emit(json!(["ifaceHide", p, iface, child, hide]));
        Ok(())
    }
    fn attribute(&mut self, p: &String, key: &str, default: Attr) -> Result<Attr> {
        let v = self.attrs(p).get(key).cloned();
        let value = match v {
            None => default,
            Some(Value::Bool(b)) => Attr::Bool(b),
            Some(v) => Attr::Int(int(&v)),
        };
        self.emit(json!(["getAttribute", p, key, attr_json(value)]));
        Ok(value)
    }
    fn set_attribute(&mut self, p: &String, key: &str, value: Attr) -> Result<()> {
        self.attrs(p).insert(key.into(), attr_json(value));
        self.emit(json!(["setAttribute", p, key, attr_json(value)]));
        Ok(())
    }
    fn remove_attribute(&mut self, p: &String, key: &str) -> Result<()> {
        self.attrs(p).remove(key);
        self.emit(json!(["removeAttribute", p, key]));
        Ok(())
    }
    fn amount_in_inventory(&mut self, p: &String, id: i32) -> Result<i32> {
        Ok(self.total(p, id))
    }
    fn inventory_add(&mut self, p: &String, id: i32, amount: i32) -> Result<bool> {
        let ok = self.inv_add(p, id, amount);
        self.emit(json!(["invAdd", p, id, amount, ok]));
        Ok(ok)
    }
    fn remove_item(&mut self, p: &String, id: i32, amount: i32) -> Result<bool> {
        let ok = self.inv_remove(p, id, amount);
        self.emit(json!(["removeItem", p, id, amount, "INVENTORY", ok]));
        Ok(ok)
    }
    fn replace_slot(&mut self, p: &String, container: Container, slot: i32, id: i32) -> Result<()> {
        let (key, size, name) = match container {
            Container::Inventory => ("inv", 28, "INVENTORY"),
            Container::Equipment => ("equip", 14, "EQUIPMENT"),
        };
        let player = self.player(p);
        if !player[key].is_array() {
            player[key] = json!([]);
        }
        let slots = player[key].as_array_mut().unwrap();
        while slots.len() < size {
            slots.push(Value::Null);
        }
        let old = std::mem::replace(&mut slots[slot as usize], json!([id, 1]));
        let previous = (!old.is_null()).then(|| int(&old[0]));
        self.emit(json!(["replaceSlot", p, name, slot, id, 1, previous]));
        Ok(())
    }
    fn amount_prompt(&mut self, p: &String, prompt: &str, item: ShopItem) -> Result<()> {
        self.emit(json!(["input", p, "AMOUNT", prompt]));
        self.input = Some(item);
        Ok(())
    }
    fn inventory(&mut self, p: &String) -> Result<Vec<Option<(i32, i32)>>> {
        Ok(self
            .slots(p)
            .iter()
            .map(|s| (!s.is_null()).then(|| (int(&s[0]), int(&s[1]))))
            .collect())
    }
    #[allow(clippy::too_many_arguments)]
    fn generate_items(
        &mut self,
        p: &String,
        items: &[Option<(i32, i32)>],
        options: &[&str],
        iface: i32,
        child: i32,
        x: i32,
        y: i32,
    ) -> Result<()> {
        let items: Vec<Value> = items
            .iter()
            .map(|i| i.map_or(Value::Null, |(id, n)| json!([id, n])))
            .collect();
        self.emit(json!([
            "generateItems",
            p,
            items,
            options,
            iface,
            child,
            x,
            y
        ]));
        Ok(())
    }
    fn examine(&mut self, id: i32) -> Result<String> {
        self.state["examines"][id.to_string()]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| Error::Binding(format!("no declared examine for {id}")))
    }
}

struct Replay {
    w: World,
    regs: Vec<Registration>,
}

fn s<'a>(op: &'a Value, key: &str) -> &'a str {
    op[key].as_str().unwrap()
}

impl Replay {
    fn player(op: &Value) -> String {
        op["player"].as_str().unwrap_or("a").to_string()
    }
    fn op(&mut self, op: &Value) -> Result<Value> {
        let p = Self::player(op);
        match s(op, "op") {
            "init" => {
                self.regs = rc::registrations();
                let out: Vec<Value> = self
                    .regs
                    .iter()
                    .map(|r| match r {
                        Registration::On(id, scenery, option, _) => {
                            json!(["on", if *scenery { "SCENERY" } else { "ITEM" }, id, option])
                        }
                        Registration::UseWith(u, w) => json!(["useWith", "SCENERY", u, w]),
                        Registration::Open(id) => json!(["iface.open", id]),
                        Registration::Close(id) => json!(["iface.close", id]),
                        Registration::Button(id) => json!(["iface.on", id]),
                    })
                    .collect();
                Ok(Value::Array(out))
            }
            "set" => {
                let value = op["value"].clone();
                self.w.player(&p)[s(op, "key")] = value;
                Ok(Value::Null)
            }
            "handle" => {
                let scenery = s(op, "type") == "SCENERY";
                let id = int(&op["id"]);
                let option = s(op, "option");
                let Some(handler) = self.regs.iter().find_map(|r| match r {
                    Registration::On(i, sc, o, h) if *i == id && *sc == scenery && *o == option => {
                        Some(*h)
                    }
                    _ => None,
                }) else {
                    return Ok(json!("unregistered"));
                };
                let at = op["at"]
                    .as_array()
                    .map(|a| [int(&a[0]), int(&a[1]), int(&a[2])]);
                let slot = op.get("slot").map_or(0, int);
                rc::handle(&mut self.w, &p, handler, id, at, slot).map(|b| json!(b))
            }
            "use" => {
                let (used, target) = (int(&op["used"]), int(&op["target"]));
                if !self.regs.contains(&Registration::UseWith(used, target)) {
                    return Ok(json!("unregistered"));
                }
                rc::use_on_map(&mut self.w, &p, used).map(|b| json!(b))
            }
            "iface.open" => match int(&op["id"]) {
                rc::MAP => rc::open_map(&mut self.w, &p).map(|b| json!(b)),
                rc::MAP_SIDE => rc::open_side(&mut self.w, &p).map(|b| json!(b)),
                rc::EXCHANGE => rc::open_exchange(&mut self.w, &p).map(|b| json!(b)),
                _ => Ok(json!("unregistered")),
            },
            "iface.close" => match int(&op["id"]) {
                rc::MAP => rc::close_map(&mut self.w, &p).map(|b| json!(b)),
                _ => Ok(json!("unregistered")),
            },
            "iface.button" => {
                let (opcode, button) = (int(&op["opcode"]), int(&op["button"]));
                match int(&op["id"]) {
                    rc::MAP_SIDE => {
                        let slot = op.get("slot").map_or(-1, int);
                        rc::side_button(&mut self.w, &p, opcode, slot).map(|b| json!(b))
                    }
                    rc::EXCHANGE => {
                        rc::exchange_button(&mut self.w, &p, opcode, button).map(|b| json!(b))
                    }
                    _ => Ok(json!("unregistered")),
                }
            }
            "input" => {
                let Some(item) = self.w.input else {
                    return Ok(json!("none"));
                };
                rc::exchange_input(&mut self.w, &p, item, int(&op["value"])).map(|_| Value::Null)
            }
            other => panic!("unknown op {other}"),
        }
    }
}

fn throws(e: Error) -> Value {
    match e {
        Error::Null => json!("Null"),
        Error::Cast => json!("java.lang.ClassCastException"),
        Error::Binding(m) => json!(format!("binding: {m}")),
    }
}

pub fn replay(case: &Value) -> Value {
    let mut r = Replay {
        w: World {
            state: case["state"].clone(),
            trace: Vec::new(),
            input: None,
        },
        regs: Vec::new(),
    };
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        r.w.trace.clear();
        let mut result = serde_json::Map::new();
        match r.op(op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(e) => {
                result.insert("throws".into(), throws(e));
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut r.w.trace)));
        result.insert("players".into(), r.w.state["players"].clone());
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
