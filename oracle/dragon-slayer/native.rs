//! The native side of the Dragon Slayer content corpus: replays one case's
//! operations over `world::dragon_slayer` with a recording world that
//! answers from the case's declared state, as the oracle's adapters do
//! (oracle/dragon-slayer).
use rs09_server::world::dragon_slayer::{
    self as ds, Class, Container, Direction, Error, Host, Kind, Loc, Node, Pulse, Result, Scenery,
    Style, Who,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

struct Npc {
    /// The index the trace names (-1 for one the driver constructed).
    shown: i64,
    id: i32,
    at: Loc,
    direction: Direction,
}

struct World {
    state: Value,
    trace: Vec<Value>,
    npcs: Vec<Npc>,
    /// Registered handlers by "kind:id:option:<option>", "use:id:type",
    /// "SCENERY:id:option" (listeners) and "dest:NPC:id:option".
    handlers: HashMap<String, Class>,
    pulses: Vec<(usize, Pulse<usize>)>,
    /// The flags each player's saved data holds (loaded on first use).
    flags: HashMap<usize, [bool; 9]>,
    made: HashMap<String, (Class, usize)>,
}

fn loc(v: &Value) -> Loc {
    let n = |k: usize| v[k].as_i64().unwrap() as i32;
    [n(0), n(1), n(2)]
}

fn lines(lines: &[&str]) -> Value {
    json!(lines)
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn player(&self, p: usize) -> &Value {
        &self.state["players"][p]
    }
    fn player_mut(&mut self, p: usize) -> &mut Map<String, Value> {
        self.state["players"][p].as_object_mut().unwrap()
    }
    fn who_npc(&self, n: usize) -> Value {
        json!(["npc", self.npcs[n].shown])
    }
    fn who(&self, w: &Who<usize, usize>) -> Value {
        match w {
            Who::Player(p) => json!(p),
            Who::Npc(n) => self.who_npc(*n),
        }
    }
    fn scenery(o: &Scenery) -> Value {
        json!([o.id, o.at, o.rotation])
    }
    fn amount(&self, p: usize, c: &str, id: i32) -> i64 {
        self.player(p)[c][id.to_string()].as_i64().unwrap_or(0)
    }
    fn set_amount(&mut self, p: usize, c: &str, id: i32, amount: i64) {
        let map = self
            .player_mut(p)
            .entry(c)
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .unwrap();
        if amount == 0 {
            map.remove(&id.to_string());
        } else {
            map.insert(id.to_string(), json!(amount));
        }
    }
    fn flags(&mut self, p: usize) -> &mut [bool; 9] {
        if !self.flags.contains_key(&p) {
            let mut f = [false; 9];
            if let Some(a) = self.player(p)["ds"].as_array() {
                for (i, v) in a.iter().enumerate().take(9) {
                    f[i] = v == &json!(true);
                }
            }
            self.flags.insert(p, f);
        }
        self.flags.get_mut(&p).unwrap()
    }
    fn stage(&self, p: usize) -> i32 {
        self.player(p)["questStage"].as_i64().unwrap_or(0) as i32
    }
}

/// QuestData's attribute index of a name.
fn attribute_index(name: &str) -> usize {
    match name {
        "ship" => 4,
        "memorized" => 5,
        "repaired" => 6,
        "ned" => 7,
        _ => 8,
    }
}

/// QuestData's item index of a name.
fn item_index(name: &str) -> usize {
    match name {
        "wizard" => 3,
        "silk" => 2,
        "bowl" => 1,
        _ => 0,
    }
}

impl Host for World {
    type P = usize;
    type N = usize;

    fn option_handler(&mut self, kind: Kind, id: i32, option: &str, class: Class) -> Result<()> {
        let (name, key) = match kind {
            Kind::Scenery => ("sceneryHandler", "scenery"),
            Kind::Npc => ("npcHandler", "npc"),
            Kind::Item => ("itemHandler", "item"),
        };
        self.emit(json!([
            name,
            id,
            format!("option:{option}"),
            class.simple_name()
        ]));
        self.handlers
            .insert(format!("{key}:{id}:option:{option}"), class);
        Ok(())
    }
    fn use_handler(&mut self, id: i32, kind: i32, class: Class, allowed: &[i32]) -> Result<()> {
        self.emit(json!([
            "useHandler",
            id,
            kind,
            class.simple_name(),
            allowed
        ]));
        self.handlers.insert(format!("use:{id}:{kind}"), class);
        Ok(())
    }
    fn abstract_npc(&mut self, class: Class, ids: &[i32]) -> Result<()> {
        self.emit(json!(["abstractNpc", class.simple_name(), ids]));
        Ok(())
    }
    fn on_scenery(&mut self, id: i32, options: &[&str]) -> Result<()> {
        self.emit(json!([
            "on",
            "SCENERY",
            id,
            format!("[{}]", options.join(", "))
        ]));
        for o in options {
            self.handlers
                .insert(format!("SCENERY:{id}:{o}"), Class::Listeners);
        }
        Ok(())
    }
    fn set_dest_npc(&mut self, ids: &[i32], options: &[&str]) -> Result<()> {
        let list: Vec<String> = ids.iter().map(i32::to_string).collect();
        self.emit(json!([
            "setDest",
            "NPC",
            format!("[{}]", list.join(", ")),
            format!("[{}]", options.join(", "))
        ]));
        for id in ids {
            for o in options {
                self.handlers
                    .insert(format!("dest:NPC:{id}:{o}"), Class::Listeners);
            }
        }
        Ok(())
    }
    fn define_plugin(&mut self, name: &str) -> Result<()> {
        self.emit(json!(["definePlugin", name]));
        Ok(())
    }

    fn location(&mut self, p: &usize) -> Result<Loc> {
        self.emit(json!(["location", p]));
        Ok(loc(&self.player(*p)["location"]))
    }
    fn quest_stage(&mut self, p: &usize) -> Result<i32> {
        self.emit(json!(["questStage", p, "DRAGON_SLAYER"]));
        Ok(self.stage(*p))
    }
    fn api_quest_stage(&mut self, p: &usize, quest: &str) -> Result<i32> {
        self.emit(json!(["apiQuestStage", p, quest]));
        Ok(self.player(*p)["apiStages"][quest].as_i64().unwrap_or(0) as i32)
    }
    fn contains_item(&mut self, p: &usize, c: Container, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["containsItem", c.name(), p, id, amount]));
        Ok(self.amount(*p, c.name(), id) >= i64::from(amount))
    }
    fn remove(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["remove", "inventory", p, id, amount]));
        let have = self.amount(*p, "inventory", id);
        if have < i64::from(amount) {
            return Ok(false);
        }
        self.set_amount(*p, "inventory", id, have - i64::from(amount));
        Ok(true)
    }
    fn add(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["add", "inventory", p, id, amount]));
        if self.player(*p)["full"] == json!(true) {
            return Ok(false);
        }
        let have = self.amount(*p, "inventory", id);
        self.set_amount(*p, "inventory", id, have + i64::from(amount));
        Ok(true)
    }
    fn ground_create(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["groundCreate", p, id, amount]));
        Ok(())
    }
    fn ground_create_at(&mut self, p: Option<&usize>, id: i32, amount: i32, at: Loc) -> Result<()> {
        self.emit(json!(["groundCreateAt", p, id, amount, at]));
        Ok(())
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        self.emit(json!(["dispatchMessage", p, text]));
        Ok(())
    }
    fn api_message(&mut self, p: &usize, text: &str) -> Result<()> {
        self.emit(json!(["apiSendMessage", p, text]));
        Ok(())
    }
    fn autowalk_door(&mut self, p: &usize, door: &Scenery) -> Result<()> {
        self.emit(json!(["autowalkDoor", p, World::scenery(door)]));
        Ok(())
    }
    fn climb(&mut self, p: &usize, animation: i32, to: Loc) -> Result<()> {
        self.emit(json!(["climb", p, animation, to, 0]));
        Ok(())
    }
    fn climb_ladder(&mut self, p: &usize, ladder: &Scenery, option: &str) -> Result<()> {
        self.emit(json!(["climbLadder", p, World::scenery(ladder), option]));
        Ok(())
    }
    fn force_movement(
        &mut self,
        p: &usize,
        start: Loc,
        end: Loc,
        animation: i32,
        speed: i32,
    ) -> Result<()> {
        self.emit(json!(["forceMovement", p, start, end, animation, p, speed]));
        Ok(())
    }
    fn agility_walk(&mut self, p: &usize, start: Loc, end: Loc) -> Result<()> {
        self.emit(json!(["agilityWalk", p, 0, start, end, null, 0.0, null]));
        Ok(())
    }
    fn finish_karamja_task(&mut self, p: &usize, level: i32, index: i32) -> Result<()> {
        self.emit(json!(["finishTask", p, "KARAMJA", level, index]));
        Ok(())
    }
    fn ds_attribute(&mut self, p: &usize, name: &str) -> Result<bool> {
        self.emit(json!(["dsAttribute", p, name]));
        Ok(self.flags(*p)[attribute_index(name)])
    }
    fn set_ds_attribute(&mut self, p: &usize, name: &str, value: bool) -> Result<()> {
        self.emit(json!(["setDsAttribute", p, name, value]));
        self.flags(*p)[attribute_index(name)] = value;
        Ok(())
    }
    fn ds_item(&mut self, p: &usize, name: &str) -> Result<bool> {
        self.emit(json!(["dsItem", p, name]));
        Ok(self.flags(*p)[item_index(name)])
    }
    fn set_ds_item(&mut self, p: &usize, index: usize) -> Result<()> {
        self.emit(json!(["dsItems", p]));
        self.flags(*p)[index] = true;
        Ok(())
    }
    fn ds_planks(&mut self, p: &usize) -> Result<i32> {
        self.emit(json!(["dsPlanks", p]));
        Ok(self.player(*p)["planks"].as_i64().unwrap_or(0) as i32)
    }
    fn set_ds_planks(&mut self, p: &usize, planks: i32) -> Result<()> {
        self.emit(json!(["setDsPlanks", p, planks]));
        self.player_mut(*p).insert("planks".into(), json!(planks));
        Ok(())
    }
    fn set_varp(&mut self, p: &usize, varp: i32, value: i32) -> Result<()> {
        self.emit(json!(["setVarp", p, varp, value]));
        Ok(())
    }
    fn open_interface(&mut self, p: &usize, id: i32) -> Result<()> {
        self.emit(json!(["openInterface", p, id]));
        Ok(())
    }
    fn scenery_animation(
        &mut self,
        p: &usize,
        object: Option<&Scenery>,
        animation: i32,
    ) -> Result<()> {
        let o = object.map(World::scenery);
        self.emit(json!(["sceneryAnimation", p, o, animation]));
        object.map(|_| ()).ok_or(Error::Null)
    }
    fn face(&mut self, p: &usize, n: &usize) -> Result<()> {
        let w = self.who_npc(*n);
        self.emit(json!(["face", p, w]));
        Ok(())
    }
    fn player_attack(&mut self, p: &usize, n: &usize) -> Result<()> {
        let w = self.who_npc(*n);
        self.emit(json!(["attack", p, w]));
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.emit(json!(["itemName", id]));
        Ok(self.state["names"][id.to_string()]
            .as_str()
            .unwrap_or("null")
            .to_string())
    }

    fn send_dialogue(&mut self, p: &usize, l: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogue", p, lines(l)]));
        Ok(())
    }
    fn send_item_message(&mut self, p: &usize, id: i32, l: &[&str]) -> Result<()> {
        self.emit(json!(["sendItemMessage", p, id, lines(l)]));
        Ok(())
    }
    fn send_npc_dialogues(&mut self, p: &usize, n: &usize, l: &[&str]) -> Result<()> {
        let w = self.who_npc(*n);
        self.emit(json!(["sendDialogues", p, w, null, lines(l)]));
        Ok(())
    }
    fn open_dialogue(
        &mut self,
        p: &usize,
        key: i32,
        npc: Option<&usize>,
        flag: bool,
    ) -> Result<()> {
        let mut args = vec![];
        if let Some(n) = npc {
            args.push(self.who_npc(*n));
        }
        if flag {
            args.push(json!(true));
        }
        self.emit(json!(["openDialogue", p, key, args]));
        Ok(())
    }

    fn animate(&mut self, who: &Who<usize, usize>, id: i32) -> Result<()> {
        let w = self.who(who);
        self.emit(json!(["animate", w, id]));
        Ok(())
    }
    fn face_location(&mut self, who: &Who<usize, usize>, at: Loc) -> Result<()> {
        let w = self.who(who);
        self.emit(json!(["faceLocation", w, at]));
        Ok(())
    }
    fn lock(&mut self, who: &Who<usize, usize>, ticks: Option<i32>) -> Result<()> {
        let w = self.who(who);
        self.emit(match ticks {
            Some(t) => json!(["lock", w, t]),
            None => json!(["lock", w]),
        });
        Ok(())
    }
    fn unlock(&mut self, who: &Who<usize, usize>) -> Result<()> {
        let w = self.who(who);
        self.emit(json!(["unlock", w]));
        Ok(())
    }

    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        Ok(self.npcs[*n].id)
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        let w = self.who_npc(*n);
        self.emit(json!(["npcLocation", w]));
        Ok(self.npcs[*n].at)
    }
    fn npc_centre(&mut self, n: &usize) -> Result<Loc> {
        Ok(self.npcs[*n].at)
    }
    fn npc_attack(&mut self, n: &usize, p: &usize) -> Result<()> {
        let w = self.who_npc(*n);
        self.emit(json!(["attack", w, p]));
        Ok(())
    }
    fn open_shop(&mut self, n: &usize, p: &usize) -> Result<()> {
        let w = self.who_npc(*n);
        self.emit(json!(["openShop", w, p]));
        Ok(())
    }
    fn send_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        let w = self.who_npc(*n);
        self.emit(json!(["sendChat", w, text]));
        Ok(())
    }
    fn set_direction(&mut self, n: &usize, d: Direction) -> Result<()> {
        let w = self.who_npc(*n);
        self.emit(json!(["setDirection", w, d.name()]));
        self.npcs[*n].direction = d;
        Ok(())
    }
    fn direction(&mut self, n: &usize) -> Result<Direction> {
        Ok(self.npcs[*n].direction)
    }
    fn set_level(&mut self, n: &usize, skill: i32, level: i32) -> Result<()> {
        let w = self.who_npc(*n);
        self.emit(json!(["setLevel", w, skill, level]));
        Ok(())
    }
    fn super_init(&mut self, n: &usize) -> Result<()> {
        let w = self.who_npc(*n);
        self.emit(json!(["superInit", w]));
        Ok(())
    }
    fn super_finalize_death(
        &mut self,
        n: &usize,
        killer: Option<&Who<usize, usize>>,
    ) -> Result<()> {
        let w = self.who_npc(*n);
        let k = killer.map(|k| self.who(k));
        self.emit(json!(["superFinalizeDeath", w, k]));
        Ok(())
    }
    fn super_tick_actions(&mut self, n: &usize) -> Result<()> {
        let w = self.who_npc(*n);
        self.emit(json!(["superTickActions", w]));
        Ok(())
    }
    fn super_attackable(
        &mut self,
        n: &usize,
        entity: &Who<usize, usize>,
        style: Option<Style>,
        message: bool,
    ) -> Result<bool> {
        let (w, e) = (self.who_npc(*n), self.who(entity));
        self.emit(json!([
            "superAttackable",
            w,
            e,
            style.map(Style::name),
            message
        ]));
        Ok(self.state["attackable"] != json!(false))
    }
    fn is_dead(&mut self, n: &usize) -> Result<bool> {
        let w = self.who_npc(*n);
        self.emit(json!(["isDead", w]));
        Ok(self.state["dead"] == json!(true))
    }
    fn is_attacking(&mut self, n: &usize) -> Result<bool> {
        let w = self.who_npc(*n);
        self.emit(json!(["isAttacking", w]));
        Ok(self.state["attacking"] == json!(true))
    }

    fn get_object(&mut self, at: Loc) -> Result<Option<Scenery>> {
        self.emit(json!(["getObject", at]));
        let key = format!("{},{},{}", at[0], at[1], at[2]);
        Ok(self.state["objects"][key].as_i64().map(|id| Scenery {
            id: id as i32,
            at,
            rotation: 0,
        }))
    }
    fn local_npcs(&mut self, at: Loc) -> Result<Vec<usize>> {
        self.emit(json!(["localNpcs", at]));
        Ok(self.state["local"]
            .as_array()
            .map(|a| a.iter().map(|v| v.as_u64().unwrap() as usize).collect())
            .unwrap_or_default())
    }
    fn scenery_centre(&mut self, object: &Scenery) -> Result<Loc> {
        Ok(object.at)
    }
    fn scenery_replace(&mut self, remove: &Scenery, construct: &Scenery) -> Result<()> {
        self.emit(json!([
            "sceneryReplace",
            World::scenery(remove),
            World::scenery(construct)
        ]));
        Ok(())
    }
    fn scenery_add(&mut self, object: &Scenery) -> Result<()> {
        self.emit(json!(["sceneryAdd", World::scenery(object)]));
        Ok(())
    }
    fn scenery_remove(&mut self, object: Option<&Scenery>) -> Result<()> {
        self.emit(json!(["sceneryRemove", object.map(World::scenery)]));
        object.map(|_| ()).ok_or(Error::Null)
    }
    fn submit(&mut self, p: &usize, pulse: Pulse<usize>) -> Result<()> {
        self.emit(json!(["submit", pulse.delay]));
        self.pulses.push((*p, pulse));
        Ok(())
    }
    fn random(&mut self, a: i32, b: Option<i32>) -> Result<i32> {
        self.emit(match b {
            Some(b) => json!(["random", a, b]),
            None => json!(["random", a]),
        });
        let queue = self.state["random"].as_array_mut();
        Ok(match queue {
            Some(q) if !q.is_empty() => q.remove(0).as_i64().unwrap() as i32,
            _ => 0,
        })
    }
}

fn failure(e: &Error) -> Value {
    json!(match e {
        Error::Null => "Null",
        Error::Index => "Index",
        Error::Cast => "Cast",
        Error::Binding(s) => s.as_str(),
    })
}

fn node(w: &World, v: &Value) -> Node<usize> {
    if let Some(s) = v.get("scenery") {
        return Node::Scenery(Scenery {
            id: s[0].as_i64().unwrap() as i32,
            at: [
                s[1].as_i64().unwrap() as i32,
                s[2].as_i64().unwrap() as i32,
                s[3].as_i64().unwrap() as i32,
            ],
            rotation: s.get(4).and_then(Value::as_i64).unwrap_or(0) as i32,
        });
    }
    if let Some(n) = v.get("npc") {
        return Node::Npc(n.as_u64().unwrap() as usize);
    }
    if let Some(i) = v.get("item") {
        return Node::Item(i.as_i64().unwrap() as i32);
    }
    if let Some(m) = v.get("made") {
        return Node::Npc(w.made[m.as_str().unwrap()].1);
    }
    panic!("node {v}")
}

fn killer(w: &World, v: &Value) -> Who<usize, usize> {
    if let Some(p) = v.get("player") {
        return Who::Player(p.as_u64().unwrap() as usize);
    }
    match node(w, v) {
        Node::Npc(n) => Who::Npc(n),
        _ => panic!("killer {v}"),
    }
}

fn style(v: &Value) -> Option<Style> {
    match v.as_str() {
        Some("MELEE") => Some(Style::Melee),
        Some("RANGE") => Some(Style::Range),
        Some("MAGIC") => Some(Style::Magic),
        _ => None,
    }
}

const SCAN: [Class; 12] = Class::ALL;

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let p = op["player"].as_u64().unwrap_or(0) as usize;
    let kind = op["op"].as_str().unwrap();
    let key = || {
        format!(
            "{}:{}:option:{}",
            op["kind"].as_str().unwrap(),
            op["id"],
            op["option"].as_str().unwrap()
        )
    };
    match kind {
        "setup" => {
            for c in SCAN {
                ds::define(w, c)?;
            }
            w.trace.clear();
            Ok(Value::Null)
        }
        "define" => {
            let name = op["class"].as_str().unwrap();
            if name == "DragonSlayer" {
                ds::define_quest_plugins(w)?;
            } else {
                ds::define(w, Class::of_simple_name(name).unwrap())?;
            }
            Ok(Value::Null)
        }
        "option" => {
            if !w.handlers.contains_key(&key()) {
                return Ok(json!("none"));
            }
            let n = node(w, &op["node"]);
            Ok(json!(ds::plugin(
                w,
                &p,
                &n,
                op["option"].as_str().unwrap()
            )?))
        }
        "destination" => {
            if !w.handlers.contains_key(&key()) {
                return Ok(json!("none"));
            }
            let n = node(w, &op["node"]);
            Ok(json!(ds::destination(w, &p, &n)?))
        }
        "walk" => {
            if !w.handlers.contains_key(&key()) {
                return Ok(json!("none"));
            }
            let (a, b) = ds::walk(&node(w, &op["node"]));
            Ok(json!([a, b]))
        }
        "use" | "useDestination" => {
            let k = format!("use:{}:{}", op["with"], op["type"]);
            let Some(&class) = w.handlers.get(&k) else {
                return Ok(json!("none"));
            };
            if kind == "useDestination" {
                return Ok(match class {
                    Class::MagicDoor => json!(ds::magic_door_destination()),
                    _ => Value::Null,
                });
            }
            let used = op["used"].as_i64().unwrap() as i32;
            Ok(json!(match class {
                Class::CrandorMap => ds::crandor_map(w, &p)?,
                Class::MagicDoor => ds::magic_door_use(w, &p, used)?,
                _ => unreachable!(),
            }))
        }
        "listener" => {
            let k = format!(
                "{}:{}:{}",
                op["type"].as_str().unwrap(),
                op["id"],
                op["option"].as_str().unwrap()
            );
            if !w.handlers.contains_key(&k) {
                return Ok(json!("none"));
            }
            Ok(json!(ds::cell_door(w, &p)?))
        }
        "listenerDestination" => {
            let k = format!(
                "dest:{}:{}:{}",
                op["type"].as_str().unwrap(),
                op["id"],
                op["option"].as_str().unwrap()
            );
            if !w.handlers.contains_key(&k) {
                return Ok(json!("none"));
            }
            let Node::Npc(n) = node(w, &op["node"]) else {
                panic!()
            };
            Ok(json!(ds::wormbrain_destination(w, &p, &n)?))
        }
        "magicDoor" => Ok(json!(ds::magic_door(
            w,
            &p,
            op["interaction"].as_bool().unwrap()
        )?)),
        "construct" => {
            let class = Class::of_simple_name(op["class"].as_str().unwrap()).unwrap();
            let id = op["id"].as_i64().unwrap() as i32;
            let direction = op["direction"]
                .as_str()
                .map(|d| Direction::of_name(d).unwrap())
                .unwrap_or(Direction::South);
            w.npcs.push(Npc {
                shown: -1,
                id,
                at: loc(&op["at"]),
                direction,
            });
            let name = op["name"].as_str().unwrap_or("npc").to_string();
            let index = w.npcs.len() - 1;
            w.made.insert(name, (class, index));
            Ok(json!(id))
        }
        "ids" => Ok(json!(
            Class::of_simple_name(op["class"].as_str().unwrap())
                .unwrap()
                .ids()
        )),
        "npc" => {
            let (class, n) = w.made[op["name"].as_str().unwrap_or("npc")];
            let member = op["member"].as_str().unwrap();
            let k = if op["killer"].is_null() {
                None
            } else {
                Some(killer(w, &op["killer"]))
            };
            let message = op["message"].as_bool().unwrap_or(false);
            let s = style(&op["style"]);
            match (member, class) {
                ("finalizeDeath", Class::Elvarg) => match k.unwrap() {
                    Who::Player(p) => ds::elvarg_death(w, &n, &p)?,
                    Who::Npc(_) => return Err(Error::Cast),
                },
                ("finalizeDeath", Class::MeldarMad) => ds::melzar_death(w, &n, &k.unwrap())?,
                ("finalizeDeath", Class::Wormbrain) => ds::wormbrain_death(w, &n, &k.unwrap())?,
                ("finalizeDeath", Class::ZombieRat) => ds::zombie_rat_death(w, &n, &k.unwrap())?,
                ("finalizeDeath", c) => ds::maze_npc_death(w, c, &n, &k.unwrap())?,
                ("commenceDeath", Class::Elvarg) => match k.unwrap() {
                    Who::Player(p) => ds::elvarg_commence_death(w, &n, &p)?,
                    Who::Npc(_) => panic!("npc killer"),
                },
                ("init", Class::MeldarMad) => ds::melzar_init(w, &n)?,
                ("tickActions", Class::MeldarMad) => ds::melzar_tick(w, &n)?,
                ("attackable", Class::Elvarg) => {
                    return Ok(json!(ds::elvarg_attackable(
                        w,
                        &n,
                        &k.unwrap(),
                        s,
                        message
                    )?));
                }
                ("attackable", Class::Wormbrain) => {
                    return Ok(json!(ds::wormbrain_attackable(
                        w,
                        &n,
                        &k.unwrap(),
                        s,
                        message
                    )?));
                }
                ("dragonfireProtection", Class::Elvarg) => {
                    return Ok(json!(ds::ELVARG_DRAGONFIRE_PROTECTION));
                }
                ("rotation", Class::Elvarg) => return Ok(json!(ds::elvarg_rotation(w, &n)?)),
                other => panic!("member {other:?}"),
            }
            Ok(Value::Null)
        }
        "pulses" => {
            let mut rounds = vec![];
            for _ in 0..op["rounds"].as_u64().unwrap_or(1) {
                let pending = std::mem::take(&mut w.pulses);
                let mut done = vec![];
                let mut kept = vec![];
                for (owner, mut pulse) in pending {
                    let (finished, _) = pulse.update(w, &owner);
                    done.push(json!(finished));
                    if !finished {
                        kept.push((owner, pulse));
                    }
                }
                kept.append(&mut w.pulses);
                w.pulses = kept;
                rounds.push(Value::Array(done));
            }
            Ok(Value::Array(rounds))
        }
        "state" => {
            let flags = *w.flags(p);
            let player = w.player(p);
            Ok(json!({
                "inventory": player["inventory"],
                "ds": flags,
                "planks": player["planks"].as_i64().unwrap_or(0),
                "questStage": player["questStage"].as_i64().unwrap_or(0),
            }))
        }
        other => panic!("op {other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let state = case["state"].clone();
    let npcs = state["npcs"]
        .as_array()
        .map(|a| {
            a.iter()
                .enumerate()
                .map(|(i, n)| Npc {
                    shown: i as i64,
                    id: n["id"].as_i64().unwrap() as i32,
                    at: loc(&n["location"]),
                    direction: Direction::South,
                })
                .collect()
        })
        .unwrap_or_default();
    let mut w = World {
        state,
        trace: vec![],
        npcs,
        handlers: HashMap::new(),
        pulses: vec![],
        flags: HashMap::new(),
        made: HashMap::new(),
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
                result.insert("throws".into(), failure(&e));
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
