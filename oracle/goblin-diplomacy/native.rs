//! Native replay of the Goblin Diplomacy corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result, log, the dialogue's stage and the sources' own
//! fields must equal the original's.
use rs09_server::world::dragon_slayer::cutscene::{Loc, View};
use rs09_server::world::goblin_diplomacy::{
    self as gd, Arg, Error, Fields, GrubFoot, Host, Pulse, Result, Shared, Speaker, Target,
};
use serde_json::{Map, Value, json};
use std::sync::{Arc, Mutex};

/// An entity: 0 is the player, any other an NPC of `World::npcs_made`.
type Node = usize;
const PLAYER: Node = 0;

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    pulses: Vec<Pulse<World>>,
    cutscene: bool,
    base: Option<Loc>,
    region: Option<i32>,
    /// Every NPC made: (id, location); index + 1 is its node.
    made: Vec<(i32, Loc)>,
    npcs: Vec<Node>,
    dialogue: bool,
    stage: i32,
    npc: Option<Node>,
    fields: Shared<World>,
}

fn loc(v: &Value) -> Option<Loc> {
    let a = v.as_array()?;
    let n = |i: usize| a[i].as_i64().unwrap() as i32;
    Some([n(0), n(1), ((n(2) % 4) + 4) % 4])
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    fn base_from_state(&mut self) {
        self.base = self.state.get("base").and_then(loc);
    }
    fn label(&self, n: Node) -> Value {
        if n == PLAYER {
            json!("player")
        } else {
            json!(format!("npc:{}", self.made[n - 1].0))
        }
    }
    fn opt(&self, n: Option<&Node>) -> Value {
        n.map_or(Value::Null, |n| self.label(*n))
    }
    fn new_npc(&mut self, id: i32, at: Loc) -> Node {
        self.made.push((id, at));
        self.made.len()
    }
    fn map(&mut self, key: &str) -> &mut Map<String, Value> {
        if !self.state.get(key).is_some_and(Value::is_object) {
            self.state.insert(key.into(), json!({}));
        }
        self.state.get_mut(key).unwrap().as_object_mut().unwrap()
    }
    fn items(&mut self) -> &mut Vec<Value> {
        if !self.state.get("inv").is_some_and(Value::is_array) {
            self.state.insert("inv".into(), json!([]));
        }
        self.state.get_mut("inv").unwrap().as_array_mut().unwrap()
    }
    fn name(&self, id: i32) -> Option<String> {
        self.state
            .get("names")
            .and_then(|n| n.get(id.to_string()))
            .and_then(Value::as_str)
            .map(str::to_owned)
    }
    fn view(&self) -> Value {
        let mut v = Map::new();
        if self.cutscene {
            let npcs: Vec<Value> = self.npcs.iter().map(|n| self.label(*n)).collect();
            v.insert("npcs".into(), json!(npcs));
        }
        if self.dialogue {
            let f = self.fields.lock().unwrap();
            v.insert(
                "cutscene".into(),
                f.cutscene.as_ref().map_or(Value::Null, |c| json!(c)),
            );
            v.insert("npc".into(), self.opt(self.npc.as_ref()));
            v.insert("other".into(), self.opt(f.other.as_ref()));
            v.insert("grubfoot".into(), self.opt(f.grubfoot.as_ref()));
            v.insert("dialIndex".into(), json!(f.dial_index));
            v.insert("index".into(), json!(f.index));
            v.insert(
                "type".into(),
                f.kind.map_or(Value::Null, |k| json!(k.name())),
            );
            v.insert("quest".into(), json!(f.quest));
        }
        Value::Object(v)
    }
    fn lines(lines: &[&str]) -> Value {
        json!(lines)
    }
}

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
            self.made[npc - 1].0
        })
    }
    fn npc_name(&mut self, npc: &Node) -> Result<String> {
        let id = self.npc_id(npc)?;
        Ok(self.name(id).unwrap_or_else(|| format!("Npc {id}")))
    }
    fn location(&mut self, e: &Node) -> Result<Loc> {
        if *e == PLAYER {
            return Ok(loc(&self.state["loc"]).unwrap());
        }
        Ok(self.made[e - 1].1)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Ok(self.name(id).unwrap_or_else(|| "null".into()))
    }
    fn start_base(&mut self, c: &String, player: &Node, login: bool) -> Result<bool> {
        let p = self.label(*player);
        self.emit(json!(["cutsceneStart", c, p, login, 0]));
        Ok(self.state.get("starts") != Some(&Value::Bool(false)))
    }
    fn cutscene_stop(&mut self, c: &String, fade: bool) -> Result<()> {
        self.emit(json!(["cutsceneStop", c, fade]));
        Ok(())
    }
    fn create_region(&mut self, _: &String, id: i32) -> Result<i32> {
        self.emit(json!(["createRegion", id]));
        let region = self.number("regionId");
        self.region = Some(region);
        Ok(region)
    }
    fn set_region_base(&mut self, c: &String) -> Result<()> {
        self.emit(json!(["setRegionBase", c]));
        Ok(())
    }
    fn register_region(&mut self, c: &String, id: i32) -> Result<()> {
        self.emit(json!(["registerRegion", c, id]));
        Ok(())
    }
    fn dialogue_add(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["interpreterAdd", id, gd::DIALOGUE_CLASS]));
        Ok(())
    }
    fn interpreter_open(&mut self, _: &Node, id: i32, npc: &Node, c: &String) -> Result<bool> {
        let n = self.label(*npc);
        self.emit(json!(["interpreterOpen", id, [n, c]]));
        Ok(self.state.get("opens") != Some(&Value::Bool(false)))
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        self.emit(json!(["random", max]));
        let draws = self.state.get_mut("draws").and_then(Value::as_array_mut);
        Ok(match draws {
            Some(d) if !d.is_empty() => d.remove(0).as_i64().unwrap() as i32,
            _ => 0,
        })
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<Node>> {
        self.emit(json!(["findNPC", id]));
        let found = self.state.get("found").and_then(Value::as_array);
        if !found.is_some_and(|f| f.contains(&json!(id))) {
            return Ok(None);
        }
        let at = loc(&self.state["foundLoc"]).unwrap();
        Ok(Some(self.new_npc(id, at)))
    }
    fn tribe_stage(&mut self, _: &Node) -> Result<i32> {
        self.emit(json!(["questStage", "THE_LOST_TRIBE"]));
        Ok(self.number("tlt"))
    }
    fn activity_start(&mut self, p: &Node, name: &str, login: bool) -> Result<bool> {
        let p = self.label(*p);
        self.emit(json!(["activityStart", p, name, login, 0]));
        Ok(true)
    }
    fn lock(&mut self, e: &Node) -> Result<()> {
        let e = self.label(*e);
        self.emit(json!(["lock", e]));
        Ok(())
    }
    fn set_direction_west(&mut self, e: &Node) -> Result<()> {
        let e = self.label(*e);
        self.emit(json!(["setDirection", e, "WEST"]));
        Ok(())
    }
    fn face(&mut self, e: &Node, t: Option<&Node>) -> Result<()> {
        let (e, t) = (self.label(*e), self.opt(t));
        self.emit(json!(["face", e, t]));
        Ok(())
    }
    fn face_location(&mut self, e: &Node, l: Loc) -> Result<()> {
        let e = self.label(*e);
        self.emit(json!(["faceLocation", e, l[0], l[1], l[2]]));
        Ok(())
    }
    fn npc_create(&mut self, id: i32, l: Loc) -> Result<Node> {
        self.emit(json!(["npcCreate", id, l[0], l[1], l[2]]));
        Ok(self.new_npc(id, l))
    }
    fn npc_init(&mut self, n: &Node) -> Result<()> {
        let n = self.label(*n);
        self.emit(json!(["npcInit", n]));
        Ok(())
    }
    fn set_walks(&mut self, n: &Node, walks: bool) -> Result<()> {
        let n = self.label(*n);
        self.emit(json!(["setWalks", n, walks]));
        Ok(())
    }
    fn transform(&mut self, n: &Node, id: i32) -> Result<()> {
        let l = self.label(*n);
        self.emit(json!(["transform", l, id]));
        self.made[n - 1].0 = id;
        Ok(())
    }
    fn teleport(&mut self, e: &Node, l: Loc) -> Result<()> {
        let e = self.label(*e);
        self.emit(json!(["teleport", e, l[0], l[1], l[2]]));
        Ok(())
    }
    fn path_walk(&mut self, e: &Node, l: Loc) -> Result<()> {
        let e = self.label(*e);
        self.emit(json!(["pathFind", e, l[0], l[1], l[2]]));
        self.emit(json!(["pathWalk", e]));
        Ok(())
    }
    fn camera(&mut self, _: Option<&Node>, v: View) -> Result<()> {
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
    fn scenery_at(&mut self, l: Loc) -> Result<Option<(i32, Loc)>> {
        self.emit(json!(["getObject", l[0], l[1], l[2]]));
        Ok(self
            .state
            .get("object")
            .and_then(Value::as_i64)
            .map(|id| (id as i32, l)))
    }
    fn scenery_animation(&mut self, _: &Node, o: &(i32, Loc), id: i32) -> Result<()> {
        self.emit(json!(["sceneryAnimation", format!("scenery:{}", o.0), id]));
        Ok(())
    }
    fn message(&mut self, _: &Node, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn attribute_int(&mut self, _: &Node, key: &str, default: i32) -> Result<i32> {
        self.emit(json!(["getAttribute", key, default]));
        Ok(self
            .map("attrs")
            .get(key)
            .and_then(Value::as_i64)
            .map_or(default, |v| v as i32))
    }
    fn set_attribute_int(&mut self, _: &Node, key: &str, value: i32) -> Result<()> {
        self.emit(json!(["setAttribute", key, value]));
        self.map("attrs").insert(key.into(), json!(value));
        Ok(())
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.number("ticks"))
    }
    fn get_varp(&mut self, p: &Node, id: i32) -> Result<i32> {
        let p = self.label(*p);
        self.emit(json!(["getVarp", p, id]));
        Ok(self
            .map("varps")
            .get(&id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32)
    }
    fn set_varp(&mut self, p: &Node, id: i32, value: i32) -> Result<()> {
        let p = self.label(*p);
        self.emit(json!(["setVarp", p, id, value, false]));
        self.map("varps").insert(id.to_string(), json!(value));
        Ok(())
    }
    fn quest_stage(&mut self, _: &Node) -> Result<i32> {
        self.emit(json!(["questStage", "GOBLIN_DIPLOMACY"]));
        Ok(self.number("stage"))
    }
    fn set_quest_stage(&mut self, _: &Node, stage: i32) -> Result<()> {
        self.emit(json!(["setQuestStage", "GOBLIN_DIPLOMACY", stage]));
        self.state.insert("stage".into(), json!(stage));
        Ok(())
    }
    fn quest_start(&mut self, _: &Node) -> Result<()> {
        self.emit(json!(["questStart", "GOBLIN_DIPLOMACY"]));
        Ok(())
    }
    fn quest_finish(&mut self, _: &Node) -> Result<()> {
        self.emit(json!(["questFinish", "GOBLIN_DIPLOMACY"]));
        Ok(())
    }
    fn contains_item(&mut self, _: &Node, id: i32) -> Result<bool> {
        self.emit(json!(["invContainsItem", id, 1]));
        Ok(self.items().iter().any(|v| v.as_i64() == Some(id as i64)))
    }
    fn inventory_add(&mut self, _: &Node, id: i32) -> Result<bool> {
        self.emit(json!(["invAdd", id, 1]));
        if self.state.get("full") == Some(&Value::Bool(true)) {
            return Ok(false);
        }
        self.items().push(json!(id));
        Ok(true)
    }
    fn inventory_remove(&mut self, _: &Node, ids: &[i32]) -> Result<bool> {
        let mut all = true;
        for id in ids {
            self.emit(json!(["invRemove", id, 1]));
            let items = self.items();
            match items.iter().position(|v| v.as_i64() == Some(*id as i64)) {
                Some(i) => {
                    items.remove(i);
                }
                None => all = false,
            }
        }
        Ok(all)
    }
    fn ground_create(&mut self, id: i32, p: &Node) -> Result<()> {
        let p = self.label(*p);
        self.emit(json!(["groundCreate", id, 1, p]));
        Ok(())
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
        self.emit(json!([
            "sendDialogues",
            who,
            expression,
            Self::lines(lines)
        ]));
        Ok(())
    }
    fn send_options(&mut self, _: &String, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["sendOptions", title, Self::lines(options)]));
        Ok(())
    }
    fn send_item_message_player(&mut self, _: &Node, id: i32, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendItemMessage", id, Self::lines(lines)]));
        Ok(())
    }
    fn send_plain_message(&mut self, _: &Node, hide: bool, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendPlainMessage", hide, Self::lines(lines)]));
        Ok(())
    }
    fn close(&mut self, _: &String) -> Result<()> {
        self.emit(json!(["interpreterClose"]));
        Ok(())
    }
    fn submit(&mut self, pulse: Pulse<Self>) -> Result<()> {
        let n = self.pulses.len();
        self.emit(json!(["submit", gd::PULSE_CLASS, 1, ["player"], n]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn put_item_handler(&mut self, id: i32, key: &str, class: &'static str) -> Result<()> {
        self.emit(json!(["putItemHandler", id, key, class]));
        Ok(())
    }
    fn put_scenery_handler(&mut self, id: i32, key: &str, class: &'static str) -> Result<()> {
        self.emit(json!(["putHandler", id, key, class]));
        Ok(())
    }
    fn add_use_with(&mut self, id: i32, kind: i32, class: &'static str) -> Result<()> {
        self.emit(json!(["addUseWith", id, kind, class]));
        Ok(())
    }
    fn define_plugin(&mut self, class: &'static str) -> Result<()> {
        self.emit(json!(["definePlugin", class]));
        Ok(())
    }
}

fn failure(e: Error) -> Value {
    json!(match e {
        Error::Null => "Null",
        Error::ClassCast => "Cast",
        Error::Index => "Index",
        Error::Binding(t) => panic!("binding error {t}"),
    })
}

fn cutscene(w: &World) -> Result<String> {
    if w.cutscene {
        Ok("cutscene".into())
    } else {
        Err(Error::Null)
    }
}

/// The general an open passes: the cutscene's second NPC (Wartface), or
/// one made where the case says ("general" at "npcLoc").
fn talker(w: &mut World) -> Node {
    if w.cutscene && w.npcs.len() > 1 {
        return w.npcs[1];
    }
    let at = loc(&w.state["npcLoc"]).unwrap();
    let id = w.number("general");
    w.new_npc(id, at)
}

fn target(op: &Value) -> Target {
    let id = op["id"].as_i64().unwrap() as i32;
    if op["node"] == json!("item") {
        Target::Item(id)
    } else {
        Target::Scenery(id)
    }
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let d = "dialogue".to_owned();
    Ok(match op["op"].as_str().unwrap() {
        "proto" => json!([gd::CUTSCENE_NAME, gd::CUTSCENE_CLASS, gd::FADE]),
        "register" => {
            gd::register(w)?;
            Value::Null
        }
        "instance" => {
            w.cutscene = true;
            w.npcs.clear();
            w.base_from_state();
            json!([gd::CUTSCENE_NAME, gd::CUTSCENE_CLASS, "player"])
        }
        "configure" => {
            let c = cutscene(w)?;
            gd::configure(w, &c)?;
            w.region.map_or(Value::Null, |r| json!(r))
        }
        "start" => {
            let c = cutscene(w)?;
            let login = op["login"] == json!(true);
            json!(gd::start(w, &c, &PLAYER, login)?)
        }
        "open" => {
            let c = cutscene(w)?;
            gd::open(w, &c)?;
            Value::Null
        }
        "spawn" => {
            cutscene(w)?;
            json!(gd::spawn_location())
        }
        "startLoc" => {
            let c = cutscene(w)?;
            json!(gd::start_location(w, &c)?)
        }
        "dialogue" => {
            w.dialogue = true;
            w.stage = 0;
            w.npc = None;
            w.fields = Arc::new(Mutex::new(Fields::default()));
            json!([gd::DIALOGUE_CLASS, [gd::WARTFACE, gd::BENTNOZE]])
        }
        "dOpen" => {
            let args = match op["arg"].as_str().unwrap() {
                "none" => vec![],
                "null" => vec![Arg::Null],
                "npc" => vec![Arg::Npc(talker(w))],
                "npcOther" => vec![Arg::Npc(talker(w)), Arg::Other],
                "npcNull" => vec![Arg::Npc(talker(w)), Arg::Null],
                _ => {
                    let n = talker(w);
                    match cutscene(w) {
                        Ok(c) => vec![Arg::Npc(n), Arg::Cutscene(c)],
                        Err(_) => vec![Arg::Npc(n), Arg::Null],
                    }
                }
            };
            // The view's cutscene field is the case's one cutscene.
            json!(gd::dialogue_open(w, &d, &args)?)
        }
        "handle" => {
            let button = op["button"].as_i64().unwrap_or(0) as i32;
            json!(gd::handle(w, &d, button)?)
        }
        "stage" => {
            w.stage = op["stage"].as_i64().unwrap() as i32;
            Value::Null
        }
        "pulse" => {
            let n = op["n"].as_u64().unwrap() as usize;
            if n >= w.pulses.len() {
                json!("no pulse")
            } else {
                let mut p = w.pulses[n].clone();
                let done = gd::pulse(w, &mut p);
                w.pulses[n].counter = p.counter;
                json!(done?)
            }
        }
        "plugin" => {
            gd::plugin_new_instance(w)?;
            Value::Null
        }
        "option" => {
            let option = op["option"].as_str().unwrap();
            json!(gd::plugin_handle(w, &PLAYER, target(op), option)?)
        }
        "isWalk" => json!([false, gd::is_walk(target(op))]),
        "mail" => {
            gd::mail_new_instance(w)?;
            Value::Null
        }
        "use" => {
            let used = op["used"].as_i64().unwrap() as i32;
            let with = op["with"].as_i64().unwrap() as i32;
            json!(gd::mail_handle(w, &PLAYER, used, with)?)
        }
        "forConfig" => json!(gd::for_config(w, &PLAYER)?.name()),
        "setConfig" => {
            let foot = GrubFoot::by_name(op["type"].as_str().unwrap()).unwrap();
            gd::set_config(w, &PLAYER, foot)?;
            Value::Null
        }
        "set" => {
            for (k, v) in op["state"].as_object().unwrap() {
                w.state.insert(k.clone(), v.clone());
            }
            if op["state"].get("base").is_some() {
                w.base_from_state();
            }
            Value::Null
        }
        other => panic!("{other}"),
    })
}

pub fn replay(case: &Value) -> Value {
    let mut w = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: vec![],
        pulses: vec![],
        cutscene: false,
        base: None,
        region: None,
        made: vec![],
        npcs: vec![],
        dialogue: false,
        stage: 0,
        npc: None,
        fields: Arc::new(Mutex::new(Fields::default())),
    };
    let mut out = vec![];
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(e) => {
                result.insert("throws".into(), failure(e));
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        result.insert(
            "stage".into(),
            if w.dialogue {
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
