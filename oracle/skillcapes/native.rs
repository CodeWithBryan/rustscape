//! Native replay of the skillcape corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
//!
//! The equip handler is the original's `{ player, node -> true }`: it
//! answers true and records nothing. `updateCapePerks`' `c.get(slot)` is
//! the driver's container, logged before the library is given its cape.
use rs09_server::world::skillcapes::{
    self as capes, Cape, Error, Holder, Perk, Result, SKILLCAPES,
};
use serde_json::{Map, Value, json};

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
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn attributes(&mut self) -> &mut Map<String, Value> {
        self.state.get_mut("attr").unwrap().as_object_mut().unwrap()
    }
    fn store_value(&mut self, archive: &str, key: &str) -> Option<Value> {
        self.emit(json!(["storeGet", archive, key]));
        self.state["store"]
            .get(archive)
            .and_then(|a| a.get(key))
            .cloned()
    }
}

fn pair(item: &Value) -> Option<(i32, i32)> {
    let row = item.as_array()?;
    Some((
        row[0].as_i64().unwrap() as i32,
        row[1].as_i64().unwrap() as i32,
    ))
}

impl capes::Host for World {
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        if !(0..24).contains(&skill) {
            return Err(Error::Index);
        }
        self.emit(json!(["staticLevel", skill]));
        let level = self.state["levels"].get(skill.to_string());
        Ok(level.and_then(Value::as_i64).map_or(1, |l| l as i32))
    }
    fn mastered_skills(&mut self) -> Result<i32> {
        self.emit(json!(["mastered"]));
        Ok(self.number("mastered"))
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.emit(json!(["freeSlots"]));
        Ok(self.number("freeSlots"))
    }
    fn player_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["playerDialogue", "HALF_GUILTY", lines]));
        Ok(())
    }
    fn contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", id, amount]));
        Ok(id == 995 && self.number("coins") >= amount)
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["remove", id, amount]));
        Ok(self.flag("removes"))
    }
    fn inventory_add(&mut self, items: &[(i32, i32)]) -> Result<bool> {
        let all: Vec<Value> = items.iter().map(|(id, n)| json!([id, n])).collect();
        self.emit(json!(["add", all]));
        Ok(self.flag("adds"))
    }
    fn container_items(&mut self, holder: Holder) -> Result<Vec<Option<(i32, i32)>>> {
        self.emit(json!(["items", holder.name()]));
        Ok(self.state[holder.name()]
            .as_array()
            .unwrap()
            .iter()
            .map(pair)
            .collect())
    }
    fn container_replace(&mut self, holder: Holder, id: i32, amount: i32, slot: i32) -> Result<()> {
        self.emit(json!(["replace", holder.name(), id, amount, slot]));
        let slots = self
            .state
            .get_mut(holder.name())
            .unwrap()
            .as_array_mut()
            .unwrap();
        slots[slot as usize] = json!([id, amount]);
        Ok(())
    }
    fn rack_items(&mut self) -> Result<Vec<i32>> {
        self.emit(json!(["rackItems"]));
        Ok(self.state["rack"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_i64().unwrap() as i32)
            .collect())
    }
    fn rack_withdraw(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["rackWithdraw", id]));
        let rack = self.state.get_mut("rack").unwrap().as_array_mut().unwrap();
        rack.retain(|v| v.as_i64() != Some(i64::from(id)));
        Ok(())
    }
    fn rack_add(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["rackAdd", id]));
        let rack = self.state.get_mut("rack").unwrap().as_array_mut().unwrap();
        if !rack.iter().any(|v| v.as_i64() == Some(i64::from(id))) {
            rack.push(json!(id));
        }
        Ok(())
    }
    fn perks_setting(&mut self) -> Result<Option<bool>> {
        self.emit(json!(["settings"]));
        Ok(self.state.get("perks").map(|v| v.as_bool().unwrap()))
    }
    fn attribute(&mut self, key: &str) -> Result<bool> {
        self.emit(json!(["getAttribute", key]));
        Ok(self
            .attributes()
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(false))
    }
    fn set_attribute(&mut self, key: &str) -> Result<()> {
        self.emit(json!(["setAttribute", key, true]));
        let stored = key.strip_prefix("/save:").unwrap_or(key).to_owned();
        self.attributes().insert(stored, json!(true));
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", key]));
        self.attributes().remove(key);
        Ok(())
    }
    fn debug(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["debug", text]));
        Ok(())
    }
    fn check_dark_area(&mut self) -> Result<()> {
        self.emit(json!(["checkDarkArea"]));
        Ok(())
    }
    fn location(&mut self) -> Result<[i32; 3]> {
        self.emit(json!(["location"]));
        let at = self.state["location"].as_array().unwrap();
        Ok([0, 1, 2].map(|i| at[i].as_i64().unwrap() as i32))
    }
    fn teleport(&mut self, [x, y, z]: [i32; 3]) -> Result<()> {
        self.emit(json!(["teleport", x, y, z]));
        Ok(())
    }
    fn close_dialogue(&mut self) -> Result<()> {
        self.emit(json!(["closeDialogue"]));
        Ok(())
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn api_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["apiMessage", text]));
        Ok(())
    }
    fn name(&mut self) -> Result<String> {
        self.emit(json!(["name"]));
        Ok(self.state["name"].as_str().unwrap().to_owned())
    }
    fn store_int(&mut self, archive: &str, key: &str) -> Result<i32> {
        // ServerStore's getInt: a Long or a Double is narrowed, anything else is the default.
        Ok(match self.store_value(archive, key) {
            Some(Value::Number(n)) if n.is_i64() => n.as_i64().unwrap() as i32,
            Some(Value::Number(n)) => n.as_f64().unwrap() as i32,
            _ => 0,
        })
    }
    fn store_put_int(&mut self, archive: &str, key: &str, value: i32) -> Result<()> {
        self.emit(json!(["storePut", archive, key, value]));
        let stores = self
            .state
            .get_mut("store")
            .unwrap()
            .as_object_mut()
            .unwrap();
        let archive = stores.entry(archive).or_insert_with(|| json!({}));
        archive
            .as_object_mut()
            .unwrap()
            .insert(key.into(), json!(value));
        Ok(())
    }
    fn store_bool(&mut self, archive: &str, key: &str) -> Result<bool> {
        Ok(self
            .store_value(archive, key)
            .and_then(|v| v.as_bool())
            .unwrap_or(false))
    }
    fn interpreter_dialogue(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["dialogue", text]));
        Ok(())
    }
    fn open_dialogue(&mut self, id: i32) -> Result<bool> {
        self.emit(json!(["open", id]));
        Ok(true)
    }
    fn api_dialogue(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["apiDialogue", text]));
        Ok(())
    }
    fn update_bonuses(&mut self) -> Result<()> {
        self.emit(json!(["updateBonuses"]));
        Ok(())
    }
    fn update_slayer_flags(&mut self) -> Result<()> {
        self.emit(json!(["updateSlayerFlags"]));
        Ok(())
    }
}

fn perk(op: &Value) -> Perk {
    let name = op["perk"].as_str().unwrap();
    *Perk::ALL.iter().find(|p| p.name() == name).unwrap()
}

fn num(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    Ok(match op["op"].as_str().unwrap() {
        "registrations" => {
            let ids = capes::cape_ids();
            json!({"equip": ids, "unequip": ids, "operate": ids})
        }
        "tables" => json!({
            "skillcapes": SKILLCAPES,
            "perks": Perk::ALL.iter().map(|p| json!([p.name(), p.attribute()])).collect::<Vec<_>>(),
            "capes": Cape::ALL.iter().map(|c| json!([c.name(), Perk::for_skillcape(*c).name()])).collect::<Vec<_>>(),
        }),
        "forId" => json!(Cape::for_id(num(op, "id")).name()),
        "capeIndex" => json!(capes::cape_index(num(op, "id"))),
        "trimmed" => {
            let skill = num(op, "skill");
            let base = usize::try_from(skill)
                .ok()
                .and_then(|i| SKILLCAPES.get(i))
                .ok_or(Error::Index)?;
            json!(base + 1)
        }
        "isMaster" => json!(capes::is_master(w, num(op, "skill"))?),
        "items" => {
            let items = capes::items(w, num(op, "skill"))?;
            json!(
                items
                    .iter()
                    .map(|(id, n)| json!([id, n]))
                    .collect::<Vec<_>>()
            )
        }
        "purchase" => json!(capes::purchase(w, num(op, "skill"))?),
        "trim" => {
            capes::trim(w)?;
            Value::Null
        }
        "isActive" => json!(capes::is_active(w, perk(op))?),
        "activate" => {
            capes::activate(w, perk(op))?;
            Value::Null
        }
        "deactivate" => {
            capes::deactivate(w, perk(op))?;
            Value::Null
        }
        "operate" => {
            capes::operate(w, perk(op))?;
            Value::Null
        }
        "operateOption" => json!(capes::operate_option(w, num(op, "id"))?),
        "equip" => json!(true),
        "unequip" => json!(capes::unequip(w, num(op, "id"))?),
        "update" => {
            let slot = num(op, "slot");
            let cape = op["cape"].as_i64().map(|c| c as i32);
            if slot == capes::SLOT_CAPE {
                w.emit(json!(["get", slot]));
            }
            capes::update_cape_perks(w, slot, cape)?;
            Value::Null
        }
        "set" => {
            let changes = op["state"].as_object().unwrap().clone();
            w.state.extend(changes);
            Value::Null
        }
        "state" => Value::Object(w.state.clone()),
        other => panic!("unknown operation {other}"),
    })
}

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
            Err(Error::Index) => result.insert("throws".into(), json!("Index")),
            Err(Error::Null) => result.insert("throws".into(), json!("Null")),
            Err(other) => panic!("binding failure: {other:?}"),
        };
        result.insert("trace".into(), Value::Array(world.trace.clone()));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
