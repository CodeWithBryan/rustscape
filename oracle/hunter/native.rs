//! Native replay of the hunter corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does (oracle/hunter/adapters/oracle/W.java), and every
//! recorded call is logged in the same form; each operation's result and
//! log must equal the original's.
use rs09_server::world::hunter::bnet::{self, BNetPulse};
use rs09_server::world::hunter::pitfall;
use rs09_server::world::hunter::tracking::{self, Tracker, TrailDefinition};
use rs09_server::world::hunter::{
    self as hunter, CatchPulse, Error, Host, Hunting, Loc, Placement, Result, SkillPulse, Target,
    Trap, Who, data,
};
use serde_json::{Map, Value, json};
use std::collections::{BTreeSet, HashMap};

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}
fn loc(v: &Value) -> Loc {
    let a = v.as_array().unwrap();
    [0, 1, 2].map(|i| a[i].as_i64().unwrap() as i32)
}
fn label(who: &Who<(), usize>) -> String {
    match who {
        Who::Player(()) => "player".into(),
        Who::Npc(n) => format!("n{n}"),
    }
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    sceneries: Vec<Placement>,
    placed: Vec<usize>,
    grounds: usize,
    attributes: HashMap<(String, String), i32>,
    npc_locations: Vec<Loc>,
    hunting: Hunting<(), usize>,
    pulse: Option<SkillPulse<usize, usize>>,
    world: Vec<CatchPulse<(), usize>>,
    /// The BNetPulse the pulse manager last ran (in place of `pulse`).
    bnet: Option<BNetPulse<usize>>,
    /// The handlers the plugins' newInstance and the listener registered.
    registered: BTreeSet<String>,
    jar_defined: bool,
    /// The pitfall listeners' player attributes (Integers and the clock
    /// stamps), the teased beast, the beasts' last pits, the collapse
    /// pulses (pit, updates so far) and whether defineListeners ran.
    pit_ints: HashMap<String, i32>,
    pit_stamps: HashMap<String, i64>,
    pit_npc: Option<usize>,
    last_pit: HashMap<usize, Loc>,
    collapses: Vec<(Loc, i32)>,
    pit_defined: bool,
    /// The tracking plugins by kind, the player's trail lists and Integer
    /// attributes, and the submitted reward pulses (kind, delay, updates so
    /// far, success).
    trackers: HashMap<String, Tracker>,
    trails: HashMap<String, Vec<TrailDefinition>>,
    track_ints: HashMap<String, i32>,
    rewards: Vec<(String, i32, i32, bool)>,
    /// The kind whose handler or pulse runs.
    track_kind: String,
}
impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    fn held(&self, id: i32) -> i32 {
        self.state["inv"]
            .get(id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32
    }
    fn npc(&self, n: usize) -> &Value {
        &self.state["npcs"][n]
    }
    fn place(&mut self, s: usize) {
        let at = self.sceneries[s];
        let sceneries = &self.sceneries;
        self.placed
            .retain(|o| !(sceneries[*o].location == at.location && sceneries[*o].kind == at.kind));
        self.placed.push(s);
    }
}

impl Host for World {
    type Player = ();
    type Npc = usize;
    type Scenery = usize;
    type Ground = usize;

    fn hunting(&mut self) -> &mut Hunting<(), usize> {
        &mut self.hunting
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.number("ticks"))
    }
    fn dev_mode(&mut self) -> Result<bool> {
        self.emit(json!(["devMode"]));
        Ok(self.state["dev"] == Value::Bool(true))
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        if max <= 0 {
            return Ok(0);
        }
        self.next_int(max)
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        let draws = self.state["draws"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Index);
        }
        let v = draws.remove(0).as_i64().unwrap() as i32;
        self.emit(json!(["random", bound, v]));
        Ok(v)
    }
    fn log_error(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["log", "ERR", message]));
        Ok(())
    }
    fn player_name(&mut self, _: &()) -> Result<String> {
        Ok(self.state["name"].as_str().unwrap().to_owned())
    }
    fn player_location(&mut self, _: &()) -> Result<Loc> {
        Ok(loc(&self.state["loc"]))
    }
    fn static_level(&mut self, who: &Who<(), usize>, skill: i32) -> Result<i32> {
        self.emit(json!(["staticLevel", label(who), skill]));
        Ok(self.state["levels"]
            .get(skill.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(1) as i32)
    }
    fn add_experience(&mut self, _: &(), skill: i32, xp: f64) -> Result<()> {
        self.emit(json!(["xp", skill, bits(xp), true]));
        Ok(())
    }
    fn message(&mut self, _: &(), text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn read_manager_attribute(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["getAttribute", "player", hunter::MANAGER_ATTRIBUTE]));
        Ok(())
    }
    fn set_manager_attribute(&mut self, _: &()) -> Result<()> {
        self.emit(json!([
            "setAttribute",
            "player",
            hunter::MANAGER_ATTRIBUTE,
            "HunterManager"
        ]));
        Ok(())
    }
    fn hook_tick(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["hook", "player", "TickEvent"]));
        Ok(())
    }
    fn contains(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", id, amount]));
        Ok(self.held(id) >= amount)
    }
    fn free_slots(&mut self, _: &()) -> Result<i32> {
        self.emit(json!(["freeSlots"]));
        Ok(self.number("free"))
    }
    fn remove_item(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let ok = self.held(id) >= amount;
        self.emit(json!(["remove", id, amount, ok]));
        if ok {
            let left = self.held(id) - amount;
            let inv = self.state["inv"].as_object_mut().unwrap();
            if left == 0 {
                inv.remove(&id.to_string());
            } else {
                inv.insert(id.to_string(), json!(left));
            }
        }
        Ok(ok)
    }
    fn add_item(&mut self, _: &(), id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["add", id, amount]));
        let total = self.held(id) + amount;
        self.state["inv"]
            .as_object_mut()
            .unwrap()
            .insert(id.to_string(), json!(total));
        Ok(())
    }
    fn equipped(&mut self, _: &(), id: i32) -> Result<bool> {
        self.emit(json!(["equipped", id]));
        Ok(self.state["equipment"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_i64() == Some(i64::from(id))))
    }
    fn force_animation(&mut self, _: &(), id: i32) -> Result<()> {
        self.emit(json!(["forceAnimation", "player", id]));
        Ok(())
    }
    fn reset_animation(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["animate", "player", -1, "HIGH"]));
        Ok(())
    }
    fn visualize(&mut self, _: &(), animation: i32, graphics: i32) -> Result<()> {
        self.emit(json!(["visualize", "player", animation, graphics]));
        Ok(())
    }
    fn positioned_graphic(&mut self, _: &(), id: i32, at: Loc) -> Result<()> {
        self.emit(json!(["positionedGraphic", id, 0, 0, at]));
        Ok(())
    }
    fn audio(&mut self, _: &(), id: i32, delay: i32, at: Option<Loc>, radius: i32) -> Result<()> {
        self.emit(json!(["audio", id, delay, 1, at, radius]));
        Ok(())
    }
    fn run_pulse(&mut self, p: &(), mut pulse: SkillPulse<usize, usize>) -> Result<()> {
        self.bnet = None;
        self.emit(json!(["run", "player"]));
        let started = pulse.start(self, p);
        let running = pulse.base.running;
        self.pulse = Some(pulse);
        started?;
        if running {
            self.emit(json!(["submit"]));
        }
        Ok(())
    }
    fn lock(&mut self, who: &Who<(), usize>, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", label(who), ticks]));
        Ok(())
    }
    fn walk_reset(&mut self, who: &Who<(), usize>) -> Result<()> {
        self.emit(json!(["walkReset", label(who)]));
        Ok(())
    }
    fn move_step(&mut self, who: &Who<(), usize>) -> Result<()> {
        self.emit(json!(["moveStep", label(who)]));
        Ok(())
    }
    fn face(&mut self, who: &Who<(), usize>, at: Loc) -> Result<()> {
        self.emit(json!(["face", label(who), at]));
        Ok(())
    }
    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        Ok(self.npc(*n)["id"].as_i64().unwrap() as i32)
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        Ok(self.npc_locations[*n])
    }
    fn npc_invisible(&mut self, n: &usize) -> Result<bool> {
        self.emit(json!(["invisible", format!("n{n}")]));
        Ok(self.npc(*n)["invisible"] == Value::Bool(true))
    }
    fn npc_clear_pulses(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["clearPulses", format!("n{n}")]));
        Ok(())
    }
    fn npc_finalize_death(&mut self, n: &usize, _: &()) -> Result<()> {
        self.emit(json!(["finalizeDeath", format!("n{n}"), "player"]));
        Ok(())
    }
    fn npc_set_hunter(&mut self, n: &usize, value: i32) -> Result<()> {
        self.emit(json!(["setAttribute", format!("n{n}"), "hunter", value]));
        self.attributes
            .insert((format!("n{n}"), "hunter".into()), value);
        Ok(())
    }
    fn npc_hunter(&mut self, n: &usize) -> Result<i32> {
        self.emit(json!(["getAttribute", format!("n{n}"), "hunter"]));
        Ok(*self
            .attributes
            .get(&(format!("n{n}"), "hunter".into()))
            .unwrap_or(&0))
    }
    fn npc_spawn(&mut self, n: &usize) -> Result<Loc> {
        Ok(loc(&self.npc(*n)["spawn"]))
    }
    fn npc_teleport_location(&mut self, n: &usize, at: Loc) -> Result<()> {
        self.emit(json!(["teleport", format!("n{n}"), at]));
        Ok(())
    }
    fn npc_base_destination(&mut self, n: &usize) -> Result<Option<Loc>> {
        self.emit(json!(["baseDestination", format!("n{n}")]));
        let v = &self.npc(*n)["base"];
        Ok((!v.is_null()).then(|| loc(v)))
    }
    fn npc_base_drops(&mut self, n: &usize, _: &()) -> Result<()> {
        self.emit(json!(["baseDrops", format!("n{n}")]));
        Ok(())
    }
    fn npc_walk_radius(&mut self, _: &usize) -> Result<i32> {
        Ok(11)
    }
    fn pathable_random(&mut self, n: &usize, radius: i32, center: Loc) -> Result<Loc> {
        self.emit(json!([
            "pathableRandom",
            format!("n{n}"),
            radius,
            center,
            3
        ]));
        Ok(loc(&self.npc(*n)["random"]))
    }
    fn send_graphics(&mut self, id: i32, at: Loc) -> Result<()> {
        self.emit(json!(["sendGraphics", id, at]));
        Ok(())
    }
    fn npc_teleport(&mut self, n: &usize, at: Loc) -> Result<()> {
        self.emit(json!(["teleportNpc", format!("n{n}"), at, "INSTANT"]));
        Ok(())
    }
    fn submit_catch(&mut self, pulse: CatchPulse<(), usize>) -> Result<()> {
        self.emit(json!(["submitWorld"]));
        self.world.push(pulse);
        Ok(())
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["duration", id]));
        Ok(self.state["durations"][id.to_string()].as_i64().unwrap() as i32)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.emit(json!(["itemName", id]));
        Ok(self.state["itemNames"]
            .get(id.to_string())
            .and_then(Value::as_str)
            .unwrap_or("null")
            .to_owned())
    }
    fn scenery_name(&mut self, id: i32) -> Result<String> {
        self.emit(json!(["sceneryName", id]));
        Ok(self.state["sceneryNames"]
            .get(id.to_string())
            .and_then(Value::as_str)
            .unwrap_or("null")
            .to_owned())
    }
    fn new_ground(&mut self, _: &(), id: i32, amount: i32, at: Loc) -> Result<usize> {
        let serial = self.grounds;
        self.grounds += 1;
        self.emit(json!(["newGround", serial, id, amount, at]));
        Ok(serial)
    }
    fn create_ground(&mut self, g: &usize) -> Result<()> {
        self.emit(json!(["createGround", g]));
        Ok(())
    }
    fn destroy_ground(&mut self, g: Option<&usize>) -> Result<()> {
        self.emit(json!(["destroyGround", g]));
        Ok(())
    }
    fn placement(&mut self, s: &usize) -> Result<Placement> {
        Ok(self.sceneries[*s])
    }
    fn same(&mut self, a: &usize, b: &usize) -> bool {
        a == b
    }
    fn new_scenery(&mut self, at: Placement) -> Result<usize> {
        // Scenery's constructor: Direction.get(rotation) throws past 7.
        if !(0..=7).contains(&at.rotation) {
            return Err(Error::Binding("Direction.get".into()));
        }
        self.sceneries.push(at);
        Ok(self.sceneries.len() - 1)
    }
    fn scenery_active(&mut self, s: &usize) -> Result<bool> {
        self.emit(json!(["active", s]));
        Ok(self.placed.contains(s))
    }
    fn add_scenery(&mut self, s: &usize) -> Result<usize> {
        let at = self.sceneries[*s];
        let made = self.new_scenery(at)?;
        self.emit(json!([
            "addScenery",
            made,
            s,
            at.id,
            at.location,
            at.rotation
        ]));
        self.place(made);
        Ok(made)
    }
    fn remove_scenery(&mut self, s: &usize) -> Result<bool> {
        let removed = match self.placed.iter().position(|o| o == s) {
            Some(i) => {
                self.placed.remove(i);
                true
            }
            None => false,
        };
        self.emit(json!(["removeScenery", s, removed]));
        Ok(removed)
    }
    fn object_at(&mut self, at: Loc) -> Result<Option<usize>> {
        let found = self
            .placed
            .iter()
            .copied()
            .find(|o| self.sceneries[*o].location == at);
        self.emit(json!(["objectAt", at, found]));
        Ok(found)
    }
    fn set_scenery_attribute(&mut self, s: &usize, key: &str, value: i32) -> Result<()> {
        self.emit(json!(["setAttribute", format!("s{s}"), key, value]));
        self.attributes.insert((format!("s{s}"), key.into()), value);
        Ok(())
    }
    fn scenery_attribute(&mut self, s: &usize, key: &str, default: i32) -> Result<i32> {
        self.emit(json!(["getAttribute", format!("s{s}"), key]));
        Ok(*self
            .attributes
            .get(&(format!("s{s}"), key.into()))
            .unwrap_or(&default))
    }
}

impl bnet::Host for World {
    type Player = ();
    type Npc = usize;
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.number("ticks"))
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        Host::random(self, max)
    }
    fn unseeded_next_int(&mut self, bound: i32) -> Result<i32> {
        // Not recorded: the JVM's own unseeded generator. The cases are
        // designed so that the outcome holds for any draw; this answers the
        // largest.
        Ok(bound - 1)
    }
    fn shuffle(&mut self, _: usize) -> Result<Vec<usize>> {
        Err(Error::Binding("no case reaches Collections.shuffle".into()))
    }
    fn level(&mut self, _: &(), skill: i32) -> Result<i32> {
        self.emit(json!(["level", "player", skill]));
        Ok(self.state["levels"]
            .get(skill.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(1) as i32)
    }
    fn add_experience(&mut self, p: &(), skill: i32, xp: f64) -> Result<()> {
        Host::add_experience(self, p, skill, xp)
    }
    fn message(&mut self, p: &(), text: &str) -> Result<()> {
        Host::message(self, p, text)
    }
    fn equipment_slot(&mut self, _: &(), slot: i32) -> Result<Option<i32>> {
        self.emit(json!(["equipmentSlot", slot]));
        if slot != bnet::SLOT_WEAPON {
            return Ok(None);
        }
        Ok(self
            .state
            .get("weapon")
            .and_then(Value::as_i64)
            .map(|v| v as i32))
    }
    fn equipped(&mut self, p: &(), id: i32) -> Result<bool> {
        Host::equipped(self, p, id)
    }
    fn contains(&mut self, p: &(), id: i32, amount: i32) -> Result<bool> {
        Host::contains(self, p, id, amount)
    }
    fn free_slots(&mut self, p: &()) -> Result<i32> {
        Host::free_slots(self, p)
    }
    fn remove_item(&mut self, p: &(), id: i32, amount: i32) -> Result<bool> {
        Host::remove_item(self, p, id, amount)
    }
    fn add_item(&mut self, p: &(), id: i32, amount: i32) -> Result<()> {
        Host::add_item(self, p, id, amount)
    }
    fn add_or_drop_inventory(&mut self, p: &(), id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["addOrDrop", id, amount]));
        Host::add_item(self, p, id, amount)
    }
    fn remove_item_api(&mut self, p: &(), id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["removeItem", "INVENTORY"]));
        Host::remove_item(self, p, id, amount)
    }
    fn add_item_or_drop(&mut self, p: &(), id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["addItemOrDrop", id, amount]));
        Host::add_item(self, p, id, amount)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Host::item_name(self, id)
    }
    fn npc_name(&mut self, id: i32) -> Result<String> {
        self.emit(json!(["npcName", id]));
        Ok(self.state["npcNames"]
            .get(id.to_string())
            .and_then(Value::as_str)
            .unwrap_or("null")
            .to_owned())
    }
    fn animate(&mut self, _: &(), id: i32) -> Result<()> {
        self.emit(json!(["animate", "player", id, "MID"]));
        Ok(())
    }
    fn graphics(&mut self, _: &(), id: i32) -> Result<()> {
        self.emit(json!(["graphics", "player", id]));
        Ok(())
    }
    fn audio(&mut self, p: &(), id: i32) -> Result<()> {
        Host::audio(self, p, id, 0, None, 8)
    }
    fn lock(&mut self, _: &(), ticks: i32) -> Result<()> {
        Host::lock(self, &Who::Player(()), ticks)
    }
    fn in_zone(&mut self, _: &(), name: &str) -> Result<bool> {
        self.emit(json!(["inZone", name]));
        Ok(self.state.get("zone").and_then(Value::as_str) == Some(name))
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Host::animation_duration(self, id)
    }
    fn run_pulse(&mut self, p: &(), mut pulse: BNetPulse<usize>) -> Result<()> {
        self.pulse = None;
        self.emit(json!(["run", "player"]));
        let started = pulse.start(self, p);
        let running = pulse.running;
        self.bnet = Some(pulse);
        started?;
        if running {
            self.emit(json!(["submit"]));
        }
        Ok(())
    }
    fn npc_invisible(&mut self, n: &usize) -> Result<bool> {
        Host::npc_invisible(self, n)
    }
    fn npc_active(&mut self, _: &usize) -> Result<bool> {
        Ok(true)
    }
    fn npc_dead(&mut self, n: &usize) -> Result<bool> {
        self.emit(json!(["isDead", format!("n{n}")]));
        Ok(self.npc(*n)["dead"] == Value::Bool(true))
    }
    fn npc_attribute(&mut self, n: &usize, key: &str, default: i32) -> Result<i32> {
        self.emit(json!(["getAttribute", format!("n{n}"), key]));
        Ok(*self
            .attributes
            .get(&(format!("n{n}"), key.to_owned()))
            .unwrap_or(&default))
    }
    fn npc_set_attribute(&mut self, n: &usize, key: &str, value: i32) -> Result<()> {
        self.emit(json!(["setAttribute", format!("n{n}"), key, value]));
        self.attributes
            .insert((format!("n{n}"), key.to_owned()), value);
        Ok(())
    }
    fn npc_finalize_death(&mut self, n: &usize, p: &()) -> Result<()> {
        Host::npc_finalize_death(self, n, p)
    }
    fn npc_move_step(&mut self, n: &usize) -> Result<()> {
        Host::move_step(self, &Who::Npc(*n))
    }
    fn has_clue(&mut self, _: &()) -> Result<bool> {
        self.emit(json!(["hasClue"]));
        Ok(self.state["hasClue"] == Value::Bool(true))
    }
    fn exclude_clues(&mut self, jar: usize) -> Result<()> {
        let slots = rs09_server::world::drop_tables::CLUE_SCROLL_SLOTS;
        self.emit(json!(["excluding", bnet::JARS[jar].name, slots]));
        Ok(())
    }
    fn roll(&mut self, jar: usize, excluded: bool) -> Result<Vec<(i32, i32)>> {
        self.emit(json!(["roll", bnet::JARS[jar].name, excluded]));
        Ok(self.state["loot"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| (p[0].as_i64().unwrap() as i32, p[1].as_i64().unwrap() as i32))
            .collect())
    }
}

fn bnet_table() -> Value {
    let types: Vec<Value> = bnet::BNET
        .iter()
        .map(|t| {
            let mut row = json!({
                "name": t.name,
                "class": if t.imp.is_some() { "ImplingNode" } else { "BNetNode" },
                "npcs": t.npcs,
                "levels": t.levels,
                "xp": t.experience.iter().map(|x| bits(*x)).collect::<Vec<_>>(),
                "graphics": t.graphics,
                "reward": [[t.reward, 1]],
            });
            if let Some(imp) = &t.imp {
                row["respawn"] = json!(imp.respawn);
                row["loot"] = imp
                    .loot
                    .iter()
                    .map(|(id, min, _, f)| json!([id, min, bits(f64::from(bnet::RATES[*f]))]))
                    .collect();
            }
            row
        })
        .collect();
    let implings: Vec<&str> = bnet::BNET
        .iter()
        .filter(|t| t.imp.is_some())
        .map(|t| t.name)
        .collect();
    json!({"types": types, "implings": implings})
}

fn jar_tables() -> Value {
    let jars: Vec<Value> = bnet::JARS
        .iter()
        .map(|j| {
            let slot = match j.clue {
                bnet::Clue::Easy => rs09_server::world::drop_tables::SLOT_CLUE_EASY,
                bnet::Clue::Medium => rs09_server::world::drop_tables::SLOT_CLUE_MEDIUM,
                bnet::Clue::Hard => rs09_server::world::drop_tables::SLOT_CLUE_HARD,
            };
            let mut entries: Vec<Value> = j
                .items
                .iter()
                .map(|(id, min, max, w)| json!([id, min, max, bits(*w), false]))
                .collect();
            entries.push(json!([slot, 1, 1, bits(j.clue_weight), false]));
            json!({"name": j.name, "jar": j.jar, "entries": entries})
        })
        .collect();
    json!({"jars": jars, "ids": bnet::jar_ids()})
}

fn items(list: &[(i32, i32)]) -> Value {
    list.iter().map(|(i, a)| json!([i, a])).collect()
}

fn table() -> Value {
    let traps: Vec<Value> = data::TRAPS
        .iter()
        .map(|t| {
            let s = t.setting();
            let nodes: Vec<Value> = t
                .nodes()
                .iter()
                .map(|n| {
                    let class = match n.class {
                        data::NodeClass::Plain => "TrapNode",
                        data::NodeClass::Box(_) => "BoxTrapNode",
                        data::NodeClass::Net(_) => "NetTrapNode",
                        data::NodeClass::Never => "Traps$1",
                        data::NodeClass::Grenwall => "Traps$2",
                    };
                    json!({"class": class, "npcIds": n.npc_ids, "level": n.level, "xp": bits(n.experience),
                           "objectIds": n.object_ids, "rewards": items(n.rewards)})
                })
                .collect();
            let setting = match s.class {
                data::SettingClass::Plain => "TrapSetting",
                data::SettingClass::MagicBox => "MagicBoxSetting",
                data::SettingClass::Deadfall => "DeadfallSetting",
                data::SettingClass::Net => "NetTrapSetting",
            };
            json!({"name": t.name(), "setting": setting, "nodeIds": s.node_ids, "items": items(s.items),
                   "objectIds": s.object_ids, "baitIds": s.bait_ids, "option": s.option, "level": s.level,
                   "failId": s.fail_id, "setup": s.setup_animation, "dismantle": s.dismantle_animation,
                   "objectTrap": s.object_trap, "nodes": nodes})
        })
        .collect();
    let nets: Vec<Value> = data::NET_TRAPS
        .iter()
        .map(|n| {
            json!([
                n.original, n.bent, n.failing, n.failed, n.catching, n.caught, n.net
            ])
        })
        .collect();
    json!({"traps": traps, "nets": nets, "npcIds": data::hunter_npc_ids()})
}

fn manager(world: &World) -> Result<usize> {
    world.hunting.manager_of(&()).ok_or(Error::Null)
}

fn wrappers(world: &mut World) -> Value {
    let Ok(m) = manager(world) else {
        return Value::Null;
    };
    let ids = world.hunting.managers[m].traps.clone();
    let mut all = Vec::new();
    for id in ids {
        let w = world.hunting.wrappers[&id].clone();
        let hook: Vec<Value> = world.hunting.hooks[w.kind.ordinal()]
            .iter()
            .find(|k| k.wrapper == id && w.hooked)
            .map(|k| k.locations.iter().map(|l| json!(l)).collect())
            .unwrap_or_default();
        all.push(
            json!({"type": w.kind.name(), "object": w.object, "secondary": w.secondary,
            "original": w.original_id, "ticks": w.ticks, "busy": w.busy_ticks, "smoked": w.smoked,
            "baited": w.baited, "failed": w.failed, "net": w.net.map(|n| n.name),
            "reward": w.reward.map_or(-1, |r| r as i64), "items": items(&w.items), "hook": hook}),
        );
    }
    let hooks: Vec<usize> = world.hunting.hooks.iter().map(Vec::len).collect();
    json!({"wrappers": all, "hooks": hooks})
}

fn target(world: &mut World, op: &Value) -> Result<Target<usize, usize>> {
    if let Some(id) = op.get("item") {
        return Ok(Target::Item(id.as_i64().unwrap() as i32));
    }
    if let Some(id) = op.get("ground") {
        let id = id.as_i64().unwrap() as i32;
        let at = loc(&op["at"]);
        let g = world.new_ground(&(), id, 1, at)?;
        return Ok(Target::Ground(g, id, at));
    }
    let s = op["object"].as_u64().unwrap() as usize;
    world.sceneries.get(s).ok_or(Error::Index)?;
    Ok(Target::Scenery(s))
}
fn target_id(world: &World, t: &Target<usize, usize>) -> i32 {
    match t {
        Target::Item(id) | Target::Ground(_, id, _) => *id,
        Target::Scenery(s) => world.sceneries[*s].id,
    }
}
fn wrapper_of(world: &mut World, object: usize) -> Result<u64> {
    world.sceneries.get(object).ok_or(Error::Index)?;
    let m = manager(world)?;
    hunter::get_wrapper(world, m, &object)?.ok_or(Error::Null)
}

fn step(world: &mut World, op: &Value) -> Result<Value> {
    let num = |k: &str| op[k].as_i64().unwrap() as i32;
    let object = || op["object"].as_u64().unwrap() as usize;
    match op["op"].as_str().unwrap() {
        "table" => Ok(table()),
        "set" => {
            for (key, value) in op["state"].as_object().unwrap() {
                world.state.insert(key.clone(), value.clone());
            }
            Ok(Value::Null)
        }
        "tick" => {
            let t = world.number("ticks") + num("n");
            world.state.insert("ticks".into(), json!(t));
            Ok(Value::Null)
        }
        "forNode" => {
            let t = target(world, op)?;
            Ok(Trap::for_node(target_id(world, &t)).map_or(Value::Null, |t| json!(t.name())))
        }
        "getNode" => {
            Ok(Trap::get_node(num("id")).map_or(Value::Null, |(t, n)| json!([t.name(), n])))
        }
        "gear" => hunter::gear_chance(world, &()).map(|v| json!(bits(v))),
        "limit" => {
            manager(world)?;
            hunter::maximum_traps(world, &()).map(|v| json!(v))
        }
        "login" => hunter::login(world, &()).map(|()| Value::Null),
        "logout" => hunter::logout(world, &()).map(|()| Value::Null),
        "process" => {
            let m = manager(world)?;
            hunter::process(world, m).map(|()| Value::Null)
        }
        "create" => {
            let t = target(world, op)?;
            let trap = Trap::for_node(target_id(world, &t)).ok_or(Error::Null)?;
            hunter::create(world, &(), trap, t).map(|()| Value::Null)
        }
        "dismantle" => {
            let id = world.sceneries.get(object()).ok_or(Error::Index)?.id;
            Trap::for_node(id).ok_or(Error::Null)?;
            hunter::dismantle(world, &(), &object()).map(|()| Value::Null)
        }
        "investigate" => {
            let id = world.sceneries.get(object()).ok_or(Error::Index)?.id;
            Trap::for_node(id).ok_or(Error::Null)?;
            hunter::investigate(world, &(), &object()).map(|()| Value::Null)
        }
        "smoke" => {
            let w = wrapper_of(world, object())?;
            hunter::smoke(world, w).map(|()| Value::Null)
        }
        "bait" => {
            let w = wrapper_of(world, object())?;
            hunter::bait(world, w, num("item")).map(|()| Value::Null)
        }
        "update" if world.bnet.is_some() => {
            let mut pulse = world.bnet.take().unwrap();
            let done = pulse.update(world, &());
            world.bnet = Some(pulse);
            done.map(|d| json!(d))
        }
        "stop" if world.bnet.is_some() => {
            let mut pulse = world.bnet.take().unwrap();
            let stopped = pulse.stop(world, &());
            world.bnet = Some(pulse);
            stopped.map(|()| Value::Null)
        }
        "update" => {
            let mut pulse = world.pulse.take().ok_or(Error::Null)?;
            let done = pulse.update(world, &());
            world.pulse = Some(pulse);
            done.map(|d| json!(d))
        }
        "stop" => {
            let mut pulse = world.pulse.take().ok_or(Error::Null)?;
            let stopped = pulse.stop(world, &());
            world.pulse = Some(pulse);
            stopped.map(|()| Value::Null)
        }
        "world" => {
            let pulses = std::mem::take(&mut world.world);
            let mut kept = Vec::new();
            let mut done = Vec::new();
            for mut p in pulses {
                let d = p.update(world)?;
                done.push(json!(d));
                if !d {
                    kept.push(p);
                }
            }
            kept.append(&mut world.world);
            world.world = kept;
            Ok(Value::Array(done))
        }
        "move" => {
            let n = num("npc") as usize;
            world.npc_locations[n] = loc(&op["to"]);
            hunter::npc_update_location(world, &n).map(|()| Value::Null)
        }
        "destination" => {
            let n = num("npc") as usize;
            hunter::npc_movement_destination(world, &n).map(|d| json!(d))
        }
        "drops" => {
            let n = num("npc") as usize;
            hunter::npc_handle_drops(world, &n, &()).map(|()| Value::Null)
        }
        "npcTick" => {
            let n = num("npc") as usize;
            world.emit(json!(["baseTick", format!("n{n}")]));
            hunter::npc_imp_roll(world, &n, 1000).map(|()| Value::Null)
        }
        "npcImpact" => {
            let n = num("npc") as usize;
            world.emit(json!(["baseCheckImpact", format!("n{n}")]));
            hunter::npc_imp_roll(world, &n, 10).map(|()| Value::Null)
        }
        "wrappers" => Ok(wrappers(world)),
        "useIds" => Ok(json!(hunter::use_with_ids())),
        "useWith" => {
            hunter::use_with_trap(world, &(), &object(), num("item")).map(|()| json!(true))
        }
        "bnetTable" => Ok(bnet_table()),
        "jarTables" => Ok(jar_tables()),
        "bnetInstall" => {
            for id in bnet::net_plugin_npcs() {
                world.registered.insert(format!(
                    "npc|option:catch|{id}|HunterPlugin$HunterNetPlugin"
                ));
            }
            world
                .registered
                .insert("itemGlobal|release|-1|HunterPlugin$HunterItemPlugin".into());
            for id in bnet::item_plugin_loot_ids() {
                world.registered.insert(format!(
                    "item|option:loot|{id}|HunterPlugin$HunterItemPlugin"
                ));
            }
            Ok(json!(world.registered))
        }
        "jarDefine" => {
            for id in bnet::jar_ids() {
                world.registered.insert(format!(
                    "listener.ITEM|loot|{id}|{}$defineListeners$1",
                    bnet::JAR_LISTENER_CLASS
                ));
            }
            world.jar_defined = true;
            Ok(json!(world.registered))
        }
        "catch" => {
            let n = num("npc") as usize;
            let id = world.npc(n)["id"].as_i64().unwrap() as i32;
            bnet::catch_npc(world, &(), &n, id).map(|b| json!(b))
        }
        "itemOption" => {
            let option = op["option"].as_str().unwrap();
            bnet::item_option(world, &(), num("item"), num("amount"), option).map(|b| json!(b))
        }
        "jarLoot" => {
            if !world.jar_defined {
                return Err(Error::Null);
            }
            bnet::jar_loot(world, &(), num("item"), num("amount")).map(|b| json!(b))
        }
        "pitDefine" => {
            world.pit_defined = true;
            for r in pitfall::registrations() {
                world.registered.insert(r);
            }
            Ok(json!(world.registered))
        }
        "pitDest" | "pitOn" => {
            let s = *world.sceneries.get(object()).ok_or(Error::Index)?;
            let option = op["option"].as_str().unwrap();
            if !world.pit_defined {
                return Err(Error::Null);
            }
            if op["op"] == "pitDest" {
                if !pitfall::DEST_IDS.contains(&s.id) || !pitfall::DEST_OPTIONS.contains(&option) {
                    return Err(Error::Null);
                }
                return pitfall::destination(world, &(), s.location).map(|l| json!(l));
            }
            if !pitfall::handles(s.id, option) {
                return Err(Error::Null);
            }
            pitfall::pit_option(world, &(), s.id, option, s.location).map(|b| json!(b))
        }
        "tease" => {
            let n = num("npc") as usize;
            let id = world.npc(n)["id"].as_i64().unwrap() as i32;
            if !world.pit_defined || !pitfall::BEAST_IDS.contains(&id) {
                return Err(Error::Null);
            }
            pitfall::tease(world, &(), &n).map(|b| json!(b))
        }
        "pulses" => {
            let mut done = Vec::new();
            for i in 0..num("n") {
                let mut k = 0;
                while k < world.collapses.len() {
                    world.collapses[k].1 += 1;
                    if world.collapses[k].1 >= pitfall::COLLAPSE_DELAY {
                        let (pit, _) = world.collapses.remove(k);
                        pitfall::collapse(world, &(), pit)?;
                        done.push(i);
                    } else {
                        k += 1;
                    }
                }
                let mut k = 0;
                while k < world.rewards.len() {
                    world.rewards[k].2 += 1;
                    if world.rewards[k].2 >= world.rewards[k].1 {
                        let (kind, _, _, success) = world.rewards.remove(k);
                        let t = world.trackers.get(&kind).ok_or(Error::Null)?.clone();
                        tracking::reward_pulse(world, &t, &(), success)?;
                        done.push(i);
                    } else {
                        k += 1;
                    }
                }
            }
            Ok(json!(done))
        }
        "place" => {
            world.npc_locations[num("npc") as usize] = loc(&op["to"]);
            Ok(Value::Null)
        }
        "attr" => {
            let key = op["key"].as_str().unwrap().to_owned();
            if op["kind"] == "long" {
                world.pit_stamps.insert(key, op["value"].as_i64().unwrap());
            } else {
                world.pit_ints.insert(key, num("value"));
            }
            Ok(Value::Null)
        }
        "npcAttr" => {
            world
                .last_pit
                .insert(num("npc") as usize, loc(&op["value"]));
            Ok(Value::Null)
        }
        "trackDefine" => {
            let kind = op["kind"].as_str().unwrap().to_owned();
            let mut t = Tracker::new(if kind == "polar" {
                tracking::Kind::Polar
            } else {
                tracking::Kind::Common
            });
            t.new_instance(world)?;
            let class = t.class().replace("content.global.skill.hunter.", "");
            for (id, option) in t.handlers() {
                world
                    .registered
                    .insert(format!("scenery|option:{option}|{id}|{class}"));
            }
            world.trackers.insert(kind, t);
            Ok(json!(world.registered))
        }
        "track" => {
            let kind = op["kind"].as_str().unwrap().to_owned();
            let t = world.trackers.get(&kind).ok_or(Error::Null)?.clone();
            let s = *world.sceneries.get(object()).ok_or(Error::Index)?;
            world.track_kind = kind;
            let option = op["option"].as_str().unwrap();
            tracking::handle(world, &t, &(), (s.id, s.location), option).map(|b| json!(b))
        }
        "trail" => {
            let kind = op["kind"].as_str().unwrap();
            let t = world.trackers.get(kind).ok_or(Error::Null)?;
            let show = |d: &TrailDefinition| {
                let l = |[x, y, z]: Loc| format!("[{x}, {y}, {z}]");
                format!(
                    "{} {} [varbit: {}] [{}] [inverted: {}]",
                    l(d.start),
                    l(d.end),
                    d.varbit,
                    d.kind.name(),
                    d.inverted
                )
            };
            Ok(json!({
                "trail": world.trails.get(t.attribute).map(|v| v.iter().map(show).collect::<Vec<_>>()),
                "index": world.track_ints.get(t.index_attribute),
                "linking": t.linking.iter().map(show).collect::<Vec<_>>(),
            }))
        }
        "pitNpc" => Ok(json!({
            "ids": pitfall::BEAST_IDS, "attackable": false, "ignorePlayer": true,
            "ignoreNpc": false, "walkRadius": pitfall::WALK_RADIUS
        })),
        other => panic!("unknown operation {other}"),
    }
}

impl tracking::Host for World {
    type Player = ();
    fn kotlin_random(&mut self, size: i32) -> Result<i32> {
        let draws = self.state["kdraws"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Index);
        }
        let v = draws.remove(0).as_i64().unwrap() as i32;
        self.emit(json!(["kotlinRandom", size, v]));
        Ok(v)
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        Host::next_int(self, bound)
    }
    fn trail(&mut self, _: &(), key: &str) -> Result<Option<Vec<TrailDefinition>>> {
        self.emit(json!(["getAttribute", "player", key]));
        Ok(self.trails.get(key).cloned())
    }
    fn set_trail(&mut self, _: &(), key: &str, trail: &[TrailDefinition]) -> Result<()> {
        self.emit(json!(["setAttribute", "player", key, "ArrayList"]));
        self.trails.insert(key.into(), trail.to_vec());
        Ok(())
    }
    fn sync_trail(&mut self, _: &(), key: &str, trail: &[TrailDefinition]) -> Result<()> {
        self.trails.insert(key.into(), trail.to_vec());
        Ok(())
    }
    fn int_attribute(&mut self, _: &(), key: &str, default: i32) -> Result<i32> {
        self.emit(json!(["getAttribute", "player", key]));
        Ok(*self.track_ints.get(key).unwrap_or(&default))
    }
    fn set_int_attribute(&mut self, _: &(), key: &str, value: i32) -> Result<()> {
        self.emit(json!(["setAttribute", "player", key, value]));
        self.track_ints.insert(key.into(), value);
        Ok(())
    }
    fn remove_attribute(&mut self, _: &(), key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", "player", key]));
        self.trails.remove(key);
        self.track_ints.remove(key);
        Ok(())
    }
    fn level(&mut self, p: &(), skill: i32) -> Result<i32> {
        bnet::Host::level(self, p, skill)
    }
    fn send_dialogue(&mut self, _: &(), text: &str) -> Result<()> {
        self.emit(json!(["dialogue", text]));
        Ok(())
    }
    fn log_warn(&mut self, _: &str, message: &str) -> Result<()> {
        self.emit(json!(["log", "WARN", message]));
        Ok(())
    }
    fn varp(&mut self, _: &(), varp: i32) -> Result<i32> {
        self.emit(json!(["getVarp", varp]));
        Ok(0)
    }
    fn set_varp(&mut self, _: &(), varp: i32, value: i32) -> Result<()> {
        self.emit(json!(["varp", varp, value, false]));
        Ok(())
    }
    fn set_varbit(&mut self, _: &(), varbit: i32, value: i32) -> Result<()> {
        self.emit(json!(["varbit", varbit, value, false]));
        Ok(())
    }
    fn equipment_contains(&mut self, p: &(), id: i32, _: i32) -> Result<bool> {
        Host::equipped(self, p, id)
    }
    fn inventory_contains(&mut self, p: &(), id: i32, amount: i32) -> Result<bool> {
        Host::contains(self, p, id, amount)
    }
    fn lock(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["lockForever", "player"]));
        Ok(())
    }
    fn unlock(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["unlock", "player"]));
        Ok(())
    }
    fn animate(&mut self, _: &(), id: i32) -> Result<()> {
        self.emit(json!(["animatorAnimate", "player", id]));
        Ok(())
    }
    fn audio(&mut self, p: &(), id: i32) -> Result<()> {
        Host::audio(self, p, id, 0, None, 8)
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Host::animation_duration(self, id)
    }
    fn submit_reward(&mut self, _: &(), delay: i32, success: bool) -> Result<()> {
        self.emit(json!(["submitWorld"]));
        let kind = self.track_kind.clone();
        self.rewards.push((kind, delay, 0, success));
        Ok(())
    }
    fn add_item(&mut self, p: &(), id: i32) -> Result<bool> {
        if self.state.get("full").and_then(Value::as_bool) == Some(true) {
            self.emit(json!(["addRefused", id, 1]));
            return Ok(false);
        }
        Host::add_item(self, p, id, 1)?;
        Ok(true)
    }
    fn create_ground(&mut self, _: &(), id: i32) -> Result<()> {
        self.emit(json!(["createGroundItem", id, 1]));
        Ok(())
    }
    fn add_experience(&mut self, _: &(), skill: i32, xp: f64) -> Result<()> {
        self.emit(json!(["xp", skill, bits(xp), false]));
        Ok(())
    }
}

impl pitfall::Host for World {
    type Player = ();
    type Npc = usize;
    fn level(&mut self, p: &(), skill: i32) -> Result<i32> {
        bnet::Host::level(self, p, skill)
    }
    fn message(&mut self, p: &(), text: &str) -> Result<()> {
        Host::message(self, p, text)
    }
    fn api_message(&mut self, _: &(), text: &str) -> Result<()> {
        self.emit(json!(["apiMessage", text]));
        Ok(())
    }
    fn maximum_traps(&mut self, p: &()) -> Result<i32> {
        self.emit(json!(["getAttribute", "player", hunter::MANAGER_ATTRIBUTE]));
        manager(self)?;
        hunter::maximum_traps(self, p)
    }
    fn int_attribute(&mut self, _: &(), key: &str, default: i32) -> Result<i32> {
        self.emit(json!(["getAttribute", "player", key]));
        Ok(*self.pit_ints.get(key).unwrap_or(&default))
    }
    fn set_int_attribute(&mut self, _: &(), key: &str, value: i32) -> Result<()> {
        self.emit(json!(["setAttribute", "player", key, value]));
        self.pit_ints.insert(key.into(), value);
        Ok(())
    }
    fn set_stamp(&mut self, _: &(), key: &str) -> Result<()> {
        self.emit(json!(["setAttribute", "player", key, "long"]));
        let now = self.state["now"].as_i64().unwrap();
        self.pit_stamps.insert(key.into(), now);
        Ok(())
    }
    fn stamp(&mut self, _: &(), key: &str) -> Result<i64> {
        self.emit(json!(["getAttribute", "player", key]));
        let now = self.state["now"].as_i64().unwrap();
        Ok(*self.pit_stamps.get(key).unwrap_or(&now))
    }
    fn now_millis(&mut self) -> Result<i64> {
        Ok(self.state["now"].as_i64().unwrap())
    }
    fn remove_attribute(&mut self, _: &(), key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", "player", key]));
        self.pit_ints.remove(key);
        self.pit_stamps.remove(key);
        Ok(())
    }
    fn contains(&mut self, p: &(), id: i32, amount: i32) -> Result<bool> {
        Host::contains(self, p, id, amount)
    }
    fn remove_item(&mut self, p: &(), id: i32, amount: i32) -> Result<bool> {
        Host::remove_item(self, p, id, amount)
    }
    fn add_item(&mut self, p: &(), id: i32, amount: i32) -> Result<()> {
        Host::add_item(self, p, id, amount)
    }
    fn free_slots(&mut self, p: &()) -> Result<i32> {
        Host::free_slots(self, p)
    }
    fn set_varbit(&mut self, _: &(), varbit: i32, value: i32) -> Result<()> {
        self.emit(json!(["varbit", varbit, value, false]));
        Ok(())
    }
    fn audio(
        &mut self,
        _: &(),
        id: i32,
        delay: i32,
        loops: i32,
        at: Option<Loc>,
        radius: i32,
    ) -> Result<()> {
        self.emit(json!(["audio", id, delay, loops, at, radius]));
        Ok(())
    }
    fn submit_collapse(&mut self, _: &(), pit: Loc) -> Result<()> {
        self.emit(json!(["submitWorld"]));
        self.collapses.push((pit, 0));
        Ok(())
    }
    fn player_location(&mut self, p: &()) -> Result<Loc> {
        Host::player_location(self, p)
    }
    fn force_jump(&mut self, _: &(), start: Loc, end: Loc, dir: pitfall::Dir) -> Result<()> {
        self.emit(json!([
            "forceMove",
            "player",
            start,
            end,
            pitfall::WALK_ANIMATION,
            pitfall::JUMP_ANIMATION,
            dir.name(),
            16
        ]));
        Ok(())
    }
    fn pitfall_npc(&mut self, _: &()) -> Result<Option<usize>> {
        self.emit(json!(["getAttribute", "player", pitfall::PITFALL_NPC]));
        Ok(self.pit_npc)
    }
    fn set_pitfall_npc(&mut self, _: &(), n: &usize) -> Result<()> {
        self.emit(json!([
            "setAttribute",
            "player",
            pitfall::PITFALL_NPC,
            "NPC"
        ]));
        self.pit_npc = Some(*n);
        Ok(())
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        Ok(self.npc_locations[*n])
    }
    fn npc_name(&mut self, n: &usize) -> Result<String> {
        let id = self.npc(*n)["id"].as_i64().unwrap();
        Ok(self.state["npcNames"]
            .get(id.to_string())
            .and_then(Value::as_str)
            .unwrap_or("null")
            .to_owned())
    }
    fn npc_last_pit(&mut self, n: &usize) -> Result<Option<Loc>> {
        self.emit(json!(["getAttribute", format!("n{n}"), pitfall::LAST_PIT]));
        Ok(self.last_pit.get(n).copied())
    }
    fn set_npc_last_pit(&mut self, n: &usize, pit: Loc) -> Result<()> {
        self.emit(json!([
            "setAttribute",
            format!("n{n}"),
            pitfall::LAST_PIT,
            "Location"
        ]));
        self.last_pit.insert(*n, pit);
        Ok(())
    }
    fn remove_npc_last_pit(&mut self, n: &usize) -> Result<()> {
        self.emit(json!([
            "removeAttribute",
            format!("n{n}"),
            pitfall::LAST_PIT
        ]));
        self.last_pit.remove(n);
        Ok(())
    }
    fn next_double(&mut self) -> Result<f64> {
        let draws = self.state["doubles"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Index);
        }
        let v = draws.remove(0).as_f64().unwrap();
        self.emit(json!(["randomDouble", bits(v)]));
        Ok(v)
    }
    fn teleport_npc(&mut self, n: &usize, to: Loc) -> Result<()> {
        self.emit(json!(["teleportNpc", format!("n{n}"), to, "INSTANT"]));
        Ok(())
    }
    fn npc_start_death(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["startDeath", format!("n{n}"), null]));
        Ok(())
    }
    fn npc_animate(&mut self, n: &usize, id: i32) -> Result<()> {
        self.emit(json!(["animate", format!("n{n}"), id, "HIGH"]));
        Ok(())
    }
    fn npc_attack(&mut self, n: &usize, _: &()) -> Result<()> {
        self.emit(json!(["attack", format!("n{n}"), "player"]));
        Ok(())
    }
    fn add_experience(&mut self, p: &(), skill: i32, xp: f64) -> Result<()> {
        Host::add_experience(self, p, skill, xp)
    }
    fn finish_task(&mut self, _: &(), diary: &str, level: i32, index: i32) -> Result<()> {
        self.emit(json!(["finishTask", diary, level, index]));
        Ok(())
    }
}

/// Replays one case and returns its results in the corpus's form.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let mut world = World {
        npc_locations: state["npcs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| loc(&n["loc"]))
            .collect(),
        state,
        trace: Vec::new(),
        sceneries: Vec::new(),
        placed: Vec::new(),
        grounds: 0,
        attributes: HashMap::new(),
        hunting: Hunting::default(),
        pulse: None,
        world: Vec::new(),
        bnet: None,
        registered: BTreeSet::new(),
        jar_defined: false,
        pit_ints: HashMap::new(),
        pit_stamps: HashMap::new(),
        pit_npc: None,
        last_pit: HashMap::new(),
        collapses: Vec::new(),
        pit_defined: false,
        trackers: HashMap::new(),
        trails: HashMap::new(),
        track_ints: HashMap::new(),
        rewards: Vec::new(),
        track_kind: String::new(),
    };
    for o in world.state["objects"].as_array().unwrap().clone() {
        let s = world
            .new_scenery(Placement {
                id: o["id"].as_i64().unwrap() as i32,
                location: loc(&o["loc"]),
                kind: 10,
                rotation: o["rot"].as_i64().unwrap() as i32,
            })
            .unwrap();
        world.place(s);
    }
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut result = Map::new();
        match step(&mut world, op) {
            Ok(value) => result.insert("result".into(), value),
            Err(Error::Index) => result.insert("throws".into(), json!("Index")),
            Err(Error::Null) => result.insert("throws".into(), json!("Null")),
            Err(Error::Cast) => result.insert("throws".into(), json!("Cast")),
            Err(Error::Arithmetic) => {
                result.insert("throws".into(), json!("java.lang.ArithmeticException"))
            }
            Err(Error::NoSuchElement) => {
                result.insert("throws".into(), json!("java.util.NoSuchElementException"))
            }
            Err(other) => panic!("binding failure: {other:?}"),
        };
        result.insert("trace".into(), Value::Array(world.trace.clone()));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
