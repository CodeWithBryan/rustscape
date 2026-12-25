//! The native side of the Plague City listener corpus: replays one case's
//! operations over `world::content::ardougne::plague_city_listeners` with a
//! recording world that answers from the case's declared state, as the
//! oracle's adapters do (oracle/plague-city/adapters/oracle/W.java).
use rs09_server::world::content::ardougne::plague_city_listeners::{
    self as pcl, Attr, Error, Face, FileKind, KidnapShared, Lambda, Loc, Node, Registration,
    Result, Scen, Script, Topic,
};
use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
enum E {
    Player,
    Npc(usize),
}

struct World<'a> {
    state: &'a Value,
    trace: Vec<Value>,
    location: Loc,
    stage: i32,
    attributes: HashMap<String, Attr>,
    inventory: Vec<(i32, i32)>,
    /// The NPCs (id, location) by index.
    npcs: Vec<(i32, Option<Loc>)>,
    on: HashMap<String, Lambda>,
    uses: HashMap<String, Lambda>,
    digs: HashMap<Loc, Lambda>,
    dests: HashMap<String, Lambda>,
    scripts: Vec<Script<E>>,
    /// The open file: its kind, speaker and stage.
    file: Option<(FileKind, Option<E>, i32)>,
    /// openDialogue's file during a file's handle (applied after it).
    opened: Option<(FileKind, Option<E>)>,
    shared: KidnapShared<E>,
    run: bool,
    base: Option<Loc>,
    added: Vec<(i32, usize)>,
    kept_continue: bool,
    kept_end: bool,
    /// Whether UndergroundCutscene was made (`runStage` before answers "none").
    cutscene: bool,
}

fn loc(v: &Value) -> Loc {
    let n = |k: usize| v[k].as_i64().unwrap() as i32;
    [n(0), n(1), n(2)]
}
fn strip(key: &str) -> &str {
    key.strip_prefix("/save:").unwrap_or(key)
}
fn attr_json(a: Attr) -> Value {
    match a {
        Attr::Bool(b) => json!(b),
        Attr::Int(i) => json!(i),
    }
}

impl World<'_> {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn get(&self, key: &str) -> &Value {
        &self.state["player"][key]
    }
    fn flag(&self, key: &str) -> bool {
        self.get(key) == &json!(true)
    }
    fn holds(&self, key: &str, id: i32) -> bool {
        self.get(key)
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v.as_i64() == Some(i64::from(id))))
    }
    fn amount(&self, id: i32) -> i32 {
        self.inventory
            .iter()
            .filter(|s| s.0 == id)
            .map(|s| s.1)
            .sum()
    }
    fn name(e: &E) -> Value {
        match e {
            E::Player => json!("player"),
            E::Npc(i) => json!(format!("npc#{i}")),
        }
    }
    fn opt_name(e: Option<&E>) -> Value {
        e.map_or(Value::Null, Self::name)
    }
    fn free_slots_value(&self) -> i32 {
        self.get("freeSlots").as_i64().unwrap_or(10) as i32
    }
}

fn options_json(options: &[&str]) -> Value {
    json!(options)
}

impl pcl::Listen for World<'_> {
    fn listen(&mut self, _: &'static str, r: Registration) -> Result<()> {
        match r {
            Registration::On {
                id,
                ty,
                options,
                lambda,
            } => {
                self.emit(json!([
                    "on",
                    [id],
                    ty.name(),
                    options_json(options),
                    lambda.label()
                ]));
                for o in options {
                    self.on.insert(format!("{id}:{}", o.to_lowercase()), lambda);
                }
            }
            Registration::UseWith {
                ty,
                used,
                with,
                lambda,
            } => {
                self.emit(json!([
                    "onUseWith",
                    ty.name(),
                    used,
                    [with],
                    lambda.label()
                ]));
                self.uses.insert(format!("{used}:{with}"), lambda);
            }
            Registration::Dig { at, lambda } => {
                self.emit(json!(["onDig", at, lambda.label()]));
                self.digs.insert(at, lambda);
            }
            Registration::Dest {
                ty,
                id,
                options,
                lambda,
            } => {
                self.emit(json!([
                    "setDest",
                    ty.name(),
                    [id],
                    options_json(options),
                    lambda.label()
                ]));
                for o in options {
                    self.dests
                        .insert(format!("{id}:{}", o.to_lowercase()), lambda);
                }
            }
        }
        Ok(())
    }
}

impl pcl::World for World<'_> {
    type E = E;
    fn player(&self) -> E {
        E::Player
    }
    fn location(&mut self, e: &E) -> Result<Loc> {
        self.emit(json!(["location", Self::name(e)]));
        match e {
            E::Player => Ok(self.location),
            E::Npc(i) => self.npcs[*i].1.ok_or(Error::Null),
        }
    }
    fn npc_id(&mut self, e: &E) -> Result<i32> {
        match e {
            E::Npc(i) => Ok(self.npcs[*i].0),
            E::Player => Err(Error::ClassCast),
        }
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn send_dialogue(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["sendDialogue", text]));
        Ok(())
    }
    fn send_dialogue_lines(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogueLines", lines]));
        Ok(())
    }
    fn send_item_dialogue(&mut self, item: i32, text: &str) -> Result<()> {
        self.emit(json!(["sendItemDialogue", item, text]));
        Ok(())
    }
    fn send_player_dialogue(&mut self, text: &str, expr: &str, hide: bool) -> Result<()> {
        self.emit(json!(["sendPlayerDialogue", text, expr, hide]));
        Ok(())
    }
    fn send_npc_dialogue(&mut self, npc: i32, text: &str, expr: &str, hide: bool) -> Result<()> {
        self.emit(json!(["sendNPCDialogue", npc, text, expr, hide]));
        Ok(())
    }
    fn open_dialogue_id(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["openDialogue", id, []]));
        Ok(())
    }
    fn open_dialogue_file(&mut self, file: FileKind, args: &[Option<E>]) -> Result<()> {
        let names: Vec<Value> = args.iter().map(|a| Self::opt_name(a.as_ref())).collect();
        self.emit(json!(["openDialogue", file.class(), names]));
        let npc = args.first().cloned().flatten();
        self.opened = Some((file, npc));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["openInterface", id]));
        Ok(())
    }
    fn set_interface_text(&mut self, text: &str, iface: i32, child: i32) -> Result<()> {
        self.emit(json!(["setInterfaceText", text, iface, child]));
        Ok(())
    }
    fn quest_stage(&mut self) -> Result<i32> {
        self.emit(json!(["getQuestStage", pcl::QUEST]));
        Ok(self.stage)
    }
    fn set_quest_stage(&mut self, stage: i32) -> Result<()> {
        self.emit(json!(["setQuestStage", pcl::QUEST, stage]));
        self.stage = stage;
        Ok(())
    }
    fn quest_complete(&mut self) -> Result<bool> {
        self.emit(json!(["isQuestComplete", pcl::QUEST]));
        Ok(self.flag("complete"))
    }
    fn handle_autowalk_door(&mut self, e: &E, door: Option<Scen>) -> Result<bool> {
        self.emit(json!(["handleAutowalkDoor", Self::name(e), door]));
        Ok(true)
    }
    fn replace_scenery(&mut self, s: Scen, with: i32, ticks: i32, loc: Option<Loc>) -> Result<()> {
        self.emit(json!(["replaceScenery", s, with, ticks, loc]));
        Ok(())
    }
    fn add_scenery(&mut self, id: i32, at: Loc, rotation: i32, ty: i32) -> Result<Scen> {
        self.emit(json!(["addScenery", id, at, rotation, ty]));
        Ok([id, at[0], at[1], at[2]])
    }
    fn remove_scenery(&mut self, s: Scen) -> Result<()> {
        self.emit(json!(["removeScenery", s]));
        Ok(())
    }
    fn get_scenery(&mut self, at: Loc) -> Result<Option<Scen>> {
        self.emit(json!(["getScenery", at]));
        let all = self.state["scenery"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        Ok(all.iter().find_map(|s| {
            let n = |k: usize| s[k].as_i64().unwrap() as i32;
            ([n(1), n(2), n(3)] == at).then(|| [n(0), at[0], at[1], at[2]])
        }))
    }
    fn teleport(&mut self, e: &E, to: Loc, ty: &str) -> Result<bool> {
        self.emit(json!(["teleport", Self::name(e), to, ty]));
        Ok(true)
    }
    fn face(&mut self, e: &E, to: Face<E>) -> Result<()> {
        let to = match to {
            Face::Entity(t) => Self::name(&t),
            Face::Loc(l) => json!(l),
        };
        self.emit(json!(["face", Self::name(e), to, -1]));
        Ok(())
    }
    fn reset_face(&mut self, e: &E) -> Result<()> {
        self.emit(json!(["resetFace", Self::name(e)]));
        Ok(())
    }
    fn animate(&mut self, e: &E, anim: i32, forced: bool) -> Result<()> {
        self.emit(json!(["animate", Self::name(e), anim, forced]));
        Ok(())
    }
    fn animate_scenery(&mut self, s: Scen, anim: i32, global: bool) -> Result<()> {
        self.emit(json!(["animateScenery", s, anim, global]));
        Ok(())
    }
    fn send_chat(&mut self, e: &E, text: &str, delay: i32) -> Result<()> {
        self.emit(json!(["sendChat", Self::name(e), text, delay]));
        Ok(())
    }
    fn send_graphics(&mut self, id: i32, height: i32, at: Loc) -> Result<()> {
        self.emit(json!(["sendGraphics", id, height, at]));
        Ok(())
    }
    fn impact(&mut self, e: &E, amount: i32, ty: &str) -> Result<()> {
        self.emit(json!(["impact", Self::name(e), amount, ty]));
        Ok(())
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        self.emit(json!(["setVarbit", id, value, save]));
        Ok(())
    }
    fn force_walk(&mut self, e: &E, to: Loc, ty: &str) -> Result<()> {
        self.emit(json!(["forceWalk", Self::name(e), to, ty]));
        Ok(())
    }
    fn force_move(
        &mut self,
        start: Loc,
        dest: Loc,
        start_arrive: i32,
        dest_arrive: i32,
        dir: Option<&str>,
        anim: i32,
        callback: bool,
    ) -> Result<()> {
        self.emit(json!([
            "forceMove",
            start,
            dest,
            start_arrive,
            dest_arrive,
            dir,
            anim,
            callback
        ]));
        Ok(())
    }
    fn queue_script(
        &mut self,
        e: &E,
        delay: i32,
        strength: &str,
        persist: bool,
        script: Script<E>,
    ) -> Result<()> {
        self.emit(json!([
            "queueScript",
            Self::name(e),
            delay,
            strength,
            persist,
            self.scripts.len()
        ]));
        self.scripts.push(script);
        Ok(())
    }
    fn delay_script(&mut self, e: &E, ticks: i32) -> Result<bool> {
        self.emit(json!(["delayScript", Self::name(e), ticks]));
        Ok(false)
    }
    fn stop_executing(&mut self, e: &E) -> Result<bool> {
        self.emit(json!(["stopExecuting", Self::name(e)]));
        Ok(true)
    }
    fn get_attribute(&mut self, key: &str, default: Attr) -> Result<Attr> {
        self.emit(json!(["getAttribute", "player", key, attr_json(default)]));
        Ok(self.attributes.get(strip(key)).copied().unwrap_or(default))
    }
    fn set_attribute(&mut self, key: &str, value: Attr) -> Result<()> {
        self.emit(json!(["setAttribute", "player", key, attr_json(value)]));
        self.attributes.insert(strip(key).into(), value);
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", "player", key]));
        self.attributes.remove(strip(key));
        Ok(())
    }
    fn increment_attribute(&mut self, key: &str, amount: i32) -> Result<()> {
        self.emit(json!(["incrementAttribute", "player", key, amount]));
        let v = match self.attributes.get(strip(key)) {
            None => 0,
            Some(Attr::Int(i)) => *i,
            Some(Attr::Bool(_)) => return Err(Error::ClassCast),
        };
        self.attributes
            .insert(strip(key).into(), Attr::Int(v + amount));
        Ok(())
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["removeItem", id, amount, "INVENTORY"]));
        if self.amount(id) < amount {
            return Ok(false);
        }
        let mut left = amount;
        self.inventory.retain_mut(|s| {
            if left > 0 && s.0 == id {
                let take = left.min(s.1);
                s.1 -= take;
                left -= take;
            }
            s.1 > 0 || s.0 != id
        });
        Ok(true)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["addItem", id, amount, "INVENTORY"]));
        if self.flag("addFails") {
            return Ok(false);
        }
        self.inventory.push((id, amount));
        Ok(true)
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inInventory", id, amount]));
        Ok(self.amount(id) >= amount)
    }
    fn in_equipment(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inEquipment", id, amount]));
        Ok(self.holds("equipment", id))
    }
    fn has_an_item(&mut self, id: i32) -> Result<bool> {
        self.emit(json!(["hasAnItem", id, false, false]));
        Ok(self.amount(id) > 0 || self.holds("equipment", id) || self.holds("elsewhere", id))
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["hasSpaceFor", id, amount]));
        Ok(self.free_slots_value() > 0)
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.emit(json!(["freeSlots"]));
        Ok(self.free_slots_value())
    }
    fn npc_new(&mut self, id: i32) -> Result<E> {
        self.npcs.push((id, None));
        let e = E::Npc(self.npcs.len() - 1);
        self.emit(json!(["npcNew", id, Self::name(&e)]));
        Ok(e)
    }
    fn local_npcs(&mut self, at: Loc, distance: i32) -> Result<Vec<E>> {
        self.emit(json!(["getLocalNPCs", at, distance]));
        let ids = self.state["local"][distance.to_string()]
            .as_array()
            .cloned()
            .unwrap_or_default();
        Ok(ids
            .iter()
            .map(|v| E::Npc(v.as_u64().unwrap() as usize))
            .collect())
    }
    fn kidnap_shared(&mut self) -> &mut KidnapShared<E> {
        &mut self.shared
    }
    fn npcl(&mut self, npc: Option<&E>, expr: &str, text: &str) -> Result<()> {
        self.emit(json!(["npcl", Self::opt_name(npc), expr, text]));
        Ok(())
    }
    fn npc_lines(&mut self, npc: Option<&E>, expr: &str, lines: &[&str]) -> Result<()> {
        self.emit(json!(["npc", Self::opt_name(npc), expr, lines]));
        Ok(())
    }
    fn playerl(&mut self, expr: &str, text: &str) -> Result<()> {
        self.emit(json!(["playerl", expr, text]));
        Ok(())
    }
    fn file_end(&mut self) -> Result<()> {
        self.emit(json!(["end"]));
        Ok(())
    }
    fn options(&mut self, options: &[&str]) -> Result<()> {
        self.emit(json!(["options", options, "Select an Option"]));
        Ok(())
    }
    fn show_topics(&mut self, topics: &[Topic]) -> Result<()> {
        let rows: Vec<Value> = topics
            .iter()
            .map(|t| json!(["ASKING", t.text, t.to_stage, false, null]))
            .collect();
        self.emit(json!(["showTopics", rows, "Select an Option"]));
        Ok(())
    }
    fn run_toggled(&mut self) -> Result<bool> {
        self.emit(json!(["isRunToggled"]));
        Ok(self.run)
    }
    fn toggle_run(&mut self) -> Result<()> {
        self.emit(json!(["toggleRun"]));
        self.run = !self.run;
        Ok(())
    }
    fn cs_set_exit(&mut self, at: Loc) -> Result<()> {
        self.emit(json!(["cs.setExit", at]));
        Ok(())
    }
    fn cs_load_region(&mut self, region: i32) -> Result<()> {
        self.emit(json!(["cs.loadRegion", region]));
        if self.state["base"].is_array() {
            self.base = Some(loc(&self.state["base"]));
        }
        Ok(())
    }
    fn cs_base(&mut self) -> Result<Loc> {
        self.emit(json!(["cs.base"]));
        self.base.ok_or(Error::Uninitialized)
    }
    fn cs_add_npc(&mut self, id: i32, rx: i32, ry: i32, dir: &str, plane: i32) -> Result<()> {
        self.npcs.push((id, Some([rx, ry, plane])));
        let i = self.npcs.len() - 1;
        self.added.push((id, i));
        self.emit(json!([
            "cs.addNPC",
            id,
            rx,
            ry,
            dir,
            plane,
            Self::name(&E::Npc(i))
        ]));
        Ok(())
    }
    fn cs_get_npc(&mut self, id: i32) -> Result<Option<E>> {
        self.emit(json!(["cs.getNPC", id]));
        Ok(self.added.iter().find(|a| a.0 == id).map(|a| E::Npc(a.1)))
    }
    fn cs_fade_to_black(&mut self) -> Result<()> {
        self.emit(json!(["cs.fadeToBlack"]));
        Ok(())
    }
    fn cs_fade_from_black(&mut self) -> Result<()> {
        self.emit(json!(["cs.fadeFromBlack"]));
        Ok(())
    }
    fn cs_teleport(&mut self, e: &E, rx: i32, ry: i32, plane: i32) -> Result<()> {
        self.emit(json!(["cs.teleport", Self::name(e), rx, ry, plane]));
        Ok(())
    }
    fn cs_move(&mut self, e: &E, rx: i32, ry: i32) -> Result<()> {
        self.emit(json!(["cs.move", Self::name(e), rx, ry]));
        Ok(())
    }
    fn cs_dialogue_update(&mut self, npc: i32, expr: &str, text: &str, hide: bool) -> Result<()> {
        self.emit(json!(["cs.dialogueUpdate", npc, expr, text, hide]));
        self.kept_continue = true;
        Ok(())
    }
    fn cs_timed_update(&mut self, ticks: i32, new_stage: i32) -> Result<()> {
        self.emit(json!(["cs.timedUpdate", ticks, new_stage]));
        Ok(())
    }
    fn cs_end(&mut self) -> Result<()> {
        self.emit(json!(["cs.end", true, true]));
        self.kept_end = true;
        Ok(())
    }
    fn cs_move_camera(&mut self, rx: i32, ry: i32, height: i32, speed: i32) -> Result<()> {
        self.emit(json!(["cs.moveCamera", rx, ry, height, speed]));
        Ok(())
    }
    fn cs_rotate_camera(&mut self, rx: i32, ry: i32, height: i32, speed: i32) -> Result<()> {
        self.emit(json!(["cs.rotateCamera", rx, ry, height, speed]));
        Ok(())
    }
}

fn node(w: &World, d: &Value) -> Node<E> {
    if let Some(s) = d.get("scenery") {
        let n = |k: usize| s[k].as_i64().unwrap() as i32;
        return Node::Scenery([n(0), n(1), n(2), n(3)]);
    }
    if let Some(i) = d.get("npc") {
        let i = i.as_u64().unwrap() as usize;
        assert!(i < w.npcs.len());
        return Node::Npc(E::Npc(i));
    }
    let a = &d["item"];
    Node::Item(a[0].as_i64().unwrap() as i32, a[1].as_i64().unwrap() as i32)
}

fn failure(e: Error) -> Value {
    json!(match e {
        Error::Null => "Null".to_string(),
        Error::ClassCast => "ClassCast".to_string(),
        Error::Uninitialized => "Uninitialized".to_string(),
        Error::Binding(s) => s,
    })
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let i = |k: &str| op[k].as_i64().unwrap() as i32;
    Ok(match op["op"].as_str().unwrap() {
        "define" => {
            match op["class"].as_str().unwrap() {
                "sarah" => pcl::define_sarahs_box(w)?,
                "hq" => pcl::define_mourner_hq(w)?,
                _ => pcl::define_listeners(w)?,
            }
            Value::Null
        }
        "on" => {
            let key = format!("{}:{}", i("id"), op["option"].as_str().unwrap());
            let Some(lambda) = w.on.get(&key).copied() else {
                return Ok(json!("none"));
            };
            let n = node(w, &op["node"]);
            json!(pcl::on(w, lambda, &n)?)
        }
        "use" => {
            let Some(lambda) = w.uses.get(&format!("{}:{}", i("used"), i("with"))).copied() else {
                return Ok(json!("none"));
            };
            let n = node(w, &op["node"]);
            json!(pcl::use_with(w, lambda, &n)?)
        }
        "dig" => {
            if !w.digs.contains_key(&loc(&op["at"])) {
                return Ok(json!("none"));
            }
            pcl::dig(w)?;
            Value::Null
        }
        "dest" => {
            let Some(lambda) = w
                .dests
                .get(&format!("{}:{}", i("id"), op["option"].as_str().unwrap()))
                .copied()
            else {
                return Ok(json!("none"));
            };
            let n = node(w, &op["node"]);
            json!(pcl::dest(lambda, &n)?)
        }
        "script" => {
            let k = i("index") as usize;
            let Some(s) = w.scripts.get(k).cloned() else {
                return Ok(json!("none"));
            };
            json!(pcl::script(w, &s, i("stage"))?)
        }
        "file" => {
            let Some((kind, mut npc, mut stage)) = w.file.clone() else {
                return Ok(json!("none"));
            };
            let result = pcl::file_handle(w, kind, &mut npc, &mut stage, i("button"));
            w.file = Some((kind, npc, stage));
            result?;
            json!(stage)
        }
        "setStage" => {
            let Some(f) = w.file.as_mut() else {
                return Ok(json!("none"));
            };
            f.2 = i("stage");
            Value::Null
        }
        "kidnap" => {
            let npc = op
                .get("npc")
                .and_then(Value::as_u64)
                .map(|n| E::Npc(n as usize));
            json!(pcl::kidnap_dialogue_handle(w, npc)?)
        }
        "ids" => json!(pcl::KIDNAP_IDS),
        "cutscene" => {
            w.base = None;
            w.added.clear();
            pcl::cutscene_setup(w)?;
            Value::Null
        }
        "runStage" => {
            if !w.cutscene {
                return Ok(json!("none"));
            }
            pcl::cutscene_stage(w, i("stage"))?;
            Value::Null
        }
        "continue" => {
            if !std::mem::take(&mut w.kept_continue) {
                return Ok(json!("none"));
            }
            w.emit(json!(["cs.incrementStage"]));
            Value::Null
        }
        "endActions" => {
            if !std::mem::take(&mut w.kept_end) {
                return Ok(json!("none"));
            }
            pcl::cutscene_end_actions(w)?;
            Value::Null
        }
        "move" => {
            w.location = loc(&op["at"]);
            Value::Null
        }
        other => panic!("unknown op {other}"),
    })
}

pub fn replay(case: &Value) -> Value {
    let state = &case["state"];
    let p = &state["player"];
    let mut w = World {
        state,
        trace: Vec::new(),
        location: if p["location"].is_array() {
            loc(&p["location"])
        } else {
            [2514, 9740, 0]
        },
        stage: p["stage"].as_i64().unwrap_or(0) as i32,
        attributes: HashMap::new(),
        inventory: Vec::new(),
        npcs: Vec::new(),
        on: HashMap::new(),
        uses: HashMap::new(),
        digs: HashMap::new(),
        dests: HashMap::new(),
        scripts: Vec::new(),
        file: None,
        opened: None,
        shared: KidnapShared::default(),
        run: p["run"] == json!(true),
        base: None,
        added: Vec::new(),
        kept_continue: false,
        kept_end: false,
        cutscene: false,
    };
    if let Some(attrs) = p["attributes"].as_object() {
        for (k, v) in attrs {
            let a = match v {
                Value::Bool(b) => Attr::Bool(*b),
                v => Attr::Int(v.as_i64().unwrap() as i32),
            };
            w.attributes.insert(strip(k).into(), a);
        }
    }
    if let Some(inv) = p["inventory"].as_array() {
        for s in inv {
            w.inventory
                .push((s[0].as_i64().unwrap() as i32, s[1].as_i64().unwrap() as i32));
        }
    }
    if let Some(npcs) = state["npcs"].as_array() {
        for n in npcs {
            let v = |k: usize| n[k].as_i64().unwrap() as i32;
            w.npcs.push((v(0), Some([v(1), v(2), v(3)])));
        }
    }
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        if op["op"] == "cutscene" {
            w.cutscene = true;
        }
        let r = step(&mut w, op);
        if let Some((kind, npc)) = w.opened.take() {
            w.file = Some((kind, npc, 0));
        }
        let mut row = serde_json::Map::new();
        match r {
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
