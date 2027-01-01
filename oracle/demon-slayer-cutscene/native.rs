//! Native replay of the Demon Slayer cutscene corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result, log, the dialogue's stage and the sources' own
//! fields must equal the original's.
use rs09_server::world::demon_slayer::{
    self as ds, Arg, Dialogue, Error, Fields, Host, NpcClass, Pulse, Result, Shared, Speaker,
    Value as AttrValue, gypsy,
};
use rs09_server::world::dragon_slayer::cutscene::{Loc, View};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

/// An entity: 0 is the player, any other an NPC of `World::made`.
type Node = usize;
const PLAYER: Node = 0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Ds,
    Wally,
}
impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Ds => ds::CUTSCENE_NAME,
            Self::Wally => ds::WALLY_NAME,
        }
    }
    fn class(self) -> &'static str {
        match self {
            Self::Ds => ds::CUTSCENE_CLASS,
            Self::Wally => ds::WALLY_CLASS,
        }
    }
}

struct Made {
    id: i32,
    original: i32,
    at: Loc,
    serial: u32,
    class: Option<NpcClass>,
}

/// A player attribute: a JSON value or the case's cutscene.
#[derive(Clone)]
enum Attr {
    Json(Value),
    Cutscene,
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    pulses: Vec<Pulse<World>>,
    proto: Option<Kind>,
    cutscene: Option<Kind>,
    base: Option<Loc>,
    region: bool,
    made: Vec<Made>,
    serial: u32,
    mapping: HashMap<i32, NpcClass>,
    npcs: Vec<Node>,
    delrith: Option<Node>,
    stone_table: Option<(i32, Loc)>,
    dialogue: Option<Dialogue>,
    stage: i32,
    npc: Option<Node>,
    fields: Shared<World>,
    attrs: BTreeMap<String, Attr>,
    draw: usize,
}

fn loc(v: &Value) -> Option<Loc> {
    let a = v.as_array()?;
    let n = |i: usize| a[i].as_i64().unwrap() as i32;
    Some([n(0), n(1), ((n(2) % 4) + 4) % 4])
}
fn at(l: Loc) -> Value {
    json!(l)
}

impl World {
    fn new(state: Map<String, Value>) -> Self {
        let attrs = state
            .get("attrs")
            .and_then(Value::as_object)
            .map(|a| {
                a.iter()
                    .map(|(k, v)| (k.clone(), Attr::Json(v.clone())))
                    .collect()
            })
            .unwrap_or_default();
        Self {
            state,
            trace: Vec::new(),
            pulses: Vec::new(),
            proto: None,
            cutscene: None,
            base: None,
            region: false,
            made: Vec::new(),
            serial: 0,
            mapping: HashMap::new(),
            npcs: Vec::new(),
            delrith: None,
            stone_table: None,
            dialogue: None,
            stage: 0,
            npc: None,
            fields: Arc::new(Mutex::new(Fields::default())),
            attrs,
            draw: 0,
        }
    }
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    fn state_loc(&self, key: &str) -> Loc {
        loc(&self.state[key]).unwrap()
    }
    fn base_from_state(&mut self) {
        if self.cutscene.is_some() {
            self.base = self.state.get("base").and_then(loc);
        }
    }
    fn label(&self, n: Node) -> Value {
        if n == PLAYER {
            json!("player")
        } else {
            let m = &self.made[n - 1];
            json!(format!("npc:{}#{}", m.id, m.serial))
        }
    }
    fn opt(&self, n: Option<&Node>) -> Value {
        n.map_or(Value::Null, |n| self.label(*n))
    }
    /// `new NPC(id, location)` (or a class's construct): the next serial.
    fn new_npc(&mut self, id: i32, at: Loc, class: Option<NpcClass>) -> Node {
        self.serial += 1;
        self.made.push(Made {
            id,
            original: id,
            at,
            serial: self.serial,
            class,
        });
        self.made.len()
    }
    fn class_of(&self, n: Node) -> Option<NpcClass> {
        if n == PLAYER {
            None
        } else {
            self.made[n - 1].class
        }
    }
    fn items(&mut self, key: &str) -> &mut Vec<Value> {
        if !self.state.get(key).is_some_and(Value::is_array) {
            self.state.insert(key.into(), json!([]));
        }
        self.state.get_mut(key).unwrap().as_array_mut().unwrap()
    }
    fn count(&mut self, key: &str, id: i32) -> i32 {
        self.items(key)
            .iter()
            .filter(|v| v.as_i64() == Some(i64::from(id)))
            .count() as i32
    }
    fn attr_label(a: &Attr) -> Value {
        match a {
            Attr::Json(v) => v.clone(),
            Attr::Cutscene => json!("cutscene"),
        }
    }
    fn view(&self) -> Value {
        let mut v = Map::new();
        if let Some(kind) = self.cutscene {
            let npcs: Vec<Value> = self.npcs.iter().map(|n| self.label(*n)).collect();
            v.insert("npcs".into(), json!(npcs));
            if kind == Kind::Ds {
                v.insert("delrith".into(), self.opt(self.delrith.as_ref()));
                v.insert(
                    "stoneTable".into(),
                    self.stone_table
                        .map_or(Value::Null, |(id, _)| json!(format!("scenery:{id}"))),
                );
            }
        }
        if let Some(d) = self.dialogue {
            let f = self.fields.lock().unwrap();
            v.insert("npc".into(), self.opt(self.npc.as_ref()));
            v.insert(
                "cutscene".into(),
                f.cutscene.as_ref().map_or(Value::Null, |c| json!(c)),
            );
            match d {
                Dialogue::Gypsy => {
                    v.insert("wally".into(), self.opt(f.wally.as_ref()));
                    v.insert("quest".into(), json!(f.quest));
                }
                Dialogue::Delrith => {
                    v.insert("counter".into(), json!(f.counter));
                    v.insert("incantation".into(), json!(f.incantation));
                }
                Dialogue::Denath => {}
            }
        }
        let attrs: Map<String, Value> = self
            .attrs
            .iter()
            .map(|(k, a)| (k.clone(), Self::attr_label(a)))
            .collect();
        v.insert("attrs".into(), Value::Object(attrs));
        Value::Object(v)
    }
    fn quest(&self) -> bool {
        self.state.get("quest") != Some(&Value::Bool(false))
    }
    fn arg(&self, a: &Arg<Node, String>) -> Value {
        match a {
            Arg::Npc(n) => self.label(*n),
            Arg::Cutscene(c) => json!(c),
            Arg::Null => Value::Null,
            Arg::Other => json!("other"),
        }
    }
}

const D: &str = "dialogue";

impl Host for World {
    type Node = Node;
    type Cutscene = String;
    type Dialogue = String;
    type Scenery = (i32, Loc);

    fn cutscene_player(&mut self, _: &String) -> Result<Option<Node>> {
        Ok(Some(PLAYER))
    }
    fn base(&mut self, _: &String) -> Result<Option<Loc>> {
        Ok(self.base)
    }
    fn npcs(&mut self, _: &String) -> Result<Vec<Node>> {
        Ok(self.npcs.clone())
    }
    fn npcs_add(&mut self, _: &String, npc: &Node) -> Result<()> {
        self.npcs.push(*npc);
        Ok(())
    }
    fn npcs_remove(&mut self, _: &String, npc: &Node) -> Result<()> {
        if let Some(i) = self.npcs.iter().position(|n| n == npc) {
            self.npcs.remove(i);
        }
        Ok(())
    }
    fn npcs_clear(&mut self, _: &String) -> Result<()> {
        self.npcs.clear();
        Ok(())
    }
    fn delrith(&mut self, _: &String) -> Result<Option<Node>> {
        Ok(self.delrith)
    }
    fn set_delrith(&mut self, _: &String, npc: &Node) -> Result<()> {
        self.delrith = Some(*npc);
        Ok(())
    }
    fn stone_table(&mut self, _: &String) -> Result<Option<(i32, Loc)>> {
        Ok(self.stone_table)
    }
    fn set_stone_table(&mut self, _: &String, object: &(i32, Loc)) -> Result<()> {
        self.stone_table = Some(*object);
        Ok(())
    }
    fn dialogue_player(&mut self, _: &String) -> Result<Option<Node>> {
        Ok(Some(PLAYER))
    }
    fn fields(&mut self, _: &String) -> Result<Shared<Self>> {
        Ok(self.fields.clone())
    }
    fn stage(&mut self, _: &String) -> Result<i32> {
        Ok(self.stage)
    }
    fn set_stage(&mut self, _: &String, stage: i32) -> Result<()> {
        self.stage = stage;
        Ok(())
    }
    fn dialogue_npc(&mut self, _: &String) -> Result<Option<Node>> {
        Ok(self.npc)
    }
    fn set_dialogue_npc(&mut self, _: &String, npc: Option<&Node>) -> Result<()> {
        self.npc = npc.copied();
        Ok(())
    }
    fn npc_id(&mut self, npc: &Node) -> Result<i32> {
        Ok(if *npc == PLAYER {
            0
        } else {
            self.made[npc - 1].id
        })
    }
    fn location(&mut self, e: &Node) -> Result<Loc> {
        if *e == PLAYER {
            return Ok(self.state_loc("loc"));
        }
        Ok(self.made[e - 1].at)
    }
    fn is_player(&mut self, e: &Node) -> Result<bool> {
        Ok(*e == PLAYER)
    }

    fn start_base(&mut self, c: &String, player: &Node, login: bool) -> Result<bool> {
        let p = self.label(*player);
        self.emit(json!(["cutsceneStart", c, p, login, 0]));
        Ok(self.state.get("starts") != Some(&Value::Bool(false)))
    }
    fn end_base(&mut self, c: &String) -> Result<()> {
        self.emit(json!(["cutsceneEnd", c]));
        Ok(())
    }
    fn enter_base(&mut self, c: &String, e: &Node) -> Result<bool> {
        let l = self.label(*e);
        self.emit(json!(["enterBase", c, l]));
        Ok(true)
    }
    fn leave_base(&mut self, c: &String, e: &Node, logout: bool) -> Result<bool> {
        let l = self.label(*e);
        self.emit(json!(["leaveBase", c, l, logout]));
        Ok(true)
    }
    fn location_update_base(&mut self, c: &String, e: &Node) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!(["locationUpdateBase", c, l]));
        Ok(())
    }
    fn cutscene_stop(&mut self, c: &String, fade: bool) -> Result<()> {
        self.emit(json!(["cutsceneStop", c, fade]));
        Ok(())
    }
    fn cutscene_end(&mut self, c: &String) -> Result<()> {
        match self.cutscene {
            Some(Kind::Ds) => ds::end(self, c),
            Some(Kind::Wally) => ds::wally_end(self, c),
            None => Err(Error::Null),
        }
    }
    fn create_region(&mut self, _: &String, id: i32) -> Result<i32> {
        self.emit(json!(["createRegion", id]));
        self.region = true;
        Ok(self.number("regionId"))
    }
    fn set_region_base(&mut self, c: &String) -> Result<()> {
        self.emit(json!(["setRegionBase", c]));
        Ok(())
    }
    fn register_region(&mut self, c: &String, id: i32) -> Result<()> {
        self.emit(json!(["registerRegion", c, id]));
        Ok(())
    }
    fn dialogue_add(&mut self, dialogue: Dialogue) -> Result<()> {
        for id in dialogue.ids() {
            self.emit(json!(["interpreterAdd", id, dialogue.class()]));
        }
        Ok(())
    }
    fn npc_class_add(&mut self, class: NpcClass) -> Result<()> {
        for id in class.ids() {
            if self.mapping.get(id).is_some_and(|c| *c != class) {
                continue;
            }
            self.emit(json!(["npcClassAdd", id, class.class()]));
            self.mapping.insert(*id, class);
        }
        Ok(())
    }
    fn interpreter_open(&mut self, _: &Node, id: i32, args: &[Arg<Node, String>]) -> Result<bool> {
        let labels: Vec<Value> = args.iter().map(|a| self.arg(a)).collect();
        self.emit(json!(["interpreterOpen", id, labels]));
        Ok(self.state.get("opens") != Some(&Value::Bool(false)))
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<Node>> {
        self.emit(json!(["findNPC", id]));
        let found = self.state.get("found").and_then(Value::as_array);
        if !found.is_some_and(|f| f.iter().any(|v| v.as_i64() == Some(i64::from(id)))) {
            return Ok(None);
        }
        let at = self.state_loc("foundLoc");
        Ok(Some(self.new_npc(id, at, None)))
    }
    fn activity_start(&mut self, player: &Node, name: &str, login: bool) -> Result<bool> {
        let p = self.label(*player);
        self.emit(json!(["activityStart", p, name, login, 0]));
        Ok(true)
    }
    fn shuffle_int(&mut self, bound: i32) -> Result<i32> {
        self.emit(json!(["nextInt", bound]));
        let draws = self.state.get("draws").and_then(Value::as_array);
        let v = draws
            .and_then(|d| d.get(self.draw))
            .map(|v| v.as_i64().unwrap() as i32);
        Ok(match v {
            Some(v) => {
                self.draw += 1;
                v
            }
            None => 0,
        })
    }

    fn lock(&mut self, e: &Node) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!(["lock", l]));
        Ok(())
    }
    fn unlock(&mut self, e: &Node) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!(["unlock", l]));
        Ok(())
    }
    fn lock_movement(&mut self, e: &Node, ticks: i32) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!(["lockMovement", l, ticks]));
        Ok(())
    }
    fn face(&mut self, e: &Node, target: Option<&Node>) -> Result<()> {
        let (l, t) = (self.label(*e), self.opt(target));
        self.emit(json!(["face", l, t]));
        Ok(())
    }
    fn face_location(&mut self, e: &Node, location: Option<Loc>) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!(["faceLocation", l, location.map_or(Value::Null, at)]));
        Ok(())
    }
    fn set_direction(&mut self, e: &Node, direction: &'static str) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!(["setDirection", l, direction]));
        Ok(())
    }
    fn animate(&mut self, e: &Node, id: i32) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!(["animate", l, id]));
        Ok(())
    }
    fn send_chat(&mut self, e: &Node, text: &str) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!(["sendChat", l, text]));
        Ok(())
    }
    fn npc_create(&mut self, id: i32, location: Loc) -> Result<Node> {
        self.emit(json!(["npcCreate", id, at(location)]));
        let class = self.mapping.get(&id).copied();
        Ok(self.new_npc(id, location, class))
    }
    fn npc_init(&mut self, npc: &Node) -> Result<()> {
        match self.class_of(*npc) {
            Some(NpcClass::DarkWizard) => ds::dark_wizard_init(self, npc),
            _ => self.super_init(npc),
        }
    }
    fn set_walks(&mut self, npc: &Node, walks: bool) -> Result<()> {
        let l = self.label(*npc);
        self.emit(json!(["setWalks", l, walks]));
        Ok(())
    }
    fn transform(&mut self, npc: &Node, id: i32) -> Result<()> {
        let l = self.label(*npc);
        self.emit(json!(["transform", l, id]));
        self.made[npc - 1].id = id;
        Ok(())
    }
    fn re_transform(&mut self, npc: &Node) -> Result<()> {
        let l = self.label(*npc);
        self.emit(json!(["reTransform", l]));
        let m = &mut self.made[npc - 1];
        m.id = m.original;
        Ok(())
    }
    fn npc_clear(&mut self, npc: &Node) -> Result<()> {
        let l = self.label(*npc);
        self.emit(json!(["npcClear", l]));
        Ok(())
    }
    fn move_step(&mut self, npc: &Node) -> Result<()> {
        let l = self.label(*npc);
        self.emit(json!(["moveStep", l]));
        Ok(())
    }
    fn walk_reset(&mut self, e: &Node) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!(["walkReset", l]));
        Ok(())
    }
    fn teleport(&mut self, e: &Node, location: Option<Loc>) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!(["teleport", l, location.map_or(Value::Null, at)]));
        Ok(())
    }
    fn set_location(&mut self, e: &Node, location: Loc) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!(["setLocation", l, at(location)]));
        self.state.insert("loc".into(), at(location));
        Ok(())
    }
    fn path_walk(&mut self, e: &Node, location: Loc) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!([
            "pathFind",
            l,
            location[0],
            location[1],
            location[2]
        ]));
        self.emit(json!(["pathWalk", l]));
        Ok(())
    }
    fn camera(&mut self, _: &Node, v: View) -> Result<()> {
        self.emit(json!([
            "camera",
            "CameraViewPacket",
            v.kind.name(),
            v.x,
            v.y,
            v.height,
            v.speed,
            v.zoom
        ]));
        Ok(())
    }
    fn minimap_state(&mut self, _: &Node, state: i32) -> Result<()> {
        self.emit(json!(["minimap", "MinimapState", state]));
        Ok(())
    }
    fn scenery_add(&mut self, id: i32, location: Loc) -> Result<(i32, Loc)> {
        self.emit(json!(["sceneryAdd", id, at(location)]));
        Ok((id, location))
    }
    fn scenery_replace(&mut self, object: &(i32, Loc), id: i32) -> Result<()> {
        self.emit(json!(["sceneryReplace", object.0, id, at(object.1)]));
        Ok(())
    }
    fn open_overlay(&mut self, _: &Node, id: i32) -> Result<()> {
        self.emit(json!(["openOverlay", id]));
        Ok(())
    }
    fn close_overlay(&mut self, _: &Node) -> Result<()> {
        self.emit(json!(["closeOverlay"]));
        Ok(())
    }
    fn interface_close(&mut self, _: &Node) -> Result<()> {
        self.emit(json!(["interfaceClose"]));
        Ok(())
    }
    fn restore_tabs(&mut self, _: &Node) -> Result<()> {
        self.emit(json!(["restoreTabs"]));
        Ok(())
    }
    fn attack(&mut self, attacker: &Node, victim: &Node) -> Result<()> {
        let (a, v) = (self.label(*attacker), self.label(*victim));
        self.emit(json!(["attack", a, v]));
        Ok(())
    }
    fn set_magic_level(&mut self, npc: &Node, level: i32) -> Result<()> {
        let l = self.label(*npc);
        self.emit(json!(["setLevel", l, 6, level]));
        Ok(())
    }
    fn set_respawn(&mut self, npc: &Node, respawn: bool) -> Result<()> {
        let l = self.label(*npc);
        self.emit(json!(["setRespawn", l, respawn]));
        Ok(())
    }
    fn set_respawn_tick(&mut self, npc: &Node, tick: i32) -> Result<()> {
        let l = self.label(*npc);
        self.emit(json!(["setRespawnTick", l, tick]));
        Ok(())
    }
    fn autocast_wind_strike(&mut self, npc: &Node) -> Result<()> {
        let l = self.label(*npc);
        self.emit(json!(["autocast", l, 4]));
        self.emit(json!(["combatStyle", l, "MAGIC"]));
        Ok(())
    }
    fn super_init(&mut self, npc: &Node) -> Result<()> {
        let l = self.label(*npc);
        self.emit(json!(["npcInit", l]));
        Ok(())
    }
    fn super_tick(&mut self, npc: &Node) -> Result<()> {
        let l = self.label(*npc);
        self.emit(json!(["npcTick", l]));
        Ok(())
    }
    fn super_finalize_death(&mut self, npc: &Node, killer: Option<&Node>) -> Result<()> {
        let (l, k) = (self.label(*npc), self.opt(killer));
        self.emit(json!(["npcFinalizeDeath", l, k]));
        Ok(())
    }

    fn attribute_bool(&mut self, e: &Node, key: &str, default: bool) -> Result<bool> {
        let l = self.label(*e);
        self.emit(json!(["getAttribute", l, key, default]));
        if *e != PLAYER {
            return Ok(default);
        }
        Ok(match self.attrs.get(key) {
            Some(Attr::Json(Value::Bool(b))) => *b,
            Some(_) => return Err(Error::ClassCast),
            None => default,
        })
    }
    fn attribute_text(&mut self, _: &Node, key: &str, default: &str) -> Result<String> {
        self.emit(json!(["getAttribute", "player", key, default]));
        Ok(match self.attrs.get(key) {
            Some(Attr::Json(Value::String(s))) => s.clone(),
            Some(_) => return Err(Error::ClassCast),
            None => default.to_owned(),
        })
    }
    fn attribute_cutscene(&mut self, _: &Node) -> Result<Option<String>> {
        self.emit(json!(["getAttribute", "player", "cutscene", null]));
        Ok(match self.attrs.get("cutscene") {
            Some(Attr::Cutscene) => Some("cutscene".into()),
            Some(_) => return Err(Error::ClassCast),
            None => None,
        })
    }
    fn set_attribute(&mut self, e: &Node, key: &str, value: AttrValue<'_, String>) -> Result<()> {
        let l = self.label(*e);
        let attr = match value {
            AttrValue::Bool(b) => Attr::Json(json!(b)),
            AttrValue::Loc(v) => Attr::Json(at(v)),
            AttrValue::Text(t) => Attr::Json(json!(t)),
            AttrValue::Cutscene(_) => Attr::Cutscene,
        };
        self.emit(json!(["setAttribute", l, key, Self::attr_label(&attr)]));
        if *e == PLAYER {
            let key = key.strip_prefix("/save:").unwrap_or(key);
            self.attrs.insert(key.to_owned(), attr);
        }
        Ok(())
    }
    fn remove_attribute(&mut self, e: &Node, key: &str) -> Result<()> {
        let l = self.label(*e);
        self.emit(json!(["removeAttribute", l, key]));
        if *e == PLAYER {
            self.attrs.remove(key);
        }
        Ok(())
    }

    fn has_quest(&mut self, _: &Node) -> Result<bool> {
        Ok(self.quest())
    }
    fn quest_stage(&mut self, _: &Node) -> Result<i32> {
        if !self.quest() {
            return Err(Error::Null);
        }
        self.emit(json!(["questStage"]));
        Ok(self.number("stage"))
    }
    fn quest_start(&mut self, _: &Node) -> Result<()> {
        if !self.quest() {
            return Err(Error::Null);
        }
        self.emit(json!(["questStart"]));
        Ok(())
    }
    fn quest_finish(&mut self, _: &Node) -> Result<()> {
        if !self.quest() {
            return Err(Error::Null);
        }
        self.emit(json!(["questFinish"]));
        Ok(())
    }
    fn set_varp(&mut self, _: &Node, id: i32, value: i32, save: bool) -> Result<()> {
        self.emit(json!(["setVarp", "player", id, value, save]));
        Ok(())
    }
    fn inventory_contains(&mut self, _: &Node, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["invContainsItem", id, amount]));
        Ok(self.count("inv", id) >= amount)
    }
    fn equipment_contains(&mut self, _: &Node, id: i32) -> Result<bool> {
        self.emit(json!(["wornContainsItem", id, 1]));
        Ok(self.count("worn", id) >= 1)
    }
    fn inventory_remove(&mut self, _: &Node, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["invRemove", id, amount]));
        let items = self.items("inv");
        match items.iter().position(|v| v.as_i64() == Some(i64::from(id))) {
            Some(i) => {
                items.remove(i);
                Ok(true)
            }
            None => Ok(false),
        }
    }

    fn send_dialogues(
        &mut self,
        _: &String,
        speaker: Speaker<'_, Node>,
        expression: Option<&'static str>,
        lines: &[&str],
    ) -> Result<()> {
        let who = match speaker {
            Speaker::Entity(None) => return Err(Error::Null),
            Speaker::Entity(Some(n)) => self.label(*n),
            Speaker::Id(id) => json!(id),
        };
        self.emit(json!(["sendDialogues", who, expression, lines]));
        Ok(())
    }
    fn send_options(&mut self, _: &String, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["sendOptions", title, options]));
        Ok(())
    }
    fn send_dialogue(&mut self, _: &String, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogue", lines]));
        Ok(())
    }
    fn send_plain_message(&mut self, _: &String, hide: bool, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendPlainMessage", hide, lines]));
        Ok(())
    }
    fn close(&mut self, _: &String) -> Result<()> {
        self.emit(json!(["dialogueClose", D]));
        Ok(())
    }
    fn interpreter_close(&mut self, _: &String) -> Result<()> {
        self.emit(json!(["interpreterClose"]));
        Ok(())
    }
    fn submit(&mut self, pulse: Pulse<Self>) -> Result<()> {
        let checks = if pulse.kind.checks_player() {
            json!(["player"])
        } else {
            Value::Null
        };
        let n = self.pulses.len();
        self.emit(json!([
            "submit",
            pulse.kind.class(),
            pulse.kind.delay(),
            checks,
            n
        ]));
        self.pulses.push(pulse);
        Ok(())
    }
}

fn failure(e: &Error) -> &'static str {
    match e {
        Error::Null => "Null",
        Error::ClassCast => "Cast",
        Error::Index => "Index",
        Error::Binding(_) => "Binding",
    }
}

fn number(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

fn cutscene(w: &World) -> Result<String> {
    w.cutscene.map(|_| "cutscene".to_owned()).ok_or(Error::Null)
}

fn talker(w: &mut World) -> Node {
    if w.dialogue == Some(Dialogue::Denath) && w.cutscene.is_some() && w.npcs.len() > 3 {
        return w.npcs[3];
    }
    let (id, at) = (w.number("talker"), w.state_loc("npcLoc"));
    w.new_npc(id, at, None)
}

fn who(w: &mut World, op: &Value) -> Node {
    if op["who"] == "npc" {
        let (id, at) = (w.number("talker"), w.state_loc("npcLoc"));
        w.new_npc(id, at, None)
    } else {
        PLAYER
    }
}

fn listed(w: &World, i: i32) -> Result<Node> {
    if w.cutscene.is_none() {
        return Err(Error::Null);
    }
    usize::try_from(i)
        .ok()
        .and_then(|i| w.npcs.get(i).copied())
        .ok_or(Error::Index)
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let c = "cutscene".to_owned();
    let d = D.to_owned();
    Ok(match op["op"].as_str().unwrap() {
        "proto" => {
            let kind = if op["which"] == "wally" {
                Kind::Wally
            } else {
                Kind::Ds
            };
            w.proto = Some(kind);
            json!([kind.name(), kind.class(), ds::FADE])
        }
        "register" => {
            if w.proto.ok_or(Error::Null)? == Kind::Ds {
                ds::register(w)?;
            }
            Value::Null
        }
        "instance" => {
            let kind = w.proto.ok_or(Error::Null)?;
            w.cutscene = Some(kind);
            w.npcs.clear();
            w.delrith = None;
            w.stone_table = None;
            w.region = false;
            w.base_from_state();
            json!([kind.name(), kind.class(), "player"])
        }
        "configure" => {
            cutscene(w)?;
            json!(ds::configure(w, &c)?)
        }
        "start" => {
            let login = op["login"] == true;
            match w.cutscene.ok_or(Error::Null)? {
                Kind::Ds => json!(ds::start(w, &c, &PLAYER, login)?),
                Kind::Wally => json!(w.start_base(&c, &PLAYER, login)?),
            }
        }
        "open" => {
            match w.cutscene.ok_or(Error::Null)? {
                Kind::Ds => ds::open(w, &c)?,
                Kind::Wally => ds::wally_open(w, &c)?,
            }
            Value::Null
        }
        "end" => {
            cutscene(w)?;
            w.cutscene_end(&c)?;
            Value::Null
        }
        "fade" => {
            if w.cutscene.ok_or(Error::Null)? == Kind::Wally {
                ds::wally_fade(w, &c)?;
            }
            Value::Null
        }
        "spawn" => match w.cutscene.ok_or(Error::Null)? {
            Kind::Ds => ds::spawn_location().map_or(Value::Null, at),
            Kind::Wally => ds::wally_spawn_location().map_or(Value::Null, at),
        },
        "startLoc" => match w.cutscene.ok_or(Error::Null)? {
            Kind::Ds => at(ds::start_location(w, &c)?),
            Kind::Wally => at(ds::wally_start_location(w, &c)?),
        },
        "enter" => {
            let kind = w.cutscene.ok_or(Error::Null)?;
            let e = who(w, op);
            match kind {
                Kind::Ds => json!(ds::enter(w, &c, &e)?),
                Kind::Wally => json!(w.enter_base(&c, &e)?),
            }
        }
        "leave" => {
            let kind = w.cutscene.ok_or(Error::Null)?;
            let e = who(w, op);
            let logout = op["logout"] == true;
            match kind {
                Kind::Ds => json!(ds::leave(w, &c, &e, logout)?),
                Kind::Wally => json!(w.leave_base(&c, &e, logout)?),
            }
        }
        "locUpdate" => {
            let kind = w.cutscene.ok_or(Error::Null)?;
            let e = who(w, op);
            match kind {
                Kind::Ds => ds::location_update(w, &c, &e)?,
                Kind::Wally => w.location_update_base(&c, &e)?,
            }
            Value::Null
        }
        "dialogue" => {
            let kind = match op["kind"].as_str().unwrap() {
                "gypsy" => Dialogue::Gypsy,
                "delrith" => Dialogue::Delrith,
                _ => Dialogue::Denath,
            };
            w.dialogue = Some(kind);
            w.stage = 0;
            w.npc = None;
            w.fields = Arc::new(Mutex::new(Fields::default()));
            json!([kind.class(), kind.ids()])
        }
        "dOpen" => {
            let kind = w.dialogue.ok_or(Error::Null)?;
            let scene = || {
                if w.cutscene.is_some() {
                    Arg::Cutscene(c.clone())
                } else {
                    Arg::Null
                }
            };
            let scene = scene();
            let args = match op["arg"].as_str().unwrap() {
                "none" => vec![],
                "null" => vec![Arg::Null],
                "npc" => vec![Arg::Npc(talker(w))],
                "npcOther" => vec![Arg::Npc(talker(w)), Arg::Other],
                "npcNull" => vec![Arg::Npc(talker(w)), Arg::Null],
                "nullCutscene" => vec![Arg::Null, scene],
                "otherCutscene" => vec![Arg::Other, scene],
                _ => vec![Arg::Npc(talker(w)), scene],
            };
            json!(match kind {
                Dialogue::Gypsy => gypsy::open(w, &d, &args)?,
                Dialogue::Delrith => ds::delrith_open(w, &d)?,
                Dialogue::Denath => ds::denath_open(w, &d, &args)?,
            })
        }
        "handle" => {
            let button = op.get("button").map_or(0, |_| number(op, "button"));
            json!(match w.dialogue.ok_or(Error::Null)? {
                Dialogue::Gypsy => gypsy::handle(w, &d, button)?,
                Dialogue::Delrith => ds::delrith_handle(w, &d, button)?,
                Dialogue::Denath => ds::denath_handle(w, &d)?,
            })
        }
        "stage" => {
            w.dialogue.ok_or(Error::Null)?;
            w.stage = number(op, "stage");
            Value::Null
        }
        "pulse" => {
            let n = number(op, "n") as usize;
            if n >= w.pulses.len() {
                return Ok(json!("no pulse"));
            }
            let mut p = w.pulses[n].clone();
            let done = ds::pulse(w, &mut p);
            w.pulses[n].counter = p.counter;
            json!(done?)
        }
        "death" => {
            if w.cutscene != Some(Kind::Ds) {
                return Err(Error::Null);
            }
            let Some(delrith) = w.delrith else {
                return Ok(json!("no delrith"));
            };
            let killer = if op["killer"] == "none" {
                None
            } else {
                Some(PLAYER)
            };
            if w.class_of(delrith) == Some(NpcClass::Delrith) {
                ds::delrith_finalize_death(w, &delrith, killer.as_ref())?;
            } else {
                w.super_finalize_death(&delrith, killer.as_ref())?;
            }
            json!(w.npc_id(&delrith)?)
        }
        "wizardInit" => {
            let n = listed(w, number(op, "n"))?;
            w.npc_init(&n)?;
            Value::Null
        }
        "wizardTick" => {
            let n = listed(w, number(op, "n"))?;
            match w.class_of(n) {
                Some(NpcClass::DarkWizard) => ds::dark_wizard_tick(w, &n)?,
                _ => w.super_tick(&n)?,
            }
            Value::Null
        }
        "incantation" => json!(ds::get_incantation(w, &PLAYER)?),
        "generate" => json!(ds::generate_incantation(w, &PLAYER)?),
        "set" => {
            let changes = op["state"].as_object().unwrap().clone();
            let has_base = changes.contains_key("base");
            w.state.extend(changes);
            if has_base {
                w.base_from_state();
            }
            Value::Null
        }
        other => panic!("unknown op {other}"),
    })
}

/// Replays one case: each operation's result (or failure), log, stage and view.
pub fn replay(case: &Value) -> Value {
    let mut w = World::new(case["state"].as_object().unwrap().clone());
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(e) => {
                result.insert("throws".into(), json!(failure(&e)));
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        result.insert(
            "stage".into(),
            if w.dialogue.is_some() {
                json!(w.stage)
            } else {
                Value::Null
            },
        );
        result.insert("view".into(), w.view());
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
