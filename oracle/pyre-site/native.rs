//! The native side of the pyre site corpus: replays one case's operations
//! over `world::pyre_site` with a recording host that answers from the
//! case's declared state, as the oracle's adapters do (oracle/pyre-site).
use rs09_server::world::pyre_site::{self as pyre, Error, Loc, Result, Ritual, Ship, Site, Tool};
use serde_json::{Value, json};
use std::collections::BTreeMap;

struct Player {
    name: String,
    held: BTreeMap<i32, i32>,
    ints: BTreeMap<String, i32>,
    /// The ferocious spirit attribute (an NPC index).
    spirit: Option<usize>,
    location: Loc,
    hatchet: Option<String>,
    active: bool,
    ritual: Option<Ritual<usize>>,
}

struct Npc {
    class: &'static str,
    id: i32,
    at: Loc,
    respawn: bool,
    aggressive: bool,
    active: bool,
    attacking: bool,
    target: Option<usize>,
}

struct World<'a> {
    state: &'a Value,
    trace: Vec<Value>,
    players: Vec<Player>,
    npcs: Vec<Npc>,
    used: Vec<Loc>,
    defined: bool,
    rolls: usize,
    chances: usize,
}

impl World<'_> {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn name(&self, p: usize) -> String {
        self.players[p].name.clone()
    }
    fn npc(n: usize) -> String {
        format!("npc#{n}")
    }
    fn new_npc(&mut self, class: &'static str, id: i32, at: Loc) -> usize {
        self.npcs.push(Npc {
            class,
            id,
            at,
            respawn: true,
            aggressive: false,
            active: true,
            attacking: false,
            target: None,
        });
        self.npcs.len() - 1
    }
    /// FerociousBarbarianNPC's constructor: isRespawn and isAggressive.
    fn ferocious(&mut self, at: Loc) -> usize {
        let n = self.new_npc("FerociousBarbarianNPC", pyre::FEROCIOUS_SPIRIT, at);
        self.npcs[n].respawn = false;
        self.emit(json!(["npcRespawn", Self::npc(n), false]));
        self.npcs[n].aggressive = true;
        self.emit(json!(["npcAggressive", Self::npc(n), true]));
        n
    }
}

impl pyre::Host for World<'_> {
    type P = usize;
    type N = usize;
    fn attribute_int(&mut self, p: &usize, key: &str, default: i32) -> Result<i32> {
        Ok(*self.players[*p].ints.get(key).unwrap_or(&default))
    }
    fn set_attribute_int(&mut self, p: &usize, key: &str, value: i32) -> Result<()> {
        self.players[*p].ints.insert(key.into(), value);
        let name = self.name(*p);
        self.emit(json!(["setAttribute", name, key, value]));
        Ok(())
    }
    fn ferocious_attribute(&mut self, p: &usize) -> Result<Option<usize>> {
        Ok(self.players[*p].spirit)
    }
    fn set_ferocious_attribute(&mut self, p: &usize, npc: &usize) -> Result<()> {
        self.players[*p].spirit = Some(*npc);
        let name = self.name(*p);
        self.emit(json!([
            "setAttribute",
            name,
            pyre::ATTR_FEROCIOUS,
            Self::npc(*npc)
        ]));
        Ok(())
    }
    fn remove_ferocious_attribute(&mut self, p: &usize) -> Result<()> {
        self.players[*p].spirit = None;
        let name = self.name(*p);
        self.emit(json!(["removeAttribute", name, pyre::ATTR_FEROCIOUS]));
        Ok(())
    }
    fn in_inventory(&mut self, p: &usize, id: i32) -> Result<bool> {
        Ok(*self.players[*p].held.get(&id).unwrap_or(&0) >= 1)
    }
    fn amount_in_inventory(&mut self, p: &usize, id: i32) -> Result<i32> {
        Ok(*self.players[*p].held.get(&id).unwrap_or(&0))
    }
    fn remove_item(&mut self, p: &usize, id: i32) -> Result<bool> {
        let have = *self.players[*p].held.get(&id).unwrap_or(&0);
        let ok = have >= 1;
        if ok {
            self.players[*p].held.insert(id, have - 1);
        }
        let name = self.name(*p);
        self.emit(json!(["removeItem", name, id, 1, ok]));
        Ok(ok)
    }
    fn add_item_or_drop(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        *self.players[*p].held.entry(id).or_insert(0) += amount;
        let name = self.name(*p);
        self.emit(json!(["addItemOrDrop", name, id, amount]));
        Ok(())
    }
    fn send_dialogue(&mut self, p: &usize, text: &str) -> Result<()> {
        let name = self.name(*p);
        self.emit(json!(["sendDialogue", name, text]));
        Ok(())
    }
    fn send_message(&mut self, p: &usize, text: &str) -> Result<()> {
        let name = self.name(*p);
        self.emit(json!(["message", name, text]));
        Ok(())
    }
    fn hatchet(&mut self, p: &usize) -> Result<Option<Tool>> {
        let (name, hatchet) = (self.name(*p), self.players[*p].hatchet.clone());
        self.emit(json!(["getHatchet", name, hatchet]));
        Ok(hatchet.as_deref().and_then(Tool::named))
    }
    fn location(&mut self, p: &usize) -> Result<Loc> {
        Ok(self.players[*p].location)
    }
    fn used_locations(&mut self) -> &mut Vec<Loc> {
        &mut self.used
    }
    fn queue_ritual(&mut self, p: &usize, ritual: Ritual<usize>) -> Result<()> {
        let name = self.name(*p);
        self.emit(json!([
            "queueScript",
            name,
            0,
            "SOFT",
            false,
            "PyreSiteListener$ritual$1"
        ]));
        self.players[*p].ritual = Some(ritual);
        Ok(())
    }
    fn delay_script(&mut self, p: &usize, ticks: i32) -> Result<bool> {
        let name = self.name(*p);
        self.emit(json!(["delayScript", name, ticks]));
        Ok(false)
    }
    fn stop_executing(&mut self, p: &usize) -> Result<bool> {
        let name = self.name(*p);
        self.emit(json!(["stopExecuting", name]));
        Ok(true)
    }
    fn lock(&mut self, p: &usize, ticks: i32) -> Result<()> {
        let name = self.name(*p);
        self.emit(json!(["lock", name, ticks]));
        Ok(())
    }
    fn unlock(&mut self, p: &usize) -> Result<()> {
        let name = self.name(*p);
        self.emit(json!(["unlock", name]));
        Ok(())
    }
    fn animate(&mut self, p: &usize, anim: i32) -> Result<()> {
        let name = self.name(*p);
        self.emit(json!(["animate", name, anim, false]));
        Ok(())
    }
    fn reset_animator(&mut self, p: &usize) -> Result<()> {
        let name = self.name(*p);
        self.emit(json!(["resetAnimator", name]));
        Ok(())
    }
    fn animation_duration(&mut self, anim: i32) -> Result<i32> {
        Ok(self.state["durations"][anim.to_string()]
            .as_i64()
            .unwrap_or(0) as i32)
    }
    fn reward_xp(&mut self, p: &usize, skill: i32, xp: f64) -> Result<()> {
        let name = self.name(*p);
        self.emit(json!(["rewardXP", name, skill, xp]));
        Ok(())
    }
    fn scenery_add(&mut self, s: &Ship) -> Result<()> {
        self.emit(json!(["sceneryAdd", s.id, s.location, s.kind, s.rotation]));
        Ok(())
    }
    fn scenery_replace(&mut self, old: &Ship, new: &Ship) -> Result<()> {
        self.emit(json!([
            "sceneryReplace",
            old.id,
            old.location,
            new.id,
            new.location,
            new.kind,
            new.rotation
        ]));
        Ok(())
    }
    fn scenery_remove(&mut self, s: &Ship) -> Result<()> {
        self.emit(json!(["sceneryRemove", s.id, s.location]));
        Ok(())
    }
    fn scenery_add_site(&mut self, site: &Site) -> Result<()> {
        self.emit(json!([
            "sceneryAdd",
            pyre::PYRE_SITE,
            site.location,
            site.kind,
            site.rotation
        ]));
        Ok(())
    }
    fn scenery_id_at(&mut self, at: Loc) -> Result<Option<i32>> {
        let key = format!("{},{},{}", at[0], at[1], at[2]);
        let id = self.state["scenery"][key].as_i64().map(|v| v as i32);
        self.emit(json!(["getScenery", at, id]));
        Ok(id)
    }
    fn roll(&mut self, chance: i32) -> Result<bool> {
        let r = self.state["rolls"][self.rolls].as_bool().unwrap_or(false);
        self.rolls += 1;
        self.emit(json!(["roll", chance, r]));
        Ok(r)
    }
    fn chance_item(&mut self, rates: &[f64]) -> Result<Option<usize>> {
        let i = self.state["chance"][self.chances]
            .as_u64()
            .map(|v| v as usize);
        self.chances += 1;
        self.emit(json!(["getChanceItem", rates.len(), i]));
        Ok(i)
    }
    fn username(&mut self, p: &usize) -> Result<String> {
        Ok(self.name(*p))
    }
    fn send_news(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["sendNews", text]));
        Ok(())
    }
    fn finish_fremennik_hard(&mut self, p: &usize, task: i32) -> Result<()> {
        let name = self.name(*p);
        self.emit(json!(["finishTask", name, "FREMENNIK", "HARD", task]));
        Ok(())
    }
    fn spawn_peaceful(&mut self, p: &usize, at: Loc) -> Result<usize> {
        let n = self.new_npc("PeacefulBarbarianNPC", pyre::PEACEFUL_SPIRIT, at);
        self.npcs[n].respawn = false;
        self.emit(json!(["npcRespawn", Self::npc(n), false]));
        self.emit(json!([
            "npcInit",
            Self::npc(n),
            "PeacefulBarbarianNPC",
            pyre::PEACEFUL_SPIRIT,
            at
        ]));
        let name = self.name(*p);
        self.emit(json!(["face", Self::npc(n), name]));
        self.emit(json!(["animate", Self::npc(n), pyre::SPIRIT_ANIM, false]));
        Ok(n)
    }
    fn spawn_ferocious(&mut self, p: &usize, at: Loc) -> Result<usize> {
        let n = self.ferocious(at);
        self.npcs[n].target = Some(*p);
        self.emit(json!([
            "npcInit",
            Self::npc(n),
            "FerociousBarbarianNPC",
            pyre::FEROCIOUS_SPIRIT,
            at
        ]));
        self.emit(json!(["npcMoveStep", Self::npc(n)]));
        Ok(n)
    }
    fn npc_clear(&mut self, npc: &usize) -> Result<()> {
        self.emit(json!(["npcClear", Self::npc(*npc)]));
        Ok(())
    }
    fn npc_active(&mut self, npc: &usize) -> Result<bool> {
        Ok(self.npcs[*npc].active)
    }
    fn npc_location(&mut self, npc: &usize) -> Result<Loc> {
        Ok(self.npcs[*npc].at)
    }
    fn player_active(&mut self, p: &usize) -> Result<bool> {
        Ok(self.players[*p].active)
    }
    fn npc_attacking(&mut self, npc: &usize) -> Result<bool> {
        Ok(self.npcs[*npc].attacking)
    }
    fn npc_attack(&mut self, npc: &usize, p: &usize) -> Result<()> {
        let name = self.name(*p);
        self.emit(json!(["npcAttack", Self::npc(*npc), name]));
        Ok(())
    }
}

fn int(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

fn loc(v: &Value) -> Loc {
    [
        v[0].as_i64().unwrap() as i32,
        v[1].as_i64().unwrap() as i32,
        v[2].as_i64().unwrap() as i32,
    ]
}

/// `Scenery(id, Location(x, y, z), type, rotation)`: a negative rotation
/// gains 4.
fn site(op: &Value) -> Site {
    let a = &op["site"];
    let v = |k: usize| a[k].as_i64().unwrap() as i32;
    let mut rotation = v(5);
    if rotation < 0 {
        rotation += 4;
    }
    Site {
        location: [v(1), v(2), v(3)],
        kind: v(4),
        rotation,
    }
}

fn step(w: &mut World<'_>, op: &Value) -> Result<Value> {
    let p = op["player"].as_u64().unwrap_or(0) as usize;
    match op["op"].as_str().unwrap() {
        "define" => {
            w.emit(json!([
                "on",
                pyre::PYRE_SITE,
                "SCENERY",
                "[construct]",
                "PyreSiteListener$defineListeners$1"
            ]));
            w.emit(json!([
                "setDest",
                "SCENERY",
                format!("[{}]", pyre::PYRE_SITE),
                "[]",
                "PyreSiteListener$defineListeners$2"
            ]));
            w.defined = true;
            Ok(Value::Null)
        }
        "construct" => {
            if !w.defined {
                return Ok(json!("none"));
            }
            Ok(json!(pyre::construct(w, &p, site(op))?))
        }
        "dest" => {
            if !w.defined {
                return Ok(json!("none"));
            }
            Ok(json!(pyre::destination(&site(op))?))
        }
        "script" => {
            let Some(mut ritual) = w.players[p].ritual.clone() else {
                return Ok(json!("none"));
            };
            let result = pyre::ritual(w, &p, &mut ritual, int(op, "stage"));
            w.players[p].ritual = Some(ritual);
            Ok(json!(result?))
        }
        "spirit" => {
            let n = w.ferocious(loc(&op["at"]));
            w.npcs[n].active = op["active"].as_bool().unwrap_or(true);
            w.npcs[n].target = op["target"].as_u64().map(|t| t as usize);
            w.players[p].spirit = Some(n);
            Ok(json!(World::npc(n)))
        }
        "tick" => {
            let n = int(op, "npc") as usize;
            w.npcs[n].attacking = op["attacking"].as_bool().unwrap();
            let target = w.npcs[n].target;
            pyre::ferocious_tick(w, &n, target.as_ref())?;
            Ok(Value::Null)
        }
        "attackable" => {
            let n = int(op, "npc") as usize;
            let message = op["message"].as_bool().unwrap();
            let is_target = w.npcs[n].target == Some(p);
            match pyre::ferocious_attackable(w, &p, is_target, message)? {
                Some(answer) => Ok(json!(answer)),
                None => {
                    let name = w.name(p);
                    w.emit(json!(["super.isAttackable", World::npc(n), name, message]));
                    Ok(json!(true))
                }
            }
        }
        "death" => {
            let n = int(op, "npc") as usize;
            let name = w.name(p);
            w.emit(json!(["super.finalizeDeath", World::npc(n), name]));
            let is_target = w.npcs[n].target == Some(p);
            pyre::ferocious_death(w, &p, is_target)?;
            Ok(Value::Null)
        }
        "move" => {
            w.players[p].location = loc(&op["at"]);
            Ok(Value::Null)
        }
        "hold" => {
            w.players[p].held.insert(int(op, "id"), int(op, "amount"));
            Ok(Value::Null)
        }
        "active" => {
            w.players[p].active = op["active"].as_bool().unwrap();
            Ok(Value::Null)
        }
        "npc" => {
            let n = int(op, "npc") as usize;
            let Some(npc) = w.npcs.get(n) else {
                return Err(Error::Binding(format!(
                    "java.lang.IndexOutOfBoundsException: Index {n} out of bounds for length {}",
                    w.npcs.len()
                )));
            };
            Ok(json!({
                "class": npc.class,
                "id": npc.id,
                "at": npc.at,
                "respawn": npc.respawn,
                "aggressive": npc.aggressive,
            }))
        }
        "player" => {
            let player = &w.players[p];
            let inventory: serde_json::Map<String, Value> = player
                .held
                .iter()
                .filter(|(_, v)| **v != 0)
                .map(|(k, v)| (k.to_string(), json!(v)))
                .collect();
            let mut attributes: serde_json::Map<String, Value> = player
                .ints
                .iter()
                .map(|(k, v)| (k.clone(), json!(v)))
                .collect();
            if let Some(n) = player.spirit {
                attributes.insert(pyre::ATTR_FEROCIOUS.into(), json!(World::npc(n)));
            }
            Ok(json!({"inventory": inventory, "attributes": attributes}))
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
            ints: s["attributes"]
                .as_object()
                .map(|o| {
                    o.iter()
                        .map(|(k, v)| (k.clone(), v.as_i64().unwrap() as i32))
                        .collect()
                })
                .unwrap_or_default(),
            spirit: None,
            location: if s["location"].is_null() {
                [2506, 3517, 0]
            } else {
                loc(&s["location"])
            },
            hatchet: s["hatchet"].as_str().map(Into::into),
            active: s["active"].as_bool().unwrap_or(true),
            ritual: None,
        })
        .collect();
    let mut w = World {
        state,
        trace: vec![],
        players,
        npcs: vec![],
        used: vec![],
        defined: false,
        rolls: 0,
        chances: 0,
    };
    let mut out = vec![];
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let result = step(&mut w, op);
        let trace = std::mem::take(&mut w.trace);
        out.push(match result {
            Ok(v) => json!({"result": v, "trace": trace}),
            Err(Error::Null) => json!({"throws": "Null", "trace": trace}),
            Err(Error::IllegalArgument(m)) => {
                json!({"throws": format!("IllegalArgument: {m}"), "trace": trace})
            }
            Err(Error::Binding(e)) => json!({"throws": e, "trace": trace}),
        });
    }
    Value::Array(out)
}
