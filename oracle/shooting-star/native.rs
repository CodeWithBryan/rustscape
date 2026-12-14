//! Native replay of the shooting-star corpus.
//!
//! The case's declared state answers every query exactly as the oracle's
//! recording world does, and every recorded call is logged in the same
//! form; each operation's trace, result and snapshot must equal the
//! original's.
use rs09_game_core::random::JavaRandom;
use rs09_server::world::{
    gathering::tools::Tool,
    shooting_star::{
        self as ss, Attr, Error, Expr, Host, Loc, MiningPulse, Result, RingDialogue, Stars, Stored,
        sprite,
    },
};
use serde_json::{Map, Value, json};

/// A scenery object: its construction serial and id.
type Obj = (i64, i32);

struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    math: JavaRandom,
    serials: i64,
    landscape: Vec<i64>,
    inactive: Vec<i64>,
    bots: i64,
    bonus: Option<i32>,
    file: Option<RingDialogue>,
    /// An archive written this case (archive -> key -> value), over the declared `store`.
    store: Vec<(String, Vec<(String, Value)>)>,
}

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}
fn loc(at: Option<Loc>) -> Value {
    at.map_or(Value::Null, |a| json!(a))
}
fn stored_json(v: &Stored) -> Value {
    match v {
        Stored::Int(i) => json!(i),
        Stored::Long(i) => json!(i),
        Stored::Double(d) => json!(d),
        Stored::Str(s) => json!(s),
        Stored::Bool(b) => json!(b),
    }
}
fn json_stored(v: &Value) -> Option<Stored> {
    match v {
        Value::Bool(b) => Some(Stored::Bool(*b)),
        Value::String(s) => Some(Stored::Str(s.clone())),
        Value::Number(n) if n.is_i64() => Some(Stored::Long(n.as_i64().unwrap())),
        Value::Number(n) => Some(Stored::Double(n.as_f64().unwrap())),
        _ => None,
    }
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn obj(&mut self, key: &str) -> &mut Map<String, Value> {
        self.state
            .entry(key.to_owned())
            .or_insert_with(|| json!({}));
        self.state[key].as_object_mut().unwrap()
    }
    fn number(&self, key: &str, fallback: i32) -> i32 {
        self.state
            .get(key)
            .and_then(Value::as_i64)
            .map_or(fallback, |v| v as i32)
    }
    fn flag(&self, key: &str) -> bool {
        self.state
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
    fn amount(&mut self, map: &str, id: i32) -> i32 {
        self.obj(map)
            .get(&id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32
    }
    fn set_amount(&mut self, map: &str, id: i32, amount: i32) {
        self.obj(map).insert(id.to_string(), json!(amount));
    }
    fn answer(&mut self, key: &str, fallback: bool) -> bool {
        self.obj("answers")
            .get(key)
            .map_or(fallback, |v| v == &Value::Bool(true))
    }
    fn draw(&mut self, queue: &str) -> Result<i32> {
        let draws = self.obj("draws");
        let q = draws.get_mut(queue).and_then(Value::as_array_mut);
        match q {
            Some(q) if !q.is_empty() => Ok(q.remove(0).as_i64().unwrap() as i32),
            _ => Err(Error::Binding(format!("no {queue} draw declared"))),
        }
    }
    fn level_of(&mut self, skill: i32, dynamic: bool) -> i32 {
        self.obj("levels")
            .get(&skill.to_string())
            .map_or(1, |v| v[usize::from(dynamic)].as_i64().unwrap() as i32)
    }
    /// One more addition succeeds unless the declared `room` is used up.
    fn room(&mut self) -> bool {
        let room = self.number("room", -1);
        if room > 0 {
            self.state.insert("room".into(), json!(room - 1));
        }
        room != 0
    }
    fn archive(&mut self, archive: &str) -> &mut Vec<(String, Value)> {
        if !self.store.iter().any(|(a, _)| a == archive) {
            let declared: Vec<(String, Value)> = self
                .obj("store")
                .get(archive)
                .and_then(Value::as_object)
                .map(|o| o.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                .unwrap_or_default();
            self.store.push((archive.to_owned(), declared));
        }
        &mut self.store.iter_mut().find(|(a, _)| a == archive).unwrap().1
    }
}

impl Host for World {
    type Obj = Obj;
    type Npc = ();
    type Bot = i64;
    type Player = ();

    fn kotlin_random(&mut self, bound: i32) -> Result<i32> {
        let v = self.draw("kotlin")?;
        self.emit(json!(["kotlinRandom", bound, v]));
        Ok(v)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        let v = self.draw("random")?;
        self.emit(json!(["random", bound, v]));
        Ok(v)
    }
    fn math_random(&mut self) -> Result<f64> {
        Ok(self.math.next_double())
    }
    fn store_get(&mut self, archive: &str, key: &str) -> Result<Option<Stored>> {
        Ok(self
            .archive(archive)
            .iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, v)| json_stored(v)))
    }
    fn store_put(&mut self, archive: &str, key: &str, value: Stored) -> Result<()> {
        let v = stored_json(&value);
        self.emit(json!(["store", archive, key, v.clone()]));
        let entries = self.archive(archive);
        match entries.iter_mut().find(|(k, _)| k == key) {
            Some(e) => e.1 = v,
            None => entries.push((key.to_owned(), v)),
        }
        Ok(())
    }
    fn store_is_empty(&mut self, archive: &str) -> Result<bool> {
        Ok(self.archive(archive).is_empty())
    }
    fn new_scenery(&mut self, id: i32, at: Option<Loc>) -> Result<Obj> {
        let serial = self.serials;
        self.serials += 1;
        self.emit(json!(["newScenery", serial, id, loc(at)]));
        Ok((serial, id))
    }
    fn scenery_add(&mut self, o: &Obj) -> Result<()> {
        self.emit(json!(["sceneryAdd", o.0]));
        self.landscape.push(o.0);
        Ok(())
    }
    fn scenery_remove(&mut self, o: &Obj) -> Result<bool> {
        let present = self.landscape.iter().position(|s| *s == o.0);
        if let Some(at) = present {
            self.landscape.remove(at);
            self.inactive.push(o.0);
        }
        self.emit(json!(["sceneryRemove", o.0, present.is_some()]));
        Ok(present.is_some())
    }
    fn scenery_replace(&mut self, old: &Obj, new: &Obj) -> Result<bool> {
        let present = self.landscape.iter().position(|s| *s == old.0);
        if let Some(at) = present {
            self.landscape.remove(at);
            self.inactive.push(old.0);
            self.landscape.push(new.0);
        }
        self.emit(json!(["sceneryReplace", old.0, new.0, present.is_some()]));
        Ok(present.is_some())
    }
    fn scenery_active(&mut self, o: &Obj) -> Result<bool> {
        Ok(!self.inactive.contains(&o.0))
    }
    fn new_npc(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["newNpc", id]));
        Ok(())
    }
    fn npc_set_location(&mut self, _: &(), at: Option<Loc>) -> Result<()> {
        let at = at.ok_or(Error::Null)?;
        self.emit(json!(["npcLocation", at]));
        Ok(())
    }
    fn npc_init(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["npcInit"]));
        Ok(())
    }
    fn npc_clear(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["npcClear"]));
        Ok(())
    }
    fn new_bot(&mut self) -> Result<i64> {
        let n = self.bots;
        self.bots += 1;
        self.emit(json!(["newBot", n]));
        Ok(n)
    }
    fn bot_is_idle(&mut self, bot: &i64) -> Result<bool> {
        let v = self
            .obj("bots")
            .get(&bot.to_string())
            .and_then(Value::as_str)
            .unwrap_or("idle")
            == "idle";
        self.emit(json!(["botIsIdle", bot, v]));
        Ok(v)
    }
    fn bot_is_mining(&mut self, bot: &i64) -> Result<bool> {
        let v = self
            .obj("bots")
            .get(&bot.to_string())
            .and_then(Value::as_str)
            .unwrap_or("idle")
            == "mining";
        self.emit(json!(["botIsMining", bot, v]));
        Ok(v)
    }
    fn bot_activate(&mut self, bot: &i64, instant: bool) -> Result<()> {
        self.emit(json!(["botActivate", bot, instant]));
        Ok(())
    }
    fn bot_sleep(&mut self, bot: &i64) -> Result<()> {
        self.emit(json!(["botSleep", bot]));
        Ok(())
    }
    fn news(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["news", text]));
        Ok(())
    }
    fn dev_mode(&mut self) -> Result<bool> {
        Ok(self.flag("dev"))
    }
    fn world_ticks(&mut self) -> Result<i32> {
        Ok(self.number("worldTicks", 0))
    }
    fn ring_enabled(&mut self) -> Result<bool> {
        Ok(self.flag("ring"))
    }
    fn log_fine(&mut self, class: &str, text: &str) -> Result<()> {
        self.emit(json!(["log", class, "FINE", text]));
        Ok(())
    }
    fn username(&mut self, _: &()) -> Result<String> {
        self.state
            .get("username")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or(Error::Null)
    }
    fn is_artificial(&mut self, _: &()) -> Result<bool> {
        Ok(self.flag("artificial"))
    }
    fn static_level(&mut self, _: &(), skill: i32) -> Result<i32> {
        let l = self.level_of(skill, false);
        self.emit(json!(["staticLevel", skill, l]));
        Ok(l)
    }
    fn level(&mut self, _: &(), skill: i32) -> Result<i32> {
        let l = self.level_of(skill, true);
        self.emit(json!(["level", skill, l]));
        Ok(l)
    }
    fn add_experience(&mut self, _: &(), skill: i32, xp: f64) -> Result<()> {
        self.emit(json!(["addExperience", skill, bits(xp)]));
        Ok(())
    }
    fn pickaxe(&mut self, _: &()) -> Result<Option<Tool>> {
        let name = self.state.get("pickaxe").cloned().unwrap_or(Value::Null);
        self.emit(json!(["getPickaxe", name]));
        Ok(name.as_str().map(Tool::named))
    }
    fn animate(&mut self, _: &(), id: i32) -> Result<()> {
        self.emit(json!(["animate", id]));
        Ok(())
    }
    fn familiar_boost(&mut self, _: &(), skill: i32) -> Result<i32> {
        let b = self.number("boost", 0);
        self.emit(json!(["familiarBoost", skill, b]));
        Ok(b)
    }
    fn message(&mut self, _: &(), text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn send_dialogue(&mut self, _: &(), lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogue", lines]));
        Ok(())
    }
    fn send_options(&mut self, _: &(), title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["sendOptions", title, options]));
        Ok(())
    }
    fn send_item_message(&mut self, _: &(), item: i32, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendItemMessage", item, lines]));
        Ok(())
    }
    fn api_dialogue(&mut self, _: &(), text: &str) -> Result<()> {
        self.emit(json!(["apiDialogue", text]));
        Ok(())
    }
    fn free_slots(&mut self, _: &()) -> Result<i32> {
        let f = self.number("free", 28);
        self.emit(json!(["freeSlots", f]));
        Ok(f)
    }
    fn contains(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let held = self.amount("held", id) >= amount;
        self.emit(json!(["contains", id, amount, held]));
        Ok(held)
    }
    fn amount(&mut self, _: &(), id: i32) -> Result<i32> {
        let a = World::amount(self, "held", id);
        self.emit(json!(["amount", id, a]));
        Ok(a)
    }
    fn bank_amount(&mut self, _: &(), id: i32) -> Result<i32> {
        let a = World::amount(self, "bank", id);
        self.emit(json!(["bankAmount", id, a]));
        Ok(a)
    }
    fn inventory_add(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let added = self.room();
        if added {
            let held = World::amount(self, "held", id);
            self.set_amount("held", id, held + amount);
        }
        self.emit(json!(["add", id, amount, added]));
        Ok(added)
    }
    fn inventory_add_or_drop(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let added = self.room();
        if added {
            let held = World::amount(self, "held", id);
            self.set_amount("held", id, held + amount);
        }
        self.emit(json!(["addOrDrop", id, amount, added]));
        Ok(added)
    }
    fn inventory_remove(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let held = World::amount(self, "held", id);
        let removed = held >= amount;
        if removed {
            self.set_amount("held", id, held - amount);
        }
        self.emit(json!(["remove", id, amount, removed]));
        Ok(removed)
    }
    fn has_an_item(&mut self, _: &(), id: i32) -> Result<bool> {
        let found = self.answer(&format!("hasAnItem:{id}"), false);
        self.emit(json!(["hasAnItem", id, found]));
        Ok(found)
    }
    fn add_item_or_drop(&mut self, _: &(), id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["addItemOrDrop", id, amount]));
        let held = World::amount(self, "held", id);
        self.set_amount("held", id, held + amount);
        Ok(())
    }
    fn in_inventory(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let v = World::amount(self, "held", id) >= amount;
        self.emit(json!(["inInventory", id, amount, v]));
        Ok(v)
    }
    fn in_bank(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let v = World::amount(self, "bank", id) >= amount;
        self.emit(json!(["inBank", id, amount, v]));
        Ok(v)
    }
    fn in_equipment(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let v = World::amount(self, "worn", id) >= amount;
        self.emit(json!(["inEquipment", id, amount, v]));
        Ok(v)
    }
    fn remove_item(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let held = World::amount(self, "held", id);
        let removed = held >= amount;
        if removed {
            self.set_amount("held", id, held - amount);
        }
        self.emit(json!(["removeItem", id, amount, "INVENTORY", removed]));
        Ok(removed)
    }
    fn add_item(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let added = self.room();
        if added {
            let held = World::amount(self, "held", id);
            self.set_amount("held", id, held + amount);
        }
        self.emit(json!(["addItem", id, amount, "INVENTORY", added]));
        Ok(added)
    }
    fn attribute(&mut self, _: &(), key: &str, default: Attr) -> Result<Attr> {
        let key = key.replace("/save:", "");
        let fallback = match &default {
            Attr::Int(v) => json!(v),
            Attr::Bool(v) => json!(v),
        };
        let stored = self.obj("attributes").get(&key).cloned();
        let out = match stored {
            Some(Value::Bool(b)) => Attr::Bool(b),
            Some(Value::Number(n)) => Attr::Int(n.as_i64().unwrap() as i32),
            _ => default,
        };
        let shown = match &out {
            Attr::Int(v) => json!(v),
            Attr::Bool(v) => json!(v),
        };
        self.emit(json!(["getAttribute", key, fallback, shown]));
        Ok(out)
    }
    fn set_attribute(&mut self, _: &(), key: &str, value: Attr) -> Result<()> {
        let v = match value {
            Attr::Int(v) => json!(v),
            Attr::Bool(v) => json!(v),
        };
        self.emit(json!(["setAttribute", key, v.clone()]));
        let k = key.strip_prefix("/save:").unwrap_or(key).to_owned();
        self.obj("attributes").insert(k, v);
        Ok(())
    }
    fn increment_attribute(&mut self, _: &(), key: &str, amount: i32) -> Result<()> {
        self.emit(json!(["incrementAttribute", key, amount]));
        let k = key.strip_prefix("/save:").unwrap_or(key).to_owned();
        let current = self
            .obj("attributes")
            .get(&k)
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32;
        self.obj("attributes").insert(k, json!(current + amount));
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
    fn open_component(&mut self, _: &(), id: i32) -> Result<()> {
        self.emit(json!(["openComponent", id]));
        Ok(())
    }
    fn teleport(&mut self, _: &(), at: Loc, minigame: bool) -> Result<bool> {
        let done = self.answer("teleport", true);
        self.emit(json!([
            "teleport",
            at,
            if minigame { "MINIGAME" } else { "INSTANT" },
            done
        ]));
        Ok(done)
    }
    fn require_quest(&mut self, _: &(), quest: &str, message: &str) -> Result<bool> {
        let done = self.answer(&format!("quest:{quest}"), false);
        self.emit(json!(["requireQuest", quest, message, done]));
        Ok(done)
    }
    fn has_requirement(&mut self, _: &(), quest: &str) -> Result<bool> {
        let done = self.answer(&format!("requirement:{quest}"), false);
        self.emit(json!(["hasRequirement", quest, true, done]));
        Ok(done)
    }
    fn open_ring_dialogue(&mut self, _: &(), file: RingDialogue) -> Result<()> {
        self.emit(json!(["openDialogue", "RingDialogue"]));
        self.file = Some(file);
        Ok(())
    }
    fn set_star_sprite_delay(&mut self, _: &(), value: i64) -> Result<()> {
        self.emit(json!(["starSpriteDelay", value]));
        Ok(())
    }
    fn bonus_get_or_start(&mut self, _: &()) -> Result<()> {
        let existed = self.bonus.is_some();
        if !existed {
            self.bonus = Some(1500);
        }
        self.emit(json!(["getOrStartTimer", "StarBonus", existed]));
        Ok(())
    }
    fn bonus_ticks(&mut self, _: &()) -> Result<i32> {
        self.bonus.ok_or(Error::Null)
    }
    fn set_bonus_ticks(&mut self, _: &(), ticks: i32) -> Result<()> {
        self.bonus = Some(ticks);
        Ok(())
    }
    fn npc(&mut self, _: &(), lines: &[&str]) -> Result<()> {
        self.emit(json!(["npc", lines]));
        Ok(())
    }
    fn player_lines(&mut self, _: &(), lines: &[&str]) -> Result<()> {
        self.emit(json!(["player", lines]));
        Ok(())
    }
    fn options(&mut self, _: &(), options: &[&str]) -> Result<()> {
        self.emit(json!(["options", options]));
        Ok(())
    }
    fn npcl(&mut self, _: &(), expr: Expr, text: &str) -> Result<()> {
        self.emit(json!(["npcl", expr.name(), text]));
        Ok(())
    }
    fn playerl(&mut self, _: &(), expr: Expr, text: &str) -> Result<()> {
        self.emit(json!(["playerl", expr.name(), text]));
        Ok(())
    }
    fn end(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["end"]));
        Ok(())
    }
}

/// The registrations `defineListeners` and `defineCommands` record.
fn registrations(w: &mut World) {
    let stars = ss::star_ids();
    w.emit(json!(["on", [ss::NOTICEBOARD], "SCENERY", ["read"]]));
    w.emit(json!(["on", stars, "SCENERY", ["mine"]]));
    w.emit(json!(["on", stars, "SCENERY", ["prospect"]]));
    w.emit(json!(["on", [ss::RING], "ITEM", ["rub", "operate"]]));
    w.emit(json!([
        "define",
        "tostar",
        "ADMIN",
        "",
        "Teleports you adjacent to the currently active star."
    ]));
    w.emit(json!([
        "define",
        "submit",
        "ADMIN",
        "",
        "Rebuilds and fires the shooting star event immediately."
    ]));
    w.emit(json!([
        "define",
        "resetsprite",
        "ADMIN",
        "",
        "Resets your star sprite reward cooldown."
    ]));
}

fn failure(e: Error) -> Value {
    match e {
        Error::Null => json!("Null"),
        Error::NumberFormat(_) => json!("NumberFormatException"),
        Error::Index(_) => json!("ArrayIndexOutOfBoundsException"),
        Error::Cast(_) => json!("ClassCastException"),
        Error::Binding(m) if m.starts_with("no ") => json!("IllegalStateException"),
        Error::Binding(m) => json!(format!("binding: {m}")),
    }
}

struct Case {
    w: World,
    stars: Option<Stars<World>>,
    pulse: Option<MiningPulse<World>>,
    sprite_stage: Option<i32>,
}

impl Case {
    fn step(&mut self, op: &Value) -> Result<Option<Value>> {
        let w = &mut self.w;
        let kind = op["op"].as_str().unwrap();
        if kind == "init" {
            self.stars = Some(Stars::new(w)?);
            registrations(w);
            return Ok(None);
        }
        if kind == "state" {
            for (k, v) in op["set"].as_object().unwrap() {
                w.state.insert(k.clone(), v.clone());
            }
            return Ok(None);
        }
        if kind == "newBonus" {
            w.bonus = Some(1500);
            return Ok(None);
        }
        if let Some(result) = Self::bonus_op(w, kind, op)? {
            return Ok(result);
        }
        let stars = self.stars.as_mut().unwrap();
        let p = &();
        Ok(match kind {
            "set" => {
                let s = &mut stars.star;
                let int = |k: &str| op.get(k).and_then(Value::as_i64).map(|v| v as i32);
                let flag = |k: &str| op.get(k).and_then(Value::as_bool);
                if let Some(v) = int("level") {
                    s.level = v as usize;
                }
                if let Some(v) = op.get("location").and_then(Value::as_str) {
                    s.location = v.to_owned();
                }
                if let Some(v) = int("maxDust") {
                    s.max_dust = v;
                }
                if let Some(v) = int("dustLeft") {
                    s.dust_left = v;
                }
                if let Some(v) = int("ticks") {
                    s.ticks = v;
                }
                if let Some(v) = flag("discovered") {
                    s.is_discovered = v;
                }
                if let Some(v) = flag("spawned") {
                    s.is_spawned = v;
                }
                if let Some(v) = flag("spriteSpawned") {
                    s.sprite_spawned = v;
                }
                if let Some(v) = flag("firstStar") {
                    s.first_star = v;
                }
                None
            }
            "tick" => {
                for _ in 0..op.get("n").and_then(Value::as_i64).unwrap_or(1) {
                    stars.tick(w)?;
                }
                None
            }
            "login" => {
                stars.login(w, p)?;
                None
            }
            "startup" => {
                stars.startup(w)?;
                None
            }
            "read" => Some(json!(stars.read(w, p)?)),
            "mine" => {
                let mut pulse = stars.star.mine(p);
                w.emit(json!(["runPulse", "ShootingStarMiningPulse"]));
                self.pulse = None;
                let started = pulse.start(stars, w);
                self.pulse = Some(pulse);
                started?;
                Some(json!(true))
            }
            "prospect" => {
                stars.star.prospect(w, p)?;
                Some(json!(true))
            }
            "ring" => Some(json!(stars.ring(w, p)?)),
            "update" => {
                let pulse = self.pulse.as_mut().unwrap();
                Some(json!(pulse.update(stars, w)?))
            }
            "stop" => {
                self.pulse.as_mut().unwrap().stop(stars, w)?;
                None
            }
            "handle" => {
                let mut file = w.file.take().ok_or(Error::Null)?;
                let result = file.handle(stars, w, p, op["button"].as_i64().unwrap() as i32);
                w.file = Some(file);
                result?;
                None
            }
            "command" => {
                match op["name"].as_str().unwrap() {
                    "tostar" => stars.to_star(w, p)?,
                    "submit" => stars.submit(w)?,
                    "resetsprite" => stars.reset_sprite(w, p)?,
                    other => panic!("command {other}"),
                }
                None
            }
            "spriteOpen" => {
                self.sprite_stage = Some(0);
                let stage = sprite::open(w, p)?;
                self.sprite_stage = Some(stage);
                Some(json!(true))
            }
            "spriteHandle" => {
                let mut stage = self.sprite_stage.unwrap();
                let result =
                    sprite::handle(w, p, &mut stage, op["button"].as_i64().unwrap() as i32);
                self.sprite_stage = Some(stage);
                result?;
                Some(json!(true))
            }
            "chartInit" => {
                w.emit(json!(["definePlugin", "StarChartOptions"]));
                for id in ss::CHARTS {
                    w.emit(json!(["handler", id, "option:look-at", "StarChartOptions"]));
                }
                w.emit(json!([
                    "componentPlugin",
                    ss::CHART_INTERFACE,
                    "StarChartPlugin"
                ]));
                None
            }
            "chartLook" => {
                w.open_component(p, ss::CHART_INTERFACE)?;
                Some(json!(true))
            }
            "chartButton" => Some(json!(true)),
            other => panic!("operation {other}"),
        })
    }

    /// The StarBonus operations (they need no star).
    fn bonus_op(w: &mut World, kind: &str, op: &Value) -> Result<Option<Option<Value>>> {
        Ok(Some(match kind {
            "bonusRun" => {
                let mut ticks = w.bonus.ok_or(Error::Null)?;
                let more = ss::bonus_run(w, &(), &mut ticks);
                w.bonus = Some(ticks);
                Some(json!(more?))
            }
            "bonusSave" => Some(json!({"ticksLeft": ss::bonus_save(w.bonus.ok_or(Error::Null)?)})),
            "bonusParse" => {
                let text = match &op["value"] {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                w.bonus = Some(ss::bonus_parse(&text)?);
                None
            }
            _ => return Ok(None),
        }))
    }

    fn snapshot(&mut self) -> Value {
        let mut out = Map::new();
        if let Some(stars) = &self.stars {
            let s = &stars.star;
            let active = !self.w.inactive.contains(&s.star_object.0);
            out.insert(
                "star".into(),
                json!({
                    "level": s.level,
                    "location": s.location,
                    "maxDust": s.max_dust,
                    "dustLeft": s.dust_left,
                    "discovered": s.is_discovered,
                    "ticks": s.ticks,
                    "spawned": s.is_spawned,
                    "spriteSpawned": s.sprite_spawned,
                    "firstStar": s.first_star,
                    "bots": s.self_bots.len(),
                    "active": s.active_players.len(),
                    "object": [s.star_object.0, s.star_object.1, active],
                    "miningLevel": s.mining_level(),
                }),
            );
        }
        if let Some(file) = &self.w.file {
            out.insert("fileStage".into(), json!(file.stage));
        }
        if let Some(stage) = self.sprite_stage {
            out.insert("spriteStage".into(), json!(stage));
        }
        if let Some(b) = self.w.bonus {
            out.insert("bonus".into(), json!(b));
        }
        if let Some(p) = &self.pulse {
            out.insert("pulse".into(), json!(p.running));
        }
        Value::Object(out)
    }
}

/// Replays one case; answers each operation's result as the oracle records it.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let seed = state.get("mathSeed").and_then(Value::as_i64).unwrap_or(0);
    let mut c = Case {
        w: World {
            state,
            trace: Vec::new(),
            math: JavaRandom::new(seed),
            serials: 0,
            landscape: Vec::new(),
            inactive: Vec::new(),
            bots: 0,
            bonus: None,
            file: None,
            store: Vec::new(),
        },
        stars: None,
        pulse: None,
        sprite_stage: None,
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        c.w.trace.clear();
        let mut result = Map::new();
        match c.step(op) {
            Ok(Some(v)) => {
                result.insert("result".into(), v);
            }
            Ok(None) => {}
            Err(e) => {
                result.insert("throws".into(), failure(e));
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut c.w.trace)));
        result.insert("snapshot".into(), c.snapshot());
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
