//! The native side of the Pest Control corpus: replays one case's
//! operations over `world::pest_control` with a recording host whose world
//! is the oracle's (oracle/pest-control/adapters/oracle/W.java): the same
//! declared state, the same changes recorded under the same names, the same
//! snapshot after each operation.
use rs09_server::world::pest_control::{
    self as pc, Boat, Class, Destination, Error, Face, Hitsplat, Host, Loc, Pulse, Result, Source,
    Style, World, npcs, objects,
};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};

/// A scenery value (equal by id, location, rotation and type).
#[derive(Clone, Debug, PartialEq)]
pub struct Obj {
    id: i32,
    at: Loc,
    kind: i32,
    rot: i32,
}

struct PlayerState {
    name: String,
    at: Loc,
    combat: i32,
    admin: bool,
    connected: bool,
    active: bool,
    artificial: bool,
    familiar: bool,
    poisoned: bool,
    points: i32,
    overlay: i32,
    adds: Vec<bool>,
    added: usize,
    inventory: HashMap<i32, i32>,
    attrs: HashMap<String, i32>,
    session: Option<usize>,
}

struct NpcState {
    id: i32,
    original: i32,
    at: Loc,
    active: bool,
    lp: i32,
    max: i32,
    combat: i32,
    in_combat: bool,
    attacking: bool,
    victim: Option<String>,
    running: bool,
    dead: bool,
    session: Option<usize>,
}

struct Rec {
    state: Map<String, Value>,
    world: World<String, usize, Obj, usize>,
    players: Vec<PlayerState>,
    npcs: Vec<NpcState>,
    regions: Vec<(Loc, bool)>,
    objects: Vec<Obj>,
    pulses: Vec<Pulse<String, usize, Obj>>,
    blocked: HashSet<Loc>,
    defined: HashSet<String>,
    registered: HashSet<i32>,
    ticks: i32,
    draws: [usize; 4],
    bots: [bool; 2],
    trace: Vec<Value>,
    /// The hits `super.onImpact` leaves in the state (the op's `superHits`).
    super_hits: Option<(i32, i32)>,
}

const BOATS: [&str; 3] = [
    "pest control novice",
    "pest control intermediate",
    "pest control veteran",
];

fn num(v: Option<&Value>, fail: i32) -> i32 {
    v.and_then(Value::as_i64).map_or(fail, |n| n as i32)
}

fn loc_of(v: &Value) -> Loc {
    let a = v.as_array().unwrap();
    [
        num(a.first(), 0),
        num(a.get(1), 0),
        if a.len() > 2 { num(a.get(2), 0) } else { 0 },
    ]
}

fn scenery(v: &Value, bx: i32, by: i32) -> Obj {
    let a = v.as_array().unwrap();
    Obj {
        id: num(a.first(), 0),
        at: [bx + num(a.get(1), 0), by + num(a.get(2), 0), 0],
        kind: num(a.get(3), 10),
        rot: num(a.get(4), 0),
    }
}

fn within(a: Loc, b: Loc, dist: i32) -> bool {
    pc::within_distance(a, b, dist)
}

fn in_square(l: Loc, rx: i32, ry: i32) -> bool {
    l[0] >> 6 == rx && l[1] >> 6 == ry
}

fn class_name(c: Class) -> &'static str {
    match c {
        Class::Portal => "PCPortalNPC",
        Class::Squire => "PCSquireNPC",
        Class::Brawler => "PCBrawlerNPC",
        Class::Defiler => "PCDefilerNPC",
        Class::Ravager => "PCRavagerNPC",
        Class::Shifter => "PCShifterNPC",
        Class::Spinner => "PCSpinnerNPC",
        Class::Splatter => "PCSplatterNPC",
        Class::Torcher => "PCTorcherNPC",
    }
}

fn error_name(e: &Error) -> &'static str {
    match e {
        Error::Null => "NullPointerException",
        Error::Index => "ArrayIndexOutOfBoundsException",
        Error::Cast => "ClassCastException",
        Error::Arithmetic => "ArithmeticException",
        Error::Argument => "IllegalArgumentException",
        Error::Binding(b) => panic!("binding error {b}"),
    }
}

impl Rec {
    fn new(state: Map<String, Value>) -> Self {
        let mut r = Rec {
            ticks: num(state.get("ticks"), 0),
            bots: [
                state.get("noviceBots") == Some(&Value::Bool(true)),
                state.get("intermediateBots") == Some(&Value::Bool(true)),
            ],
            state,
            world: World::default(),
            players: Vec::new(),
            npcs: Vec::new(),
            regions: Vec::new(),
            objects: Vec::new(),
            pulses: Vec::new(),
            blocked: HashSet::new(),
            defined: HashSet::new(),
            registered: HashSet::new(),
            draws: [0; 4],
            trace: Vec::new(),
            super_hits: None,
        };
        if let Some(b) = r.state.get("blocked").and_then(Value::as_array) {
            r.blocked = b.iter().map(loc_of).collect();
        }
        if let Some(w) = r.state.get("world").and_then(Value::as_array) {
            r.objects = w.iter().map(|o| scenery(o, 0, 0)).collect();
        }
        let players: Vec<Value> = r
            .state
            .get("players")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for o in players {
            let b = |k: &str| o.get(k) == Some(&Value::Bool(true));
            let nb = |k: &str| o.get(k) != Some(&Value::Bool(false));
            r.players.push(PlayerState {
                name: o["name"].as_str().unwrap().to_string(),
                at: o.get("loc").map_or([2657, 2646, 0], loc_of),
                combat: num(o.get("combat"), 100),
                admin: b("admin"),
                connected: nb("connected"),
                active: nb("active"),
                artificial: b("artificial"),
                familiar: b("familiar"),
                poisoned: b("poisoned"),
                points: num(o.get("points"), 0),
                overlay: -1,
                adds: o
                    .get("adds")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().map(|v| v == &Value::Bool(true)).collect())
                    .unwrap_or_default(),
                added: 0,
                inventory: o
                    .get("inventory")
                    .and_then(Value::as_object)
                    .map(|m| {
                        m.iter()
                            .map(|(k, v)| (k.parse().unwrap(), v.as_i64().unwrap() as i32))
                            .collect()
                    })
                    .unwrap_or_default(),
                attrs: o
                    .get("attrs")
                    .and_then(Value::as_object)
                    .map(|m| {
                        m.iter()
                            .map(|(k, v)| (k.clone(), v.as_i64().unwrap() as i32))
                            .collect()
                    })
                    .unwrap_or_default(),
                session: None,
            });
        }
        r
    }

    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn int_of(&self, map: &str, key: i32, fail: i32) -> i32 {
        num(
            self.state.get(map).and_then(|m| m.get(key.to_string())),
            fail,
        )
    }
    fn draw(&mut self, key: &str, slot: usize) -> Option<Value> {
        let i = self.draws[slot];
        self.draws[slot] += 1;
        self.state
            .get(key)
            .and_then(Value::as_array)
            .and_then(|a| a.get(i).cloned())
    }
    fn p(&mut self, p: &str) -> &mut PlayerState {
        self.players.iter_mut().find(|x| x.name == p).unwrap()
    }
    fn n(&mut self, n: usize) -> &mut NpcState {
        &mut self.npcs[n]
    }
    fn obj(o: &Obj) -> Value {
        json!([o.id, o.at[0], o.at[1], o.at[2], o.kind, o.rot])
    }
    fn nh(n: usize) -> Value {
        json!(format!("n{n}"))
    }
    fn region_square(&self, r: usize) -> (i32, i32) {
        let b = self.regions[r].0;
        (b[0] >> 6, b[1] >> 6)
    }
    fn class(&mut self, n: usize) -> Option<Class> {
        npcs::class_of(self, &n)
    }
    fn entity_loc(&self, h: &str) -> Option<Loc> {
        if let Some(p) = self.players.iter().find(|x| x.name == h) {
            return Some(p.at);
        }
        h.strip_prefix('n')
            .and_then(|i| i.parse::<usize>().ok())
            .and_then(|i| self.npcs.get(i))
            .map(|n| n.at)
    }

    fn super_init(&mut self, n: usize) -> Result<()> {
        self.emit(json!(["superInit", Self::nh(n)]));
        self.n(n).active = true;
        Ok(())
    }
}

fn face(f: Face) -> Value {
    match f {
        Face::Furious => json!("FURIOUS"),
        Face::HalfGuilty => json!("HALF_GUILTY"),
        Face::Default => Value::Null,
    }
}

fn hitsplat(k: Hitsplat) -> Value {
    match k {
        Hitsplat::Normal => json!("NORMAL"),
        Hitsplat::Poison => json!("POISON"),
        Hitsplat::Default => Value::Null,
    }
}

fn pulse_class(p: &Pulse<String, usize, Obj>) -> &'static str {
    match p {
        Pulse::Activity(_) => "PestControlActivityPlugin$1",
        Pulse::Restore(_) => "PestControlActivityPlugin$2",
        Pulse::RavagerBlow(..) => "PCRavagerNPC$1",
        Pulse::ShifterArrive(..) => "PCShifterNPC$2",
        Pulse::SplatterExplode(_) => "PCSplatterNPC$1",
        Pulse::SpinnerClear(_) => "PCSpinnerNPC$2",
    }
}

impl Host for Rec {
    type P = String;
    type N = usize;
    type O = Obj;
    type R = usize;

    fn world(&mut self) -> &mut World<String, usize, Obj, usize> {
        &mut self.world
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.ticks)
    }
    fn submit(&mut self, pulse: Pulse<String, usize, Obj>, _delay: i32) -> Result<()> {
        self.emit(json!(["submit", pulse_class(&pulse)]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        if bound <= 0 {
            return Err(Error::Argument);
        }
        let v = num(self.draw("ints", 0).as_ref(), 0).rem_euclid(bound);
        self.emit(json!(["nextInt", bound, v]));
        Ok(v)
    }
    fn next_boolean(&mut self) -> Result<bool> {
        let v = self.draw("bools", 1) == Some(Value::Bool(true));
        self.emit(json!(["nextBoolean", v]));
        Ok(v)
    }
    fn random_between(&mut self, a: i32, b: i32) -> Result<i32> {
        let v = num(self.draw("rolls", 2).as_ref(), a);
        self.emit(json!(["random", a, b, v]));
        Ok(v)
    }
    fn randomize(&mut self, value: i32) -> Result<i32> {
        let v = num(self.draw("randomizes", 3).as_ref(), 0);
        self.emit(json!(["randomize", value, v]));
        Ok(v)
    }
    fn register_activity(&mut self, boat: Boat) -> Result<()> {
        self.emit(json!(["registerActivity", boat.activity_name()]));
        pc::register(self, boat)?;
        self.registered.insert(boat.ordinal());
        pc::configure(self, boat)
    }
    fn define_plugin(&mut self, class: &str) -> Result<()> {
        self.emit(json!(["definePlugin", class]));
        self.defined.insert(class.to_string());
        match class {
            "PCObjectHandler" => {
                for (id, option) in objects::HANDLERS {
                    self.emit(json!([
                        "handler",
                        "scenery",
                        id,
                        format!("option:{option}"),
                        class
                    ]));
                }
            }
            "PestControlSquire" => {
                for option in objects::SQUIRE_OPTIONS {
                    self.emit(json!([
                        "handler",
                        "npc",
                        3781,
                        format!("option:{option}"),
                        class
                    ]));
                }
            }
            "VoidSealPlugin" => {
                for id in objects::SEAL_IDS {
                    self.emit(json!(["handler", "item", id, "option:rub", class]));
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn configure_zone(&mut self, zone: &str) -> Result<()> {
        match zone {
            "lander" => {
                self.emit(json!(["configureZone", "pest control lander"]));
                for b in objects::LANDER_BORDERS {
                    let n = [
                        b[0].min(b[2]),
                        b[1].min(b[3]),
                        b[0].max(b[2]),
                        b[1].max(b[3]),
                    ];
                    self.emit(json!(["zoneRegister", "pest control lander", n]));
                }
            }
            _ => {
                self.emit(json!(["configureZone", "pest control island"]));
                self.emit(json!([
                    "registerRegion",
                    "pest control island",
                    objects::ISLAND_REGION
                ]));
            }
        }
        Ok(())
    }
    fn register_region(&mut self, boat: Boat, region: i32) -> Result<()> {
        self.emit(json!(["registerRegion", boat.activity_name(), region]));
        Ok(())
    }
    fn start_activity(&mut self, p: &String, name: &str) -> Result<bool> {
        self.emit(json!(["startActivity", p, name]));
        let Some(i) = BOATS.iter().position(|b| *b == name) else {
            return Ok(false);
        };
        if !self.registered.contains(&(i as i32)) {
            return Ok(false);
        }
        pc::activity_start(self, Boat::ALL[i], p)
    }
    fn bots_spawned(&mut self, novice: bool) -> Result<bool> {
        Ok(self.bots[usize::from(!novice)])
    }
    fn set_bots_spawned(&mut self, novice: bool, value: bool) -> Result<()> {
        self.emit(json!(["setBotsSpawned", novice, value]));
        self.bots[usize::from(!novice)] = value;
        Ok(())
    }
    fn create_bot(&mut self, novice: bool, at: Loc) -> Result<()> {
        self.emit(json!(["createBot", novice, at]));
        Ok(())
    }

    fn create_region(&mut self, id: i32) -> Result<usize> {
        let k = self.regions.len();
        let mut base = [6400 + 128 * k as i32, 2560, 0];
        if let Some(b) = self
            .state
            .get("bases")
            .and_then(Value::as_array)
            .and_then(|a| a.get(k))
        {
            base[0] = num(b.get(0), base[0]);
            base[1] = num(b.get(1), base[1]);
        }
        base[0] = base[0] >> 6 << 6;
        base[1] = base[1] >> 6 << 6;
        self.regions.push((base, true));
        self.emit(json!(["createRegion", id, k]));
        let objects: Vec<Value> = self
            .state
            .get("objects")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for o in objects {
            self.objects.push(scenery(&o, base[0], base[1]));
        }
        Ok(k)
    }
    fn region_active(&mut self, r: &usize) -> Result<bool> {
        Ok(self.regions[*r].1)
    }
    fn flag_active(&mut self, r: &usize) -> Result<()> {
        self.emit(json!(["flagActive", r]));
        Ok(())
    }
    fn toggle_multicombat(&mut self, r: &usize) -> Result<()> {
        self.emit(json!(["multicombat", r]));
        Ok(())
    }
    fn set_music(&mut self, r: &usize, id: i32) -> Result<()> {
        self.emit(json!(["music", r, id]));
        Ok(())
    }
    fn base(&mut self, r: &usize) -> Result<Loc> {
        Ok(self.regions[*r].0)
    }
    fn region_id(&mut self, r: &usize) -> Result<i32> {
        let (x, y) = self.region_square(*r);
        Ok(x << 8 | y)
    }
    fn region_players(&mut self, r: &usize) -> Result<Vec<String>> {
        let (x, y) = self.region_square(*r);
        Ok(self
            .players
            .iter()
            .filter(|p| in_square(p.at, x, y))
            .map(|p| p.name.clone())
            .collect())
    }
    fn region_objects(&mut self, r: &usize) -> Result<Vec<Obj>> {
        let (x, y) = self.region_square(*r);
        Ok(self
            .objects
            .iter()
            .filter(|o| in_square(o.at, x, y))
            .cloned()
            .collect())
    }
    fn chunk_players(&mut self, r: &usize) -> Result<Vec<String>> {
        let (x, y) = self.region_square(*r);
        let mut out = Vec::new();
        for cx in 0..8 {
            for cy in 0..8 {
                for z in 0..4 {
                    for p in &self.players {
                        if in_square(p.at, x, y)
                            && (p.at[0] & 63) >> 3 == cx
                            && (p.at[1] & 63) >> 3 == cy
                            && p.at[2] == z
                        {
                            out.push(p.name.clone());
                        }
                    }
                }
            }
        }
        Ok(out)
    }
    fn add_region_zone(&mut self, r: &usize, boat: Boat) -> Result<()> {
        self.emit(json!(["addRegionZone", r, boat.activity_name()]));
        Ok(())
    }
    fn clear_region_zones(&mut self, r: &usize) -> Result<()> {
        self.emit(json!(["clearRegionZones", r]));
        Ok(())
    }
    fn players_in_region_of(&mut self, n: &usize) -> Result<i32> {
        let at = self.npcs[*n].at;
        let (x, y) = (at[0] >> 6, at[1] >> 6);
        Ok(self
            .players
            .iter()
            .filter(|p| in_square(p.at, x, y))
            .count() as i32)
    }
    fn npcs_in_region_of(&mut self, n: &usize) -> Result<i32> {
        let at = self.npcs[*n].at;
        let (x, y) = (at[0] >> 6, at[1] >> 6);
        Ok(self
            .npcs
            .iter()
            .filter(|m| m.active && in_square(m.at, x, y))
            .count() as i32)
    }
    fn local_players(&mut self, at: Loc, distance: i32) -> Result<Vec<String>> {
        Ok(self
            .players
            .iter()
            .filter(|p| p.active && within(at, p.at, distance))
            .map(|p| p.name.clone())
            .collect())
    }
    fn local_npcs(&mut self, at: Loc, distance: i32) -> Result<Vec<usize>> {
        Ok((0..self.npcs.len())
            .filter(|&i| self.npcs[i].active && within(at, self.npcs[i].at, distance))
            .collect())
    }
    fn region_id_at(&mut self, at: Loc) -> Result<i32> {
        let id = pc::region_id_of(at);
        for r in 0..self.regions.len() {
            let (x, y) = self.region_square(r);
            if x << 8 | y == id {
                return Ok(pc::REGION);
            }
        }
        Ok(id)
    }
    fn teleport_permitted(&mut self, at: Loc) -> Result<bool> {
        Ok(!self.blocked.contains(&at))
    }

    fn prior(&mut self, p: &String) -> Result<i32> {
        self.int_attribute(p, "pc_prior", 0)
    }
    fn int_attribute(&mut self, p: &String, key: &str, default: i32) -> Result<i32> {
        Ok(*self.p(p).attrs.get(key).unwrap_or(&default))
    }
    fn set_int_attribute(&mut self, p: &String, key: &str, value: i32) -> Result<()> {
        self.emit(json!(["setAttribute", p, key, value]));
        self.p(p).attrs.insert(key.to_string(), value);
        Ok(())
    }
    fn remove_attribute(&mut self, p: &String, key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", p, key]));
        self.p(p).attrs.remove(key);
        Ok(())
    }
    fn player_session(&mut self, p: &String) -> Result<Option<usize>> {
        Ok(self.p(p).session)
    }
    fn set_player_session(&mut self, p: &String, session: usize) -> Result<()> {
        self.emit(json!(["addExtension", p, session]));
        self.p(p).session = Some(session);
        Ok(())
    }
    fn remove_player_session(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["removeExtension", p]));
        self.p(p).session = None;
        Ok(())
    }
    fn connected(&mut self, p: &String) -> Result<bool> {
        Ok(self.p(p).connected)
    }
    fn player_active(&mut self, p: &String) -> Result<bool> {
        Ok(self.p(p).active)
    }
    fn artificial(&mut self, p: &String) -> Result<bool> {
        Ok(self.p(p).artificial)
    }
    fn username(&mut self, p: &String) -> Result<String> {
        Ok(p.clone())
    }
    fn admin(&mut self, p: &String) -> Result<bool> {
        Ok(self.p(p).admin)
    }
    fn combat_level(&mut self, p: &String) -> Result<i32> {
        Ok(self.p(p).combat)
    }
    fn pest_points(&mut self, p: &String) -> Result<i32> {
        Ok(self.p(p).points)
    }
    fn increase_pest_points(&mut self, p: &String, amount: i32) -> Result<()> {
        self.emit(json!(["increasePestPoints", p, amount]));
        self.p(p).points += amount;
        Ok(())
    }
    fn message(&mut self, p: &String, text: &str) -> Result<()> {
        self.emit(json!(["message", p, text]));
        Ok(())
    }
    fn string(&mut self, p: &String, text: &str, iface: i32, child: i32) -> Result<()> {
        self.emit(json!(["string", p, iface, child, text]));
        Ok(())
    }
    fn interface_config(&mut self, p: &String, iface: i32, child: i32, hidden: bool) -> Result<()> {
        self.emit(json!(["interfaceConfig", p, iface, child, hidden]));
        Ok(())
    }
    fn varp(&mut self, p: &String, index: i32, value: i32) -> Result<()> {
        self.emit(json!(["varp", p, index, value]));
        Ok(())
    }
    fn open_overlay(&mut self, p: &String, id: i32) -> Result<()> {
        self.emit(json!(["overlay", p, id]));
        self.p(p).overlay = id;
        Ok(())
    }
    fn close_overlay(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["closeOverlay", p]));
        self.p(p).overlay = -1;
        Ok(())
    }
    fn has_component(&mut self, p: &String, id: i32) -> Result<bool> {
        Ok(self.p(p).overlay == id)
    }
    fn teleport(&mut self, p: &String, at: Loc) -> Result<()> {
        self.emit(json!(["teleport", p, at]));
        self.p(p).at = at;
        Ok(())
    }
    fn set_location(&mut self, p: &String, at: Loc) -> Result<()> {
        self.emit(json!(["setLocation", p, at]));
        self.p(p).at = at;
        Ok(())
    }
    fn location(&mut self, p: &String) -> Result<Loc> {
        Ok(self.p(p).at)
    }
    fn lock(&mut self, p: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", p, ticks]));
        Ok(())
    }
    fn animate(&mut self, p: &String, id: i32) -> Result<()> {
        self.emit(json!(["animate", p, id]));
        Ok(())
    }
    fn graphics(&mut self, p: &String, id: i32) -> Result<()> {
        self.emit(json!(["graphics", p, id]));
        Ok(())
    }
    fn full_restore(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["fullRestore", p]));
        Ok(())
    }
    fn restore_skills(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["restoreSkills", p]));
        Ok(())
    }
    fn poisoned(&mut self, p: &String) -> Result<bool> {
        Ok(self.p(p).poisoned)
    }
    fn cure_poison(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["curePoison", p]));
        Ok(())
    }
    fn cancel_death_task(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["cancelDeathTask", p]));
        Ok(())
    }
    fn has_familiar(&mut self, p: &String) -> Result<bool> {
        Ok(self.p(p).familiar)
    }
    fn inventory_contains(&mut self, p: &String, id: i32, amount: i32) -> Result<bool> {
        Ok(*self.p(p).inventory.get(&id).unwrap_or(&0) >= amount)
    }
    fn inventory_add(&mut self, p: &String, id: i32, amount: i32) -> Result<bool> {
        let s = self.p(p);
        let v = if s.added < s.adds.len() {
            s.added += 1;
            s.adds[s.added - 1]
        } else {
            true
        };
        if v {
            *s.inventory.entry(id).or_insert(0) += amount;
        }
        self.emit(json!(["add", p, id, amount, v]));
        Ok(v)
    }
    fn inventory_remove(&mut self, p: &String, id: i32, amount: i32) -> Result<bool> {
        let v = self.inventory_contains(p, id, amount)?;
        self.emit(json!(["remove", p, id, amount, v]));
        if v {
            *self.p(p).inventory.entry(id).or_insert(0) -= amount;
        }
        Ok(v)
    }
    fn drop_item(&mut self, p: &String, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["groundItem", p, id, amount]));
        Ok(())
    }
    fn replace_item(
        &mut self,
        p: &String,
        equipment: bool,
        item: Option<i32>,
        slot: i32,
    ) -> Result<()> {
        self.emit(json!(["replaceItem", p, equipment, item, slot]));
        Ok(())
    }
    fn sail(&mut self, p: &String, to_outpost: bool) -> Result<()> {
        let ship = if to_outpost {
            "PORT_SARIM_TO_PEST_CONTROL"
        } else {
            "PEST_TO_PORT_SARIM"
        };
        self.emit(json!(["sail", p, ship]));
        Ok(())
    }
    fn jingle(&mut self, p: &String, id: i32) -> Result<()> {
        self.emit(json!(["jingle", p, id]));
        Ok(())
    }
    fn super_leave(&mut self, boat: Boat, p: &String, logout: bool) -> Result<bool> {
        self.emit(json!(["superLeave", boat.activity_name(), p, logout]));
        Ok(true)
    }
    fn zone_leave(&mut self, p: &String, logout: bool) -> Result<bool> {
        self.emit(json!(["zoneLeave", p, logout]));
        Ok(true)
    }
    fn zone_teleport(&mut self, p: &String, kind: i32) -> Result<bool> {
        self.emit(json!(["zoneTeleport", p, kind]));
        Ok(true)
    }
    fn super_death(&mut self, boat: Boat, p: &String) -> Result<bool> {
        self.emit(json!(["superDeath", boat.activity_name(), p]));
        Ok(false)
    }

    fn open_squire_end(&mut self, p: &String, kind: i32, points: Option<&str>) -> Result<()> {
        let last = match points {
            Some(w) => json!(w),
            None => json!(true),
        };
        self.emit(json!(["openDialogue", p, 3781, [true, kind, last]]));
        Ok(())
    }
    fn open_squire_game(&mut self, p: &String, npc: &usize) -> Result<()> {
        self.emit(json!(["openDialogue", p, 3781, [Self::nh(*npc), true]]));
        Ok(())
    }
    fn npc_id_dialogue(&mut self, p: &String, npc: i32, f: Face, lines: &[&str]) -> Result<()> {
        self.emit(json!(["npcDialogue", p, npc, face(f), lines]));
        Ok(())
    }
    fn default_talk(&mut self, p: &String, npc: &usize) -> Result<()> {
        self.emit(json!(["defaultTalk", p, Self::nh(*npc)]));
        Ok(())
    }

    fn npc_create(&mut self, id: i32, at: Loc) -> Result<usize> {
        let n = self.npcs.len();
        let lp = self.int_of("lifepoints", id, 100);
        let max = self.int_of("maxLifepoints", id, lp);
        let combat = self.int_of("combat", id, 50);
        self.npcs.push(NpcState {
            id,
            original: id,
            at,
            active: false,
            lp,
            max,
            combat,
            in_combat: false,
            attacking: false,
            victim: None,
            running: false,
            dead: false,
            session: None,
        });
        self.emit(json!(["npcCreate", id, at, format!("n{n}")]));
        if let Some(class) = Class::for_id(id)
            && self.defined.contains(class_name(class))
        {
            npcs::construct(self, &n, class);
        }
        Ok(n)
    }
    fn npc_init(&mut self, n: &usize) -> Result<()> {
        let n = *n;
        if self.class(n).is_some() {
            npcs::init(self, &n, |h| h.super_init(n))
        } else {
            self.super_init(n)
        }
    }
    fn npc_session(&mut self, n: &usize) -> Result<Option<usize>> {
        Ok(self.npcs[*n].session)
    }
    fn set_npc_session(&mut self, n: &usize, session: usize) -> Result<()> {
        self.emit(json!(["addExtension", Self::nh(*n), session]));
        self.n(*n).session = Some(session);
        Ok(())
    }
    fn set_no_spawn_return(&mut self, n: &usize) -> Result<()> {
        self.emit(json!([
            "setAttribute",
            Self::nh(*n),
            "no-spawn-return",
            true
        ]));
        Ok(())
    }
    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        Ok(self.npcs[*n].id)
    }
    fn npc_active(&mut self, n: &usize) -> Result<bool> {
        Ok(self.npcs[*n].active)
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        Ok(self.npcs[*n].at)
    }
    fn npc_center(&mut self, n: &usize) -> Result<Loc> {
        Ok(self.npcs[*n].at)
    }
    fn npc_transform(&mut self, n: &usize, id: i32) -> Result<()> {
        self.emit(json!(["transform", Self::nh(*n), id]));
        self.n(*n).id = id;
        Ok(())
    }
    fn npc_retransform(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["reTransform", Self::nh(*n)]));
        let s = self.n(*n);
        s.id = s.original;
        Ok(())
    }
    fn npc_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        self.emit(json!(["chat", Self::nh(*n), text]));
        Ok(())
    }
    fn npc_walks(&mut self, n: &usize, walks: bool) -> Result<()> {
        self.emit(json!(["walks", Self::nh(*n), walks]));
        Ok(())
    }
    fn npc_respawn(&mut self, n: &usize, respawn: bool) -> Result<()> {
        self.emit(json!(["respawn", Self::nh(*n), respawn]));
        Ok(())
    }
    fn npc_aggressive(&mut self, n: &usize, aggressive: bool) -> Result<()> {
        self.emit(json!(["aggressive", Self::nh(*n), aggressive]));
        Ok(())
    }
    fn npc_retaliating(&mut self, n: &usize, retaliating: bool) -> Result<()> {
        self.emit(json!(["retaliating", Self::nh(*n), retaliating]));
        Ok(())
    }
    fn npc_walk_radius(&mut self, _n: &usize, _radius: i32) -> Result<()> {
        Ok(())
    }
    fn npc_attack_animation_none(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["attackAnimation", Self::nh(*n), -1]));
        Ok(())
    }
    fn npc_defence_animation_none(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["defenceAnimation", Self::nh(*n), -1]));
        Ok(())
    }
    fn npc_death_animation_none(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["deathAnimation", Self::nh(*n), -1]));
        Ok(())
    }
    fn npc_combat_distance(&mut self, n: &usize, distance: i32) -> Result<()> {
        self.emit(json!(["combatDistance", Self::nh(*n), distance]));
        Ok(())
    }
    fn npc_style(&mut self, n: &usize, style: Style) -> Result<()> {
        let s = match style {
            Style::Melee => "MELEE",
            Style::Range => "RANGE",
            Style::Magic => "MAGIC",
        };
        self.emit(json!(["style", Self::nh(*n), s]));
        Ok(())
    }
    fn npc_torcher_spell(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["autocast", Self::nh(*n), "TorcherSpell"]));
        Ok(())
    }
    fn npc_lifepoints(&mut self, n: &usize) -> Result<i32> {
        Ok(self.npcs[*n].lp)
    }
    fn npc_max_lifepoints(&mut self, n: &usize) -> Result<i32> {
        Ok(self.npcs[*n].max)
    }
    fn npc_heal(&mut self, n: &usize, amount: i32) -> Result<()> {
        self.emit(json!(["heal", Self::nh(*n), amount]));
        let s = self.n(*n);
        s.lp = s.max.min(s.lp + amount);
        Ok(())
    }
    fn npc_in_combat(&mut self, n: &usize) -> Result<bool> {
        Ok(self.npcs[*n].in_combat)
    }
    fn npc_attacking(&mut self, n: &usize) -> Result<bool> {
        Ok(self.npcs[*n].attacking)
    }
    fn npc_victim_location(&mut self, n: &usize) -> Result<Option<Loc>> {
        let v = self.npcs[*n].victim.clone();
        Ok(v.and_then(|h| self.entity_loc(&h)))
    }
    fn npc_attack(&mut self, n: &usize, target: &usize) -> Result<()> {
        self.emit(json!(["attack", Self::nh(*n), Self::nh(*target)]));
        Ok(())
    }
    fn npc_pulses_clear(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["clearPulses", Self::nh(*n)]));
        self.n(*n).running = false;
        Ok(())
    }
    fn npc_pulse_running(&mut self, n: &usize) -> Result<bool> {
        Ok(self.npcs[*n].running)
    }
    fn npc_move(&mut self, n: &usize, to: Destination<usize, Obj>, smart: bool) -> Result<()> {
        let dest = match to {
            Destination::Node(m) => Self::nh(m),
            Destination::Object(o) => Self::obj(&o),
            Destination::Tile(at) => json!(at),
        };
        self.emit(json!(["move", Self::nh(*n), dest, smart]));
        self.n(*n).running = true;
        Ok(())
    }
    fn npc_walk_reset(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["walkReset", Self::nh(*n)]));
        Ok(())
    }
    fn npc_lock_movement(&mut self, n: &usize, ticks: i32) -> Result<()> {
        self.emit(json!(["lockMovement", Self::nh(*n), ticks]));
        Ok(())
    }
    fn npc_lock(&mut self, n: &usize, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", Self::nh(*n), ticks]));
        Ok(())
    }
    fn npc_face_location(&mut self, n: &usize, at: Option<Loc>) -> Result<()> {
        self.emit(json!(["faceLocation", Self::nh(*n), at]));
        Ok(())
    }
    fn npc_face_temporary(&mut self, n: &usize, other: &usize, ticks: i32) -> Result<()> {
        self.emit(json!([
            "faceTemporary",
            Self::nh(*n),
            Self::nh(*other),
            ticks
        ]));
        Ok(())
    }
    fn npc_attack_animate(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["animate", Self::nh(*n), 0]));
        Ok(())
    }
    fn npc_death_animate(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["animate", Self::nh(*n), 0]));
        Ok(())
    }
    fn npc_animate(&mut self, n: &usize, id: i32) -> Result<()> {
        self.emit(json!(["animate", Self::nh(*n), id]));
        Ok(())
    }
    fn npc_visualize(&mut self, n: &usize, anim: i32, gfx: i32) -> Result<()> {
        self.emit(json!(["visualize", Self::nh(*n), anim, gfx]));
        Ok(())
    }
    fn npc_graphics(&mut self, n: &usize, id: i32) -> Result<()> {
        self.emit(json!(["graphics", Self::nh(*n), id]));
        Ok(())
    }
    fn graphics_at(&mut self, id: i32, at: Loc) -> Result<()> {
        self.emit(json!(["graphicsAt", id, at]));
        Ok(())
    }
    fn npc_teleport(&mut self, n: &usize, at: Loc) -> Result<()> {
        self.emit(json!(["teleport", Self::nh(*n), at]));
        self.n(*n).at = at;
        Ok(())
    }
    fn npc_clear(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["clear", Self::nh(*n)]));
        self.n(*n).active = false;
        Ok(())
    }
    fn npc_combat_level(&mut self, n: &usize) -> Result<i32> {
        Ok(self.npcs[*n].combat)
    }
    fn npc_dead(&mut self, n: &usize) -> Result<bool> {
        Ok(self.npcs[*n].dead)
    }
    fn hit_player(&mut self, p: &String, source: &usize, hit: i32, kind: Hitsplat) -> Result<()> {
        self.emit(json!([
            "hit",
            p,
            Self::nh(*source),
            hit,
            hitsplat(kind),
            -1
        ]));
        Ok(())
    }
    fn hit_npc(
        &mut self,
        n: &usize,
        source: Source<String, usize>,
        hit: i32,
        kind: Hitsplat,
        delay: Option<i32>,
    ) -> Result<()> {
        let s = match source {
            Source::Player(p) => json!(p),
            Source::Npc(m) => Self::nh(m),
        };
        self.emit(json!([
            "hit",
            Self::nh(*n),
            s,
            hit,
            hitsplat(kind),
            delay.unwrap_or(-1)
        ]));
        Ok(())
    }
    fn apply_poison(&mut self, p: &String, source: &usize, damage: i32) -> Result<()> {
        self.emit(json!(["poison", p, Self::nh(*source), damage]));
        Ok(())
    }
    fn super_tick(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["superTick", Self::nh(*n)]));
        Ok(())
    }
    fn super_on_impact(
        &mut self,
        n: &usize,
        hits: Option<(i32, i32)>,
    ) -> Result<Option<(i32, i32)>> {
        self.emit(json!(["superImpact", Self::nh(*n)]));
        Ok(hits.and(self.super_hits).or(hits))
    }
    fn super_finalize_death(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["superFinalize", Self::nh(*n)]));
        Ok(())
    }

    fn object_id(&mut self, o: &Obj) -> Result<i32> {
        Ok(o.id)
    }
    fn object_location(&mut self, o: &Obj) -> Result<Loc> {
        Ok(o.at)
    }
    fn object_local(&mut self, o: &Obj) -> Result<(i32, i32)> {
        Ok((o.at[0] & 63, o.at[1] & 63))
    }
    fn object_rotation(&mut self, o: &Obj) -> Result<i32> {
        Ok(o.rot)
    }
    fn object_type(&mut self, o: &Obj) -> Result<i32> {
        Ok(o.kind)
    }
    fn object_active(&mut self, o: &Obj) -> Result<bool> {
        Ok(self.objects.contains(o))
    }
    fn object_name(&mut self, o: &Obj) -> Result<String> {
        Ok(match o.id {
            14233..=14248 => "Gate".to_string(),
            14225..=14232 => "Barricade".to_string(),
            id => format!("Scenery {id}"),
        })
    }
    fn object_transform(&mut self, o: &Obj, id: i32, rotation: i32, kind: i32) -> Result<Obj> {
        Ok(Obj {
            id,
            at: o.at,
            kind,
            rot: rotation,
        })
    }
    fn object_new(&mut self, id: i32, at: Loc, kind: i32, rotation: i32) -> Result<Obj> {
        Ok(Obj {
            id,
            at,
            kind,
            rot: rotation,
        })
    }
    fn replace(&mut self, remove: &Obj, construct: &Obj) -> Result<()> {
        self.emit(json!(["replace", Self::obj(remove), Self::obj(construct)]));
        if let Some(i) = self.objects.iter().position(|o| o == remove) {
            self.objects.remove(i);
        }
        self.objects.push(construct.clone());
        Ok(())
    }
    fn object_at(&mut self, at: Loc) -> Result<Option<Obj>> {
        Ok(self.objects.iter().find(|o| o.at == at).cloned())
    }
    fn next_to(&mut self, at: Loc, n: &usize) -> Result<bool> {
        let l = self.npcs[*n].at;
        Ok(if l[1] == at[1] {
            (l[0] - at[0]).abs() == 1
        } else if l[0] == at[0] {
            (l[1] - at[1]).abs() == 1
        } else {
            false
        })
    }
    fn npc_region_active(&mut self, n: &usize) -> Result<bool> {
        let at = self.npcs[*n].at;
        let id = pc::region_id_of(at);
        for r in 0..self.regions.len() {
            let (x, y) = self.region_square(r);
            if x << 8 | y == id {
                return Ok(self.regions[r].1);
            }
        }
        Ok(true)
    }
}

impl Rec {
    fn npc_of(&self, v: &Value) -> Option<usize> {
        v.as_str()
            .and_then(|h| h.strip_prefix('n'))
            .and_then(|i| i.parse().ok())
            .filter(|&i: &usize| i < self.npcs.len())
    }
    fn player_of(&self, v: &Value) -> Option<String> {
        v.as_str()
            .filter(|h| self.players.iter().any(|p| p.name == *h))
            .map(str::to_string)
    }
    fn source_of(&self, v: &Value) -> Option<Source<String, usize>> {
        if let Some(p) = self.player_of(v) {
            return Some(Source::Player(p));
        }
        self.npc_of(v).map(Source::Npc)
    }
    /// The session of region k, as the oracle finds it: through an NPC's or
    /// a player's extension.
    fn session_of(&self, v: &Value) -> Option<usize> {
        let k = v.as_u64()? as usize;
        if self.npcs.iter().any(|n| n.session == Some(k))
            || self.players.iter().any(|p| p.session == Some(k))
        {
            Some(k)
        } else {
            None
        }
    }
    fn object_op(&self, op: &Value) -> Obj {
        let (bx, by) = match op.get("region").and_then(Value::as_u64) {
            Some(r) => {
                let b = self.regions[r as usize].0;
                (b[0], b[1])
            }
            None => (0, 0),
        };
        let o = scenery(&op["object"], bx, by);
        self.objects.iter().find(|x| **x == o).cloned().unwrap_or(o)
    }

    fn step(&mut self, op: &Value) -> Result<Value> {
        let s = |v: &Value| v.as_str().unwrap().to_string();
        let b = |k: &str| op.get(k) == Some(&Value::Bool(true));
        let boat = || Boat::ALL[op["boat"].as_u64().unwrap_or(0) as usize];
        Ok(match op["op"].as_str().unwrap() {
            "boot" => {
                self.register_activity(Boat::Novice)?;
                Value::Null
            }
            "tick" => {
                for _ in 0..op["n"].as_i64().unwrap() {
                    self.ticks += 1;
                    for p in self.pulses.clone() {
                        if npcs::pulse(self, &p)?
                            && let Some(i) = self.pulses.iter().position(|x| *x == p)
                        {
                            self.pulses.remove(i);
                        }
                    }
                }
                Value::Null
            }
            "start" => {
                let p = s(&op["player"]);
                let name = BOATS[op["boat"].as_u64().unwrap() as usize];
                json!(self.start_activity(&p, name)?)
            }
            "leave" => {
                if !self.registered.contains(&boat().ordinal()) {
                    return Err(Error::Null);
                }
                let p = s(&op["player"]);
                json!(pc::activity_leave(self, boat(), &p, b("logout"))?)
            }
            "activityDeath" => {
                if !self.registered.contains(&boat().ordinal()) {
                    return Err(Error::Null);
                }
                let p = s(&op["player"]);
                json!(pc::activity_death(self, boat(), &p)?)
            }
            "end" => {
                let k = self.session_of(&op["session"]).ok_or(Error::Null)?;
                pc::end(self, k, b("success"))?;
                Value::Null
            }
            "update" => {
                let k = self.session_of(&op["session"]).ok_or(Error::Null)?;
                json!(pc::session_update(self, k)?)
            }
            "zeal" => {
                self.session_of(&op["session"]).ok_or(Error::Null)?;
                let p = s(&op["player"]);
                pc::add_zeal_gained(self, &p, op["amount"].as_i64().unwrap() as i32)?;
                Value::Null
            }
            "shield" => {
                let k = self.session_of(&op["session"]).ok_or(Error::Null)?;
                pc::remove_portal_shield(self, k, op["index"].as_i64().unwrap() as i32)?;
                Value::Null
            }
            "message" => {
                let k = self.session_of(&op["session"]).ok_or(Error::Null)?;
                pc::send_message(self, k, op["text"].as_str().unwrap())?;
                Value::Null
            }
            "addNpc" => {
                let k = self.session_of(&op["session"]);
                let n = self.npc_create(op["id"].as_i64().unwrap() as i32, loc_of(&op["loc"]))?;
                let k = k.ok_or(Error::Null)?;
                pc::add_npc(self, k, &n)?;
                Self::nh(n)
            }
            "object" => {
                let p = s(&op["player"]);
                let o = self.object_op(op);
                json!(objects::handle(
                    self,
                    &p,
                    &o,
                    op["option"].as_str().unwrap()
                )?)
            }
            "secondDoor" => {
                let o = self.object_op(op);
                objects::second_door(self, &o)?.map_or(Value::Null, |o| Self::obj(&o))
            }
            "landerInteract" => {
                let p = s(&op["player"]);
                json!(objects::lander_interact(
                    self,
                    &p,
                    op["id"].as_i64().unwrap() as i32
                )?)
            }
            "landerTeleport" => {
                let p = s(&op["player"]);
                json!(objects::lander_teleport(
                    self,
                    &p,
                    op["type"].as_i64().unwrap() as i32
                )?)
            }
            "landerLeave" => {
                let p = s(&op["player"]);
                json!(objects::lander_leave(self, &p, b("logout"))?)
            }
            "islandDeath" => {
                let p = s(&op["player"]);
                json!(objects::island_death(self, &p)?)
            }
            "squire" => {
                let p = s(&op["player"]);
                let n = match op["npc"].as_str() {
                    Some(_) => self.npc_of(&op["npc"]).unwrap(),
                    None => self.npc_create(3781, loc_of(&op["npc"]))?,
                };
                let action = objects::squire_option(self, &p, &n, op["option"].as_str().unwrap())?;
                json!(action != objects::SquireAction::Unhandled)
            }
            "seal" => {
                let p = s(&op["player"]);
                json!(objects::void_seal(
                    self,
                    &p,
                    op["item"].as_i64().unwrap() as i32,
                    op["slot"].as_i64().unwrap() as i32,
                    op["option"].as_str().unwrap()
                )?)
            }
            "npcTick" => {
                let n = self.npc_of(&op["npc"]).ok_or(Error::Null)?;
                if self.class(n).is_some() {
                    npcs::tick(self, &n)?;
                } else {
                    self.super_tick(&n)?;
                }
                Value::Null
            }
            "impact" => {
                let n = self.npc_of(&op["npc"]).ok_or(Error::Null)?;
                let by = self.source_of(&op["by"]);
                let hits = op["hits"]
                    .as_array()
                    .map(|a| (a[0].as_i64().unwrap() as i32, a[1].as_i64().unwrap() as i32));
                self.super_hits = op["superHits"]
                    .as_array()
                    .map(|a| (a[0].as_i64().unwrap() as i32, a[1].as_i64().unwrap() as i32));
                let done = if self.class(n).is_some() {
                    npcs::on_impact(self, &n, by.as_ref(), hits)
                } else {
                    self.super_on_impact(&n, hits).map(drop)
                };
                self.super_hits = None;
                done?;
                Value::Null
            }
            "finalize" => {
                let n = self.npc_of(&op["npc"]).ok_or(Error::Null)?;
                if self.class(n).is_some() {
                    npcs::finalize_death(self, &n)?;
                } else {
                    self.super_finalize_death(&n)?;
                }
                Value::Null
            }
            "commence" => {
                let n = self.npc_of(&op["npc"]).ok_or(Error::Null)?;
                if self.class(n) == Some(Class::Splatter) {
                    npcs::splatter_commence_death(self, &n)?;
                }
                Value::Null
            }
            "attackable" => {
                let n = self.npc_of(&op["npc"]).ok_or(Error::Null)?;
                let by_player = self.player_of(&op["by"]).is_some();
                if self.class(n) == Some(Class::Squire) {
                    json!(npcs::squire_attackable(self, &n, by_player)?)
                } else {
                    json!(true)
                }
            }
            "stacking" => {
                let n = self.npc_of(&op["npc"]).ok_or(Error::Null)?;
                let mover_npc = self.npc_of(&op["mover"]).is_some();
                let v = self
                    .class(n)
                    .and_then(|c| npcs::prevents_stacking(c, mover_npc));
                json!(v.unwrap_or(false))
            }
            "spawn" => {
                let n = self.npc_of(&op["npc"]).ok_or(Error::Null)?;
                if self.class(n) != Some(Class::Portal) {
                    return Err(Error::Cast);
                }
                let k = npcs::fields(self, &n)
                    .and_then(|f| f.session)
                    .ok_or(Error::Null)?;
                npcs::portal_spawn_npcs(self, &n, k)?;
                Value::Null
            }
            "heal" | "explode" => {
                let n = self.npc_of(&op["npc"]).ok_or(Error::Null)?;
                if self.class(n) != Some(Class::Spinner) {
                    return Err(Error::Cast);
                }
                if op["op"] == "heal" {
                    npcs::spinner_heal(self, &n)?;
                } else {
                    npcs::spinner_explode(self, &n)?;
                }
                Value::Null
            }
            "shifterTeleport" => {
                let n = self.npc_of(&op["npc"]).ok_or(Error::Null)?;
                let k = if op["session"].is_null() {
                    None
                } else {
                    Some(self.session_of(&op["session"]).ok_or(Error::Null)?)
                };
                let dest = if op["dest"].is_null() {
                    None
                } else {
                    Some(loc_of(&op["dest"]))
                };
                npcs::shifter_teleport(self, k, &n, dest)?;
                Value::Null
            }
            "set" => {
                self.set(op);
                Value::Null
            }
            other => panic!("unknown op {other}"),
        })
    }

    fn set(&mut self, op: &Value) {
        if let Some(t) = op.get("ticks").and_then(Value::as_i64) {
            self.ticks = t as i32;
        }
        if let Some(r) = op.get("region").and_then(Value::as_u64) {
            self.regions[r as usize].1 = op.get("active") == Some(&Value::Bool(true));
        }
        if let Some(a) = op.get("sessionTicks").and_then(Value::as_array) {
            let k = self.session_of(&a[0]).unwrap();
            self.world.sessions[k].ticks = a[1].as_i64().unwrap() as i32;
        }
        if let Some(a) = op.get("activityTicks").and_then(Value::as_array) {
            let k = a[0].as_u64().unwrap() as usize;
            self.world.activities[k].ticks = a[1].as_i64().unwrap() as i32;
        }
        let Some(e) = op.get("entity") else {
            return;
        };
        let flag = |k: &str| op.get(k).map(|v| v == &Value::Bool(true));
        if let Some(p) = self.player_of(e) {
            let at = op.get("loc").map(loc_of);
            let attr = op.get("attr").and_then(Value::as_array).cloned();
            let s = self.p(&p);
            if let Some(at) = at {
                s.at = at;
            }
            if let Some(v) = flag("active") {
                s.active = v;
            }
            if let Some(v) = flag("connected") {
                s.connected = v;
            }
            if let Some(a) = attr {
                s.attrs.insert(
                    a[0].as_str().unwrap().to_string(),
                    a[1].as_i64().unwrap() as i32,
                );
            }
        } else if let Some(n) = self.npc_of(e) {
            let victim = op.get("victim").and_then(Value::as_str).map(str::to_string);
            let at = op.get("loc").map(loc_of);
            let lp = op.get("lifepoints").and_then(Value::as_i64);
            let s = self.n(n);
            if let Some(at) = at {
                s.at = at;
            }
            if let Some(v) = flag("active") {
                s.active = v;
            }
            if let Some(v) = lp {
                s.lp = v as i32;
            }
            if let Some(v) = flag("inCombat") {
                s.in_combat = v;
            }
            if let Some(v) = flag("dead") {
                s.dead = v;
            }
            if let Some(v) = flag("attacking") {
                s.attacking = v;
            }
            if victim.is_some() {
                s.victim = victim;
            }
            if let Some(v) = flag("pulseRunning") {
                s.running = v;
            }
        }
    }

    fn snapshot(&mut self) -> Value {
        let mut activities = Vec::new();
        for (i, a) in self.world.activities.iter().enumerate() {
            if !self.registered.contains(&(i as i32)) {
                continue;
            }
            activities.push(json!([a.ticks, a.waiting.heap, a.sessions]));
        }
        let mut sessions = Vec::new();
        for k in 0..self.regions.len() {
            if self.session_of(&json!(k)).is_none() {
                sessions.push(Value::Null);
                continue;
            }
            let x = &self.world.sessions[k];
            let nh = |n: &Option<usize>| n.map_or(Value::Null, Self::nh);
            sessions.push(json!([
                x.ticks,
                x.active,
                x.ids,
                nh(&x.squire),
                x.portals.iter().map(nh).collect::<Vec<_>>(),
                x.aportals.iter().map(|n| Self::nh(*n)).collect::<Vec<_>>(),
                x.barricades.iter().map(Self::obj).collect::<Vec<_>>(),
            ]));
        }
        let mut npcs_out = Map::new();
        for (n, f) in &self.world.npcs {
            let session = f.session.map_or(Value::Null, |s| json!(s));
            let mut m = Map::new();
            m.insert("class".into(), json!(class_name(f.class)));
            m.insert("session".into(), session);
            match f.class {
                Class::Portal => {
                    m.insert("updateLifepoints".into(), json!(f.update_lifepoints));
                    let sp: Vec<Value> = f
                        .spinners
                        .iter()
                        .map(|s| s.map_or(Value::Null, Self::nh))
                        .collect();
                    m.insert("spinners".into(), json!(sp));
                }
                Class::Squire => {
                    m.insert("updateLifepoints".into(), json!(f.update_lifepoints));
                }
                Class::Ravager => {
                    m.insert(
                        "target".into(),
                        f.target.as_ref().map_or(Value::Null, Self::obj),
                    );
                    m.insert("portalIndex".into(), json!(f.portal_index));
                    m.insert("nextAttack".into(), json!(f.next_attack));
                    m.insert(
                        "offLimits".into(),
                        f.off_limits.map_or(Value::Null, |b| json!(b)),
                    );
                }
                Class::Spinner => {
                    m.insert("portalIndex".into(), json!(f.portal_index));
                }
                Class::Splatter => {
                    m.insert("exploding".into(), json!(f.exploding));
                }
                _ => {}
            }
            npcs_out.insert(format!("n{n}"), Value::Object(m));
        }
        json!({"activities": activities, "sessions": sessions, "npcs": npcs_out})
    }
}

/// Replays a case's operations: each result's value (or the exception's
/// simple class name), trace and state snapshot.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().cloned().unwrap_or_default();
    let mut rec = Rec::new(state);
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        rec.trace.clear();
        let mut result = Map::new();
        match rec.step(op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(e) => {
                result.insert("throws".into(), json!(error_name(&e)));
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut rec.trace)));
        result.insert("state".into(), rec.snapshot());
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
