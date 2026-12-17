//! The native side of the rock crab corpus: replays one case's operations
//! over `world::rock_crab` with a recording host that answers from the
//! case's declared state, as the oracle's adapters do (oracle/rock-crab).
use rs09_server::world::rock_crab::{self as rc, Crab, Error, Host, Result};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

struct Ent {
    name: String,
    at: Option<[i32; 3]>,
    id: i32,
    original: i32,
}

struct Rec {
    ents: Vec<Ent>,
    npcs: usize,
    flags: HashMap<(String, String), bool>,
    rolls: Vec<i32>,
    rolled: usize,
    roll_default: i32,
    trace: Vec<Value>,
}

impl Rec {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn flag(&self, who: usize, key: &str) -> bool {
        self.flags
            .get(&(self.ents[who].name.clone(), key.to_string()))
            .copied()
            .unwrap_or(false)
    }
    fn new_npc(&mut self, id: i32, at: Option<[i32; 3]>) -> usize {
        let name = format!("npc{}", self.npcs);
        self.npcs += 1;
        if let Some(l) = at {
            self.emit(json!(["newNpc", name, id, l]));
        }
        self.ents.push(Ent {
            name,
            at,
            id,
            original: id,
        });
        self.ents.len() - 1
    }
}

impl Host for Rec {
    type E = usize;
    fn id(&mut self, npc: &usize) -> Result<i32> {
        Ok(self.ents[*npc].id)
    }
    fn original_id(&mut self, npc: &usize) -> Result<i32> {
        Ok(self.ents[*npc].original)
    }
    fn transform(&mut self, npc: &usize, id: i32) -> Result<()> {
        let n = self.ents[*npc].name.clone();
        self.emit(json!(["transform", n, id]));
        self.ents[*npc].id = id;
        Ok(())
    }
    fn re_transform(&mut self, npc: &usize) -> Result<()> {
        let n = self.ents[*npc].name.clone();
        self.emit(json!(["reTransform", n]));
        self.ents[*npc].id = self.ents[*npc].original;
        Ok(())
    }
    fn set_crab_aggressive_handler(&mut self, npc: &usize) -> Result<()> {
        let n = self.ents[*npc].name.clone();
        self.emit(json!(["aggressiveHandler", n]));
        Ok(())
    }
    fn set_aggressive(&mut self, npc: &usize, value: bool) -> Result<()> {
        let n = self.ents[*npc].name.clone();
        self.emit(json!(["aggressive", n, value]));
        Ok(())
    }
    fn set_walks(&mut self, npc: &usize, value: bool) -> Result<()> {
        let n = self.ents[*npc].name.clone();
        self.emit(json!(["walks", n, value]));
        Ok(())
    }
    fn base_can_select_target(&mut self, entity: &usize, target: &usize) -> Result<bool> {
        let v = self.flag(*target, "select");
        let (a, b) = (
            self.ents[*entity].name.clone(),
            self.ents[*target].name.clone(),
        );
        self.emit(json!(["superSelect", a, b, v]));
        Ok(v)
    }
    fn location(&mut self, entity: &usize) -> Result<Option<[i32; 3]>> {
        let n = self.ents[*entity].name.clone();
        self.emit(json!(["location", n]));
        Ok(self.ents[*entity].at)
    }
    fn in_combat(&mut self, npc: &usize) -> Result<bool> {
        let v = self.flag(*npc, "inCombat");
        let n = self.ents[*npc].name.clone();
        self.emit(json!(["inCombat", n, v]));
        Ok(v)
    }
    fn is_invisible(&mut self, npc: &usize) -> Result<bool> {
        let v = self.flag(*npc, "invisible");
        let n = self.ents[*npc].name.clone();
        self.emit(json!(["invisible", n, v]));
        Ok(v)
    }
    fn walking_reset(&mut self, npc: &usize) -> Result<()> {
        let n = self.ents[*npc].name.clone();
        self.emit(json!(["walkReset", n]));
        Ok(())
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        let v = if self.rolled < self.rolls.len() {
            self.rolled += 1;
            self.rolls[self.rolled - 1]
        } else {
            self.roll_default
        };
        self.emit(json!(["random", bound, v]));
        Ok(v)
    }
}

fn at(v: &Value) -> Option<[i32; 3]> {
    let a = v.as_array()?;
    Some([0, 1, 2].map(|i| a[i].as_i64().unwrap() as i32))
}

/// Replays one case: the expected array of `{result|throws, trace, crab}`.
pub fn replay(case: &Value) -> Value {
    let st = &case["state"];
    let mut h = Rec {
        ents: Vec::new(),
        npcs: 0,
        flags: HashMap::new(),
        rolls: st["rolls"]
            .as_array()
            .map(|a| a.iter().map(|v| v.as_i64().unwrap() as i32).collect())
            .unwrap_or_default(),
        rolled: 0,
        roll_default: st["rollDefault"].as_i64().unwrap_or(0) as i32,
        trace: Vec::new(),
    };
    let mut mobs: HashMap<String, usize> = HashMap::new();
    for m in st["mobs"].as_array().unwrap() {
        let name = m["name"].as_str().unwrap().to_string();
        h.ents.push(Ent {
            name: name.clone(),
            at: at(&m["at"]),
            id: -1,
            original: -1,
        });
        mobs.insert(name, h.ents.len() - 1);
    }
    let mut crab: Option<(usize, Crab<usize>)> = None;
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        h.trace.clear();
        let who = |name: &Value, crab: &Option<(usize, Crab<usize>)>| -> Option<usize> {
            match name.as_str()? {
                "crab" => crab.as_ref().map(|c| c.0),
                other => mobs.get(other).copied(),
            }
        };
        let result: Result<Value> = (|| {
            Ok(match op["op"].as_str().unwrap() {
                "new" => {
                    let id = op["id"].as_i64().unwrap() as i32;
                    // AbstractNPC(id, location, false): NPC, then setWalks(false).
                    let n = h.new_npc(id, at(&op["at"]));
                    h.set_walks(&n, false)?;
                    let c = rc::construct(&mut h, &n)?;
                    crab = Some((n, c));
                    json!(h.ents[n].name)
                }
                "proto" => {
                    // new RockCrabNPC(): super(-1, null) through the autowalk constructor.
                    let p = h.new_npc(-1, None);
                    h.set_walks(&p, true)?;
                    let id = op["id"].as_i64().unwrap() as i32;
                    let n = h.new_npc(id, at(&op["at"]));
                    h.set_walks(&n, false)?;
                    let c = rc::construct(&mut h, &n)?;
                    crab = Some((n, c));
                    json!([rc::IDS, h.ents[n].name])
                }
                "ignore" => json!(rc::ignore_combat_level_difference()),
                "select" => {
                    let e = who(&op["entity"], &crab).ok_or(Error::Null)?;
                    let t = who(&op["target"], &crab).ok_or(Error::Null)?;
                    json!(rc::can_select_target(&mut h, &e, &t)?)
                }
                "attack" => {
                    let t = who(&op["target"], &crab);
                    let (n, c) = crab.as_mut().unwrap();
                    rc::on_attack(&mut h, c, n, t.as_ref())?;
                    Value::Null
                }
                "tick" => {
                    let (n, c) = crab.as_mut().unwrap();
                    let name = h.ents[*n].name.clone();
                    h.emit(json!(["superTick", name]));
                    rc::tick_actions(&mut h, c, n)?;
                    Value::Null
                }
                "impact" => {
                    let mut hit = op["hit"].as_i64().unwrap() as i32;
                    rc::send_impact(&mut h, &mut hit)?;
                    json!(hit)
                }
                "move" => {
                    let w = who(&op["who"], &crab).unwrap();
                    h.ents[w].at = at(&op["at"]);
                    Value::Null
                }
                "flags" => {
                    let w = who(&op["who"], &crab).unwrap();
                    let name = h.ents[w].name.clone();
                    for (k, v) in op["flags"].as_object().unwrap() {
                        h.flags
                            .insert((name.clone(), k.clone()), v.as_bool().unwrap());
                    }
                    Value::Null
                }
                other => panic!("op {other}"),
            })
        })();
        let mut row = Map::new();
        match result {
            Ok(v) => {
                row.insert("result".into(), v);
            }
            Err(Error::Null) => {
                row.insert("throws".into(), json!("NullPointerException"));
            }
            Err(e) => panic!("{e:?}"),
        }
        row.insert("trace".into(), Value::Array(h.trace.clone()));
        row.insert(
            "crab".into(),
            match &crab {
                None => Value::Null,
                Some((n, c)) => json!({
                    "id": h.ents[*n].id,
                    "aggressor": c.aggressor,
                    "target": c.target.map(|t| h.ents[t].name.clone()),
                }),
            },
        );
        out.push(Value::Object(row));
    }
    Value::Array(out)
}
