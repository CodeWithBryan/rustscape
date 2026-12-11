//! Native replay of the Warriors' Guild corpus.
//!
//! The case's declared state answers every query exactly as the oracle's
//! recording world does, and every recorded call is logged in the same
//! form; each operation's trace, result and snapshot must equal the
//! original's.
use rs09_server::world::warriors_guild::{
    self as wg, Arg, Attr, ClaimTokens, Entity, Error, Expr, Guild, Host, Key, Loc, Logout, Pulse,
    Registration, Result, Scenery,
};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

type P = usize;
type N = usize;

#[derive(Clone, Debug, Default)]
struct PlayerState {
    tokens: i32,
    held: BTreeMap<i32, i32>,
    equipment: BTreeMap<i32, i32>,
    energy: f64,
    location: Loc,
    movement_locked: bool,
    active: bool,
    space: bool,
    wields: bool,
    style: (i32, i32),
    attack_anim: i32,
    levels: BTreeMap<i32, i32>,
    attributes: Vec<(String, Attr<N>)>,
    logout: Vec<(String, Logout)>,
    equipment_lock: Option<String>,
}

fn loc_of(v: &Value) -> Loc {
    let a = v.as_array().unwrap();
    [0, 1, 2].map(|i| a[i].as_i64().unwrap() as i32)
}
fn int_map(v: &Value) -> BTreeMap<i32, i32> {
    v.as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.parse().unwrap(), v.as_i64().unwrap() as i32))
        .collect()
}

impl PlayerState {
    fn load(&mut self, s: &Map<String, Value>) {
        if let Some(v) = s.get("tokens") {
            self.tokens = v.as_i64().unwrap() as i32;
        }
        if let Some(v) = s.get("held") {
            self.held = int_map(v);
        }
        if let Some(v) = s.get("equipment") {
            self.equipment = int_map(v);
        }
        if let Some(v) = s.get("levels") {
            self.levels.extend(int_map(v));
        }
        if let Some(v) = s.get("energy") {
            self.energy = v.as_f64().unwrap();
        }
        if let Some(v) = s.get("location") {
            self.location = loc_of(v);
        }
        for (key, field) in [
            ("movementLocked", &mut self.movement_locked),
            ("active", &mut self.active),
            ("space", &mut self.space),
            ("wields", &mut self.wields),
        ] {
            if let Some(v) = s.get(key) {
                *field = v == &Value::Bool(true);
            }
        }
        if let Some(v) = s.get("style") {
            self.style = (v[0].as_i64().unwrap() as i32, v[1].as_i64().unwrap() as i32);
        }
        if let Some(v) = s.get("attackAnim") {
            self.attack_anim = v.as_i64().unwrap() as i32;
        }
    }
}

struct Npc {
    serial: N,
    id: i32,
    loc: Loc,
    active: bool,
    attacking: bool,
}

struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    players: Vec<PlayerState>,
    npcs: Vec<Npc>,
    pending: Vec<Pulse<P, N>>,
    active: Vec<Pulse<P, N>>,
}

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}
fn obj_json(o: &Scenery) -> Value {
    json!([o.id, o.loc[0], o.loc[1], o.loc[2], o.kind, o.rotation])
}
fn entity(e: &Entity<P, N>) -> Value {
    match e {
        Entity::Player(p) => json!(p),
        Entity::Npc(n) => json!(["npc", n]),
    }
}
fn attr_json(a: &Attr<N>) -> Value {
    match a {
        Attr::Int(v) => json!(v),
        Attr::Bool(v) => json!(v),
        Attr::Npc(n) => json!(["npc", n]),
        Attr::Catapult(i) => json!(format!("enum:{i}")),
    }
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn p(&mut self, p: &P) -> &mut PlayerState {
        &mut self.players[*p]
    }
    fn npc(&mut self, n: &N) -> &mut Npc {
        self.npcs.iter_mut().find(|x| x.serial == *n).unwrap()
    }
    fn draw(&mut self) -> Result<i32> {
        let q = self.state["draws"]["random"].as_array_mut().unwrap();
        if q.is_empty() {
            return Err(Error::Binding("no random draw declared".into()));
        }
        Ok(q.remove(0).as_i64().unwrap() as i32)
    }
}

impl Host for World {
    type Player = P;
    type Npc = N;

    fn register(&mut self, what: Registration) -> Result<()> {
        let row = match what {
            Registration::Scenery(id, key) => json!(["scenery", id, key]),
            Registration::Item(id, key) => json!(["item", id, key]),
            Registration::Npc(id, key) => json!(["npc", id, key]),
            Registration::NpcOption(option) => json!(["npcOption", option]),
            Registration::Plugin(name) => json!(["plugin", name]),
            Registration::UseWith(id, ids) => json!(["useWith", id, ids]),
            Registration::Component(id) => json!(["component", id]),
            Registration::Listener(id, option) => json!(["listener", id, option]),
            Registration::Zone(name, corners, plane) => json!(["zone", name, corners, plane]),
        };
        self.emit(row);
        Ok(())
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        let v = self.draw()?;
        self.emit(json!(["random", bound, v]));
        Ok(v)
    }
    fn randomize(&mut self, bound: i32) -> Result<i32> {
        let v = self.draw()?;
        self.emit(json!(["randomize", bound, v]));
        Ok(v)
    }
    fn world_ticks(&mut self) -> Result<i32> {
        Ok(self
            .state
            .get("worldTicks")
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32)
    }
    fn submit(&mut self, pulse: Pulse<P, N>) -> Result<()> {
        let delay = match &pulse {
            Pulse::Dummy | Pulse::Catapult => 10,
            Pulse::Cyclopes | Pulse::Barrel => 5,
            Pulse::CatapultHit(b)
            | Pulse::Animate { base: b, .. }
            | Pulse::ShotPutFace { base: b, .. }
            | Pulse::ShotPutThrow { base: b, .. }
            | Pulse::BarrelPickUp { base: b, .. } => b.delay,
            Pulse::_Npc(_) => 0,
        };
        self.emit(json!(["submit", pulse.name(), delay]));
        self.pending.push(pulse);
        Ok(())
    }
    fn player_active(&mut self, p: &P) -> Result<bool> {
        Ok(self.p(p).active)
    }
    fn location(&mut self, p: &P) -> Result<Loc> {
        Ok(self.p(p).location)
    }
    fn static_level(&mut self, p: &P, skill: i32) -> Result<i32> {
        Ok(*self.p(p).levels.get(&skill).unwrap_or(&1))
    }
    fn add_experience(&mut self, p: &P, skill: i32, xp: f64, flag: Option<bool>) -> Result<()> {
        self.emit(json!(["addExperience", p, skill, bits(xp), flag]));
        Ok(())
    }
    fn tokens(&mut self, p: &P) -> Result<i32> {
        Ok(self.p(p).tokens)
    }
    fn set_tokens(&mut self, p: &P, tokens: i32) -> Result<()> {
        self.emit(json!(["setTokens", p, tokens]));
        self.p(p).tokens = tokens;
        Ok(())
    }
    fn update_tokens(&mut self, p: &P, amount: i32) -> Result<()> {
        self.emit(json!(["updateTokens", p, amount]));
        let s = self.p(p);
        s.tokens = s.tokens.wrapping_add(amount);
        Ok(())
    }
    fn attribute(&mut self, p: &P, key: &str) -> Result<Option<Attr<N>>> {
        Ok(self
            .p(p)
            .attributes
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone()))
    }
    fn set_attribute(&mut self, p: &P, key: &str, value: Attr<N>) -> Result<()> {
        let attrs = &mut self.p(p).attributes;
        match attrs.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = value,
            None => attrs.push((key.to_owned(), value)),
        }
        Ok(())
    }
    fn remove_attribute(&mut self, p: &P, key: &str) -> Result<()> {
        self.p(p).attributes.retain(|(k, _)| k != key);
        Ok(())
    }
    fn run_energy(&mut self, p: &P) -> Result<f64> {
        Ok(self.p(p).energy)
    }
    fn update_run_energy(&mut self, p: &P, amount: f64) -> Result<()> {
        self.emit(json!(["updateRunEnergy", p, bits(amount)]));
        let s = self.p(p);
        s.energy -= amount;
        s.energy = s.energy.clamp(0.0, 100.0);
        Ok(())
    }
    fn movement_locked(&mut self, p: &P) -> Result<bool> {
        Ok(self.p(p).movement_locked)
    }
    fn lock(&mut self, p: &P, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", p, ticks]));
        Ok(())
    }
    fn lock_all(&mut self, p: &P) -> Result<()> {
        self.emit(json!(["lockAll", p]));
        Ok(())
    }
    fn unlock(&mut self, p: &P) -> Result<()> {
        self.emit(json!(["unlock", p]));
        Ok(())
    }
    fn equipment_lock(&mut self, p: &P, message: &str) -> Result<()> {
        self.emit(json!(["equipmentLock", p, message]));
        self.p(p).equipment_lock = Some(message.to_owned());
        Ok(())
    }
    fn unlock_equipment_lock(&mut self, p: &P) -> Result<()> {
        if self.p(p).equipment_lock.is_some() {
            self.emit(json!(["unlockEquipmentLock", p]));
        }
        Ok(())
    }
    fn inventory_contains(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        Ok(*self.p(p).held.get(&id).unwrap_or(&0) >= amount)
    }
    fn has_space_for(&mut self, p: &P, _: i32, _: i32) -> Result<bool> {
        Ok(self.p(p).space)
    }
    fn inventory_add(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        *self.p(p).held.entry(id).or_insert(0) += amount;
        self.emit(json!(["add", p, id, amount]));
        Ok(true)
    }
    fn inventory_add_or_drop(&mut self, p: &P, id: i32, amount: i32) -> Result<()> {
        *self.p(p).held.entry(id).or_insert(0) += amount;
        self.emit(json!(["addOrDrop", p, id, amount]));
        Ok(())
    }
    fn inventory_remove(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let held = self.p(p);
        let have = *held.held.get(&id).unwrap_or(&0);
        let removed = have >= amount;
        if removed {
            if have == amount {
                held.held.remove(&id);
            } else {
                held.held.insert(id, have - amount);
            }
        }
        self.emit(json!(["remove", p, id, amount, removed]));
        Ok(removed)
    }
    fn equipped(&mut self, p: &P, slot: i32) -> Result<Option<i32>> {
        Ok(self.p(p).equipment.get(&slot).copied())
    }
    fn equipment_replace(&mut self, p: &P, slot: i32, id: Option<i32>) -> Result<()> {
        self.emit(json!(["equip", p, slot, id]));
        match id {
            Some(id) => self.p(p).equipment.insert(slot, id),
            None => self.p(p).equipment.remove(&slot),
        };
        Ok(())
    }
    fn wield(&mut self, p: &P, id: i32, option: &str) -> Result<()> {
        self.emit(json!(["wield", p, id, option]));
        if self.p(p).wields {
            self.p(p).equipment.insert(5, id);
        }
        Ok(())
    }
    fn attack_style(&mut self, p: &P) -> Result<(i32, i32)> {
        Ok(self.p(p).style)
    }
    fn attack_animation(&mut self, p: &P) -> Result<i32> {
        Ok(self.p(p).attack_anim)
    }
    fn manual_hit(&mut self, p: &P, amount: i32, delay: Option<i32>) -> Result<()> {
        self.emit(json!(["manualHit", p, amount, delay]));
        Ok(())
    }
    fn animate(&mut self, p: &P, id: i32) -> Result<()> {
        self.emit(json!(["animate", p, id]));
        Ok(())
    }
    fn visualize(&mut self, p: &P, anim: i32, gfx: i32, height: i32) -> Result<()> {
        self.emit(json!(["visualize", p, anim, gfx, height]));
        Ok(())
    }
    fn face_location(&mut self, p: &P, at: Loc) -> Result<()> {
        self.emit(json!(["faceLocation", p, at]));
        Ok(())
    }
    fn send_chat(&mut self, p: &P, text: &str) -> Result<()> {
        self.emit(json!(["sendChat", p, text]));
        Ok(())
    }
    fn set_animations(&mut self, p: &P, id: Option<i32>) -> Result<()> {
        self.emit(json!(["setAnimations", p, id]));
        Ok(())
    }
    fn set_stand_animation(&mut self, p: &P, id: i32) -> Result<()> {
        self.emit(json!(["standAnimation", p, id]));
        Ok(())
    }
    fn appearance_sync(&mut self, p: &P) -> Result<()> {
        self.emit(json!(["appearanceSync", p]));
        Ok(())
    }
    fn force_movement(&mut self, p: &P, to: Loc, direction: &str) -> Result<()> {
        self.emit(json!(["forceMovement", p, to, direction]));
        Ok(())
    }
    fn walk_to(&mut self, e: &Entity<P, N>, from: Loc, to: Loc) -> Result<()> {
        self.emit(json!(["walk", entity(e), from, to]));
        Ok(())
    }
    fn walking_reset(&mut self, p: &P) -> Result<()> {
        self.emit(json!(["walkingReset", p]));
        Ok(())
    }
    fn add_path(&mut self, p: &P, x: i32, y: i32) -> Result<()> {
        self.emit(json!(["addPath", p, x, y]));
        Ok(())
    }
    fn set_run_disabled(&mut self, p: &P, disabled: bool) -> Result<()> {
        self.emit(json!(["runDisabled", p, disabled]));
        Ok(())
    }
    fn clear_pulses(&mut self, p: &P) -> Result<()> {
        self.emit(json!(["clearPulses", p]));
        Ok(())
    }
    fn set_location(&mut self, p: &P, at: Loc) -> Result<()> {
        self.emit(json!(["setLocation", p, at]));
        self.p(p).location = at;
        Ok(())
    }
    fn autowalk_door(&mut self, p: &P, door: &Scenery) -> Result<()> {
        self.emit(json!(["autowalkDoor", p, obj_json(door)]));
        Ok(())
    }
    fn message(&mut self, p: &P, text: &str) -> Result<()> {
        self.emit(json!(["message", p, text]));
        Ok(())
    }
    fn send_messages(&mut self, p: &P, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendMessages", p, lines]));
        Ok(())
    }
    fn send_dialogue(&mut self, p: &P, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogue", p, lines]));
        Ok(())
    }
    fn send_dialogues(
        &mut self,
        p: &P,
        npc: i32,
        expr: Option<Expr>,
        lines: &[&str],
    ) -> Result<()> {
        self.emit(json!([
            "sendDialogues",
            p,
            npc,
            expr.map(Expr::name),
            lines
        ]));
        Ok(())
    }
    fn send_plain_message(&mut self, p: &P, hide: bool, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendPlainMessage", p, hide, lines]));
        Ok(())
    }
    fn send_item_message(&mut self, p: &P, id: i32, amount: i32, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendItemMessage", p, id, amount, lines]));
        Ok(())
    }
    fn send_options(&mut self, p: &P, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["sendOptions", p, title, options]));
        Ok(())
    }
    fn open_dialogue(&mut self, p: &P, key: Key, args: &[Arg<N>]) -> Result<()> {
        let key = match key {
            Key::Id(id) => json!(id),
            Key::Name(name) => json!(name),
        };
        let args: Vec<Value> = args
            .iter()
            .map(|a| match a {
                Arg::Npc(n) => json!(["npc", n]),
                Arg::Int(v) => json!(v),
                Arg::Bool(v) => json!(v),
            })
            .collect();
        self.emit(json!(["openDialogue", p, key, args]));
        Ok(())
    }
    fn player_line(&mut self, p: &P, lines: &[&str]) -> Result<()> {
        self.emit(json!(["player", p, lines]));
        Ok(())
    }
    fn npc_line(&mut self, p: &P, npc: i32, lines: &[&str]) -> Result<()> {
        self.emit(json!(["npcLine", p, npc, lines]));
        Ok(())
    }
    fn end_dialogue(&mut self, p: &P) -> Result<()> {
        self.emit(json!(["end", p]));
        Ok(())
    }
    fn close_chatbox(&mut self, p: &P) -> Result<()> {
        self.emit(json!(["closeChatbox", p]));
        Ok(())
    }
    fn open_interface(&mut self, p: &P, id: i32) -> Result<()> {
        self.emit(json!(["openInterface", p, id]));
        Ok(())
    }
    fn remove_tabs(&mut self, p: &P, tabs: &[i32]) -> Result<()> {
        self.emit(json!(["removeTabs", p, tabs]));
        Ok(())
    }
    fn open_tab(&mut self, p: &P, slot: i32, id: i32) -> Result<()> {
        self.emit(json!(["openTab", p, slot, id]));
        Ok(())
    }
    fn set_viewed_tab(&mut self, p: &P, slot: i32) -> Result<()> {
        self.emit(json!(["setViewedTab", p, slot]));
        Ok(())
    }
    fn restore_tabs(&mut self, p: &P) -> Result<()> {
        self.emit(json!(["restoreTabs", p]));
        Ok(())
    }
    fn set_varp(&mut self, p: &P, varp: i32, value: i32) -> Result<()> {
        self.emit(json!(["setVarp", p, varp, value]));
        Ok(())
    }
    fn play_audio(&mut self, p: &P, id: i32) -> Result<()> {
        self.emit(json!(["playAudio", p, id]));
        Ok(())
    }
    fn set_child_index(&mut self, p: &P, object: &Scenery, index: i32) -> Result<()> {
        self.emit(json!(["childIndex", p, obj_json(object), index]));
        Ok(())
    }
    fn put_logout(&mut self, p: &P, listener: Logout) -> Result<()> {
        self.emit(json!(["putLogout", p, listener.key()]));
        let l = &mut self.p(p).logout;
        match l.iter_mut().find(|(k, _)| k == listener.key()) {
            Some(slot) => slot.1 = listener,
            None => l.push((listener.key().to_owned(), listener)),
        }
        Ok(())
    }
    fn remove_logout(&mut self, p: &P, key: &str) -> Result<()> {
        self.emit(json!(["removeLogout", p, key]));
        self.p(p).logout.retain(|(k, _)| k != key);
        Ok(())
    }
    fn hint_icon(&mut self, p: &P, npc: &N) -> Result<()> {
        self.emit(json!(["hintIcon", p, ["npc", npc]]));
        Ok(())
    }
    fn clear_hint_icons(&mut self, p: &P) -> Result<()> {
        self.emit(json!(["clearHints", p]));
        Ok(())
    }
    fn object_at(&mut self, at: Loc) -> Result<Option<Scenery>> {
        let Some(objects) = self.state.get("objects").and_then(Value::as_array) else {
            return Ok(None);
        };
        for o in objects {
            let a: Vec<i32> = o
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_i64().unwrap() as i32)
                .collect();
            if [a[1], a[2], a[3]] == at {
                return Ok(Some(Scenery::new(a[0], at, a[4], a[5])));
            }
        }
        Ok(None)
    }
    fn replace(&mut self, old: &Scenery, new: &Scenery, ticks: i32) -> Result<()> {
        self.emit(json!(["replace", obj_json(old), obj_json(new), ticks]));
        Ok(())
    }
    fn animate_object(&mut self, object: &Scenery, anim: i32) -> Result<()> {
        self.emit(json!(["animateObject", obj_json(object), anim]));
        Ok(())
    }
    fn ground_item(
        &mut self,
        id: i32,
        amount: i32,
        at: Loc,
        owner: &P,
        decay: Option<i32>,
    ) -> Result<()> {
        self.emit(json!(["ground", id, amount, at, owner, decay]));
        Ok(())
    }
    fn projectile(&mut self, from: Loc, to: Loc, id: i32, rest: [i32; 6]) -> Result<()> {
        self.emit(json!(["projectile", from, to, id, rest]));
        Ok(())
    }
    fn npc_new(&mut self, id: i32, at: Loc) -> Result<N> {
        let serial = self.npcs.len();
        self.emit(json!(["newNpc", serial, id, at]));
        self.npcs.push(Npc {
            serial,
            id,
            loc: at,
            active: true,
            attacking: false,
        });
        Ok(serial)
    }
    fn npc_init(&mut self, n: &N) -> Result<()> {
        self.emit(json!(["npcInit", n]));
        self.npc(n).active = true;
        Ok(())
    }
    fn npc_clear(&mut self, n: &N) -> Result<()> {
        self.emit(json!(["npcClear", n]));
        self.npc(n).active = false;
        Ok(())
    }
    fn npc_active(&mut self, n: &N) -> Result<bool> {
        Ok(self.npc(n).active)
    }
    fn npc_location(&mut self, n: &N) -> Result<Loc> {
        Ok(self.npc(n).loc)
    }
    fn npc_id(&mut self, n: &N) -> Result<i32> {
        Ok(self.npc(n).id)
    }
    fn npc_animate(&mut self, n: &N, id: i32) -> Result<()> {
        self.emit(json!(["npcAnimate", n, id]));
        Ok(())
    }
    fn npc_chat(&mut self, n: &N, text: &str) -> Result<()> {
        self.emit(json!(["npcChat", n, text]));
        Ok(())
    }
    fn npc_attack(&mut self, n: &N, target: &P) -> Result<()> {
        self.emit(json!(["npcAttack", n, target]));
        self.npc(n).attacking = true;
        Ok(())
    }
    fn npc_attacking(&mut self, n: &N) -> Result<bool> {
        Ok(self.npc(n).attacking)
    }
    fn npc_stop_combat(&mut self, n: &N) -> Result<()> {
        self.emit(json!(["npcStopCombat", n]));
        self.npc(n).attacking = false;
        Ok(())
    }
    fn npc_lifepoints(&mut self, _: &N) -> Result<(i32, i32)> {
        Ok(match self.state.get("npcLife") {
            Some(v) => (v[0].as_i64().unwrap() as i32, v[1].as_i64().unwrap() as i32),
            None => (10, 10),
        })
    }
    fn npc_on_impact_base(&mut self, n: &N, e: &Entity<P, N>) -> Result<()> {
        self.emit(json!(["npcOnImpact", n, entity(e)]));
        Ok(())
    }
    fn npc_attackable_base(&mut self, n: &N, e: &Entity<P, N>) -> Result<bool> {
        let out = self
            .state
            .get("attackable")
            .is_none_or(|v| v == &Value::Bool(true));
        self.emit(json!(["npcAttackable", n, entity(e), out]));
        Ok(out)
    }
}

enum Dialogue {
    Claim(ClaimTokens),
    Shot(bool),
    Kamfreena { index: i32, stage: i32 },
}

fn int(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}
fn scenery(op: &Value) -> Scenery {
    Scenery::new(
        int(op, "id"),
        loc_of(&op["at"]),
        op.get("type").and_then(Value::as_i64).unwrap_or(10) as i32,
        op.get("rotation").and_then(Value::as_i64).unwrap_or(0) as i32,
    )
}

struct Replay {
    w: World,
    g: Guild<P, N>,
    inits: Vec<String>,
    dialogue: Option<Dialogue>,
    /// The player the dialogue was opened for.
    speaker: usize,
}

impl Replay {
    fn armour(&self) -> N {
        self.g.armours.last().unwrap().npc
    }

    fn step(&mut self, op: &Value) -> Result<Option<Value>> {
        let who = op.get("who").and_then(Value::as_u64).unwrap_or(0) as usize;
        let (w, g) = (&mut self.w, &mut self.g);
        let out = |b: bool| Ok(Some(json!(b)));
        match op["op"].as_str().unwrap() {
            "init" => {
                for name in op["classes"].as_array().unwrap() {
                    let name = name.as_str().unwrap();
                    self.inits.push(name.to_owned());
                    match name {
                        "guild" => wg::init_guild(w)?,
                        "listeners" => wg::init_listeners(w)?,
                        "dust" => wg::init_dust(w)?,
                        "dummy" => g.init_dummy(w)?,
                        "shot" => Guild::init_shot_put(w)?,
                        "animation" => Guild::init_animation(w)?,
                        "cyclopes" => g.init_cyclopes(w)?,
                        "barrel" => g.init_barrel(w)?,
                        "catapult" => g.init_catapult(w)?,
                        other => panic!("{other}"),
                    }
                }
            }
            "tick" => {
                for _ in 0..op.get("n").and_then(Value::as_i64).unwrap_or(1) {
                    let pending = std::mem::take(&mut w.pending);
                    w.active.extend(pending);
                    let list = std::mem::take(&mut w.active);
                    let mut keep = Vec::new();
                    for mut pulse in list {
                        if !g.update(&mut pulse, w)? {
                            keep.push(pulse);
                        }
                    }
                    w.active = keep;
                }
            }
            "set" => {
                for (k, v) in op["set"].as_object().unwrap() {
                    w.state.insert(k.clone(), v.clone());
                }
                if let Some(fields) = op.get("player").and_then(Value::as_object) {
                    w.players[who].load(fields);
                }
            }
            "claimOpen" => {
                self.speaker = who;
                self.dialogue = Some(Dialogue::Claim(ClaimTokens::open(w, &who, int(op, "npc"))?));
                return out(true);
            }
            "handle" => {
                let button = int(op, "button");
                let who = self.speaker;
                return match self.dialogue.as_mut().unwrap() {
                    Dialogue::Claim(d) => out(d.handle(w, &who)?),
                    Dialogue::Shot(low) => out(Guild::shot_handle(w, &who, *low, button)?),
                    Dialogue::Kamfreena { index, stage } => {
                        *stage = Guild::kamfreena_handle(w, &who, *index, *stage)?;
                        out(true)
                    }
                };
            }
            "shotOpen" => {
                self.speaker = who;
                self.dialogue = Some(Dialogue::Shot(op["low"].as_bool().unwrap()));
                return out(Guild::shot_open(w, &who)?);
            }
            "kamOpen" => {
                self.speaker = who;
                let index = int(op, "index");
                self.dialogue = Some(Dialogue::Kamfreena { index, stage: 0 });
                return out(Guild::kamfreena_open(w, &who, index)?);
            }
            "npcOption" => {
                let npc = w.npc_new(int(op, "npc"), [2860, 3540, 0])?;
                return out(wg::npc_option(
                    w,
                    &who,
                    &npc,
                    op["option"].as_str().unwrap(),
                )?);
            }
            "equip" => return out(wg::shield_equip(w, &who)?),
            "unequip" => return out(wg::shield_unequip(w, &who)?),
            "dust" => {
                let amount = op.get("amount").and_then(Value::as_i64).unwrap_or(1) as i32;
                return out(wg::dust_hands(w, &who, amount)?);
            }
            "scenery" => {
                let object = scenery(op);
                let option = op["option"].as_str().unwrap();
                return out(match (object.id, option) {
                    (15656, "view") => g.dummy_handle(w, &who, &object)?,
                    (_, "hit") => g.dummy_handle(w, &who, &object)?,
                    (_, "throw") => Guild::shot_throw(w, &who, object.id)?,
                    (_, "open") => g.cyclopes_door(w, &who, &object)?,
                    (_, "pick-up") => Guild::barrel_pick_up(w, &who, &object)?,
                    (15657, "view") => Guild::catapult_view(w, &who)?,
                    other => panic!("{other:?}"),
                });
            }
            "item" => {
                return out(match op["option"].as_str().unwrap() {
                    "take" => Guild::shot_take(w, &who)?,
                    "wield" => Guild::catapult_wield(w, &who, "wield")?,
                    other => panic!("{other}"),
                });
            }
            "destination" => {
                return Ok(Some(json!(Guild::<P, N>::shot_put_destination(&scenery(
                    op
                )))));
            }
            "use" => {
                let object = scenery(op);
                return out(g.animator_use(w, &who, int(op, "item"), &object)?);
            }
            "component" => return out(Guild::catapult_button(w, &who, int(op, "button"))?),
            "armourTick" => {
                let n = self.armour();
                self.g.armour_tick(&mut self.w, &n)?;
            }
            "armourImpact" => {
                let n = self.armour();
                let by = Entity::Player(int(op, "by") as usize);
                self.g.armour_impact(&mut self.w, &n, &by)?;
            }
            "armourAttackable" => {
                let n = self.armour();
                let by = Entity::Player(int(op, "by") as usize);
                return out(self.g.armour_attackable(&mut self.w, &n, &by)?);
            }
            "armourDeath" => {
                let n = self.armour();
                let killer = op
                    .get("killer")
                    .and_then(Value::as_u64)
                    .map(|k| Entity::Player(k as usize));
                self.g.armour_death(&mut self.w, &n, killer.as_ref())?;
            }
            "zone" => {
                let zone = op["zone"].as_str().unwrap();
                let logout = op.get("logout") == Some(&Value::Bool(true));
                return match (zone, op["event"].as_str().unwrap()) {
                    ("animation", "leave") => out(g.animation_leave(w, &who)?),
                    ("cyclopes", "leave") => out(g.cyclopes_leave(w, &who, logout)?),
                    ("cyclopes", "death") => {
                        let npc = w.npc_new(int(op, "npc"), loc_of(&op["at"]))?;
                        out(g.cyclopes_death(w, &npc, &who)?)
                    }
                    ("barrel", "leave") => out(g.barrel_leave(w, &who)?),
                    ("catapult", "enter") => out(g.catapult_enter(w, &who)?),
                    ("catapult", "leave") => out(g.catapult_leave(w, &who)?),
                    ("catapult", "moved") => {
                        Guild::catapult_moved(w, &who, loc_of(&op["last"]))?;
                        Ok(None)
                    }
                    other => panic!("{other:?}"),
                };
            }
            "logout" => {
                let listeners: Vec<Logout> =
                    w.players[who].logout.iter().map(|(_, l)| *l).collect();
                for l in listeners {
                    match l {
                        Logout::Animation(set) => Guild::armour_logout(w, &who, set)?,
                        Logout::Cyclopes => Guild::cyclopes_logout(w, &who)?,
                    }
                }
            }
            other => panic!("{other}"),
        }
        Ok(None)
    }

    fn snapshot(&self) -> Value {
        let mut out = Map::new();
        let players: Vec<Value> = self
            .w
            .players
            .iter()
            .map(|p| {
                let mut logout: Vec<&str> = p.logout.iter().map(|(k, _)| k.as_str()).collect();
                logout.sort();
                json!({
                    "tokens": p.tokens,
                    "held": p.held.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<Map<_, _>>(),
                    "equipment": p.equipment.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<Map<_, _>>(),
                    "energy": bits(p.energy),
                    "location": p.location,
                    "attributes": p.attributes.iter().map(|(k, v)| (k.clone(), attr_json(v))).collect::<Map<_, _>>(),
                    "logout": logout,
                    "equipmentLock": p.equipment_lock,
                })
            })
            .collect();
        out.insert("players".into(), json!(players));
        let pulses: Vec<Value> = self
            .w
            .active
            .iter()
            .chain(&self.w.pending)
            .map(|pulse| {
                let b = self.g.base(pulse).unwrap();
                json!([pulse.name(), b.running, b.delay, b.ticks_passed])
            })
            .collect();
        out.insert("pulses".into(), json!(pulses));
        let has = |n: &str| self.inits.iter().any(|i| i == n);
        if has("dummy") {
            out.insert("dummy".into(), json!(self.g.dummy));
            out.insert("timeStamp".into(), json!(self.g.time_stamp));
        }
        for (key, list, base) in [
            ("cyclopes", &self.g.cyclopes, &self.g.cyclopes_pulse),
            ("barrel", &self.g.barrel, &self.g.barrel_pulse),
            ("catapult", &self.g.catapult, &self.g.catapult_pulse),
        ] {
            if !has(key) {
                continue;
            }
            out.insert(key.into(), json!(list));
            out.insert(format!("{key}Running"), json!(base.running));
            if key == "catapult" {
                out.insert("attack".into(), json!(self.g.attack));
            }
        }
        let armours: Vec<Value> = self
            .g
            .armours
            .iter()
            .map(|a| {
                let npc = self.w.npcs.iter().find(|n| n.serial == a.npc).unwrap();
                json!([a.npc, a.running, npc.attacking, npc.active])
            })
            .collect();
        out.insert("armours".into(), json!(armours));
        if let Some(d) = &self.dialogue {
            let stage = match d {
                Dialogue::Claim(c) => c.stage,
                Dialogue::Shot(_) => 0,
                Dialogue::Kamfreena { stage, .. } => *stage,
            };
            out.insert("stage".into(), json!(stage));
        }
        Value::Object(out)
    }
}

/// Replays one case: each operation's result, trace and snapshot.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let players = state["players"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            let mut p = PlayerState::default();
            p.load(s.as_object().unwrap());
            p
        })
        .collect();
    let mut r = Replay {
        w: World {
            state,
            trace: Vec::new(),
            players,
            npcs: Vec::new(),
            pending: Vec::new(),
            active: Vec::new(),
        },
        g: Guild::default(),
        inits: Vec::new(),
        dialogue: None,
        speaker: 0,
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        r.w.trace.clear();
        let mut result = Map::new();
        match r.step(op) {
            Ok(Some(v)) => {
                result.insert("result".into(), v);
            }
            Ok(None) => {}
            Err(Error::Null) => {
                result.insert("throws".into(), json!("Null"));
            }
            Err(e) => panic!("case {} operation {op}: {e:?}", case["id"]),
        }
        result.insert("trace".into(), json!(r.w.trace));
        result.insert("snapshot".into(), r.snapshot());
        results.push(Value::Object(result));
    }
    json!(results)
}
