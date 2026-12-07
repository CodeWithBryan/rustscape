//! Native replay of the farming corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result, log, patches and varbits must equal the
//! original's. The original's patch map is a HashMap whose order is the
//! enum constants' identity hashes: before each operation the native map is
//! put in the order the original's last snapshot listed.
use rs09_server::{
    definitions::item_config::json::{self as java_json, Json},
    world::farming::{
        CompostType, Crops, Error, FarmingPatch, Host, Level, Patch, PatchDefinition, PatchType,
        Plantable, Result, data,
    },
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

/// The synthetic patch definitions (`FarmingPatch.nodeMap`): by varbit, the
/// last node of `patchNodes` that carries it.
pub struct Defs {
    by_varbit: HashMap<i32, PatchDefinition>,
}
impl Defs {
    pub fn new(defs: &Value) -> Self {
        let nodes = defs["nodes"].as_object().unwrap();
        let names = defs["names"].as_object().unwrap();
        let name_of = |id: i64| -> String {
            if let Some(node) = nodes.get(&id.to_string()) {
                return node["name"].as_str().unwrap().into();
            }
            names
                .get(&id.to_string())
                .and_then(Value::as_str)
                .unwrap_or("null")
                .into()
        };
        let mut by_varbit = HashMap::new();
        for node in data::patch_nodes() {
            let (varbit, name, children) = match nodes.get(&node.to_string()) {
                Some(n) => (
                    n["varbit"].as_i64().unwrap() as i32,
                    n["name"].as_str().unwrap().to_string(),
                    n["children"].as_array().map(|c| {
                        c.iter()
                            .map(|id| {
                                let id = id.as_i64().unwrap();
                                (id as i32, name_of(id))
                            })
                            .collect()
                    }),
                ),
                None => (-1, "null".into(), None),
            };
            by_varbit.insert(varbit, PatchDefinition { name, children });
        }
        Self { by_varbit }
    }
}

pub struct World<'d> {
    state: Map<String, Value>,
    trace: Vec<Value>,
    defs: &'d Defs,
}
impl World<'_> {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn varbits(&mut self) -> &mut Map<String, Value> {
        self.state
            .get_mut("varbits")
            .unwrap()
            .as_object_mut()
            .unwrap()
    }
}

impl Host for World<'_> {
    fn varbit(&mut self, id: i32) -> Result<i32> {
        Ok(self
            .varbits()
            .get(&id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32)
    }
    fn set_varbit(&mut self, id: i32, value: i32) -> Result<()> {
        self.varbits().insert(id.to_string(), json!(value));
        self.emit(json!(["setVarbit", id, value, false]));
        Ok(())
    }
    fn now(&mut self) -> Result<i64> {
        Ok(self.state["clock"].as_i64().unwrap())
    }
    fn minute(&mut self) -> Result<i32> {
        Ok(self.state["minute"].as_i64().unwrap() as i32)
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        let draws = self.state.get_mut("draws").unwrap().as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Binding("draws exhausted".into()));
        }
        let v = (draws.remove(0).as_i64().unwrap() as i32).rem_euclid(bound);
        self.emit(json!(["random", bound, v]));
        Ok(v)
    }
    fn log(&mut self, origin: &str, level: Level, message: &str) -> Result<()> {
        self.emit(json!(["log", origin, level.name(), message]));
        Ok(())
    }
    fn username(&mut self) -> Result<String> {
        Ok(self.state["username"].as_str().unwrap().into())
    }
    fn debug(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["debug", message]));
        Ok(())
    }
    fn patch_definition(&mut self, varbit: i32) -> Result<Option<PatchDefinition>> {
        Ok(self.defs.by_varbit.get(&varbit).cloned())
    }
}

fn failure(e: &Error) -> String {
    match e {
        Error::Null => "Null".into(),
        Error::Number => "Number".into(),
        Error::Index => "Index".into(),
        Error::Cast => "Cast".into(),
        Error::Binding(m) => m.clone(),
    }
}

fn fields(p: &Patch) -> Value {
    json!({
        "patch": p.patch.ordinal(),
        "plantable": p.plantable.map_or(-1, |p| p.ordinal()),
        "stage": p.current_growth_stage,
        "diseased": p.is_diseased,
        "dead": p.is_dead,
        "watered": p.is_watered,
        "nextGrowth": p.next_growth,
        "harvestAmt": p.harvest_amt,
        "checkHealth": p.is_check_health,
        "diseaseMod": p.disease_mod,
        "compost": p.compost.ordinal(),
        "protectionPaid": p.protection_paid,
        "cropLives": p.crop_lives,
    })
}

fn by_name<T: Copy>(name: &str, all: impl Iterator<Item = T>, f: impl Fn(T) -> &'static str) -> T {
    all.into_iter().find(|t| f(*t) == name).unwrap()
}
fn farming_patch(name: &str) -> FarmingPatch {
    by_name(name, FarmingPatch::all(), |p| p.name())
}
fn plantable(name: &str) -> Plantable {
    by_name(name, Plantable::all(), |p| p.row().name)
}

/// `getOrStartTimer<CropGrowth>`: the case's one timer, started (logged,
/// registered with its empty catch-up) when missing.
fn crops<'c>(slot: &'c mut Option<Crops>, w: &mut World) -> Result<&'c mut Crops> {
    if slot.is_none() {
        w.emit(json!(["startTimer", "CropGrowth"]));
        let mut c = Crops::default();
        c.on_register(w)?;
        *slot = Some(c);
    }
    Ok(slot.as_mut().unwrap())
}

fn data_dump() -> Value {
    let types: Vec<Value> = PatchType::ALL
        .iter()
        .map(|t| json!([t.name(), t.stage_growth_time(), t.display_name()]))
        .collect();
    let compost: Vec<Value> = CompostType::ALL.iter().map(|c| json!(c.name())).collect();
    let item = |i: Option<(i32, i32)>| i.map_or(Value::Null, |(id, n)| json!([id, n]));
    let plantables: Vec<Value> = Plantable::all()
        .map(|p| {
            let r = p.row();
            json!([
                r.name,
                r.item_id,
                r.display_name,
                r.value,
                r.stages,
                bits(r.planting_xp),
                bits(r.harvest_xp),
                bits(r.check_health_xp),
                r.required_level,
                r.applicable_patch.name(),
                r.harvest_item,
                item(r.protection_item),
                r.protection_flower.map(|f| f.row().name),
                item(r.protection_item_secondary),
                item(r.protection_item_tertiary)
            ])
        })
        .collect();
    let patches: Vec<Value> = FarmingPatch::all()
        .map(|p| json!([p.name(), p.varbit(), p.patch_type().name()]))
        .collect();
    let for_item: Vec<Value> = Plantable::all()
        .map(|p| json!(Plantable::for_item_id(p.row().item_id).map(|f| f.row().name)))
        .collect();
    json!({
        "patchTypes": types,
        "compost": compost,
        "plantables": plantables,
        "patches": patches,
        "nodes": data::patch_nodes(),
        "forItem": for_item,
    })
}

fn step(op: &Value, w: &mut World, slot: &mut Option<Crops>) -> Result<Value> {
    let name = |key: &str| op[key].as_str().unwrap();
    let num = |key: &str| op[key].as_i64().unwrap();
    match op["op"].as_str().unwrap() {
        "data" => Ok(data_dump()),
        "clock" => {
            w.state.insert("clock".into(), op["value"].clone());
            Ok(Value::Null)
        }
        "minute" => {
            w.state.insert("minute".into(), op["value"].clone());
            Ok(Value::Null)
        }
        "varbit" => {
            let id = op["id"].to_string();
            w.varbits().insert(id, op["value"].clone());
            Ok(Value::Null)
        }
        "get" => {
            let fp = farming_patch(name("patch"));
            let add = op["add"] == Value::Bool(true);
            let c = crops(slot, w)?;
            Ok(match c.get_patch(fp, add) {
                Some(i) => fields(&c.patches[i].1),
                None => fields(&Patch::new(fp)),
            })
        }
        "run" => Ok(json!(slot.as_mut().ok_or(Error::Null)?.run(w)?)),
        "register" => {
            slot.as_mut().ok_or(Error::Null)?.on_register(w)?;
            Ok(Value::Null)
        }
        "delay" => Ok(json!(Crops::initial_delay(w)?)),
        "save" => {
            let mut root = Json::object();
            slot.as_ref().ok_or(Error::Null)?.save(w, &mut root)?;
            Ok(json!(root.text()))
        }
        "load" => {
            *slot = Some(Crops::default());
            let root = java_json::parse(name("data")).unwrap();
            let c = slot.as_mut().unwrap();
            c.parse(w, &root)?;
            if op["register"] == Value::Bool(true) {
                c.on_register(w)?;
            }
            Ok(Value::Null)
        }
        "set" => {
            let fp = farming_patch(name("patch"));
            let c = crops(slot, w)?;
            let i = c.get_patch(fp, true).unwrap();
            let p = &mut c.patches[i].1;
            for (key, v) in op["fields"].as_object().unwrap() {
                match key.as_str() {
                    "plantable" => p.plantable = v.as_str().map(plantable),
                    "stage" => p.current_growth_stage = v.as_i64().unwrap() as i32,
                    "diseased" => p.is_diseased = v.as_bool().unwrap(),
                    "dead" => p.is_dead = v.as_bool().unwrap(),
                    "watered" => p.is_watered = v.as_bool().unwrap(),
                    "nextGrowth" => p.next_growth = v.as_i64().unwrap(),
                    "harvestAmt" => p.harvest_amt = v.as_i64().unwrap() as i32,
                    "checkHealth" => p.is_check_health = v.as_bool().unwrap(),
                    "diseaseMod" => p.disease_mod = v.as_i64().unwrap() as i32,
                    "compost" => {
                        p.compost = *CompostType::ALL
                            .iter()
                            .find(|c| c.name() == v.as_str().unwrap())
                            .unwrap()
                    }
                    "protectionPaid" => p.protection_paid = v.as_bool().unwrap(),
                    "cropLives" => p.crop_lives = v.as_i64().unwrap() as i32,
                    other => panic!("unknown field {other}"),
                }
            }
            Ok(Value::Null)
        }
        "call" => {
            let fp = farming_patch(name("patch"));
            let c = crops(slot, w)?;
            let i = c.get_patch(fp, true).unwrap();
            let method = name("method");
            if method == "update" {
                c.update(w, i)?;
                return Ok(Value::Null);
            }
            if method == "isFlowerProtected" {
                let flower = c.flower(i);
                return Ok(json!(c.patches[i].1.is_flower_protected(flower)));
            }
            let p = &mut c.patches[i].1;
            Ok(match method {
                "plant" => {
                    p.plant(w, plantable(name("arg")))?;
                    Value::Null
                }
                "updateBit" => {
                    p.update_bit(w)?;
                    Value::Null
                }
                "cureDisease" => {
                    p.cure_disease(w)?;
                    Value::Null
                }
                "water" => {
                    p.water(w)?;
                    Value::Null
                }
                "clear" => {
                    p.clear(w)?;
                    Value::Null
                }
                "setNewHarvestAmount" => {
                    p.set_new_harvest_amount();
                    Value::Null
                }
                "rollLivesDecrement" => {
                    p.roll_lives_decrement(
                        w,
                        num("level") as i32,
                        op["magic"] == Value::Bool(true),
                    )?;
                    Value::Null
                }
                "regrowIfTreeStump" => {
                    p.regrow_if_tree_stump(w)?;
                    Value::Null
                }
                "setCurrentState" => {
                    p.set_current_state(w, num("arg") as i32)?;
                    Value::Null
                }
                "setVisualState" => {
                    p.set_visual_state(w, num("arg") as i32)?;
                    Value::Null
                }
                "ensureStateSanity" => json!(p.ensure_state_sanity(w, num("arg") as i32)?),
                "getFruitOrBerryCount" => json!(p.fruit_or_berry_count(w)?),
                "getStageGrowthMinutes" => json!(p.stage_growth_minutes()),
                "isWeedy" => json!(p.is_weedy(w)?),
                "isEmptyAndWeeded" => json!(p.is_empty_and_weeded(w)?),
                "isChoppedFruitTree" => json!(p.is_chopped_fruit_tree(w)?),
                "isGrown" => json!(p.is_grown()),
                "isCheckable" => json!(p.is_checkable()),
                "isFertilized" => json!(p.is_fertilized()),
                other => panic!("unknown method {other}"),
            })
        }
        other => panic!("unknown op {other}"),
    }
}

/// Puts the native map in the original's order (`patches` of the last
/// snapshot), keeping patches the snapshot did not list at the end.
fn reorder(c: &mut Crops, order: &[i64]) {
    c.patches.sort_by_key(|(fp, _)| {
        order
            .iter()
            .position(|o| *o == i64::from(fp.ordinal()))
            .unwrap_or(usize::MAX)
    });
}

fn sorted(v: &Value) -> Value {
    match v {
        Value::Array(rows) => {
            let mut rows = rows.clone();
            rows.sort_by_key(|r| r["patch"].as_i64().unwrap());
            Value::Array(rows)
        }
        other => other.clone(),
    }
}

/// Replays one case; returns the operations' rows in the corpus's form,
/// with each row's `patches` sorted by patch (the original's order is the
/// HashMap's, replayed through [`reorder`]).
pub fn replay(case: &Value, defs: &Defs) -> Vec<(Value, Value)> {
    let mut w = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
        defs,
    };
    let mut slot: Option<Crops> = None;
    let mut out = Vec::new();
    let expected = case["expected"].as_array().unwrap();
    let mut order: Vec<i64> = Vec::new();
    for (n, op) in case["ops"].as_array().unwrap().iter().enumerate() {
        if let Some(c) = slot.as_mut() {
            reorder(c, &order);
        }
        w.trace.clear();
        let mut row = Map::new();
        match step(op, &mut w, &mut slot) {
            Ok(v) => {
                row.insert("result".into(), v);
            }
            Err(e) => {
                row.insert("throws".into(), json!(failure(&e)));
            }
        }
        row.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        row.insert(
            "patches".into(),
            slot.as_ref().map_or(Value::Null, |c| {
                Value::Array(c.values().map(fields).collect())
            }),
        );
        row.insert("varbits".into(), w.state["varbits"].clone());
        let mut e = expected[n].clone();
        if let Some(rows) = e["patches"].as_array() {
            order = rows.iter().map(|r| r["patch"].as_i64().unwrap()).collect();
        }
        let p = sorted(&e["patches"]);
        e["patches"] = p;
        let mut a = Value::Object(row);
        let p = sorted(&a["patches"]);
        a["patches"] = p;
        out.push((e, a));
    }
    out
}
