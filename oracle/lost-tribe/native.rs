//! The native side of the Lost Tribe listener corpus: replays one case's
//! actions over `world::content::dorgeshuun::lost_tribe_listeners` with a
//! recording world that answers from the case's declared state, as the
//! oracle's adapters do (oracle/lost-tribe/adapters/oracle/W.java).
use rs09_server::world::content::dorgeshuun::lost_tribe_listeners::{
    self as ltl, Attr, Direction, Error, Loc, Node, Pulse, Result, Tool,
};
use serde_json::{Value, json};
use std::collections::HashMap;

struct World<'a> {
    state: &'a Value,
    trace: Vec<Value>,
    location: Loc,
    stage: i32,
    attributes: HashMap<String, Value>,
    inventory: Vec<(i32, i32)>,
    npcs: Vec<(i32, Loc)>,
    pulses: Vec<(Pulse, i32)>,
    draw: usize,
    registered: bool,
    /// The cutscene's added NPCs (id, index).
    added: Vec<(i32, usize)>,
    cutscene: bool,
    kept_end: bool,
    /// The stage HistoryOfTheGoblinRace's open read (its close event's).
    book: Option<i32>,
}

fn loc(v: &Value) -> Loc {
    let n = |k: usize| v[k].as_i64().unwrap() as i32;
    [n(0), n(1), n(2)]
}
fn strip(key: &str) -> &str {
    key.strip_prefix("/save:").unwrap_or(key)
}
fn lines(l: &[&str]) -> Value {
    json!(l)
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
    fn amount(&self, container: &str, id: i32) -> i32 {
        if container == "inventory" {
            return self
                .inventory
                .iter()
                .filter(|s| s.0 == id)
                .map(|s| s.1)
                .sum();
        }
        self.get(container)
            .as_array()
            .map(|a| {
                a.iter()
                    .filter(|s| s[0].as_i64() == Some(i64::from(id)))
                    .map(|s| s[1].as_i64().unwrap() as i32)
                    .sum()
            })
            .unwrap_or(0)
    }
    fn name(&self, npc: usize) -> String {
        format!("npc#{npc}")
    }
}

impl ltl::World for World<'_> {
    type Npc = usize;
    fn stage(&mut self) -> Result<i32> {
        self.emit(json!(["stage"]));
        Ok(self.stage)
    }
    fn set_stage(&mut self, stage: i32) -> Result<()> {
        self.emit(json!(["setStage", stage]));
        self.stage = stage;
        Ok(())
    }
    fn finish(&mut self) -> Result<()> {
        self.emit(json!(["finish"]));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["open", id]));
        Ok(())
    }
    fn close_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["close", id]));
        Ok(())
    }
    fn interface_config(&mut self, iface: i32, child: i32, hidden: bool) -> Result<()> {
        self.emit(json!(["config", iface, child, hidden]));
        Ok(())
    }
    fn model_on_interface(&mut self, model: i32, iface: i32, child: i32, zoom: i32) -> Result<()> {
        self.emit(json!(["model", model, iface, child, zoom]));
        Ok(())
    }
    fn store_book(&mut self, item: i32) -> Result<bool> {
        self.emit(json!(["storeBook", item]));
        Ok(self.flag("storeBook"))
    }
    fn inventory_contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventory.containsItem", id, amount]));
        Ok(self.amount("inventory", id) >= amount)
    }
    fn bank_contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["bank.containsItem", id, amount]));
        Ok(self.amount("bank", id) >= amount)
    }
    fn inventory_contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventory.contains", id, amount]));
        Ok(self.amount("inventory", id) >= amount)
    }
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventory.add", id, amount]));
        if self.flag("full") {
            return Ok(false);
        }
        self.inventory.push((id, amount));
        Ok(true)
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventory.remove", id, amount]));
        if self.amount("inventory", id) < amount {
            return Ok(false);
        }
        if let Some(i) = self.inventory.iter().position(|s| s.0 == id) {
            self.inventory.remove(i);
            return Ok(true);
        }
        Ok(false)
    }
    fn ground_create(&mut self, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["ground", id, amount]));
        Ok(())
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["addItemOrDrop", id, amount]));
        Ok(())
    }
    fn send_dialogue(&mut self, l: &[&str]) -> Result<()> {
        self.emit(json!(["dialogue", lines(l)]));
        Ok(())
    }
    fn send_item_message(&mut self, item: i32, l: &[&str]) -> Result<()> {
        self.emit(json!(["itemMessage", item, lines(l)]));
        Ok(())
    }
    fn player_says(&mut self, expression: &str, l: &[&str]) -> Result<()> {
        self.emit(json!(["says", "player", expression, lines(l)]));
        Ok(())
    }
    fn npc_says(&mut self, npc: i32, expression: &str, l: &[&str]) -> Result<()> {
        self.emit(json!(["npcSays", npc, expression, lines(l)]));
        Ok(())
    }
    fn open_dialogue(&mut self, id: i32, npc: &usize, arg: &str) -> Result<()> {
        let n = self.name(*npc);
        self.emit(json!(["openDialogue", id, n, arg]));
        Ok(())
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn lock(&mut self) -> Result<()> {
        self.emit(json!(["lock"]));
        Ok(())
    }
    fn unlock(&mut self) -> Result<()> {
        self.emit(json!(["unlock"]));
        Ok(())
    }
    fn walk_reset(&mut self) -> Result<()> {
        self.emit(json!(["walkReset"]));
        Ok(())
    }
    fn add_path(&mut self, x: i32, y: i32, run: bool) -> Result<()> {
        self.emit(json!(["addPath", x, y, run]));
        Ok(())
    }
    fn animate(&mut self, animation: i32, graphics: Option<(i32, i32, i32)>) -> Result<()> {
        let g = graphics.map(|(a, b, c)| json!([a, b, c]));
        self.emit(json!(["animate", animation, g]));
        Ok(())
    }
    fn animation_duration(&mut self, animation: i32) -> Result<i32> {
        let d = &self.state["durations"][animation.to_string()];
        Ok(d.as_i64().map_or(1, |v| v as i32))
    }
    fn animator_reset(&mut self) -> Result<()> {
        self.emit(json!(["animReset"]));
        Ok(())
    }
    fn set_attribute(&mut self, key: &str, value: Attr) -> Result<()> {
        let v = match value {
            Attr::Bool(b) => json!(b),
            Attr::Int(i) => json!(i),
        };
        self.emit(json!(["setAttribute", key, v.clone()]));
        self.attributes.insert(strip(key).to_string(), v);
        Ok(())
    }
    fn get_attribute(&mut self, key: &str, fail: Attr) -> Result<Option<Attr>> {
        self.emit(json!(["getAttribute", key]));
        Ok(match self.attributes.get(strip(key)) {
            None => Some(fail),
            Some(Value::Bool(b)) => Some(Attr::Bool(*b)),
            Some(Value::Number(n)) => Some(Attr::Int(n.as_i64().unwrap() as i32)),
            Some(_) => None,
        }
        .and_then(|a| match (a, fail) {
            (Attr::Bool(_), Attr::Bool(_)) | (Attr::Int(_), Attr::Int(_)) => Some(a),
            _ => None,
        }))
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", key]));
        self.attributes.remove(strip(key));
        Ok(())
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        self.emit(json!(["setVarbit", id, value, save]));
        Ok(())
    }
    fn skill_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["level", skill]));
        Ok(self.get("levels")[skill.to_string()]
            .as_i64()
            .map_or(1, |v| v as i32))
    }
    fn pickaxe(&mut self) -> Result<Option<Tool>> {
        self.emit(json!(["pickaxe"]));
        let t = self.get("pickaxe");
        Ok(t.as_array().map(|t| Tool {
            id: t[0].as_i64().unwrap() as i32,
            animation: t[1].as_i64().unwrap() as i32,
        }))
    }
    fn submit(&mut self, pulse: Pulse) -> Result<()> {
        let delay = pulse.delay();
        self.emit(json!(["submit", delay]));
        self.pulses.push((pulse, delay));
        Ok(())
    }
    fn teleport(&mut self, to: Loc) -> Result<()> {
        self.emit(json!(["teleport", to]));
        Ok(())
    }
    fn random(&mut self, a: i32, b: i32) -> Result<i32> {
        self.emit(json!(["random", a, b]));
        let v = self.state["draws"][self.draw].as_i64();
        if v.is_some() {
            self.draw += 1;
        }
        Ok(v.map_or(1, |v| v as i32))
    }
    fn manual_hit(&mut self, amount: i32) -> Result<()> {
        self.emit(json!(["manualHit", amount, "NORMAL"]));
        Ok(())
    }
    fn location(&mut self) -> Result<Loc> {
        Ok(self.location)
    }
    fn local_npcs(&mut self) -> Result<Vec<usize>> {
        self.emit(json!(["localNpcs"]));
        Ok(self.state["local"]
            .as_array()
            .map(|a| a.iter().map(|v| v.as_u64().unwrap() as usize).collect())
            .unwrap_or_default())
    }
    fn npc_id(&mut self, npc: &usize) -> Result<i32> {
        let n = self.name(*npc);
        self.emit(json!(["npcId", n]));
        Ok(self.npcs[*npc].0)
    }
    fn npc_location(&mut self, npc: &usize) -> Result<Loc> {
        Ok(self.npcs[*npc].1)
    }
    fn equipment(&mut self, slot: i32) -> Result<Option<i32>> {
        self.emit(json!(["equipment.get", slot]));
        Ok(self.get("equipment")[slot.to_string()]
            .as_i64()
            .map(|v| v as i32))
    }
    fn lock_key(&mut self, key: &str, ticks: i32) -> Result<()> {
        self.emit(json!(["lockKey", key, ticks]));
        Ok(())
    }
    fn run_toggled(&mut self) -> Result<bool> {
        self.emit(json!(["runToggled"]));
        Ok(self.flag("run"))
    }
    fn toggle_run(&mut self) -> Result<()> {
        self.emit(json!(["toggleRun"]));
        Ok(())
    }
    fn username(&mut self) -> Result<String> {
        self.emit(json!(["username"]));
        Ok(self
            .get("username")
            .as_str()
            .unwrap_or("Player")
            .to_string())
    }
    fn face_location(&mut self, at: Loc) -> Result<()> {
        self.emit(json!(["faceLocation", at]));
        Ok(())
    }
    fn cs_set_exit(&mut self, at: Loc) -> Result<()> {
        self.emit(json!(["cs.setExit", at]));
        Ok(())
    }
    fn cs_load_region(&mut self, region: i32) -> Result<()> {
        self.emit(json!(["cs.loadRegion", region]));
        Ok(())
    }
    fn cs_add_npc(&mut self, id: i32, x: i32, y: i32, direction: Direction) -> Result<()> {
        let index = self.npcs.len();
        self.npcs.push((id, [x, y, 0]));
        self.added.push((id, index));
        let n = self.name(index);
        self.emit(json!(["cs.addNPC", id, x, y, direction.name(), 0, n]));
        Ok(())
    }
    fn cs_get_npc(&mut self, id: i32) -> Result<Option<usize>> {
        self.emit(json!(["cs.getNPC", id]));
        Ok(self.added.iter().find(|a| a.0 == id).map(|a| a.1))
    }
    fn cs_fade_to_black(&mut self) -> Result<()> {
        self.emit(json!(["cs.fadeToBlack"]));
        Ok(())
    }
    fn cs_fade_from_black(&mut self) -> Result<()> {
        self.emit(json!(["cs.fadeFromBlack"]));
        Ok(())
    }
    fn cs_timed_update(&mut self, ticks: i32, new_stage: i32) -> Result<()> {
        self.emit(json!(["cs.timedUpdate", ticks, new_stage]));
        Ok(())
    }
    fn cs_teleport_player(&mut self, x: i32, y: i32) -> Result<()> {
        self.emit(json!(["cs.teleport", "player", x, y, 0]));
        Ok(())
    }
    fn cs_move_player(&mut self, x: i32, y: i32) -> Result<()> {
        self.emit(json!(["cs.move", "player", x, y]));
        Ok(())
    }
    fn cs_move_npc(&mut self, npc: &usize, x: i32, y: i32) -> Result<()> {
        let n = self.name(*npc);
        self.emit(json!(["cs.move", n, x, y]));
        Ok(())
    }
    fn cs_move_camera(&mut self, x: i32, y: i32, height: i32, speed: i32) -> Result<()> {
        self.emit(json!(["cs.moveCamera", x, y, height, speed]));
        Ok(())
    }
    fn cs_rotate_camera(&mut self, x: i32, y: i32, height: i32, speed: i32) -> Result<()> {
        self.emit(json!(["cs.rotateCamera", x, y, height, speed]));
        Ok(())
    }
    fn cs_open_door(&mut self, x: i32, y: i32) -> Result<()> {
        self.emit(json!(["cs.openDoor", x, y]));
        Ok(())
    }
    fn cs_player_dialogue(&mut self, expression: &str, message: &str) -> Result<()> {
        self.emit(json!(["cs.playerDialogueUpdate", expression, message]));
        Ok(())
    }
    fn cs_dialogue(&mut self, npc: i32, expression: &str, message: &str) -> Result<()> {
        self.emit(json!([
            "cs.dialogueUpdate",
            npc,
            expression,
            message,
            false
        ]));
        Ok(())
    }
    fn cs_animate_npc(&mut self, npc: &usize, animation: i32) -> Result<()> {
        let n = self.name(*npc);
        self.emit(json!(["cs.animate", n, animation, false]));
        Ok(())
    }
    fn cs_face_npc(&mut self, npc: &usize, at: Loc) -> Result<()> {
        let n = self.name(*npc);
        self.emit(json!(["cs.face", n, at, -1]));
        Ok(())
    }
    fn cs_face_player(&mut self, at: Loc) -> Result<()> {
        self.emit(json!(["cs.face", "player", at, -1]));
        Ok(())
    }
    fn cs_end(&mut self) -> Result<()> {
        self.emit(json!(["cs.end", true, true]));
        self.kept_end = true;
        Ok(())
    }
    fn cs_increment_stage(&mut self) -> Result<()> {
        self.emit(json!(["cs.incrementStage"]));
        Ok(())
    }
    fn cs_update_stage(&mut self, stage: i32) -> Result<()> {
        self.emit(json!(["cs.updateStage", stage]));
        Ok(())
    }
}

fn error_name(e: &Error) -> &'static str {
    match e {
        Error::Null => "NullPointerException",
        Error::ClassCast => "ClassCastException",
        Error::Binding(_) => "Binding",
    }
}

fn node(w: &World<'_>, a: &Value) -> Node<usize> {
    if let Some(i) = a["item"].as_i64() {
        return Node::Item(i as i32);
    }
    if let Some(i) = a["npc"].as_u64() {
        return Node::Npc(i as usize);
    }
    let s = &a["scenery"];
    let _ = w;
    Node::Scenery(
        s[0].as_i64().unwrap() as i32,
        [
            s[1].as_i64().unwrap() as i32,
            s[2].as_i64().unwrap() as i32,
            s[3].as_i64().unwrap() as i32,
        ],
        Direction::from_name(s[4].as_str().unwrap()).unwrap(),
    )
}

fn register(w: &mut World<'_>) {
    let mut used = false;
    for (kind, id, option) in ltl::registrations() {
        match kind {
            "use" => {
                if !used {
                    w.emit(json!(["useItems", ltl::PICKAXES]));
                    used = true;
                }
                w.emit(json!(["useHandler", id, 2]));
            }
            "component" => w.emit(json!(["componentDef", id])),
            "listener" => w.emit(json!(["on", id, "NPC", option])),
            "zone" => {
                w.emit(json!(["zoneConfigure", option]));
                let b = ltl::ZONE_BORDERS;
                w.emit(json!(["zoneRegister", option, b[0], b[1], b[2], b[3]]));
            }
            _ => w.emit(json!(["defHandler", kind, id, format!("option:{option}")])),
        }
    }
    w.registered = true;
}

fn act(w: &mut World<'_>, a: &Value) -> Result<Value> {
    Ok(match a["op"].as_str().unwrap() {
        "register" => {
            register(w);
            Value::Null
        }
        "option" => {
            let n = node(w, a);
            let option = a["option"].as_str().unwrap();
            let id = match &n {
                Node::Item(i) | Node::Scenery(i, ..) => *i,
                Node::Npc(_) => 0,
            };
            json!(match a["handler"].as_str().unwrap() {
                "tribe" => ltl::option(w, &n, option)?,
                "chest" => ltl::chest(w)?,
                _ => ltl::rock(w, id)?,
            })
        }
        "dest" => match node(w, a) {
            Node::Scenery(_, at, d) => json!(ltl::rock_destination(at, d)),
            _ => Value::Null,
        },
        "use" => {
            // A UseWithHandler's constructor records its items.
            w.emit(json!(["useItems", ltl::PICKAXES]));
            json!(ltl::pickaxe_on_rubble(
                w,
                a["item"].as_i64().unwrap() as i32
            )?)
        }
        "pickpocket" => {
            if !w.registered {
                return Err(Error::Null);
            }
            json!(ltl::pickpocket(w)?)
        }
        "tick" => {
            if w.pulses.is_empty() {
                return Ok(json!("none"));
            }
            let (mut pulse, mut delay) = w.pulses.remove(0);
            let done = pulse.pulse(w, &mut delay)?;
            if !done {
                w.pulses.insert(0, (pulse, delay));
            }
            json!([done, delay])
        }
        "bookOpen" => {
            w.book = Some(ltl::book_open(w)?);
            Value::Null
        }
        "bookClose" => match w.book {
            Some(at) => json!(ltl::book_close(w, at)?),
            None => return Err(Error::Null),
        },
        "bookButton" => json!(ltl::book_button(w, a["b"].as_i64().unwrap() as i32)?),
        "move" => {
            if !w.registered {
                return Err(Error::Null);
            }
            json!(ltl::zone_move(w, loc(&a["from"]))?)
        }
        "follow" => {
            let to = if a["to"] == json!("mines") {
                ltl::MINES
            } else {
                ltl::LUMBRIDGE
            };
            ltl::goblin_follower(w, to)?;
            Value::Null
        }
        "cutscene" => {
            w.cutscene = true;
            ltl::cutscene_setup(w)?;
            Value::Null
        }
        "runStage" => {
            if !w.cutscene {
                return Err(Error::Null);
            }
            ltl::cutscene_stage(w, a["s"].as_i64().unwrap() as i32)?;
            Value::Null
        }
        "end" => {
            if !w.kept_end {
                return Err(Error::Null);
            }
            ltl::cutscene_end_action(w)?;
            Value::Null
        }
        "emote" => {
            match a["e"].as_str().unwrap() {
                "GOBLIN_BOW" => ltl::goblin_bow(w)?,
                _ => ltl::bow(w)?,
            }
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
            [3222, 3218, 0]
        },
        stage: p["stage"].as_i64().unwrap_or(0) as i32,
        attributes: HashMap::new(),
        inventory: Vec::new(),
        npcs: Vec::new(),
        pulses: Vec::new(),
        draw: 0,
        registered: false,
        added: Vec::new(),
        cutscene: false,
        kept_end: false,
        book: None,
    };
    if let Some(attrs) = p["attributes"].as_object() {
        for (k, v) in attrs {
            w.attributes.insert(strip(k).to_string(), v.clone());
        }
    }
    if let Some(inv) = p["inventory"].as_array() {
        for s in inv {
            w.inventory
                .push((s[0].as_i64().unwrap() as i32, s[1].as_i64().unwrap() as i32));
        }
    }
    if let Some(list) = state["npcs"].as_array() {
        for n in list {
            w.npcs.push((
                n[0].as_i64().unwrap() as i32,
                [
                    n[1].as_i64().unwrap() as i32,
                    n[2].as_i64().unwrap() as i32,
                    n[3].as_i64().unwrap() as i32,
                ],
            ));
        }
    }
    let mut out = Vec::new();
    for a in case["actions"].as_array().unwrap() {
        w.trace.clear();
        let (result, error) = match act(&mut w, a) {
            Ok(v) => (v, Value::Null),
            Err(e) => (Value::Null, json!(error_name(&e))),
        };
        out.push(json!({"events": std::mem::take(&mut w.trace), "result": result, "error": error}));
    }
    Value::Array(out)
}
