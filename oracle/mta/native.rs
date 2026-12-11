//! Native replay of the Mage Training Arena corpus (oracle/mta).
//!
//! The case's declared state answers every query exactly as the oracle's
//! recording adapters do, and every recorded call is logged in the same
//! form; each operation's result, its trace and the statics' snapshot must
//! equal the original's.
use rs09_game_core::random::JavaRandom;
use rs09_server::world::mta::{
    self as mta, Camera, Cont, DArg, Error, Host, Install, Loc, Node, Result, Room, Statics, Type,
    WorldPulse, alchemist, enchanting, graveyard, shop, telekinetic,
};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

pub const RESTOCK: &str = "content.minigame.mta.MTAShop$2";
pub const POINTS: &str = "content.minigame.mta.MTAShop$3";
pub const MOVER: &str = "content.minigame.mta.impl.TelekineticZone$3";

fn pulse_class(p: WorldPulse) -> &'static str {
    match p {
        WorldPulse::Alchemist => "content.minigame.mta.impl.AlchemistZone$1",
        WorldPulse::Enchanting => "content.minigame.mta.impl.EnchantingZone$1",
        WorldPulse::Graveyard => "content.minigame.mta.impl.GraveyardZone$1",
    }
}

#[derive(Clone, Debug)]
pub struct Scenery {
    tag: String,
    id: i32,
}

type Theatre = telekinetic::Theatre<String, String>;

struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    statics: Statics<String, String>,
    shuffle: JavaRandom,
    grounds: i32,
    npcs: i32,
    ground_at: BTreeMap<String, Loc>,
    theatres: BTreeMap<String, Theatre>,
    spawns: BTreeMap<String, Option<Vec<String>>>,
    sessions: BTreeMap<String, bool>,
    running: BTreeMap<&'static str, bool>,
    points_player: Option<String>,
    mover: Option<(String, telekinetic::Dir)>,
    actions: Vec<String>,
}

fn loc_json(l: Loc) -> Value {
    json!([l[0], l[1], l[2]])
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn player(&mut self, name: &str) -> &mut Map<String, Value> {
        self.state["players"][name].as_object_mut().unwrap()
    }
    fn held(&mut self, p: &str, c: Cont, id: i32) -> i32 {
        self.player(p)["containers"][c.name()][id.to_string()]
            .as_i64()
            .unwrap_or(0) as i32
    }
    fn put(&mut self, p: &str, c: Cont, id: i32, amount: i32) {
        let map = self.player(p)["containers"][c.name()]
            .as_object_mut()
            .unwrap();
        if amount <= 0 {
            map.remove(&id.to_string());
        } else {
            map.insert(id.to_string(), json!(amount));
        }
    }
    fn space(&mut self, p: &str, id: i32) -> bool {
        self.player(p)["space"][id.to_string()].as_bool() != Some(false)
    }
    fn next(&mut self, queue: &str) -> Value {
        let q = self.state[queue].as_array_mut().unwrap();
        assert!(!q.is_empty(), "no {queue} left");
        q.remove(0)
    }
    fn attr(&mut self, p: &str, key: &str) -> Option<Value> {
        self.player(p)["attributes"].get(key).cloned()
    }
}

impl Host for World {
    type P = String;
    type N = String;
    type S = Scenery;
    type G = String;

    fn statics(&mut self) -> &mut Statics<String, String> {
        &mut self.statics
    }
    fn started_mta(&mut self, p: &String) -> Result<bool> {
        self.emit(json!(["isStartedMta", p]));
        Ok(self.player(p)["startedMta"].as_bool().unwrap_or(false))
    }
    fn pizazz(&mut self, p: &String, index: i32) -> Result<i32> {
        self.emit(json!(["getPizazzPoints", p, index]));
        Ok(self.player(p)["pizazz"][index as usize].as_i64().unwrap() as i32)
    }
    fn increment_pizazz(&mut self, p: &String, index: i32, amount: i32) -> Result<()> {
        self.emit(json!(["incrementPizazz", p, index, amount]));
        let v = self.player(p)["pizazz"][index as usize].as_i64().unwrap() as i32;
        self.player(p)["pizazz"][index as usize] = json!(v + amount);
        Ok(())
    }
    fn decrement_pizazz(&mut self, p: &String, index: i32, amount: i32) -> Result<()> {
        self.emit(json!(["decrementPizazz", p, index, amount]));
        let v = self.player(p)["pizazz"][index as usize].as_i64().unwrap() as i32;
        self.player(p)["pizazz"][index as usize] = json!(v - amount);
        Ok(())
    }
    fn bones_to_peaches(&mut self, p: &String) -> Result<bool> {
        self.emit(json!(["isBonesToPeaches", p]));
        Ok(self.player(p)["bonesToPeaches"].as_bool().unwrap_or(false))
    }
    fn set_bones_to_peaches(&mut self, p: &String, value: bool) -> Result<()> {
        self.emit(json!(["setBonesToPeaches", p, value]));
        self.player(p).insert("bonesToPeaches".into(), json!(value));
        Ok(())
    }
    fn solved_mazes(&mut self, p: &String) -> Result<i32> {
        self.emit(json!(["getSolvedMazes", p]));
        Ok(self.player(p)["solvedMazes"].as_i64().unwrap_or(0) as i32)
    }
    fn set_solved_mazes(&mut self, p: &String, value: i32) -> Result<()> {
        self.emit(json!(["setSolvedMazes", p, value]));
        self.player(p).insert("solvedMazes".into(), json!(value));
        Ok(())
    }
    fn has_level(&mut self, p: &String, skill: i32, level: i32) -> Result<bool> {
        self.emit(json!(["hasLevel", p, skill, level]));
        let default = if skill == 3 { 10 } else { 1 };
        let have = self.player(p)["levels"][skill.to_string()]
            .as_i64()
            .unwrap_or(default) as i32;
        Ok(have >= level)
    }
    fn add_experience(&mut self, p: &String, skill: i32, amount: f64, modded: bool) -> Result<()> {
        self.emit(json!(["addExperience", p, skill, amount, modded]));
        Ok(())
    }
    fn send_dialogue(&mut self, p: &String, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogue", p, lines]));
        Ok(())
    }
    fn open_dialogue(&mut self, p: &String, id: i32, args: &[DArg]) -> Result<()> {
        let args: Vec<Value> = args
            .iter()
            .map(|a| match a {
                DArg::Plugin => json!("plugin"),
                DArg::Bool(b) => json!(b),
                DArg::Node(id) => json!(["node", id]),
            })
            .collect();
        self.emit(json!(["openDialogue", p, id, args]));
        Ok(())
    }
    fn has_dialogue(&mut self, p: &String) -> Result<bool> {
        self.emit(json!(["getDialogue", p]));
        Ok(self.player(p)["dialogue"].as_bool().unwrap_or(false))
    }
    fn add_win_action(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["addAction", p]));
        self.actions.push(p.clone());
        Ok(())
    }
    fn message(&mut self, p: &String, text: &str) -> Result<()> {
        self.emit(json!(["message", p, text]));
        Ok(())
    }
    fn open_overlay(&mut self, p: &String, id: i32) -> Result<()> {
        self.emit(json!(["openOverlay", p, id]));
        Ok(())
    }
    fn close_overlay(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["closeOverlay", p]));
        Ok(())
    }
    fn open_shop_interface(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["openInterface", p, shop::INTERFACE]));
        Ok(())
    }
    fn send_string(&mut self, p: &String, text: &str, iface: i32, child: i32) -> Result<()> {
        self.emit(json!(["sendString", p, text, iface, child]));
        Ok(())
    }
    fn send_interface_config(
        &mut self,
        p: &String,
        iface: i32,
        child: i32,
        hidden: bool,
    ) -> Result<()> {
        self.emit(json!(["interfaceConfig", p, iface, child, hidden]));
        Ok(())
    }
    fn generate_shop_items(&mut self, p: &String, items: &[(i32, i32)]) -> Result<()> {
        let list: Vec<Value> = items.iter().map(|(i, a)| json!([i, a])).collect();
        self.emit(json!([
            "generateItems",
            p,
            list,
            ["Buy", "Value"],
            197,
            16,
            4,
            7
        ]));
        Ok(())
    }
    fn is_active(&mut self, p: &String) -> Result<bool> {
        self.emit(json!(["isActive", p]));
        Ok(!self.player(p)["inactive"].as_bool().unwrap_or(false))
    }
    fn contains_item(&mut self, p: &String, c: Cont, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["containsItem", p, c.name(), id, amount]));
        Ok(self.held(p, c, id) >= amount)
    }
    fn contains(&mut self, p: &String, c: Cont, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", p, c.name(), id, amount]));
        Ok(self.held(p, c, id) >= amount)
    }
    fn amount(&mut self, p: &String, c: Cont, id: i32) -> Result<i32> {
        self.emit(json!(["getAmount", p, c.name(), id]));
        Ok(self.held(p, c, id))
    }
    fn remove(&mut self, p: &String, c: Cont, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["remove", p, c.name(), id, amount]));
        let h = self.held(p, c, id);
        if h < amount {
            return Ok(false);
        }
        self.put(p, c, id, h - amount);
        Ok(true)
    }
    fn add(&mut self, p: &String, c: Cont, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["add", p, c.name(), id, amount]));
        if !self.space(p, id) {
            return Ok(false);
        }
        let h = self.held(p, c, id);
        self.put(p, c, id, h + amount);
        Ok(true)
    }
    fn add_or_drop(&mut self, p: &String, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["addOrDrop", p, id, amount]));
        if self.space(p, id) {
            let h = self.held(p, Cont::Inventory, id);
            self.put(p, Cont::Inventory, id, h + amount);
        }
        Ok(())
    }
    fn has_space_for(&mut self, p: &String, c: Cont, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["hasSpaceFor", p, c.name(), id, amount]));
        Ok(self.space(p, id))
    }
    fn free_slots(&mut self, p: &String) -> Result<i32> {
        self.emit(json!(["freeSlots", p]));
        Ok(self.player(p)["freeSlots"].as_i64().unwrap_or(28) as i32)
    }
    fn has_item(&mut self, p: &String, id: i32) -> Result<bool> {
        self.emit(json!(["hasItem", p, id]));
        Ok([Cont::Inventory, Cont::Bank, Cont::Equipment]
            .into_iter()
            .any(|c| self.held(p, c, id) > 0))
    }
    fn has_an_item(&mut self, p: &String, id: i32) -> Result<Option<Cont>> {
        self.emit(json!(["hasAnItem", p, id]));
        Ok([Cont::Inventory, Cont::Equipment, Cont::Bank]
            .into_iter()
            .find(|c| self.held(p, *c, id) > 0))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        match self.state["names"][id.to_string()].as_str() {
            Some(n) => Ok(n.to_string()),
            None => Err(Error::Throw("java.lang.IllegalStateException".into())),
        }
    }
    fn location(&mut self, p: &String) -> Result<Loc> {
        let l = &self.player(p)["location"];
        Ok([
            l[0].as_i64().unwrap() as i32,
            l[1].as_i64().unwrap() as i32,
            l[2].as_i64().unwrap() as i32,
        ])
    }
    fn teleport(&mut self, p: &String, to: Loc) -> Result<()> {
        self.emit(json!(["teleport", p, to[0], to[1], to[2]]));
        Ok(())
    }
    fn set_location(&mut self, p: &String, to: Loc) -> Result<()> {
        self.emit(json!(["setLocation", p, to[0], to[1], to[2]]));
        Ok(())
    }
    fn set_spawn(&mut self, p: &String, to: Loc) -> Result<()> {
        self.emit(json!(["setSpawnLocation", p, to[0], to[1], to[2]]));
        Ok(())
    }
    fn agility_walk(&mut self, p: &String, start: Loc, end: Loc, anim: i32) -> Result<()> {
        self.emit(json!([
            "agilityWalk",
            p,
            -1,
            loc_json(start),
            loc_json(end),
            anim,
            0.0,
            null
        ]));
        Ok(())
    }
    fn lock(&mut self, p: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", p, ticks]));
        Ok(())
    }
    fn unlock(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["unlock", p]));
        Ok(())
    }
    fn animate(&mut self, p: &String, id: i32) -> Result<()> {
        self.emit(json!(["animate", p, id]));
        Ok(())
    }
    fn manual_hit(&mut self, p: &String, hit: i32) -> Result<()> {
        self.emit(json!(["manualHit", p, hit]));
        Ok(())
    }
    fn positioned_graphics(&mut self, p: &String, id: i32, at: Loc) -> Result<()> {
        self.emit(json!(["positionedGraphics", p, id, at[0], at[1], at[2]]));
        Ok(())
    }
    fn attr_int(&mut self, p: &String, key: &str, default: i32) -> Result<i32> {
        self.emit(json!(["getAttribute", p, key, default]));
        Ok(self
            .attr(p, key)
            .and_then(|v| v.as_i64())
            .map(|v| v as i32)
            .unwrap_or(default))
    }
    fn attr_bool(&mut self, p: &String, key: &str, default: bool) -> Result<bool> {
        self.emit(json!(["getAttribute", p, key, default]));
        Ok(self
            .attr(p, key)
            .and_then(|v| v.as_bool())
            .unwrap_or(default))
    }
    fn set_attr_int(&mut self, p: &String, key: &str, value: i32) -> Result<()> {
        self.emit(json!(["setAttribute", p, key, value]));
        self.player(p)["attributes"]
            .as_object_mut()
            .unwrap()
            .insert(key.into(), json!(value));
        Ok(())
    }
    fn set_attr_bool(&mut self, p: &String, key: &str, value: bool) -> Result<()> {
        self.emit(json!(["setAttribute", p, key, value]));
        self.player(p)["attributes"]
            .as_object_mut()
            .unwrap()
            .insert(key.into(), json!(value));
        Ok(())
    }
    fn remove_attr(&mut self, p: &String, key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", p, key]));
        self.player(p)["attributes"]
            .as_object_mut()
            .unwrap()
            .remove(key);
        if key == alchemist::SESSION {
            self.sessions.remove(p);
        }
        Ok(())
    }
    fn alch_session(&mut self, p: &String) -> Result<bool> {
        self.emit(json!(["getAttribute", p, alchemist::SESSION, null]));
        Ok(self.sessions.get(p).copied().unwrap_or(false))
    }
    fn set_alch_session(&mut self, p: &String, _: i32) -> Result<()> {
        self.emit(json!(["setAttribute", p, alchemist::SESSION, "object"]));
        self.sessions.insert(p.clone(), true);
        Ok(())
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        if bound <= 0 {
            return Ok(0);
        }
        let draws = self.state["random"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Throw("java.lang.IllegalStateException".into()));
        }
        let v = draws.remove(0).as_i64().unwrap() as i32;
        if v < 0 || v >= bound {
            return Err(Error::Throw("java.lang.IllegalStateException".into()));
        }
        self.emit(json!(["random", bound, v]));
        Ok(v)
    }
    fn shuffle_draw(&mut self, bound: i32) -> Result<i32> {
        let v = self.shuffle.next_bound(bound).unwrap();
        self.emit(json!(["shuffle", bound, v]));
        Ok(v)
    }
    fn dev_mode(&mut self) -> Result<bool> {
        Ok(self.state["devMode"].as_bool().unwrap_or(false))
    }
    fn npc_chat(&mut self, n: &String, text: &str) -> Result<()> {
        self.emit(json!(["npcChat", n, text]));
        Ok(())
    }
    fn find_npc(&mut self, at: Loc, id: i32, distance: i32) -> Result<Option<String>> {
        self.emit(json!(["getNpc", at[0], at[1], at[2], id, distance]));
        Ok(self.state["npcs"][id.to_string()]
            .as_str()
            .map(str::to_string))
    }
    fn spawn_npc(&mut self, id: i32, at: Loc, walks: bool) -> Result<String> {
        self.npcs += 1;
        let tag = format!("c{}", self.npcs);
        self.emit(json!(["npcCreate", tag, id, at[0], at[1], at[2], walks]));
        Ok(tag)
    }
    fn clear_npc(&mut self, n: &String) -> Result<()> {
        self.emit(json!(["npcClear", n]));
        Ok(())
    }
    fn scenery_id(&mut self, s: &Scenery) -> Result<i32> {
        Ok(s.id)
    }
    fn scenery_life(&mut self, s: &Scenery, default: i32) -> Result<i32> {
        self.emit(json!(["sceneryLife", s.tag]));
        Ok(self.state["sceneries"][&s.tag]["life"]
            .as_i64()
            .map(|v| v as i32)
            .unwrap_or(default))
    }
    fn set_scenery_life(&mut self, s: &Scenery, life: i32) -> Result<()> {
        self.emit(json!(["setSceneryLife", s.tag, life]));
        let all = self.state["sceneries"].as_object_mut().unwrap();
        let entry = all.entry(s.tag.clone()).or_insert_with(|| json!({}));
        entry
            .as_object_mut()
            .unwrap()
            .insert("life".into(), json!(life));
        Ok(())
    }
    fn replace_scenery(&mut self, s: &Scenery, to: i32, ticks: i32) -> Result<()> {
        self.emit(json!(["replace", s.tag, to, ticks]));
        Ok(())
    }
    fn pulse_running(&mut self, pulse: WorldPulse) -> Result<bool> {
        let c = pulse_class(pulse);
        self.emit(json!(["isRunning", c]));
        Ok(self.running.get(c).copied().unwrap_or(false))
    }
    fn pulse_start(&mut self, pulse: WorldPulse) -> Result<()> {
        let c = pulse_class(pulse);
        self.emit(json!(["restart", c]));
        self.emit(json!(["start", c]));
        self.running.insert(c, true);
        self.emit(json!(["submit", c]));
        Ok(())
    }
    fn pulse_stop(&mut self, pulse: WorldPulse) -> Result<()> {
        let c = pulse_class(pulse);
        self.emit(json!(["stop", c]));
        self.running.insert(c, false);
        Ok(())
    }
    fn pulse_delay(&mut self, pulse: WorldPulse, delay: i32) -> Result<()> {
        self.emit(json!(["setDelay", pulse_class(pulse), delay]));
        Ok(())
    }
    fn submit_points_pulse(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["submit", POINTS]));
        self.points_player = Some(p.clone());
        Ok(())
    }
    fn register_borders(&mut self, room: Room, b: [i32; 5], zero: bool) -> Result<()> {
        self.emit(json!([
            "registerBorders",
            room.name(),
            b[0],
            b[1],
            b[2],
            b[3],
            b[4],
            zero
        ]));
        Ok(())
    }
    fn ground_create(&mut self, g: &String) -> Result<()> {
        self.emit(json!(["groundCreate", g]));
        Ok(())
    }
    fn ground_destroy(&mut self, g: &String) -> Result<()> {
        self.emit(json!(["groundDestroy", g]));
        Ok(())
    }
    fn ground_dragonstone(&mut self, p: &String, at: Loc) -> Result<String> {
        self.new_ground(enchanting::DRAGONSTONE, at, p)
    }
    fn ground_set_dropper(&mut self, g: &String, p: &String) -> Result<()> {
        self.emit(json!(["setDropper", g, p]));
        Ok(())
    }
    fn spawns(&mut self, p: &String) -> Result<&mut Option<Vec<String>>> {
        Ok(self.spawns.entry(p.clone()).or_insert(None))
    }
    fn theatre(&mut self, p: &String) -> Result<Option<Theatre>> {
        Ok(self.theatres.get(p).cloned())
    }
    fn set_theatre(&mut self, p: &String, zone: Option<Theatre>) -> Result<()> {
        match zone {
            Some(z) => self.theatres.insert(p.clone(), z),
            None => self.theatres.remove(p),
        };
        Ok(())
    }
    fn theatre_region(&mut self, _: Option<&String>) -> Result<Loc> {
        let name = telekinetic::NAME;
        self.emit(json!([
            "setUid",
            name,
            rs09_server::world::zones::string_hash(name)
        ]));
        self.emit(json!(["dynamicRegion", telekinetic::REGION]));
        let base = self.next("regions");
        let (x, y) = (
            base[0].as_i64().unwrap() as i32,
            base[1].as_i64().unwrap() as i32,
        );
        self.emit(json!(["registerRegion", name, (x >> 6) << 8 | (y >> 6)]));
        Ok([x, y, 0])
    }
    fn statue_new(&mut self, p: &String, at: Loc) -> Result<String> {
        self.new_ground(telekinetic::STATUE, at, p)
    }
    fn ground_location(&mut self, g: &String) -> Result<Loc> {
        self.ground_at.get(g).copied().ok_or(Error::Null)
    }
    fn find_path(&mut self, from: Loc, to: Loc) -> Result<(bool, bool, i32)> {
        self.emit(json!(["find", loc_json(from), loc_json(to)]));
        let p = self.next("paths");
        Ok((
            p[0].as_bool().unwrap(),
            p[1].as_bool().unwrap(),
            p[2].as_i64().unwrap() as i32,
        ))
    }
    fn submit_mover(&mut self, p: &String, dir: telekinetic::Dir) -> Result<()> {
        self.emit(json!(["submit", MOVER]));
        self.mover = Some((p.clone(), dir));
        Ok(())
    }
    fn camera(
        &mut self,
        p: &String,
        kind: Camera,
        [x, y, height, speed, zoom]: [i32; 5],
    ) -> Result<()> {
        self.emit(json!(["camera", p, kind.name(), x, y, height, speed, zoom]));
        Ok(())
    }
}

impl World {
    fn new_ground(&mut self, id: i32, at: Loc, p: &String) -> Result<String> {
        self.grounds += 1;
        let tag = format!("g{}", self.grounds);
        self.emit(json!(["groundNew", tag, id, at[0], at[1], at[2], p]));
        self.ground_at.insert(tag.clone(), at);
        Ok(tag)
    }
}

fn int(v: &Value, k: &str) -> i32 {
    v[k].as_i64().unwrap() as i32
}

fn node_of(n: &Value) -> Node {
    let has = n.get("x").is_some();
    Node {
        id: int(n, "id"),
        location: if has {
            [int(n, "x"), int(n, "y"), int(n, "z")]
        } else {
            [0, 0, 0]
        },
        ground: n["kind"] == "ground",
    }
}

fn type_of(name: &str) -> Type {
    match name {
        "TELEKINETIC" => Type::Telekinetic,
        "ALCHEMISTS" => Type::Alchemists,
        "ENCHANTERS" => Type::Enchanters,
        _ => Type::Graveyard,
    }
}
fn type_name(t: Option<Type>) -> Value {
    match t {
        None => Value::Null,
        Some(Type::Telekinetic) => json!("TELEKINETIC"),
        Some(Type::Alchemists) => json!("ALCHEMISTS"),
        Some(Type::Enchanters) => json!("ENCHANTERS"),
        Some(Type::Graveyard) => json!("GRAVEYARD"),
    }
}

fn register(w: &mut World) -> Result<()> {
    w.emit(json!(["submit", RESTOCK]));
    let mut loaded = false;
    for step in mta::new_instance_order() {
        match step {
            Install::Item(id, key) => w.emit(json!(["register", "item", id, key])),
            Install::Scenery(id, key) => w.emit(json!(["register", "scenery", id, key])),
            Install::Npc(id, key) => w.emit(json!(["register", "npc", id, key])),
            Install::Configure(t) => {
                if !loaded {
                    loaded = true;
                    enchanting::class_load(w)?;
                }
                w.emit(json!(["configure", t.zone_name()]));
                mta::configure(w, t)?;
            }
            Install::Define(c) => w.emit(json!(["define", c])),
        }
    }
    Ok(())
}

fn op(w: &mut World, op: &Value) -> Result<Value> {
    let p = op["player"].as_str().unwrap_or("").to_string();
    let zone = op["zone"].as_str().unwrap_or("");
    let null = |r: Result<()>| r.map(|_| Value::Null);
    let b = |r: Result<bool>| r.map(Value::Bool);
    match op["op"].as_str().unwrap() {
        "register" => null(register(w)),
        "handle" => b(mta::handle(
            w,
            &p,
            &node_of(&op["node"]),
            op["option"].as_str().unwrap(),
        )),
        "isWalk" => Ok(json!(mta::is_walk(&node_of(&op["node"])))),
        "destination" => {
            let here = w.location(&p)?;
            Ok(mta::destination(here, &node_of(&op["node"]))
                .map(loc_json)
                .unwrap_or(Value::Null))
        }
        "enterType" => null(mta::enter_type(
            w,
            &p,
            type_of(op["type"].as_str().unwrap()),
        )),
        "exitType" => null(mta::exit_type(w, &p, type_of(op["type"].as_str().unwrap()))),
        "enter" => {
            if op.get("npc").is_some() {
                return b(match zone {
                    "alch" => alchemist::enter_npc(w),
                    "ench" => enchanting::enter_npc(w),
                    _ => Ok(true),
                });
            }
            b(match zone {
                "alch" => alchemist::enter(w, &p),
                "ench" => enchanting::enter(w, &p),
                "grave" => graveyard::enter(w, &p),
                _ => telekinetic::enter(w, &p),
            })
        }
        "leave" => {
            let logout = op["logout"].as_bool().unwrap();
            b(match zone {
                "alch" => alchemist::leave(w, &p, logout),
                "ench" => enchanting::leave(w, &p, logout),
                "grave" => graveyard::leave(w, &p, logout),
                _ => match w.theatres.contains_key(&p) {
                    true => telekinetic::leave(w, &p, logout),
                    false => Err(Error::Null),
                },
            })
        }
        "interact" => {
            let n = &op["node"];
            let id = int(n, "id");
            let scenery = (n["kind"] == "scenery").then(|| Scenery {
                tag: n["tag"].as_str().unwrap().to_string(),
                id,
            });
            let option = op["option"].as_str().unwrap();
            b(match zone {
                "alch" => {
                    let name = match n["kind"].as_str().unwrap() {
                        "scenery" => n["name"].as_str().map(str::to_string),
                        "npc" => None,
                        _ => Some(w.item_name(id)?),
                    };
                    alchemist::interact(w, &p, id, name.as_deref(), option, scenery.as_ref())
                }
                "ench" => enchanting::interact(w, &p, id),
                "grave" => graveyard::interact(w, &p, id, scenery.as_ref()),
                _ => match w.theatres.contains_key(&p) {
                    true => telekinetic::interact(w, &p, id),
                    false => Err(Error::Null),
                },
            })
        }
        "teleport" => b(mta::zone_teleport(w, &p, int(op, "type"))),
        "canRequest" => b(mta::can_request(w, &p)),
        "death" => b(match zone {
            "grave" => graveyard::death(w, &p),
            _ => Ok(false),
        }),
        "parseCommand" => b(match zone {
            "tele" => match w.theatres.contains_key(&p) {
                true => telekinetic::parse_command(w, &p, op["name"].as_str().unwrap()),
                false => Err(Error::Null),
            },
            _ => Ok(false),
        }),
        "shop" => b(shop::component_handle(
            w,
            &p,
            int(op, "opcode"),
            int(op, "slot"),
        )),
        "closeShop" => {
            shop::close(w, &p);
            Ok(json!(true))
        }
        "pulse" => {
            let class = op["class"].as_str().unwrap();
            let world = [
                WorldPulse::Alchemist,
                WorldPulse::Enchanting,
                WorldPulse::Graveyard,
            ]
            .into_iter()
            .find(|x| pulse_class(*x) == class);
            let done = if let Some(pulse) = world {
                let done = match pulse {
                    WorldPulse::Alchemist => alchemist::pulse(w)?,
                    WorldPulse::Enchanting => enchanting::pulse(w)?,
                    WorldPulse::Graveyard => graveyard::pulse(w)?,
                };
                if done {
                    w.pulse_stop(pulse)?;
                }
                done
            } else if class == RESTOCK {
                let done = shop::restock(w)?;
                if done {
                    w.emit(json!(["stop", RESTOCK]));
                }
                done
            } else if class == POINTS {
                let who = w.points_player.clone().unwrap();
                let done = shop::points_pulse(w, &who)?;
                if done {
                    w.emit(json!(["stop", POINTS]));
                }
                done
            } else {
                let (who, dir) = w.mover.clone().unwrap();
                let done = telekinetic::mover_pulse(w, &who, dir)?;
                if done {
                    telekinetic::mover_stop(w, &who)?;
                    w.emit(json!(["stop", MOVER]));
                }
                done
            };
            Ok(json!(done))
        }
        "action" => {
            let who = w.actions.remove(0);
            null(telekinetic::win_action(w, &who))
        }
        "respawnDelay" => enchanting::respawn_delay(w).map(|d| json!(d)),
        "setUp" => {
            let mut zone = telekinetic::get_zone(w, &p)?;
            let r = telekinetic::set_up(w, &p, &mut zone);
            w.set_theatre(&p, Some(zone))?;
            null(r)
        }
        "moveStatue" => {
            let mut zone = telekinetic::get_zone(w, &p)?;
            let r = telekinetic::move_statue(w, &p, &mut zone);
            w.set_theatre(&p, Some(zone))?;
            null(r)
        }
        "setStock" => {
            w.statics.stock[int(op, "slot") as usize] = int(op, "amount");
            Ok(Value::Null)
        }
        "set" => {
            let key = op["key"].as_str().unwrap().to_string();
            w.player(&p).insert(key, op["value"].clone());
            Ok(Value::Null)
        }
        "setState" => {
            let key = op["key"].as_str().unwrap().to_string();
            w.state.insert(key, op["value"].clone());
            Ok(Value::Null)
        }
        other => panic!("unknown op {other}"),
    }
}

fn snapshot(w: &World) -> Value {
    let s = &w.statics;
    let alch = &s.alchemist;
    let ench = &s.enchanting;
    let spawns: Map<String, Value> = w
        .spawns
        .iter()
        .filter_map(|(k, v)| v.as_ref().map(|v| (k.clone(), json!(v))))
        .collect();
    let sessions: Map<String, Value> = alch
        .sessions
        .iter()
        .map(|(p, i)| (p.clone(), json!(i)))
        .collect();
    let theatres: Map<String, Value> = w
        .theatres
        .iter()
        .map(|(p, t)| {
            let mazes: Vec<usize> = t.mazes.iter().map(|m| m.0).collect();
            (
                p.clone(),
                json!({
                    "mazes": mazes,
                    "maze": t.maze.map(|m| m.0),
                    "solved": t.solved,
                    "base": t.base.map(loc_json),
                    "statue": t.statue,
                    "guardian": t.guardian,
                    "type": type_name(t.zone_type),
                }),
            )
        })
        .collect();
    json!({
        "stock": s.stock,
        "viewers": s.viewers,
        "types": s.types.iter().map(|t| type_name(*t)).collect::<Vec<_>>(),
        "alch": {
            "players": alch.players,
            "guardian": alch.guardian,
            "free": alch.free.map(|f| ["LEATHER_BOOTS", "ADAMANT_KITESHIELD", "ADAMANT_HELM", "EMERALD", "RUNE_LONGSWORD"][f.ordinal()]),
            "costs": alch.costs,
        },
        "ench": {
            "players": ench.players,
            "guardian": ench.guardian,
            "bonus": ench.bonus.map(|b| b.name()),
            "spawns": spawns,
        },
        "grave": s.graveyard.players,
        "sessions": sessions,
        "theatres": theatres,
    })
}

fn throws(e: &Error) -> Value {
    match e {
        Error::Null => json!("Null"),
        Error::Throw(c) => json!(c),
        Error::Binding(b) => panic!("binding failure in a replay: {b}"),
    }
}

/// Replays one case: each operation's `{result | throws, trace, snap}`.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let seed = state["shuffleSeed"].as_i64().unwrap_or(0);
    let mut w = World {
        state,
        trace: vec![],
        statics: Statics::default(),
        shuffle: JavaRandom::new(seed),
        grounds: 0,
        npcs: 0,
        ground_at: BTreeMap::new(),
        theatres: BTreeMap::new(),
        spawns: BTreeMap::new(),
        sessions: BTreeMap::new(),
        running: BTreeMap::new(),
        points_player: None,
        mover: None,
        actions: vec![],
    };
    let mut registered = false;
    let mut out = vec![];
    for o in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        let done = op(&mut w, o);
        if o["op"] == "register" {
            registered = true;
        }
        match done {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(e) => {
                result.insert("throws".into(), throws(&e));
                if o["op"] == "register" {
                    registered = false;
                }
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        if registered {
            result.insert("snap".into(), snapshot(&w));
        }
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
