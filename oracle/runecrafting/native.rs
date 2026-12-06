//! Native replay of the runecrafting corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::runecrafting::{
    self as rc, ALTARS, Altar, Error, Kind, Loc, Node, RUINS, RUNES, Result, STAFFS, TALISMANS,
    TIARAS, WorldPulse, essence, plugin,
};
use serde_json::{Map, Value, json};

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    /// The pulses submitted, in order.
    pulses: Vec<WorldPulse<i32>>,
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
    fn slots(&mut self) -> &mut Vec<Value> {
        self.state["inventory"].as_array_mut().unwrap()
    }
    fn amount_of(&mut self, id: i32) -> i32 {
        self.slots()
            .iter()
            .filter(|s| s[0] == json!(id))
            .map(|s| s[1].as_i64().unwrap() as i32)
            .sum()
    }
}

impl rc::Host for World {
    /// The NPC's id.
    type Npc = i32;

    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn quest_repository_complete(&mut self, quest: &str) -> Result<bool> {
        self.emit(json!(["repositoryComplete", quest]));
        Ok(self.flag("questComplete"))
    }
    fn is_administrator(&mut self) -> Result<bool> {
        self.emit(json!(["rights"]));
        Ok(self.flag("admin"))
    }
    fn has_requirement(&mut self, quest: &str) -> Result<bool> {
        self.emit(json!(["hasRequirement", quest, true]));
        Ok(self.state["requirements"].get(quest) == Some(&Value::Bool(true)))
    }
    fn player_location(&mut self) -> Result<Loc> {
        self.emit(json!(["location"]));
        let at = self.state["location"].as_array().unwrap();
        Ok([0, 1, 2].map(|i| at[i].as_i64().unwrap() as i32))
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", "player", ticks]));
        Ok(())
    }
    fn unlock(&mut self) -> Result<()> {
        self.emit(json!(["unlock", "player"]));
        Ok(())
    }
    fn teleport(&mut self, to: Loc) -> Result<()> {
        self.emit(json!(["teleport", "player", to]));
        Ok(())
    }
    fn player_graphics(&mut self, id: i32, height: i32) -> Result<()> {
        self.emit(json!(["graphics", "player", id, height]));
        Ok(())
    }
    fn varp(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["getVarp", id]));
        let v = self.state["varps"].get(id.to_string());
        Ok(v.map_or(0, |v| v.as_i64().unwrap() as i32))
    }
    fn inventory_contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", id, amount]));
        Ok(self.amount_of(id) >= amount)
    }
    fn inventory_slot(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["getSlot", id]));
        let at = self.slots().iter().position(|s| s[0] == json!(id));
        Ok(at.map_or(-1, |i| i as i32))
    }
    fn inventory_item(&mut self, slot: i32) -> Result<Option<i32>> {
        self.emit(json!(["get", slot]));
        let slots = self.slots();
        if slot < 0 || slot as usize >= slots.len() {
            return Ok(None);
        }
        Ok(slots[slot as usize][0].as_i64().map(|v| v as i32))
    }
    fn item_charge(&mut self, slot: i32) -> Result<i32> {
        let s = &self.slots()[slot as usize];
        let (id, charge) = (s[0].clone(), s[2].as_i64().unwrap() as i32);
        self.emit(json!(["getCharge", id]));
        Ok(charge)
    }
    fn set_item_charge(&mut self, slot: i32, charge: i32) -> Result<()> {
        let s = &mut self.slots()[slot as usize];
        s[2] = json!(charge);
        let id = s[0].clone();
        self.emit(json!(["setCharge", id, charge]));
        Ok(())
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["remove", id, amount]));
        if self.amount_of(id) < amount {
            return Ok(false);
        }
        let mut left = amount;
        for s in self.slots().iter_mut() {
            if left <= 0 {
                break;
            }
            if s[0] != json!(id) {
                continue;
            }
            let have = s[1].as_i64().unwrap() as i32;
            let take = have.min(left);
            left -= take;
            if have == take {
                *s = Value::Null;
            } else {
                s[1] = json!(have - take);
            }
        }
        Ok(true)
    }
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["add", id, amount]));
        match self.slots().iter_mut().find(|s| s.is_null()) {
            Some(s) => {
                *s = json!([id, amount, 1000]);
                Ok(true)
            }
            None => Ok(false),
        }
    }
    fn reset_abyss(&mut self) -> Result<()> {
        self.emit(json!(["resetAbyss"]));
        self.state["abyss"].as_array_mut().unwrap().clear();
        Ok(())
    }
    fn has_abyss_charge(&mut self, index: i32) -> Result<bool> {
        self.emit(json!(["hasAbyssCharge", index]));
        Ok(self.state["abyss"]
            .as_array()
            .unwrap()
            .contains(&json!(index)))
    }
    fn set_abyss_charge(&mut self, index: i32) -> Result<()> {
        self.emit(json!(["setAbyssCharge", index]));
        self.state["abyss"]
            .as_array_mut()
            .unwrap()
            .push(json!(index));
        Ok(())
    }
    fn essence_teleporter(&mut self) -> Result<i32> {
        self.emit(json!(["essenceTeleporter"]));
        Ok(self.number("teleporter"))
    }
    fn set_essence_teleporter(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["setEssenceTeleporter", id]));
        self.state.insert("teleporter".into(), json!(id));
        Ok(())
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        if bound <= 0 {
            return Ok(0);
        }
        let v = self.state["draws"].as_array_mut().unwrap().remove(0);
        let v = v.as_i64().unwrap() as i32;
        self.emit(json!(["random", bound, v]));
        Ok(v)
    }
    fn dispatch_teleport(&mut self, npc: &i32, to: Loc) -> Result<()> {
        self.emit(json!([
            "dispatch",
            "TeleportEvent",
            "TELE_OTHER",
            "NPC",
            npc,
            to
        ]));
        Ok(())
    }
    fn global_audio(&mut self, at: Loc, id: i32, delay: i32, loops: i32) -> Result<()> {
        self.emit(json!(["globalAudio", at, id, delay, loops]));
        Ok(())
    }
    fn projectile_to_player(&mut self, _: &i32, id: i32) -> Result<()> {
        self.emit(json!(["projectile", ["entities", id]]));
        Ok(())
    }
    fn projectile_between(&mut self, from: Loc, to: Loc, id: i32, n: [i32; 6]) -> Result<()> {
        self.emit(json!([
            "projectile",
            [
                "locations",
                from,
                to,
                id,
                n[0],
                n[1],
                n[2],
                n[3],
                n[4],
                n[5]
            ]
        ]));
        Ok(())
    }
    fn submit(&mut self, pulse: WorldPulse<i32>) -> Result<()> {
        self.emit(json!(["submit", pulse.class(), pulse.delay()]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn npc_id(&mut self, npc: &i32) -> Result<i32> {
        self.emit(json!(["npcId"]));
        Ok(*npc)
    }
    fn npc_animate(&mut self, _: &i32, id: i32) -> Result<()> {
        self.emit(json!(["animate", "npc", id, "MID"]));
        Ok(())
    }
    fn npc_face_player(&mut self, _: &i32, ticks: i32) -> Result<()> {
        self.emit(json!(["faceTemporary", ticks]));
        Ok(())
    }
    fn npc_graphics(&mut self, _: &i32, id: i32, height: i32) -> Result<()> {
        self.emit(json!(["graphics", "npc", id, height]));
        Ok(())
    }
    fn npc_chat(&mut self, _: &i32, text: &str) -> Result<()> {
        self.emit(json!(["chat", text]));
        Ok(())
    }
    fn open_overlay(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["openOverlay", id]));
        Ok(())
    }
    fn close_interfaces(&mut self) -> Result<()> {
        self.emit(json!(["closeInterfaces"]));
        Ok(())
    }
    fn close_overlay(&mut self) -> Result<()> {
        self.emit(json!(["closeOverlay"]));
        Ok(())
    }
    fn minimap_state(&mut self, state: i32) -> Result<()> {
        self.emit(json!(["minimapState", state]));
        Ok(())
    }
    fn climb(&mut self, to: Loc) -> Result<()> {
        self.emit(json!(["climb", null, to]));
        Ok(())
    }
    fn run_craft_pulse(&mut self, _: &'static Altar) -> Result<()> {
        Err(Error::Binding(
            "the corpus has no craft-rune pulse yet".into(),
        ))
    }
}

fn int(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}

fn node(v: &Value) -> (Node, Option<i32>) {
    let n = v.as_array().unwrap();
    let id = int(&n[1]);
    match n[0].as_str().unwrap() {
        "scenery" => (
            Node {
                kind: Kind::Scenery,
                id,
                location: Some([int(&n[2]), int(&n[3]), int(&n[4])]),
            },
            None,
        ),
        "npc" => (
            Node {
                kind: Kind::Npc,
                id,
                location: None,
            },
            Some(id),
        ),
        _ => (
            Node {
                kind: Kind::Item,
                id,
                location: None,
            },
            None,
        ),
    }
}

fn name<T>(v: Option<&T>, f: impl Fn(&T) -> &'static str) -> Value {
    v.map_or(Value::Null, |v| json!(f(v)))
}

fn registrations(w: &mut World) {
    for r in plugin::registrations() {
        let row = match r {
            plugin::Registration::Define(class) => json!(["definePlugin", class]),
            plugin::Registration::Scenery(id, key) => {
                json!(["sceneryHandler", id, key, rc::PLUGIN_CLASS])
            }
            plugin::Registration::Npc(id, key) => json!(["npcHandler", id, key, rc::PLUGIN_CLASS]),
            plugin::Registration::Item(id, key) => {
                let class = if (5509..=5515).contains(&id) {
                    plugin::POUCH_CLASS
                } else {
                    rc::PLUGIN_CLASS
                };
                json!(["itemHandler", id, key, class])
            }
            plugin::Registration::UseWith(id) => json!(["addHandler", id, 2]),
        };
        w.emit(row);
    }
}

fn lookups(op: &Value) -> Value {
    let ids = |k: &str| -> Vec<i32> { op[k].as_array().unwrap().iter().map(int).collect() };
    let objects = ids("objects");
    let items = ids("items");
    let npcs = ids("npcs");
    json!({
        "altars": objects.iter().map(|&i| name(rc::altar_for_object(i), |a| a.name)).collect::<Vec<_>>(),
        "ruins": objects.iter().map(|&i| name(rc::ruins_for_object(i), |a| a.name)).collect::<Vec<_>>(),
        "talismans": items.iter().map(|&i| name(rc::talisman_for_item(i), |a| a.name)).collect::<Vec<_>>(),
        "tiaras": items.iter().map(|&i| name(rc::tiara_for_item(i), |a| a.name)).collect::<Vec<_>>(),
        "staffs": items.iter().map(|&i| name(rc::staff_for_item(i), |a| a.name)).collect::<Vec<_>>(),
        "runes": items.iter().map(|&i| name(rc::rune_for_item(i), |a| a.name)).collect::<Vec<_>>(),
        "wizards": npcs.iter().map(|&i| essence::WIZARDS[essence::for_npc(i)].name).collect::<Vec<_>>(),
    })
}

fn tables() -> Value {
    json!({
        "runes": RUNES.iter().map(|r| json!([r.name, r.item, r.level, bits(r.experience), r.multiple, r.is_normal()])).collect::<Vec<_>>(),
        "altars": ALTARS.iter().map(|a| json!([a.name, a.object, a.portal, a.rift, a.rune, name(a.ruin(), |r| r.name),
            name(a.talisman(), |r| r.name), name(a.tiara(), |r| r.name), name(a.staff(), |r| r.name), a.is_ourania()])).collect::<Vec<_>>(),
        "ruins": RUINS.iter().map(|r| json!([r.name, r.object_ids, r.base, r.end, name(r.talisman(), |t| t.name),
            name(r.tiara(), |t| t.name), name(r.staff(), |t| t.name)])).collect::<Vec<_>>(),
        "talismans": TALISMANS.iter().map(|t| json!([t.name, t.item, name(t.ruin(), |r| r.name), name(t.tiara(), |r| r.name),
            name(t.staff(), |r| r.name)])).collect::<Vec<_>>(),
        "tiaras": TIARAS.iter().map(|t| json!([t.name, t.item, bits(t.experience), name(rc::talisman_named(t.name), |r| r.name)])).collect::<Vec<_>>(),
        "staffs": STAFFS.iter().map(|t| json!([t.name, t.item, name(rc::talisman_named(t.name), |r| r.name)])).collect::<Vec<_>>(),
        "wizards": essence::WIZARDS.iter().map(|w| json!([w.name, w.npc, w.mask, w.location])).collect::<Vec<_>>(),
        "locations": essence::LOCATIONS,
    })
}

fn failure(e: Error) -> Value {
    match e {
        Error::Null => json!("Null"),
        Error::Cast => json!("Cast"),
        Error::Index => json!("Index"),
        Error::Binding(b) => panic!("binding failure in a replay: {b}"),
    }
}

/// Replays one case: each operation's result (or failure) and its log.
pub fn replay(case: &Value) -> Value {
    let mut w = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
        pulses: Vec::new(),
    };
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let result: Result<Value> = match op["op"].as_str().unwrap() {
            "registrations" => {
                registrations(&mut w);
                Ok(Value::Null)
            }
            "lookups" => Ok(lookups(op)),
            "tables" => Ok(tables()),
            "set" => {
                for (k, v) in op["state"].as_object().unwrap() {
                    w.state.insert(k.clone(), v.clone());
                }
                Ok(Value::Null)
            }
            "handle" => {
                let (n, npc) = node(&op["node"]);
                plugin::handle(&mut w, &n, npc.as_ref(), op["option"].as_str().unwrap())
                    .map(|b| json!(b))
            }
            "teleport" => essence::teleport(&mut w, &int(&op["npc"])).map(|_| Value::Null),
            "home" => {
                let (n, _) = node(&op["node"]);
                essence::home(&mut w, n.location.unwrap()).map(|_| Value::Null)
            }
            "pulse" => {
                let at = int(&op["pulse"]) as usize;
                let mut pulse = w.pulses[at].clone();
                let done = pulse.pulse(&mut w);
                w.pulses[at] = pulse;
                done.map(|b| json!(b))
            }
            other => panic!("unknown op {other}"),
        };
        let mut row = Map::new();
        match result {
            Ok(v) => {
                row.insert("result".into(), v);
            }
            Err(e) => {
                row.insert("throws".into(), failure(e));
            }
        }
        row.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        out.push(Value::Object(row));
    }
    Value::Array(out)
}
