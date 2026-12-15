//! Replays fixtures/vinesweeper over `world::vinesweeper` with a recording
//! host that answers as the oracle's adapters do (oracle/vinesweeper).
use rs09_server::world::global_items2::random::JavaRandom;
use rs09_server::world::vinesweeper::{
    self as vs, Chat, Error, Farm, Farmer, Host, Loc, Option_, Pulse, Registration, Result, Target,
};
use serde_json::{Value, json};

fn int(v: &Value) -> i32 {
    v.as_i64()
        .map(|n| n as i32)
        .unwrap_or_else(|| v.as_f64().unwrap() as i32)
}

fn loc(v: &Value) -> Loc {
    [int(&v[0]), int(&v[1]), int(&v[2])]
}

fn key([x, y, z]: Loc) -> String {
    format!("{x},{y},{z}")
}

fn bare(key: &str) -> &str {
    key.strip_prefix("/save:").unwrap_or(key)
}

struct World {
    state: Value,
    trace: Vec<Value>,
    pulses: Vec<Option<Pulse<String, String>>>,
    draw: usize,
    shuffle: JavaRandom,
    /// The pending input: the shop's runscript (its button) or Blinkin's roots.
    input: Option<Input>,
    dialogue: Option<(String, Farmer, i32)>,
}

#[derive(Clone, Copy)]
enum Input {
    Buy(i32),
    Roots,
}

impl World {
    fn emit(&mut self, v: Value) {
        self.trace.push(v);
    }
    fn entity(&mut self, kind: &str, name: &str) -> &mut Value {
        if !self.state[kind].is_object() {
            self.state[kind] = json!({});
        }
        let map = self.state[kind].as_object_mut().unwrap();
        map.entry(name.to_string()).or_insert_with(|| json!({}))
    }
    fn player(&mut self, p: &str) -> &mut Value {
        self.entity("players", p)
    }
    fn npc(&mut self, n: &str) -> &mut Value {
        self.entity("npcs", n)
    }
    fn flag(&mut self, kind: &str, name: &str, key: &str) -> bool {
        self.entity(kind, name)[key].as_bool().unwrap_or(false)
    }
    fn attrs(&mut self, kind: &str, name: &str) -> &mut serde_json::Map<String, Value> {
        let e = self.entity(kind, name);
        if !e["attrs"].is_object() {
            e["attrs"] = json!({});
        }
        e["attrs"].as_object_mut().unwrap()
    }
    fn get_attr(&mut self, kind: &str, name: &str, key: &str, default: i32) -> i32 {
        let v = self.attrs(kind, name).get(bare(key)).map_or(default, int);
        self.emit(json!(["getAttribute", name, key, v]));
        v
    }
    fn set_attr(&mut self, kind: &str, name: &str, key: &str, value: i32) {
        self.attrs(kind, name)
            .insert(bare(key).to_string(), json!(value));
        self.emit(json!(["setAttribute", name, key, value]));
    }
    fn slots(&mut self, p: &str) -> &mut Vec<Value> {
        let inv = &mut self.player(p)["inv"];
        if inv.is_null() {
            *inv = json!([]);
        }
        let slots = inv.as_array_mut().unwrap();
        while slots.len() < 28 {
            slots.push(Value::Null);
        }
        slots
    }
    fn stackable(&self, id: i32) -> bool {
        self.state["stackable"]
            .as_array()
            .is_some_and(|s| s.iter().any(|v| int(v) == id))
    }
    fn total(&mut self, p: &str, id: i32) -> i32 {
        self.slots(p)
            .iter()
            .filter(|s| !s.is_null() && int(&s[0]) == id)
            .map(|s| int(&s[1]))
            .sum()
    }
    fn free(&mut self, p: &str) -> i32 {
        self.slots(p).iter().filter(|s| s.is_null()).count() as i32
    }
    fn inv_remove(&mut self, p: &str, id: i32, amount: i32) -> bool {
        if self.total(p, id) < amount {
            return false;
        }
        let mut left = amount;
        for slot in self.slots(p).iter_mut() {
            if left <= 0 {
                break;
            }
            if slot.is_null() || int(&slot[0]) != id {
                continue;
            }
            let have = int(&slot[1]);
            let take = have.min(left);
            left -= take;
            if have - take == 0 {
                *slot = Value::Null;
            } else {
                slot[1] = json!(have - take);
            }
        }
        true
    }
    fn inv_add(&mut self, p: &str, id: i32, amount: i32) -> bool {
        if self.stackable(id) {
            let slots = self.slots(p);
            if let Some(slot) = slots.iter_mut().find(|s| !s.is_null() && int(&s[0]) == id) {
                slot[1] = json!(int(&slot[1]) + amount);
                return true;
            }
            if let Some(slot) = slots.iter_mut().find(|s| s.is_null()) {
                *slot = json!([id, amount]);
                return true;
            }
            return false;
        }
        if self.free(p) < amount {
            return false;
        }
        let mut left = amount;
        for slot in self.slots(p).iter_mut() {
            if left > 0 && slot.is_null() {
                *slot = json!([id, 1]);
                left -= 1;
            }
        }
        true
    }
    fn local(&self, key: &str) -> Vec<String> {
        self.state["local"][key]
            .as_array()
            .map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect())
            .unwrap_or_default()
    }
    fn plain(&self, n: &str) -> bool {
        self.state["npcs"][n]["plain"].as_bool().unwrap_or(false)
    }
}

impl Host for World {
    type P = String;
    type N = String;

    fn location(&mut self, p: &String) -> Result<Loc> {
        Ok(loc(&self.player(p)["loc"].clone()))
    }
    fn name(&mut self, p: &String) -> Result<String> {
        Ok(p.clone())
    }
    fn attribute(&mut self, p: &String, key: &str, default: i32) -> Result<i32> {
        Ok(self.get_attr("players", p, key, default))
    }
    fn set_attribute(&mut self, p: &String, key: &str, value: i32) -> Result<()> {
        self.set_attr("players", p, key, value);
        Ok(())
    }
    fn set_varbit(&mut self, p: &String, varbit: i32, value: i32) -> Result<()> {
        self.emit(json!(["setVarbit", p, varbit, value, false]));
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
    fn open_interface(&mut self, p: &String, id: i32) -> Result<()> {
        self.emit(json!(["openInterface", p, id]));
        Ok(())
    }
    fn interface_config(&mut self, p: &String, iface: i32, child: i32, hidden: bool) -> Result<()> {
        self.emit(json!(["interfaceConfig", p, iface, child, hidden]));
        Ok(())
    }
    fn message(&mut self, p: &String, text: &str) -> Result<()> {
        self.emit(json!(["message", p, text]));
        Ok(())
    }
    fn send_dialogue(&mut self, p: &String, text: &str) -> Result<()> {
        self.emit(json!(["sendDialogue", p, text]));
        Ok(())
    }
    fn inventory_amount(&mut self, p: &String, id: i32) -> Result<i32> {
        Ok(self.total(p, id))
    }
    fn inventory_contains(&mut self, p: &String, id: i32, amount: i32) -> Result<bool> {
        Ok(self.total(p, id) >= amount)
    }
    fn inventory_remove(&mut self, p: &String, id: i32, amount: i32) -> Result<bool> {
        let ok = self.inv_remove(p, id, amount);
        self.emit(json!(["invRemove", p, id, amount, ok]));
        Ok(ok)
    }
    fn inventory_add(&mut self, p: &String, id: i32, amount: i32) -> Result<bool> {
        let ok = self.inv_add(p, id, amount);
        self.emit(json!(["invAdd", p, id, amount, ok]));
        Ok(ok)
    }
    fn ground_create(&mut self, p: &String, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["groundCreate", p, id, amount]));
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.state["names"][id.to_string()]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| Error::Binding(format!("no declared name for {id}")))
    }
    fn can_enter_entrana(&mut self, p: &String) -> Result<bool> {
        let ok = !self.flag("players", p, "armed");
        self.emit(json!(["canEnterEntrana", p, ok]));
        Ok(ok)
    }
    fn teleport(&mut self, p: &String, at: Loc) -> Result<()> {
        self.emit(json!(["teleport", p, at, "INSTANT"]));
        Ok(())
    }
    fn visualize(&mut self, p: &String, anim: i32, gfx: i32) -> Result<()> {
        self.emit(json!(["visualize", p, anim, gfx]));
        Ok(())
    }
    fn animate(&mut self, p: &String, anim: i32) -> Result<()> {
        self.emit(json!(["animate", p, anim]));
        Ok(())
    }
    fn graphics(&mut self, p: &String, gfx: i32) -> Result<()> {
        self.emit(json!(["graphics", p, gfx]));
        Ok(())
    }
    fn face_location(&mut self, p: &String, at: Loc) -> Result<()> {
        self.emit(json!(["faceLocation", p, at]));
        Ok(())
    }
    fn lock(&mut self, p: &String, ticks: Option<i32>) -> Result<()> {
        match ticks {
            Some(t) => self.emit(json!(["lock", p, t])),
            None => self.emit(json!(["lock", p])),
        }
        Ok(())
    }
    fn unlock(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["unlock", p]));
        Ok(())
    }
    fn static_level(&mut self, p: &String, skill: i32) -> Result<i32> {
        let level = self.player(p)["static"]
            .get(skill.to_string())
            .map_or(1, int);
        self.emit(json!(["getStaticLevel", p, skill, level]));
        Ok(level)
    }
    fn add_experience(&mut self, p: &String, skill: i32, xp: f64) -> Result<()> {
        // Through text, as the fixture's double was read (serde_json's
        // parse of a long decimal is not always the nearest double).
        let xp: Value = serde_json::from_str(&format!("{xp:?}")).unwrap();
        self.emit(json!(["addExperience", p, skill, xp]));
        Ok(())
    }
    fn timer_active(&mut self, p: &String, name: &str) -> Result<bool> {
        let v = self.player(p)["timers"]
            .as_array()
            .is_some_and(|t| t.iter().any(|x| x == name));
        self.emit(json!(["hasTimerActive", p, name, v]));
        Ok(v)
    }
    fn play_audio(&mut self, p: &String, id: i32, delay: i32, loops: i32) -> Result<()> {
        self.emit(json!(["playAudio", p, id, delay, loops]));
        Ok(())
    }
    fn set_essence_teleporter(&mut self, p: &String, id: i32) -> Result<()> {
        self.emit(json!(["essenceTeleporter", p, id]));
        Ok(())
    }
    fn set_teleport_location(&mut self, p: &String, at: Loc) -> Result<()> {
        self.emit(json!(["teleportLocation", p, at]));
        Ok(())
    }
    fn npc_dialogue_angry(&mut self, p: &String, npc: i32, text: &str) -> Result<()> {
        self.emit(json!(["npcDialogue", p, npc, text, "OLD_ANGRY1"]));
        Ok(())
    }
    fn buy_x_prompt(&mut self, p: &String, button: i32) -> Result<()> {
        // setAttribute("runscript") { .. }, then sendInput(false, ..).
        self.input = Some(Input::Buy(button));
        self.emit(json!(["setAttribute", p, "runscript", "<lambda>"]));
        self.emit(json!(["sendInput", p, false, "Enter the amount:"]));
        Ok(())
    }
    fn open_dialogue(&mut self, p: &String, file: Farmer, stage: i32, npc: &String) -> Result<()> {
        let class = match file {
            Farmer::Blinkin => "BlinkinDialogue",
            Farmer::Winkin => "WinkinDialogue",
        };
        self.dialogue = Some((p.clone(), file, stage));
        self.emit(json!(["openDialogue", p, class, stage, npc]));
        Ok(())
    }
    fn submit(&mut self, pulse: Pulse<String, String>) -> Result<()> {
        if let Pulse::FlagMove { player, hole, .. } = &pulse {
            let (player, at) = (player.clone(), hole.0);
            self.emit(json!(["movementPulse", player, at]));
        }
        let index = self.pulses.len();
        self.emit(json!(["submitPulse", index, pulse.delay()]));
        self.pulses.push(Some(pulse));
        Ok(())
    }
    fn random(&mut self, a: i32, b: i32) -> Result<i32> {
        // RandomFunction.random(a, b): min + random(|b - a|), a declared draw.
        let n = (b - a).abs();
        if n == 0 {
            return Ok(a.min(b));
        }
        let draws = self.state["draws"].as_array().cloned().unwrap_or_default();
        let v = draws
            .get(self.draw)
            .map(int)
            .ok_or_else(|| Error::Binding("no declared draw".into()))?;
        self.draw += 1;
        self.emit(json!(["draw", n, v]));
        Ok(a.min(b) + v)
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.state["ticks"].as_i64().unwrap_or(0) as i32)
    }
    fn load_region(&mut self) -> Result<()> {
        self.emit(json!(["loadRegion", vs::REGION]));
        Ok(())
    }
    fn chunk_objects(&mut self, cx: i32, cy: i32) -> Result<Vec<(Loc, i32)>> {
        let (bx, by) = (((vs::REGION >> 8) & 0xff) << 6, (vs::REGION & 0xff) << 6);
        let mut out = Vec::new();
        for x in 0..8 {
            for y in 0..8 {
                let at = [bx + cx * 8 + x, by + cy * 8 + y, 0];
                if let Some(id) = self.state["field"].get(key(at)) {
                    out.push((at, int(id)));
                }
            }
        }
        Ok(out)
    }
    fn scenery(&mut self, at: Loc) -> Result<Option<i32>> {
        Ok(self.state["field"].get(key(at)).map(int))
    }
    fn static_objects(&mut self, at: Loc) -> Result<Vec<Option<i32>>> {
        let first = self.state["statics"].get(key(at)).map(int);
        Ok(vec![first, None, None, None])
    }
    fn replace_scenery(&mut self, at: Loc, old: i32, id: i32) -> Result<()> {
        let ok = self.state["field"].get(key(at)).map(int) == Some(old);
        self.emit(json!(["replaceScenery", at, old, id, ok]));
        if ok {
            self.state["field"][key(at)] = json!(id);
        }
        Ok(())
    }
    fn shuffle(&mut self, list: &mut Vec<Loc>) -> Result<()> {
        // Collections.shuffle(list, r) of an ArrayList.
        for i in (2..=list.len()).rev() {
            let j = self.shuffle.next_int(i as i32) as usize;
            list.swap(i - 1, j);
        }
        Ok(())
    }
    fn npc_id(&mut self, n: &String) -> Result<i32> {
        Ok(int(&self.npc(n)["id"].clone()))
    }
    fn npc_location(&mut self, n: &String) -> Result<Loc> {
        Ok(loc(&self.npc(n)["loc"].clone()))
    }
    fn local_npcs(&mut self, p: &String, ids: &[i32], distance: i32) -> Result<Vec<String>> {
        let mut out = Vec::new();
        for n in self.local("npcs") {
            let id = int(&self.state["npcs"][&n]["id"]);
            if ids.contains(&id) && !self.plain(&n) {
                out.push(n);
            }
        }
        self.emit(json!(["findLocalNPCs", p, ids, distance]));
        Ok(out)
    }
    fn region_npcs(&mut self, _: &String) -> Result<Vec<String>> {
        let all = self.local("region");
        self.emit(json!(["assembleNpcList", vs::REGION, 0, all]));
        Ok(all.into_iter().filter(|n| !self.plain(n)).collect())
    }
    fn local_players(&mut self, at: Loc) -> Result<Vec<String>> {
        let out = self.local("players");
        self.emit(json!(["getLocalPlayers", at]));
        Ok(out)
    }
    fn reset_walk(&mut self, n: &String) -> Result<()> {
        self.emit(json!(["resetWalk", n]));
        Ok(())
    }
    fn npc_invisible(&mut self, n: &String) -> Result<bool> {
        let v = self.flag("npcs", n, "invisible");
        self.emit(json!(["isInvisible", n, v]));
        Ok(v)
    }
    fn npc_dead(&mut self, n: &String) -> Result<bool> {
        let v = self.flag("npcs", n, "dead");
        self.emit(json!(["isDead", n, v]));
        Ok(v)
    }
    fn npc_dead_until(&mut self, n: &String) -> Result<i32> {
        Ok(self.get_attr("npcs", n, "dead", 0))
    }
    fn set_npc_dead_until(&mut self, n: &String, tick: i32) -> Result<()> {
        self.set_attr("npcs", n, "dead", tick);
        Ok(())
    }
    fn npc_locked(&mut self, n: &String) -> Result<bool> {
        Ok(self.flag("npcs", n, "movementLocked") || self.flag("npcs", n, "interactionLocked"))
    }
    fn npc_lock(&mut self, n: &String, ticks: Option<i32>) -> Result<()> {
        self.lock(n, ticks)
    }
    fn npc_unlock(&mut self, n: &String) -> Result<()> {
        self.unlock(n)
    }
    fn npc_chat(&mut self, n: &String, text: &str) -> Result<()> {
        self.emit(json!(["chat", n, text]));
        Ok(())
    }
    fn npc_animate(&mut self, n: &String, anim: i32) -> Result<()> {
        self.animate(n, anim)
    }
    fn npc_graphics(&mut self, n: &String, gfx: i32) -> Result<()> {
        self.graphics(n, gfx)
    }
    fn projectile(&mut self, n: &String, p: &String, gfx: i32) -> Result<()> {
        self.emit(json!(["projectile", n, p, gfx]));
        Ok(())
    }
    fn finalize_death(&mut self, n: &String, p: &String) -> Result<()> {
        self.emit(json!(["finalizeDeath", n, p]));
        Ok(())
    }
    fn npc_teleport_to_spawn(&mut self, n: &String) -> Result<()> {
        let spawn = self.npc(n)["spawn"].clone();
        self.emit(json!(["teleportLocation", n, spawn]));
        Ok(())
    }
}

impl Chat for World {
    fn npcl(&mut self, p: &String, text: &str) -> Result<()> {
        self.emit(json!(["npcl", p, text]));
        Ok(())
    }
    fn playerl(&mut self, p: &String, text: &str) -> Result<()> {
        self.emit(json!(["playerl", p, text]));
        Ok(())
    }
    fn options(&mut self, p: &String, texts: &[&str]) -> Result<()> {
        self.emit(json!(["options", p, texts]));
        Ok(())
    }
    fn end(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["end", p]));
        Ok(())
    }
    fn roots_prompt(&mut self, p: &String) -> Result<()> {
        self.input = Some(Input::Roots);
        self.emit(json!([
            "sendInputDialogue",
            p,
            "AMOUNT",
            "Enter an amount:"
        ]));
        self.emit(json!(["sendInput", p, false, "Enter the amount:"]));
        Ok(())
    }
}

struct Replay {
    w: World,
    farm: Farm<String, String>,
    regs: Vec<Registration>,
}

fn s<'a>(op: &'a Value, k: &str) -> &'a str {
    op[k].as_str().unwrap_or("")
}

impl Replay {
    fn player(op: &Value) -> String {
        op["player"].as_str().unwrap_or("a").to_string()
    }

    fn target(&mut self, op: &Value) -> (i32, Target<String>) {
        if let Some(n) = op["npc"].as_str() {
            let id = int(&self.w.state["npcs"][n]["id"]);
            (id, Target::Npc(n.to_string()))
        } else {
            let id = int(&op["id"]);
            (id, Target::Scenery(loc(&op["at"]), id))
        }
    }

    fn op(&mut self, op: &Value) -> Result<Value> {
        let p = Self::player(op);
        let w = &mut self.w;
        match s(op, "op") {
            "init" => {
                vs::populate_seeds(w, &mut self.farm)?;
                self.regs = vs::registrations();
                let mut out = Vec::new();
                for r in &self.regs {
                    match r {
                        Registration::On(ids, scenery, option, _) => {
                            for id in ids {
                                out.push(json!([
                                    "on",
                                    if *scenery { "SCENERY" } else { "NPC" },
                                    id,
                                    option
                                ]));
                            }
                        }
                        Registration::UseWith(scenery, used, with) => {
                            for id in with {
                                out.push(json!([
                                    "useWith",
                                    if *scenery { "SCENERY" } else { "NPC" },
                                    used,
                                    id
                                ]));
                            }
                        }
                    }
                }
                out.push(json!(["iface.on", vs::IFACE]));
                out.push(json!(["borders", [1]]));
                Ok(Value::Array(out))
            }
            "set" => {
                let value = op["value"].clone();
                let k = s(op, "key").to_string();
                if let Some(n) = op["npc"].as_str() {
                    w.npc(n)[k] = value;
                } else if let Some(n) = op["player"].as_str() {
                    w.player(n)[k] = value;
                } else {
                    w.state[k] = value;
                }
                Ok(Value::Null)
            }
            "handle" => {
                let scenery = s(op, "type") == "SCENERY";
                let option = s(op, "option").to_string();
                let (id, node) = self.target(op);
                let Some(handler) = self.regs.iter().find_map(|r| match r {
                    Registration::On(ids, sc, o, h)
                        if ids.contains(&id) && *sc == scenery && *o == option =>
                    {
                        Some(*h)
                    }
                    _ => None,
                }) else {
                    return Ok(json!("unregistered"));
                };
                vs::handle(&mut self.w, &mut self.farm, &p, handler, &node).map(|b| json!(b))
            }
            "use" => {
                let used = int(&op["used"]);
                let (id, node) = self.target(op);
                let scenery = matches!(node, Target::Scenery(..));
                if !self.regs.iter().any(|r| {
                    matches!(r, Registration::UseWith(sc, u, with) if *sc == scenery && *u == used && with.contains(&id))
                }) {
                    return Ok(json!("unregistered"));
                }
                let w = &mut self.w;
                match (used, node) {
                    (vs::SPADE, Target::Scenery(at, _)) => {
                        vs::spade_on_hole(w, &mut self.farm, &p, at)
                    }
                    (vs::FLAG, Target::Scenery(at, id)) => vs::flag_on_hole(w, &p, (at, id)),
                    (vs::OGLEROOT, Target::Npc(n)) => vs::root_on_rabbit(w, &p, &n),
                    _ => Err(Error::Cast),
                }
                .map(|b| json!(b))
            }
            "iface" => {
                vs::shop_button(w, &p, int(&op["opcode"]), int(&op["button"])).map(|b| json!(b))
            }
            "enter" => vs::area_enter(w, &p).map(|_| Value::Null),
            "leave" => vs::area_leave(w, &p, op["logout"].as_bool().unwrap()).map(|_| Value::Null),
            "pulse" => {
                let i = int(&op["index"]) as usize;
                let Some(mut pulse) = w.pulses.get_mut(i).and_then(Option::take) else {
                    return Ok(json!("finished"));
                };
                let done = vs::pulse(w, &mut self.farm, &mut pulse);
                let done = match done {
                    Ok(d) => d,
                    Err(e) => {
                        w.pulses[i] = Some(pulse);
                        return Err(e);
                    }
                };
                if !done {
                    w.pulses[i] = Some(pulse);
                }
                Ok(json!(done))
            }
            "dialogue" => {
                let (who, file, stage) = w.dialogue.clone().ok_or(Error::Null)?;
                let button = op.get("button").map_or(0, int);
                let next = vs::dialogue(w, &who, file, stage, button)?;
                w.dialogue = Some((who, file, next));
                Ok(json!(next))
            }
            "input" => {
                let Some(input) = w.input.take() else {
                    return Ok(json!("none"));
                };
                let value = int(&op["value"]);
                match input {
                    Input::Buy(button) => vs::buy(w, &p, button, value)?,
                    Input::Roots => {
                        let (who, file, stage) = w.dialogue.clone().ok_or(Error::Null)?;
                        let next = vs::roots_input(w, &who, stage, value)?;
                        w.dialogue = Some((who, file, next));
                    }
                }
                Ok(w.dialogue.as_ref().map_or(Value::Null, |d| json!(d.2)))
            }
            "npcTick" => {
                let n = s(op, "npc").to_string();
                if vs::npc_tick(w, &mut self.farm, &n)? {
                    w.emit(json!(["npcTick", n]));
                }
                Ok(Value::Null)
            }
            "dest" => {
                let n = s(op, "npc").to_string();
                match vs::movement_destination(w, &mut self.farm, &n)? {
                    Some(at) => Ok(json!(at)),
                    None => {
                        w.emit(json!(["superMovementDestination", n]));
                        Ok(Value::Null)
                    }
                }
            }
            "teleport" => vs::teleport(w, &s(op, "npc").to_string(), &p).map(|_| Value::Null),
            "populate" => vs::populate_seeds(w, &mut self.farm).map(|_| Value::Null),
            other => panic!("op {other}"),
        }
    }

    fn snapshot(&mut self) -> Value {
        let mut seeds: Vec<String> = self.farm.seeds.iter().map(|l| key(*l)).collect();
        seeds.sort();
        let mut dests = serde_json::Map::new();
        let mut labels: Vec<String> = self.w.state["npcs"]
            .as_object()
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        labels.sort();
        for n in labels {
            if self.w.plain(&n) {
                continue;
            }
            let list: Vec<Value> = self
                .farm
                .destinations
                .iter()
                .find(|(l, _)| *l == n)
                .map(|(_, d)| {
                    d.iter()
                        .map(|d| json!([d.player, d.loc, d.alive]))
                        .collect()
                })
                .unwrap_or_default();
            dests.insert(n, Value::Array(list));
        }
        let live: Vec<usize> = (0..self.w.pulses.len())
            .filter(|i| self.w.pulses[*i].is_some())
            .collect();
        json!({
            "players": self.w.state["players"].clone(),
            "field": self.w.state["field"].clone(),
            "seeds": seeds,
            "destinations": dests,
            "pulses": live,
        })
    }
}

fn throws(e: Error) -> Value {
    match e {
        Error::Null => json!("Null"),
        Error::Cast => json!("java.lang.ClassCastException"),
        Error::Binding(m) => json!(format!("binding: {m}")),
    }
}

pub fn replay(case: &Value) -> Value {
    let state = case["state"].clone();
    let mut farm = Farm::default();
    if let Some(seeds) = state["seeds"].as_array() {
        for s in seeds {
            farm.seeds.insert(loc(s));
        }
    }
    let seed = state["shuffleSeed"].as_i64().unwrap_or(0);
    let mut r = Replay {
        w: World {
            state,
            trace: Vec::new(),
            pulses: Vec::new(),
            draw: 0,
            shuffle: JavaRandom::new(seed),
            input: None,
            dialogue: None,
        },
        farm,
        regs: Vec::new(),
    };
    let _ = Option_::Portal;
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        r.w.trace.clear();
        let mut result = serde_json::Map::new();
        match r.op(op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(e) => {
                result.insert("throws".into(), throws(e));
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut r.w.trace)));
        result.insert("world".into(), r.snapshot());
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
