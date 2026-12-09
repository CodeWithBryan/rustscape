//! Native replay of the hunter corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does (oracle/hunter/adapters/oracle/W.java), and every
//! recorded call is logged in the same form; each operation's result and
//! log must equal the original's.
use rs09_server::world::hunter::bnet::{self, BNetPulse};
use rs09_server::world::hunter::falconry::{self, FalconCatch};
use rs09_server::world::hunter::imp_box::{self, Exec, Step};
use rs09_server::world::hunter::implings::{self, Controller, Impling, SpawnType, Spawner};
use rs09_server::world::hunter::pitfall;
use rs09_server::world::hunter::puro::{self, CropCircle, Puro, ReleasePulse, WheatPulse};
use rs09_server::world::hunter::tracking::{self, Tracker, TrailDefinition};
use rs09_server::world::hunter::{
    self as hunter, CatchPulse, Error, Host, Hunting, Loc, Placement, Result, SkillPulse, Target,
    Trap, Who, data,
};
use serde_json::{Map, Value, json};
use std::collections::{BTreeSet, HashMap, HashSet};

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
    /// Falconry: whether the activity is registered, the catch pulse the
    /// pulse manager last ran, the falcons' return pulses, the NPCs made
    /// (their ids), the cleared NPCs and the falcons' attributes.
    falconry: bool,
    falcon_pulse: Option<falconry::CatchPulse<usize>>,
    falcons: Vec<falconry::ReturnPulse<usize>>,
    created: HashMap<usize, i32>,
    cleared: HashSet<usize>,
    falcon_owner: HashMap<usize, String>,
    falcon_catch: HashMap<usize, FalconCatch>,
    /// Implings: the controller's companion state, the NPCs' ids after a
    /// transform and their "transformTime" attributes.
    imp: Controller<usize>,
    imp_ids: HashMap<usize, i32>,
    imp_times: HashMap<usize, i32>,
    /// Puro-Puro: PuroPuroPlugin's and CropCircleController's statics,
    /// whether a plugin was made, the option handler defined and the crop
    /// listeners defined, the world pulser's pulses, the pulse the NPC's
    /// pulse manager last ran, the items the operations made (id, charge),
    /// the overlay, the saved exit and the defenders' captures (their jars).
    puro: Puro<usize>,
    crop: CropCircle<usize>,
    puro_made: bool,
    puro_option: bool,
    crop_defined: bool,
    puro_world: Vec<PuroPulse>,
    release: Option<(usize, ReleasePulse)>,
    puro_items: Vec<(i32, i32)>,
    overlay: bool,
    puro_exit: Option<Loc>,
    captures: HashMap<usize, i32>,
    /// ImpBoxListener: whether its listeners are defined, and the execs
    /// the last conversation kept (with its box).
    imp_defined: bool,
    imp_execs: Vec<Exec>,
    imp_box: i32,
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
    if let Some(result) = puro_step(world, op) {
        return result;
    }
    if let Some(result) = imp_step(world, op) {
        return result;
    }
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
        "update" if world.falcon_pulse.is_some() => {
            let mut pulse = world.falcon_pulse.take().unwrap();
            let done = pulse.update(world, &());
            world.falcon_pulse = Some(pulse);
            done.map(|d| json!(d))
        }
        "stop" if world.falcon_pulse.is_some() => {
            let mut pulse = world.falcon_pulse.take().unwrap();
            let stopped = pulse.stop(world, &());
            world.falcon_pulse = Some(pulse);
            stopped.map(|()| Value::Null)
        }
        "world" if !world.falcons.is_empty() => {
            let pulses = std::mem::take(&mut world.falcons);
            let mut kept = Vec::new();
            let mut done = Vec::new();
            for mut p in pulses {
                let d = p.update(world, &())?;
                done.push(json!(d));
                if !d {
                    kept.push(p);
                }
            }
            kept.append(&mut world.falcons);
            world.falcons = kept;
            Ok(Value::Array(done))
        }
        "implTables" => Ok(impling_tables()),
        "implRegister" => {
            // ImplingController.defineCommands (the behaviours' registration is id-based here).
            world.emit(json!(["defineCommand", "implings", "ADMIN"]));
            Ok(world.imp_state(Value::Null))
        }
        "implCycle" => {
            world.imp.next_cycle = op["n"].as_i64().unwrap() as i32;
            Ok(world.imp_state(Value::Null))
        }
        "implTicks" => {
            world.state.insert("ticks".into(), op["n"].clone());
            Ok(Value::Null)
        }
        "implTick" => {
            implings::controller_tick(world)?;
            Ok(world.imp_state(Value::Null))
        }
        "implClear" => {
            implings::clear_some(world, op["n"].as_u64().unwrap() as usize)?;
            Ok(world.imp_state(Value::Null))
        }
        "implGenerateAt" => {
            let kind = match op["type"].as_str().unwrap() {
                "Standard" => SpawnType::Standard,
                "LowTierOnly" => SpawnType::LowTierOnly,
                "MidTierOnly" => SpawnType::MidTierOnly,
                "HighTierOnly" => SpawnType::HighTierOnly,
                _ => SpawnType::HighPuroTierOnly,
            };
            implings::generate_spawners_at(world, loc(&op["at"]), kind)?;
            Ok(world.imp_state(Value::Null))
        }
        "implDeregister" => {
            let n = op["npc"].as_u64().unwrap() as usize;
            let r = implings::deregister(world, &n, op["graceful"] == json!(true))?;
            Ok(world.imp_state(json!(r)))
        }
        "implHook" => impling_hook(world, op),
        "falconTable" => Ok(Value::Array(
            FalconCatch::ALL
                .iter()
                .map(|c| {
                    json!([
                        c.name(),
                        c.npc(),
                        c.level(),
                        bits(c.experience()),
                        c.item(),
                        1,
                        FalconCatch::for_item(c.item()).map(FalconCatch::name)
                    ])
                })
                .collect(),
        )),
        "falconryRegister" => {
            falconry::activity_register(world)?;
            world.falconry = true;
            Ok(json!(world.registered))
        }
        "falconryStart" => {
            let login = op["login"].as_bool() == Some(true);
            falconry::activity_start(world, &(), login).map(|b| json!(b))
        }
        "falconryLeave" | "falconryEnter" | "falconryTeleport" | "falconryInteract"
        | "falconrySpawn" => {
            world.emit(json!(["getActivity", falconry::NAME]));
            if !world.falconry {
                return Err(Error::Null);
            }
            let who = match op["npc"].as_u64() {
                Some(n) => falconry::Who::Npc(n as usize),
                None => falconry::Who::Player(()),
            };
            match op["op"].as_str().unwrap() {
                "falconryLeave" => {
                    let logout = op["logout"].as_bool() == Some(true);
                    falconry::activity_leave(world, &who, logout).map(|b| json!(b))
                }
                "falconryEnter" => falconry::activity_enter(world, &who).map(|b| json!(b)),
                "falconryTeleport" => falconry::activity_teleport(world, &()).map(|b| json!(b)),
                "falconryInteract" => Ok(json!(falconry::activity_interact())),
                _ => Ok(Value::Null),
            }
        }
        "falconryOption" => {
            let n = op["npc"].as_u64().ok_or(Error::Null)? as usize;
            if n >= world.npc_locations.len() {
                return Err(Error::Index);
            }
            let option = op["option"].as_str().unwrap();
            falconry::handle(world, &(), &n, option).map(|b| json!(b))
        }
        "falconryWalk" => {
            let n = num("npc") as usize;
            let id = falconry::Host::npc_id(world, &n)?;
            let (a, b) = falconry::is_walk(Some(id));
            Ok(json!([a, b]))
        }
        "falconryEquipment" => {
            if !world.falconry {
                return Ok(json!("none"));
            }
            let event = op["event"].as_str().unwrap();
            falconry::equipment_event(world, &(), event).map(|b| json!(b))
        }
        "npcMove" => {
            let n = num("npc") as usize;
            world.npc_locations[n] = loc(&op["to"]);
            Ok(Value::Null)
        }
        "rename" => {
            world.state.insert("name".into(), op["to"].clone());
            Ok(Value::Null)
        }
        "piscBorders" => Ok(json!([falconry::AREA_BORDERS])),
        "piscLeave" => {
            let who = match op["npc"].as_u64() {
                Some(n) => falconry::Who::Npc(n as usize),
                None => falconry::Who::Player(()),
            };
            let logout = op["logout"].as_bool() == Some(true);
            falconry::area_leave(world, &who, logout).map(|()| Value::Null)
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

fn flabel(who: &falconry::Who<(), usize>) -> String {
    match who {
        falconry::Who::Player(()) => "player".into(),
        falconry::Who::Npc(n) => format!("n{n}"),
    }
}

impl World {
    fn equipment_ids(&mut self) -> &mut Vec<Value> {
        self.state["equipment"].as_array_mut().unwrap()
    }
    fn is_weapon(&self, id: i32) -> bool {
        self.state["weapon"].as_i64() == Some(i64::from(id))
    }
    fn take_equipped(&mut self, id: i32) -> bool {
        let ok = self
            .equipment_ids()
            .iter()
            .any(|v| v.as_i64() == Some(i64::from(id)));
        if ok {
            self.equipment_ids()
                .retain(|v| v.as_i64() != Some(i64::from(id)));
            if self.is_weapon(id) {
                self.state.remove("weapon");
            }
        }
        ok
    }
}

impl falconry::Host for World {
    type Player = ();
    type Npc = usize;

    fn put_npc_handler(&mut self, id: i32, key: &str, class: &str) -> Result<()> {
        let class = class.replace("content.global.skill.hunter.", "");
        self.registered.insert(format!("npc|{key}|{id}|{class}"));
        Ok(())
    }
    fn put_item_handler(&mut self, id: i32, key: &str, class: &str) -> Result<()> {
        let class = class.replace("content.global.skill.hunter.", "");
        self.registered.insert(format!("item|{key}|{id}|{class}"));
        Ok(())
    }
    fn define_plugin(&mut self, class: &str) -> Result<()> {
        self.emit(json!(["definePlugin", class]));
        match class {
            falconry::PLUGIN_CLASS => falconry::plugin_new_instance(self),
            falconry::EQUIPMENT_CLASS => falconry::equipment_new_instance(self),
            _ => Ok(()),
        }
    }
    fn activity_registered(&mut self, _: &str) -> Result<bool> {
        Ok(self.falconry)
    }
    fn get_activity(&mut self, name: &str) -> Result<bool> {
        self.emit(json!(["getActivity", name]));
        Ok(self.falconry)
    }
    fn unhandled_activity(&mut self, name: &str) -> Result<()> {
        self.emit(json!(["unhandledActivity", name]));
        Ok(())
    }
    fn zone_register(&mut self, name: &str, borders: [i32; 5]) -> Result<()> {
        self.emit(json!(["zoneRegister", name, borders]));
        Ok(())
    }
    fn activity_base_enter(&mut self, who: &falconry::Who<(), usize>) -> Result<bool> {
        self.emit(json!(["activityEnter", flabel(who), falconry::NAME]));
        self.emit(json!(["zoneEnter", flabel(who), falconry::NAME]));
        Ok(true)
    }
    fn activity_base_leave(
        &mut self,
        who: &falconry::Who<(), usize>,
        logout: bool,
    ) -> Result<bool> {
        self.emit(json!([
            "activityLeave",
            flabel(who),
            falconry::NAME,
            logout
        ]));
        self.emit(json!(["zoneLeave", flabel(who), falconry::NAME, logout]));
        Ok(true)
    }
    fn set_attribute_true(&mut self, _: &(), key: &str) -> Result<()> {
        self.emit(json!(["setAttribute", "player", key, true]));
        Ok(())
    }
    fn remove_attribute(&mut self, _: &(), key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", "player", key]));
        Ok(())
    }
    fn in_zone(&mut self, _: &(), name: &str) -> Result<bool> {
        self.emit(json!(["inZone", name]));
        Ok(self.state.get("zone").and_then(Value::as_str) == Some(name))
    }
    fn inventory_amount(&mut self, _: &(), id: i32) -> Result<i32> {
        self.emit(json!(["amount", id]));
        Ok(self.held(id))
    }
    fn inventory_remove(&mut self, p: &(), id: i32, amount: i32) -> Result<bool> {
        Host::remove_item(self, p, id, amount)
    }
    fn inventory_add(&mut self, p: &(), id: i32) -> Result<bool> {
        if self.state.get("full").and_then(Value::as_bool) == Some(true) {
            self.emit(json!(["addRefused", id, 1]));
            return Ok(false);
        }
        Host::add_item(self, p, id, 1)?;
        Ok(true)
    }
    fn free_slots(&mut self, p: &()) -> Result<i32> {
        Host::free_slots(self, p)
    }
    fn equipment_slot(&mut self, _: &(), slot: i32) -> Result<Option<i32>> {
        self.emit(json!(["equipmentSlot", slot]));
        let v = if slot == falconry::SLOT_WEAPON {
            self.state.get("weapon").and_then(Value::as_i64)
        } else {
            self.state
                .get("slots")
                .and_then(|s| s.get(slot.to_string()))
                .and_then(Value::as_i64)
        };
        Ok(v.map(|v| v as i32))
    }
    fn equipment_contains(&mut self, p: &(), id: i32) -> Result<bool> {
        Host::equipped(self, p, id)
    }
    fn equipment_remove(&mut self, _: &(), id: i32) -> Result<bool> {
        let ok = self.take_equipped(id);
        self.emit(json!(["unequip", id, ok]));
        Ok(ok)
    }
    fn equipment_add(&mut self, _: &(), id: i32, fire: bool, from_inventory: bool) -> Result<bool> {
        let ok = self.state.get("equipRefused").and_then(Value::as_bool) != Some(true);
        self.emit(json!(["equip", id, fire, from_inventory, ok]));
        if ok {
            self.equipment_ids().push(json!(id));
            let weapon = self
                .state
                .get("weaponItems")
                .and_then(Value::as_array)
                .is_some_and(|w| w.iter().any(|v| v.as_i64() == Some(i64::from(id))));
            if weapon {
                self.state.insert("weapon".into(), json!(id));
            }
        }
        Ok(ok)
    }
    fn remove_all(&mut self, _: &(), id: i32, equipment: bool) -> Result<bool> {
        let ok = if equipment {
            self.take_equipped(id)
        } else {
            let ok = self.held(id) > 0;
            self.state["inv"]
                .as_object_mut()
                .unwrap()
                .remove(&id.to_string());
            ok
        };
        let kind = if equipment { "EQUIPMENT" } else { "INVENTORY" };
        self.emit(json!(["removeAll", id, kind, ok]));
        Ok(ok)
    }
    fn username(&mut self, _: &()) -> Result<String> {
        Ok(self.state["name"].as_str().unwrap().to_string())
    }
    fn player_location(&mut self, _: &()) -> Result<Loc> {
        Ok(loc(&self.state["loc"]))
    }
    fn level(&mut self, _: &(), skill: i32) -> Result<i32> {
        self.emit(json!(["level", "player", skill]));
        Ok(self.state["levels"]
            .get(skill.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(1) as i32)
    }
    fn add_experience(&mut self, _: &(), skill: i32, xp: f64, player_mod: bool) -> Result<()> {
        self.emit(json!(["xp", skill, bits(xp), player_mod]));
        Ok(())
    }
    fn message(&mut self, _: &(), text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn send_dialogue(&mut self, _: &(), text: &str) -> Result<()> {
        self.emit(json!(["dialogue", text]));
        Ok(())
    }
    fn open_quick_falconry(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["openDialogue", falconry::MATTHIAS, [null, true]]));
        Ok(())
    }
    fn face(&mut self, _: &(), npc: Option<&usize>) -> Result<()> {
        self.emit(json!([
            "faceEntity",
            "player",
            npc.map(|n| format!("n{n}"))
        ]));
        Ok(())
    }
    fn face_temporary(&mut self, _: &(), npc: &usize, ticks: i32) -> Result<()> {
        self.emit(json!(["faceTemporary", "player", format!("n{npc}"), ticks]));
        Ok(())
    }
    fn walk_reset(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["walkReset", "player"]));
        Ok(())
    }
    fn lock(&mut self, _: &(), ticks: i32) -> Result<()> {
        self.emit(json!(["lock", "player", ticks]));
        Ok(())
    }
    fn unlock(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["unlock", "player"]));
        Ok(())
    }
    fn reset_animation(&mut self, p: &()) -> Result<()> {
        Host::reset_animation(self, p)
    }
    fn audio(
        &mut self,
        _: &(),
        id: i32,
        delay: i32,
        loops: i32,
        location: Option<Loc>,
        radius: i32,
    ) -> Result<()> {
        self.emit(json!(["audio", id, delay, loops, location, radius]));
        Ok(())
    }
    fn run_pulse(&mut self, p: &(), mut pulse: falconry::CatchPulse<usize>) -> Result<()> {
        self.emit(json!(["run", "player"]));
        let started = pulse.start(self, p);
        let running = pulse.running;
        self.falcon_pulse = Some(pulse);
        started?;
        if running {
            self.emit(json!(["submit"]));
        }
        Ok(())
    }
    fn hint_icon(&mut self, _: &(), npc: &usize) -> Result<i32> {
        self.emit(json!(["hintIcon", format!("n{npc}")]));
        Ok(self
            .state
            .get("hintSlot")
            .and_then(Value::as_i64)
            .unwrap_or(1) as i32)
    }
    fn remove_hint_icon(&mut self, _: &(), slot: i32) -> Result<()> {
        self.emit(json!(["removeHintIcon", slot]));
        Ok(())
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        self.npc_locations.get(*n).copied().ok_or(Error::Index)
    }
    fn npc_walk_reset(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["walkReset", format!("n{n}")]));
        Ok(())
    }
    fn npc_lock(&mut self, n: &usize, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", format!("n{n}"), ticks]));
        Ok(())
    }
    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        if let Some(id) = self.created.get(n) {
            return Ok(*id);
        }
        Ok(self.npc(*n)["id"].as_i64().ok_or(Error::Index)? as i32)
    }
    fn npc_active(&mut self, n: &usize) -> Result<bool> {
        Ok(!self.cleared.contains(n))
    }
    fn npc_finalize_death(&mut self, n: &usize, _: &()) -> Result<()> {
        self.emit(json!(["finalizeDeath", format!("n{n}"), "player"]));
        Ok(())
    }
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<usize> {
        let n = self.npc_locations.len();
        self.npc_locations.push(at);
        self.created.insert(n, id);
        self.emit(json!(["npcCreate", format!("n{n}"), id, at]));
        Ok(n)
    }
    fn npc_init(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["npcInit", format!("n{n}")]));
        Ok(())
    }
    fn npc_clear(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["npcClear", format!("n{n}")]));
        self.cleared.insert(*n);
        Ok(())
    }
    fn set_falcon_owner(&mut self, n: &usize, name: &str) -> Result<()> {
        self.emit(json!([
            "setAttribute",
            format!("n{n}"),
            "falcon:owner",
            name
        ]));
        self.falcon_owner.insert(*n, name.into());
        Ok(())
    }
    fn set_falcon_catch(&mut self, n: &usize, catch: FalconCatch) -> Result<()> {
        self.emit(json!([
            "setAttribute",
            format!("n{n}"),
            "falcon:catch",
            "FalconCatch"
        ]));
        self.falcon_catch.insert(*n, catch);
        Ok(())
    }
    fn falcon_owner(&mut self, n: &usize) -> Result<String> {
        self.emit(json!(["getAttribute", format!("n{n}"), "falcon:owner"]));
        Ok(self.falcon_owner.get(n).cloned().unwrap_or_default())
    }
    fn falcon_catch(&mut self, n: &usize) -> Result<Option<FalconCatch>> {
        self.emit(json!(["getAttribute", format!("n{n}"), "falcon:catch"]));
        Ok(self.falcon_catch.get(n).copied())
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<usize>> {
        self.emit(json!(["findNpc", id]));
        for n in 0..self.npc_locations.len() {
            if falconry::Host::npc_id(self, &n)? == id {
                return Ok(Some(n));
            }
        }
        Ok(None)
    }
    fn projectile(
        &mut self,
        source: &falconry::Who<(), usize>,
        victim: &falconry::Who<(), usize>,
        id: i32,
        start_height: i32,
        end_height: i32,
        delay: i32,
        speed: i32,
        angle: i32,
        distance: i32,
    ) -> Result<()> {
        self.emit(json!([
            "projectile",
            flabel(source),
            flabel(victim),
            id,
            start_height,
            end_height,
            delay,
            speed,
            angle,
            distance
        ]));
        Ok(())
    }
    fn submit_return(&mut self, _: &(), pulse: falconry::ReturnPulse<usize>) -> Result<()> {
        self.emit(json!(["submitWorld"]));
        self.falcons.push(pulse);
        Ok(())
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        Host::random(self, bound)
    }
    fn math_random(&mut self, max: i32) -> Result<i32> {
        let draws = self.state["mdraws"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Index);
        }
        let v = draws.remove(0).as_i64().unwrap() as i32;
        self.emit(json!(["mathRandom", max, v]));
        Ok(v)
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
fn impling_tables() -> Value {
    let mut all: Vec<Value> = Impling::ALL
        .iter()
        .map(|i| json!([i.name(), i.npc_id(), i.puro_id()]))
        .collect();
    for sp in Spawner::ALL {
        let mut row = vec![json!(sp.name()), json!(sp.npc_id())];
        let table = sp.table();
        for (i, w) in &table {
            row.push(json!(i.name()));
            row.push(json!(bits(*w)));
        }
        row.push(json!(bits(table.iter().fold(0.0, |a, (_, w)| a + w))));
        row.push(json!(Spawner::for_id(sp.npc_id()).map(|s| s.name())));
        all.push(Value::Array(row));
    }
    for (name, kind) in [
        ("Standard", SpawnType::Standard),
        ("LowTierOnly", SpawnType::LowTierOnly),
        ("MidTierOnly", SpawnType::MidTierOnly),
        ("HighTierOnly", SpawnType::HighTierOnly),
        ("HighPuroTierOnly", SpawnType::HighPuroTierOnly),
    ] {
        let mut row = vec![json!(name), json!(kind.spawn_rolls())];
        for (s, w) in kind.table() {
            row.push(json!(s.name()));
            row.push(json!(bits(w)));
        }
        all.push(Value::Array(row));
    }
    for ((kind, locations), name) in implings::spawn_locations()
        .into_iter()
        .zip(["StandardSpawns", "LowTierOnlySpawns"])
    {
        let kind = if kind == SpawnType::Standard {
            "Standard"
        } else {
            "LowTierOnly"
        };
        let mut row = vec![json!(name), json!(kind)];
        row.extend(locations.iter().map(|l| json!(l)));
        all.push(Value::Array(row));
    }
    all.push(json!(Impling::all_ids()));
    all.push(json!(
        Spawner::ALL.iter().map(|s| s.npc_id()).collect::<Vec<_>>()
    ));
    Value::Array(all)
}

/// NPCBehavior.forId(id)'s class name.
fn behaviour_name(id: i32) -> &'static str {
    if Impling::is_impling(id) {
        "ImplingBehavior"
    } else if Spawner::is_spawner(id) {
        "ImplingSpawnerBehavior"
    } else {
        "default"
    }
}

fn impling_hook(world: &mut World, op: &Value) -> Result<Value> {
    use implings::Host as _;
    let n = op["npc"].as_u64().unwrap() as usize;
    let id = world.npc_id_now(n);
    let impling = Impling::is_impling(id);
    let spawner = Spawner::is_spawner(id);
    let result = match op["hook"].as_str().unwrap() {
        "tick" => json!(if impling {
            implings::impling_tick(world, &n)?
        } else if spawner {
            implings::spawner_tick(world, &n)?
        } else {
            true
        }),
        "create" => {
            world.on_creation(n)?;
            Value::Null
        }
        "init" => {
            world.npc_init(&n)?;
            Value::Null
        }
        "respawn" => {
            if impling {
                implings::impling_on_respawn(world, &n)?;
            } else if spawner {
                implings::spawner_on_respawn(world, &n)?;
            }
            Value::Null
        }
        "death" => {
            if impling {
                implings::impling_on_death_finished(world, &n)?;
            }
            Value::Null
        }
        "drops" => {
            let mut drops = vec![(526, 1), (995, 10)];
            if impling {
                implings::impling_on_drop_table_rolled(&mut drops);
            }
            json!(drops.len())
        }
        "attack" => {
            let by = op["by"].as_u64().map(|b| b as usize);
            let style = match op["style"].as_str().unwrap() {
                "MELEE" => implings::Style::Melee,
                "RANGE" => implings::Style::Range,
                _ => implings::Style::Magic,
            };
            json!(if impling {
                implings::impling_can_be_attacked_by(
                    world,
                    &by,
                    style,
                    op["message"] == json!(true),
                )?
            } else {
                true
            })
        }
        "clip" => {
            if impling || spawner {
                let flag = world.number("clip");
                world.emit(json!(["clipping", 0, 2348, 3610, flag]));
                json!(implings::clipper_flag(flag))
            } else {
                Value::Null
            }
        }
        other => panic!("{other}"),
    };
    let mut st = world.imp_state(result);
    let now = world.npc_id_now(n);
    st["behavior"] = json!(behaviour_name(now));
    st["id"] = json!(now);
    Ok(st)
}

impl World {
    fn imp_state(&self, result: Value) -> Value {
        json!({
            "result": result,
            "cycle": self.imp.next_cycle,
            "active": self.imp.active.iter().map(|n| format!("n{n}")).collect::<Vec<_>>(),
        })
    }
    /// The NPC's id now: after a transform, else as made.
    fn npc_id_now(&self, n: usize) -> i32 {
        if let Some(id) = self.imp_ids.get(&n) {
            return *id;
        }
        if let Some(id) = self.created.get(&n) {
            return *id;
        }
        self.npc(n)["id"].as_i64().unwrap() as i32
    }
    fn npc_id_made(&self, n: usize) -> i32 {
        if let Some(id) = self.created.get(&n) {
            return *id;
        }
        self.npc(n)["id"].as_i64().unwrap() as i32
    }
    /// behavior.onCreation of the NPC's behaviour.
    fn on_creation(&mut self, n: usize) -> Result<()> {
        let id = self.npc_id_now(n);
        if Impling::is_impling(id) {
            implings::impling_on_creation(self, &n)
        } else if Spawner::is_spawner(id) {
            implings::spawner_on_creation(self, &n)
        } else {
            Ok(())
        }
    }
}

impl implings::Draws for World {
    fn shuffle_draw(&mut self, bound: i32) -> Result<i32> {
        let draws = self.state["sdraws"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Index);
        }
        let v = draws.remove(0).as_i64().unwrap() as i32;
        self.emit(json!(["shuffle", bound, v]));
        Ok(v)
    }
    fn random_double(&mut self, a: f64, b: f64) -> Result<f64> {
        let draws = self.state["doubles"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Index);
        }
        let v = draws.remove(0).as_f64().unwrap();
        self.emit(json!(["randomDouble", bits(v)]));
        let (min, max) = (a.min(b), a.max(b));
        Ok(min + (max - min) * v)
    }
}

impl implings::Host for World {
    type Npc = usize;
    /// The attacker: the player (None) or a case NPC.
    type Entity = Option<usize>;
    fn controller(&mut self) -> &mut Controller<usize> {
        &mut self.imp
    }
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<usize> {
        falconry::Host::npc_create(self, id, at)
    }
    fn npc_init(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["npcInit", format!("n{n}")]));
        self.on_creation(*n)
    }
    fn poof_clear(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["poofClear", format!("n{n}")]));
        Ok(())
    }
    fn npc_clear(&mut self, n: &usize) -> Result<()> {
        falconry::Host::npc_clear(self, n)
    }
    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        Ok(self.npc_id_now(*n))
    }
    fn original_id(&mut self, n: &usize) -> Result<i32> {
        Ok(self.npc_id_made(*n))
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        Ok(self.npc_locations[*n])
    }
    fn teleport_location(&mut self, n: &usize) -> Result<Option<Loc>> {
        self.emit(json!(["teleportLocation", format!("n{n}")]));
        Ok(self
            .state
            .get("npcs")
            .and_then(|a| a.get(*n))
            .and_then(|v| v.get("teleport"))
            .map(loc))
    }
    fn set_walks(&mut self, n: &usize, walks: bool) -> Result<()> {
        self.emit(json!(["walks", format!("n{n}"), walks]));
        Ok(())
    }
    fn set_never_walks(&mut self, n: &usize, never: bool) -> Result<()> {
        self.emit(json!(["neverWalks", format!("n{n}"), never]));
        Ok(())
    }
    fn set_walk_radius(&mut self, n: &usize, radius: i32) -> Result<()> {
        self.emit(json!(["walkRadius", format!("n{n}"), radius]));
        Ok(())
    }
    fn set_respawn_ticks(&mut self, n: &usize, ticks: i32) -> Result<()> {
        self.emit(json!(["respawnTicks", format!("n{n}"), ticks]));
        Ok(())
    }
    fn set_respawn(&mut self, n: &usize, respawn: bool) -> Result<()> {
        self.emit(json!(["respawn", format!("n{n}"), respawn]));
        Ok(())
    }
    fn set_invisible(&mut self, n: &usize, invisible: bool) -> Result<()> {
        self.emit(json!(["setInvisible", format!("n{n}"), invisible]));
        Ok(())
    }
    fn transform(&mut self, n: &usize, id: i32) -> Result<()> {
        self.emit(json!(["transform", format!("n{n}"), id]));
        self.imp_ids.insert(*n, id);
        Ok(())
    }
    fn re_transform(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["reTransform", format!("n{n}")]));
        self.imp_ids.remove(n);
        Ok(())
    }
    fn set_behaviour(&mut self, _: &usize, _: i32) -> Result<()> {
        // NPCBehavior.forId(id): the behaviour follows the id here.
        Ok(())
    }
    fn world_ticks(&mut self) -> Result<i32> {
        self.emit(json!(["worldTicks"]));
        Ok(self.number("ticks"))
    }
    fn int_attribute(&mut self, n: &usize, key: &str) -> Result<i32> {
        let label = format!("n{n}");
        self.emit(json!(["getAttribute", label, key]));
        let v = self.imp_times.get(n).copied().unwrap_or(0);
        self.emit(json!(["getAttribute", label, key, v]));
        Ok(v)
    }
    fn set_int_attribute(&mut self, n: &usize, key: &str, value: i32) -> Result<()> {
        let label = format!("n{n}");
        self.emit(json!(["setAttribute", label, key, value]));
        self.emit(json!(["setAttribute", label, key, value]));
        self.imp_times.insert(*n, value);
        Ok(())
    }
    fn remove_attribute(&mut self, n: &usize, key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", format!("n{n}"), key]));
        self.imp_times.remove(n);
        Ok(())
    }
    fn send_graphics(&mut self, id: i32, at: Option<Loc>) -> Result<()> {
        // Kotlin's non-null parameter check.
        let at = at.ok_or(Error::Null)?;
        self.emit(json!(["sendGraphics", id, at]));
        Ok(())
    }
    fn send_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        self.emit(json!(["chat", format!("n{n}"), text, -1]));
        Ok(())
    }
    fn roll(&mut self, chance: i32) -> Result<bool> {
        if chance <= 1 {
            return Ok(true);
        }
        Ok(Host::random(self, chance)? == 1)
    }
    fn log_error(&mut self, _: &str, message: &str) -> Result<()> {
        self.emit(json!(["log", "ERR", message]));
        Ok(())
    }
    fn is_player(&mut self, e: &Option<usize>) -> Result<bool> {
        Ok(e.is_none())
    }
    fn spell_book(&mut self, _: &Option<usize>) -> Result<i32> {
        let book = self
            .state
            .get("book")
            .and_then(Value::as_i64)
            .unwrap_or(192) as i32;
        self.emit(json!(["spellBook", book]));
        Ok(book)
    }
    fn spell_id(&mut self, _: &Option<usize>) -> Result<i32> {
        self.emit(json!(["spell"]));
        let spell = self.state.get("spell").and_then(Value::as_i64);
        spell.map(|s| s as i32).ok_or(Error::Null)
    }
    fn message(&mut self, _: &Option<usize>, text: &str) -> Result<()> {
        self.emit(json!(["apiMessage", text]));
        Ok(())
    }
}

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
        falconry: false,
        falcon_pulse: None,
        falcons: Vec::new(),
        created: HashMap::new(),
        cleared: HashSet::new(),
        falcon_owner: HashMap::new(),
        falcon_catch: HashMap::new(),
        imp: Controller::default(),
        imp_ids: HashMap::new(),
        imp_times: HashMap::new(),
        puro: Puro::default(),
        crop: CropCircle::default(),
        puro_made: false,
        puro_option: false,
        crop_defined: false,
        puro_world: Vec::new(),
        release: None,
        puro_items: Vec::new(),
        overlay: false,
        puro_exit: None,
        captures: HashMap::new(),
        imp_defined: false,
        imp_execs: Vec::new(),
        imp_box: 0,
    };
    world.overlay = world.state.get("overlay") == Some(&Value::Bool(true));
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

// ------------------------------------------------------------- Puro-Puro

/// A pulse on the world pulser of the Puro-Puro cases: PULSE (the wheat's,
/// whose state is the static [`Puro`]) or one wheat object's.
pub enum PuroPulse {
    Wheat,
    Set(WheatPulse<usize>),
}

fn plabel(who: &puro::Who<(), usize>) -> String {
    match who {
        puro::Who::Player(()) => "player".into(),
        puro::Who::Npc(n) => format!("n{n}"),
    }
}

impl World {
    fn puro_who(op: &Value) -> puro::Who<(), usize> {
        match op.get("npc").and_then(Value::as_u64) {
            Some(n) => puro::Who::Npc(n as usize),
            None => puro::Who::Player(()),
        }
    }
    /// The operation's node: the case NPC "npc", an item "item" (with its
    /// "charge", 1000 by default) or the scenery serial "object".
    fn puro_node(&mut self, op: &Value) -> Result<puro::Node<usize, usize, usize>> {
        if let Some(n) = op.get("npc").and_then(Value::as_u64) {
            let id = self.npc(n as usize)["id"].as_i64().unwrap() as i32;
            return Ok(puro::Node::Npc(n as usize, id));
        }
        if let Some(id) = op.get("item").and_then(Value::as_i64) {
            let charge = op.get("charge").and_then(Value::as_i64).unwrap_or(1000);
            self.puro_items.push((id as i32, charge as i32));
            return Ok(puro::Node::Item(self.puro_items.len() - 1, id as i32));
        }
        let s = op["object"].as_u64().unwrap() as usize;
        let id = self.sceneries.get(s).ok_or(Error::Index)?.id;
        Ok(puro::Node::Scenery(s, id))
    }
    fn puro_wheat(&self) -> Value {
        let sets: Vec<Value> = self
            .puro
            .wheat
            .iter()
            .map(|s| {
                json!([
                    s.next_whilt,
                    s.busy_ticks,
                    s.removed,
                    s.rot,
                    s.objects[0],
                    s.objects[1]
                ])
            })
            .collect();
        json!({"sets": sets, "running": self.puro.running})
    }
    fn crop_state(&self, result: Value) -> Value {
        json!({
            "result": result,
            "name": self.crop.current_name,
            "next": self.crop.next_circle,
            "active": self.crop.active,
        })
    }
    /// Runs the static Puro state against the world.
    fn with_puro<T>(
        &mut self,
        f: impl FnOnce(&mut Puro<usize>, &mut World) -> Result<T>,
    ) -> Result<T> {
        let mut state = std::mem::take(&mut self.puro);
        let out = f(&mut state, self);
        self.puro = state;
        out
    }
    fn with_crop<T>(
        &mut self,
        f: impl FnOnce(&mut CropCircle<usize>, &mut World) -> Result<T>,
    ) -> Result<T> {
        let mut state = std::mem::take(&mut self.crop);
        let out = f(&mut state, self);
        self.crop = state;
        out
    }
    /// One pass of the world pulser over the pulses submitted so far (a
    /// pulse submitted during the pass waits for the next).
    fn puro_world_pass(&mut self) -> Result<Value> {
        let pulses = std::mem::take(&mut self.puro_world);
        let mut kept = Vec::new();
        let mut done = Vec::new();
        for mut p in pulses {
            let d = match &mut p {
                PuroPulse::Wheat => self.with_puro(|s, w| s.pulse_update(w))?,
                PuroPulse::Set(set) => set.update(self)?,
            };
            done.push(json!(d));
            if !d {
                kept.push(p);
            }
        }
        let added = std::mem::take(&mut self.puro_world);
        kept.extend(added);
        self.puro_world = kept;
        Ok(Value::Array(done))
    }
}

impl puro::Host for World {
    type Player = ();
    type Npc = usize;
    type Scenery = usize;
    type Item = usize;

    fn set_zone_uid(&mut self, uid: i32) -> Result<()> {
        self.emit(json!(["zoneUid", uid]));
        Ok(())
    }
    fn register_region(&mut self, region: i32) -> Result<()> {
        self.emit(json!(["registerRegion", region]));
        Ok(())
    }
    fn define_plugin(&mut self, class: &str) -> Result<()> {
        self.emit(json!(["definePlugin", class]));
        if class == puro::OPTION_CLASS {
            self.puro_option = true;
            puro::option_new_instance(self)?;
        }
        Ok(())
    }
    fn put_npc_handler(&mut self, id: i32, key: &str) -> Result<()> {
        self.registered
            .insert(format!("npc|{key}|{id}|{}", puro::OPTION_CLASS));
        Ok(())
    }
    fn put_item_handler(&mut self, id: i32, key: &str) -> Result<()> {
        self.registered
            .insert(format!("item|{key}|{id}|{}", puro::OPTION_CLASS));
        Ok(())
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.number("ticks"))
    }
    fn api_ticks(&mut self) -> Result<i32> {
        self.emit(json!(["worldTicks"]));
        Ok(self.number("ticks"))
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        Host::random(self, bound)
    }
    fn random_double(&mut self, max: f64) -> Result<f64> {
        let draws = self.state["tdoubles"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Index);
        }
        let v = draws.remove(0).as_f64().unwrap();
        self.emit(json!(["threadRandom", bits(max), bits(v)]));
        Ok(v)
    }
    fn kotlin_random(&mut self, size: i32) -> Result<i32> {
        let draws = self.state["kdraws"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Index);
        }
        let v = draws.remove(0).as_i64().unwrap() as i32;
        self.emit(json!(["kotlinRandom", size, v]));
        Ok(v)
    }
    fn borders_random_loc(&mut self, b: [i32; 4]) -> Result<Loc> {
        self.emit(json!(["randomLoc", [b[0], b[1], b[2], b[3], 0]]));
        Ok(loc(&self.state["randomLoc"]))
    }
    fn new_scenery(&mut self, id: i32, at: Loc, kind: i32, rotation: i32) -> Result<usize> {
        Host::new_scenery(
            self,
            Placement {
                id,
                location: at,
                kind,
                rotation,
            },
        )
    }
    fn scenery_add(&mut self, object: &usize) -> Result<()> {
        Host::add_scenery(self, object).map(|_| ())
    }
    fn scenery_remove(&mut self, object: &usize) -> Result<bool> {
        Host::remove_scenery(self, object)
    }
    fn scenery_location(&mut self, object: &usize) -> Result<Loc> {
        Ok(self.sceneries[*object].location)
    }
    fn object_at(&mut self, at: Loc) -> Result<bool> {
        Host::object_at(self, at).map(|o| o.is_some())
    }
    fn animate_scenery(&mut self, object: &usize, id: i32) -> Result<()> {
        self.emit(json!(["animateScenery", object, id]));
        Ok(())
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Host::animation_duration(self, id)
    }
    fn submit_wheat_pulse(&mut self) -> Result<()> {
        self.emit(json!(["submitWorld"]));
        self.puro_world.push(PuroPulse::Wheat);
        Ok(())
    }
    fn submit_world_pulse(&mut self, pulse: WheatPulse<usize>) -> Result<()> {
        self.emit(json!(["submitWorld"]));
        self.puro_world.push(PuroPulse::Set(pulse));
        Ok(())
    }
    fn send_news(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["news", message]));
        Ok(())
    }
    fn base_enter(&mut self, e: &puro::Who<(), usize>) -> Result<bool> {
        self.emit(json!(["zoneEnter", plabel(e), puro::ZONE]));
        Ok(true)
    }
    fn base_leave(&mut self, e: &puro::Who<(), usize>, logout: bool) -> Result<bool> {
        self.emit(json!(["zoneLeave", plabel(e), puro::ZONE, logout]));
        Ok(true)
    }
    fn minimap_state(&mut self, _: &(), state: i32) -> Result<()> {
        self.emit(json!(["minimapState", state]));
        Ok(())
    }
    fn close_interface(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["closeInterface"]));
        Ok(())
    }
    fn close_overlay(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["closeOverlay"]));
        self.overlay = false;
        Ok(())
    }
    fn has_overlay(&mut self, _: &()) -> Result<bool> {
        self.emit(json!(["getOverlay"]));
        Ok(self.overlay)
    }
    fn open_overlay(&mut self, _: &(), id: i32) -> Result<()> {
        self.emit(json!(["openOverlay", id]));
        self.overlay = true;
        Ok(())
    }
    fn in_zone(&mut self, _: &(), name: &str) -> Result<bool> {
        self.emit(json!(["inZone", name]));
        Ok(self.state.get("zone").and_then(Value::as_str) == Some(name))
    }
    fn player_location(&mut self, p: &()) -> Result<Loc> {
        Host::player_location(self, p)
    }
    fn static_level(&mut self, _: &(), skill: i32) -> Result<i32> {
        Host::static_level(self, &Who::Player(()), skill)
    }
    fn message(&mut self, p: &(), text: &str) -> Result<()> {
        Host::message(self, p, text)
    }
    fn api_message(&mut self, _: &(), text: &str) -> Result<()> {
        self.emit(json!(["apiMessage", text]));
        Ok(())
    }
    fn send_dialogue(&mut self, _: &(), lines: &[&str]) -> Result<()> {
        self.emit(json!(["dialogue", lines.join("|")]));
        Ok(())
    }
    fn api_send_dialogue(&mut self, _: &(), message: &str) -> Result<()> {
        self.emit(json!(["apiDialogue", message]));
        Ok(())
    }
    fn inventory_contains(&mut self, p: &(), id: i32, amount: i32) -> Result<bool> {
        Host::contains(self, p, id, amount)
    }
    fn inventory_contains_item(&mut self, p: &(), id: i32) -> Result<bool> {
        Host::contains(self, p, id, 1)
    }
    fn inventory_add(&mut self, p: &(), id: i32) -> Result<bool> {
        Host::add_item(self, p, id, 1).map(|()| true)
    }
    fn inventory_remove(&mut self, p: &(), item: &usize) -> Result<bool> {
        let id = self.puro_items[*item].0;
        Host::remove_item(self, p, id, 1)
    }
    fn api_remove_item(&mut self, p: &(), id: i32) -> Result<bool> {
        self.emit(json!(["removeItem", "INVENTORY"]));
        Host::remove_item(self, p, id, 1)
    }
    fn set_attribute_true(&mut self, _: &(), key: &str) -> Result<()> {
        self.emit(json!(["setAttribute", "player", key, true]));
        Ok(())
    }
    fn set_location_attribute(&mut self, _: &(), key: &str, at: Loc) -> Result<()> {
        let plain = key.trim_start_matches("/save:");
        self.emit(json!(["setAttribute", "player", key, "Location"]));
        self.emit(json!(["setAttribute", "player", plain, "Location"]));
        self.puro_exit = Some(at);
        Ok(())
    }
    fn location_attribute(&mut self, _: &(), key: &str, default: Loc) -> Result<Loc> {
        let plain = key.trim_start_matches("/save:");
        self.emit(json!(["getAttribute", "player", plain]));
        self.emit(json!(["getAttribute", "player", key, "Location"]));
        Ok(self.puro_exit.unwrap_or(default))
    }
    fn lock(&mut self, _: &(), ticks: i32) -> Result<()> {
        Host::lock(self, &Who::Player(()), ticks)
    }
    fn animate(&mut self, _: &(), id: i32) -> Result<()> {
        self.emit(json!(["animate", "player", id, "MID"]));
        Ok(())
    }
    fn force_move(
        &mut self,
        _: &(),
        start: Loc,
        dest: Loc,
        sa: i32,
        da: i32,
        anim: i32,
    ) -> Result<()> {
        self.emit(json!(["forceMove", start, dest, sa, da, null, anim, false]));
        Ok(())
    }
    fn teleport_puro(&mut self, _: &(), to: Loc) -> Result<bool> {
        self.emit(json!(["teleportNpc", "player", to, "PURO_PURO"]));
        Ok(true)
    }
    fn open_elnock_shop(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["openShop"]));
        Ok(())
    }
    fn item_charge(&mut self, item: &usize) -> Result<i32> {
        Ok(self.puro_items[*item].1)
    }
    fn set_item_charge(&mut self, item: &usize, charge: i32) -> Result<()> {
        self.emit(json!(["setCharge", charge]));
        self.puro_items[*item].1 = charge;
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Host::item_name(self, id)
    }
    fn set_walks(&mut self, n: &usize, walks: bool) -> Result<()> {
        self.emit(json!(["walks", format!("n{n}"), walks]));
        Ok(())
    }
    fn set_never_walks(&mut self, n: &usize, never: bool) -> Result<()> {
        self.emit(json!(["neverWalks", format!("n{n}"), never]));
        Ok(())
    }
    fn set_walk_radius(&mut self, n: &usize, radius: i32) -> Result<()> {
        self.emit(json!(["walkRadius", format!("n{n}"), radius]));
        Ok(())
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        Ok(self.npc_locations[*n])
    }
    fn next_capture_tick(&mut self, n: &usize) -> Result<i32> {
        let key = "next-capture-tick";
        let v = *self
            .attributes
            .get(&(format!("n{n}"), key.into()))
            .unwrap_or(&0);
        self.emit(json!(["getAttribute", format!("n{n}"), key]));
        self.emit(json!(["getAttribute", format!("n{n}"), key, v]));
        Ok(v)
    }
    fn set_next_capture_tick(&mut self, n: &usize, tick: i32) -> Result<()> {
        let key = "next-capture-tick";
        for _ in 0..2 {
            self.emit(json!(["setAttribute", format!("n{n}"), key, tick]));
        }
        self.attributes.insert((format!("n{n}"), key.into()), tick);
        Ok(())
    }
    fn set_capture(&mut self, n: &usize, _: &(), jar: i32) -> Result<()> {
        for _ in 0..2 {
            self.emit(json!([
                "setAttribute",
                format!("n{n}"),
                "capture-target",
                "Player"
            ]));
        }
        for _ in 0..2 {
            self.emit(json!([
                "setAttribute",
                format!("n{n}"),
                "capture-item",
                "Item"
            ]));
        }
        self.captures.insert(*n, jar);
        Ok(())
    }
    fn capture(&mut self, n: &usize) -> Result<(Option<()>, Option<i32>)> {
        let jar = self.captures.get(n).copied();
        let target = jar.map(|_| "Player");
        self.emit(json!(["getAttribute", format!("n{n}"), "capture-target"]));
        self.emit(json!([
            "getAttribute",
            format!("n{n}"),
            "capture-target",
            target
        ]));
        self.emit(json!(["getAttribute", format!("n{n}"), "capture-item"]));
        self.emit(json!([
            "getAttribute",
            format!("n{n}"),
            "capture-item",
            jar.map(|_| "Item")
        ]));
        Ok((jar.map(|_| ()), jar))
    }
    fn local_players(&mut self, at: Loc, distance: i32) -> Result<Vec<()>> {
        self.emit(json!(["localPlayers", at, distance]));
        Ok(if self.state.get("near") == Some(&Value::Bool(true)) {
            vec![()]
        } else {
            Vec::new()
        })
    }
    fn submit_release_pulse(&mut self, n: &usize, pulse: ReleasePulse) -> Result<()> {
        self.emit(json!(["run", format!("n{n}")]));
        self.emit(json!(["submit"]));
        self.release = Some((*n, pulse));
        Ok(())
    }
    fn npc_face(&mut self, n: &usize, _: &()) -> Result<()> {
        self.emit(json!(["faceEntity", format!("n{n}"), "player"]));
        Ok(())
    }
    fn npc_animate(&mut self, n: &usize, id: i32) -> Result<()> {
        self.emit(json!(["animatorAnimate", format!("n{n}"), id]));
        Ok(())
    }
    fn npc_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        self.emit(json!(["chat", format!("n{n}"), text, -1]));
        Ok(())
    }
    fn npc_reset_face(&mut self, n: &usize) -> Result<()> {
        let at = self.npc_locations[*n];
        self.emit(json!(["faceEntity", format!("n{n}"), null]));
        self.emit(json!(["face", format!("n{n}"), at]));
        Ok(())
    }
    fn ground_create(&mut self, id: i32, at: Loc, _: &()) -> Result<()> {
        self.emit(json!(["createGroundAt", id, 1, at, "player"]));
        Ok(())
    }
}

/// The Puro-Puro operations (group 10); `None` for any other.
fn puro_step(world: &mut World, op: &Value) -> Option<Result<Value>> {
    let kind = op["op"].as_str().unwrap();
    if let Err(e) = puro_needs_plugin(world, op) {
        return Some(Err(e));
    }
    Some(match kind {
        "puroDefine" => {
            world.puro_made = true;
            world
                .with_puro(|s, w| s.new_instance(w))
                .map(|()| json!(world.registered))
        }
        "puroNew" => {
            world.puro_made = true;
            Ok(Value::Null)
        }
        "puroConfigure" => world.with_puro(|s, w| s.configure(w)).map(|()| Value::Null),
        "puroWheat" => Ok(world.puro_wheat()),
        "puroEnter" => {
            let who = World::puro_who(op);
            world.with_puro(|s, w| s.enter(w, &who)).map(|b| json!(b))
        }
        "puroLeave" => {
            let who = World::puro_who(op);
            let logout = op.get("logout") == Some(&Value::Bool(true));
            world
                .with_puro(|s, w| s.leave(w, &who, logout))
                .map(|b| json!(b))
        }
        "puroInteract" => (|| {
            let target = match op.get("target").and_then(Value::as_u64) {
                Some(n) => {
                    let id = world.npc(n as usize)["id"].as_i64().unwrap() as i32;
                    puro::Node::Npc(n as usize, id)
                }
                None => world.puro_node(op)?,
            };
            let by = match op.get("by").and_then(Value::as_u64) {
                Some(n) => puro::Who::Npc(n as usize),
                None => puro::Who::Player(()),
            };
            world
                .with_puro(|s, w| s.interact(w, &by, &target))
                .map(|b| json!(b))
        })(),
        "puroWorld" => world.puro_world_pass(),
        "puroOption" => (|| {
            if !world.puro_option {
                return Err(Error::Null);
            }
            let node = world.puro_node(op)?;
            let walk = puro::option_is_walk(&node);
            let option = op["option"].as_str().unwrap();
            let result = puro::option_handle(world, &(), &node, option)?;
            let mut out = json!({"walk": walk, "walkPlain": false, "result": result});
            if let puro::Node::Item(i, _) = node {
                out["charge"] = json!(world.puro_items[i].1);
            }
            Ok(out)
        })(),
        "puroUpdate" => (|| {
            let (n, mut pulse) = world.release.take().ok_or(Error::Null)?;
            let done = pulse.update(world, &n);
            world.release = Some((n, pulse));
            done.map(|b| json!(b))
        })(),
        "cropTick" => world
            .with_crop(|s, w| s.tick(w))
            .map(|()| world.crop_state(Value::Null)),
        "cropDefine" => {
            for key in [
                "listener.SCENERY|enter|24991|content.minigame.puropuro.CropCircleController$defineListeners$1",
                "listener.SCENERY|leave|25014|content.minigame.puropuro.CropCircleController$defineListeners$2",
                "listener.SCENERY|quick-leave|25014|content.minigame.puropuro.CropCircleController$defineListeners$2",
            ] {
                world.registered.insert(key.into());
            }
            world.crop_defined = true;
            Ok(json!(world.registered))
        }
        "cropInteract" => (|| {
            let s = op["object"].as_u64().unwrap() as usize;
            let id = world.sceneries.get(s).ok_or(Error::Index)?.id;
            let option = op["option"].as_str().unwrap();
            if !world.crop_defined {
                return Err(Error::Null);
            }
            let result = match (id, option) {
                (puro::CIRCLE_CENTER, "enter") => puro::circle_enter(world, &())?,
                (puro::PURO_EXIT, "leave" | "quick-leave") => puro::circle_leave(world, &())?,
                _ => return Err(Error::Null),
            };
            Ok(world.crop_state(json!(result)))
        })(),
        "cropLogin" => world
            .with_crop(|s, w| s.login(w, &()))
            .map(|()| Value::Null),
        "defHook" => {
            let n = op["npc"].as_u64().unwrap() as usize;
            match op["hook"].as_str().unwrap() {
                "create" => puro::defender_on_creation(world, &n).map(|()| Value::Null),
                _ => puro::defender_tick(world, &n).map(|b| json!(b)),
            }
        }
        _ => return None,
    })
}

/// The operations that need the plugin made (a NullPointerException otherwise).
fn puro_needs_plugin(world: &World, op: &Value) -> Result<()> {
    let kind = op["op"].as_str().unwrap();
    let needs = matches!(
        kind,
        "puroConfigure" | "puroEnter" | "puroLeave" | "puroInteract"
    );
    if needs && !world.puro_made {
        return Err(Error::Null);
    }
    Ok(())
}

impl imp_box::Host for World {
    type Player = ();
    fn message(&mut self, _: &(), text: &str) -> Result<()> {
        self.emit(json!(["apiMessage", text]));
        Ok(())
    }
    fn interface_text(&mut self, _: &(), text: &str, iface: i32, child: i32) -> Result<()> {
        self.emit(json!(["interfaceText", text, iface, child]));
        Ok(())
    }
    fn open_interface(&mut self, _: &(), id: i32) -> Result<()> {
        self.emit(json!(["openInterface", id]));
        Ok(())
    }
    fn close_interface(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["closeInterface"]));
        Ok(())
    }
    fn open_box_dialogue(&mut self, _: &(), box_id: i32) -> Result<()> {
        let npc = format!("npc:{}", imp_box::IMP);
        self.emit(json!(["openDialogue", "ImpBoxDialogueFile", box_id, [npc]]));
        Ok(())
    }
    fn iface_settings(
        &mut self,
        _: &(),
        settings: i32,
        child: i32,
        iface: i32,
        from: i32,
        to: i32,
    ) -> Result<()> {
        self.emit(json!(["ifaceSettings", settings, child, iface, from, to]));
        Ok(())
    }
    fn inventory_slot(&mut self, _: &(), slot: i32) -> Result<Option<imp_box::Item>> {
        self.emit(json!(["invSlot", slot]));
        Ok(self
            .state
            .get("invSlots")
            .and_then(|s| s.get(slot.to_string()))
            .map(|v| imp_box::Item {
                id: v[0].as_i64().unwrap() as i32,
                amount: v[1].as_i64().unwrap() as i32,
            }))
    }
    fn examine(&mut self, id: i32) -> Result<String> {
        self.emit(json!(["examine", id]));
        Ok(self.state["examines"]
            .get(id.to_string())
            .and_then(Value::as_str)
            .unwrap_or("null")
            .to_owned())
    }
    fn teleblocked(&mut self, _: &()) -> Result<bool> {
        self.emit(json!(["teleBlocked"]));
        Ok(self.state.get("teleblocked") == Some(&Value::Bool(true)))
    }
    fn bankable(&mut self, id: i32) -> Result<bool> {
        self.emit(json!(["itemConfig", id, "bankable"]));
        let un = self.state.get("unbankable").and_then(Value::as_array);
        Ok(!un.is_some_and(|a| a.iter().any(|v| v.as_i64() == Some(id as i64))))
    }
    fn ironman_mode(&mut self, _: &()) -> Result<imp_box::IronmanMode> {
        self.emit(json!(["ironmanMode"]));
        Ok(match self.state.get("ironman").and_then(Value::as_str) {
            Some("STANDARD") => imp_box::IronmanMode::Standard,
            Some("HARDCORE") => imp_box::IronmanMode::Hardcore,
            Some("ULTIMATE") => imp_box::IronmanMode::Ultimate,
            _ => imp_box::IronmanMode::None,
        })
    }
    fn in_combat(&mut self, _: &()) -> Result<bool> {
        self.emit(json!(["inCombat"]));
        Ok(self.state.get("combat") == Some(&Value::Bool(true)))
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        self.next_int(bound)
    }
    fn skull_level(&mut self, _: &()) -> Result<i32> {
        self.emit(json!(["skullLevel"]));
        Ok(self.state.get("wildy").and_then(Value::as_i64).unwrap_or(0) as i32)
    }
    fn npc_dialogue(&mut self, _: &(), npc: i32, message: &str) -> Result<()> {
        self.emit(json!(["npcDialogue", npc, message, "OLD_DEFAULT", false]));
        Ok(())
    }
    fn unnote(&mut self, id: i32) -> Result<i32> {
        let unnoted = self
            .state
            .get("notes")
            .and_then(|n| n.get(id.to_string()))
            .and_then(Value::as_i64)
            .map(|v| v as i32);
        self.emit(json!(["unnote", id, unnoted]));
        Ok(unnoted.unwrap_or(id))
    }
    fn bank_add(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let ok = self.state.get("bankFull") != Some(&Value::Bool(true));
        self.emit(json!(["bankAdd", id, amount, ok]));
        Ok(ok)
    }
    fn remove_item(&mut self, p: &(), item: imp_box::Item) -> Result<bool> {
        self.emit(json!(["removeItem", "INVENTORY"]));
        Host::remove_item(self, p, item.id, item.amount)
    }
    fn bank_remove(&mut self, _: &(), item: imp_box::Item) -> Result<bool> {
        self.emit(json!(["removeItem", "BANK"]));
        let ok = self.state.get("bankKeeps") != Some(&Value::Bool(true));
        self.emit(json!(["bankRemove", item.id, item.amount, ok]));
        Ok(ok)
    }
    fn dupe_alert(&mut self, _: &(), details: &str) -> Result<()> {
        self.emit(json!(["monitorLog", "DUPE_ALERT", details]));
        Ok(())
    }
    fn amount_in_inventory(&mut self, _: &(), id: i32) -> Result<i32> {
        self.emit(json!(["amount", id]));
        Ok(self.held(id))
    }
    fn add_item(&mut self, p: &(), id: i32) -> Result<()> {
        Host::add_item(self, p, id, 1)
    }
}

/// The ImpBoxListener operations (group 11); `None` for any other.
fn imp_step(world: &mut World, op: &Value) -> Option<Result<Value>> {
    let num = |k: &str| op[k].as_i64().unwrap() as i32;
    let none = || Ok(json!("none"));
    Some(match op["op"].as_str().unwrap() {
        "impDefine" => {
            for (kind, option, ids, lambda) in imp_box::REGISTRATIONS {
                for id in ids {
                    world
                        .registered
                        .insert(format!("{kind}|{option}|{id}|ImpBoxListener${lambda}"));
                }
            }
            world.imp_defined = true;
            Ok(json!(world.registered))
        }
        "impUse" => {
            if !world.imp_defined || !imp_box::BOXES.contains(&num("with")) {
                return Some(none());
            }
            let used = imp_box::Item {
                id: num("item"),
                amount: num("amount"),
            };
            imp_box::use_with(world, &(), used).map(|b| json!(b))
        }
        "impOption" => {
            let (id, option) = (num("item"), op["option"].as_str().unwrap());
            if !world.imp_defined || !imp_box::BOXES.contains(&id) {
                return Some(none());
            }
            match option {
                "bank" => imp_box::bank(world, &(), id).map(|b| json!(b)),
                "talk-to" => imp_box::talk_to(world, &(), id).map(|b| json!(b)),
                _ => none(),
            }
        }
        "impOpen" => {
            if !world.imp_defined {
                return Some(none());
            }
            imp_box::on_open(world, &()).map(|b| json!(b))
        }
        "impIface" => {
            if !world.imp_defined {
                return Some(none());
            }
            imp_box::on_button(world, &(), num("opcode"), num("button"), num("slot"))
                .map(|b| json!(b))
        }
        "impConversation" => {
            world.imp_box = num("box");
            world.imp_execs.clear();
            for step in imp_box::CONVERSATION {
                let row = match *step {
                    Step::Exec(e) => {
                        world.imp_execs.push(e);
                        json!(["dl.exec", world.imp_execs.len() - 1])
                    }
                    Step::Label(l) => json!(["dl.label", l]),
                    Step::Goto(l) => json!(["dl.goto", l]),
                    Step::Player(m) => json!(["dl.player", "NEUTRAL", m, false]),
                    Step::Npc(m) => json!(["dl.npc", "OLD_DEFAULT", m, false]),
                    Step::Options(o) => {
                        let all: Vec<Value> = o
                            .iter()
                            .map(|(g, t, s)| json!([g, t, s, "NEUTRAL", false, false]))
                            .collect();
                        json!(["dl.options", all, "Select an Option", false])
                    }
                };
                world.emit(row);
            }
            Ok(Value::Null)
        }
        "impExec" => (|| {
            let e = *world.imp_execs.get(num("n") as usize).ok_or(Error::Index)?;
            match e {
                Exec::Start => {
                    let label = imp_box::start_label(world.imp_box);
                    world.emit(json!(["dl.loadLabel", label]));
                }
                Exec::Open(b) => {
                    imp_box::exec_open(world, &(), b)?;
                    world.emit(json!(["dl.end"]));
                }
            }
            Ok(Value::Null)
        })(),
        "impRefusal" => {
            imp_box::refusal(world, &(), num("item")).map(|r| json!(r.map(|r| r.name())))
        }
        "impText" => {
            let own = op.get("self") == Some(&Value::Bool(true));
            imp_box::set_text(world, &(), num("box"), own).map(|()| Value::Null)
        }
        _ => return None,
    })
}
