//! The native side of the Mage Arena corpus: replays one case's operations
//! over `world::mage_arena` with a recording host that answers from the
//! case's declared state, as the oracle's adapters do (oracle/mage-arena).
use rs09_server::world::mage_arena::{
    self as ma, Action, Arena, Dialogue, Dir, Error, Host, Loc, Obj, Pulse, Result, Style, Target,
    Who,
};
use serde_json::{Value, json};

struct Player {
    name: String,
    location: Loc,
    active: bool,
    in_arena: bool,
    magic: i32,
    stage: i32,
    boss: i32,
    inventory: Vec<i32>,
    equipment: Vec<i32>,
    bank: Vec<i32>,
    space: bool,
    mb_loc: Option<Loc>,
    mb_dir: Option<Dir>,
    session: Option<usize>,
    actions: Vec<Action>,
    dialogue: Option<Dialogue<usize>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Class {
    /// The scan's prototypes (`new KolodionNPC()`, `new MageArenaNPC()`).
    Prototype,
    Kolodion,
    Mage,
    Plain,
}

struct Npc {
    id: i32,
    at: Option<Loc>,
    class: Class,
    attacking: bool,
    in_combat: bool,
}

struct World<'a> {
    state: &'a Value,
    trace: Vec<Value>,
    arena: Arena<usize, usize>,
    players: Vec<Player>,
    npcs: Vec<Npc>,
    pulses: Vec<Pulse<usize, usize>>,
    /// The driver's sessions (its `create` operations), as arena indices.
    created: Vec<usize>,
    booted: bool,
    ended: bool,
    rolled: usize,
}

fn loc(l: Loc) -> Value {
    json!([l[0], l[1], l[2]])
}
fn at(v: &Value) -> Loc {
    let a = v.as_array().unwrap();
    [
        a[0].as_i64().unwrap() as i32,
        a[1].as_i64().unwrap() as i32,
        a[2].as_i64().unwrap() as i32,
    ]
}
fn i(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}
fn ids(v: &Value) -> Vec<i32> {
    v.as_array()
        .map(|a| a.iter().map(|x| x.as_i64().unwrap() as i32).collect())
        .unwrap_or_default()
}
fn npc_name(n: usize) -> String {
    format!("npc{n}")
}

impl World<'_> {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn who(&self, p: usize) -> String {
        self.players[p].name.clone()
    }
    fn entity(&self, v: &Value) -> Who<usize, usize> {
        match v["player"].as_u64() {
            Some(p) => Who::Player(p as usize),
            None => Who::Npc(v["npc"].as_u64().unwrap() as usize),
        }
    }
    fn entity_name(&self, w: &Who<usize, usize>) -> String {
        match w {
            Who::Player(p) => self.who(*p),
            Who::Npc(n) => npc_name(*n),
        }
    }
    fn npc(&self, op: &Value) -> Result<usize> {
        let n = op["npc"].as_u64().unwrap() as usize;
        if n >= self.npcs.len() {
            return Err(Error::Index);
        }
        Ok(n)
    }
}

impl Host for World<'_> {
    type P = usize;
    type N = usize;
    type G = (i32, Loc);
    fn state(&mut self) -> &mut Arena<usize, usize> {
        &mut self.arena
    }
    fn submit(&mut self, pulse: Pulse<usize, usize>) -> Result<()> {
        self.emit(json!(["submit", pulse.class(), pulse.delay()]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["message", w, text]));
        Ok(())
    }
    fn dialogue(&mut self, p: &usize, lines: &[&str]) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["dialogue", w, lines]));
        Ok(())
    }
    fn add_action(&mut self, p: &usize, action: Action) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["addAction", w]));
        self.players[*p].actions.push(action);
        Ok(())
    }
    fn npc_says(&mut self, p: &usize, npc: &usize, lines: &[&str]) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["npc", w, npc_name(*npc), lines]));
        Ok(())
    }
    fn player_says(&mut self, p: &usize, lines: &[&str]) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["player", w, lines]));
        Ok(())
    }
    fn options(&mut self, p: &usize, options: &[&str]) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["options", w, "Select an Option", options]));
        Ok(())
    }
    fn end(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["end", w]));
        self.ended = true;
        Ok(())
    }
    fn item_message(&mut self, p: &usize, item: i32, text: &str) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["itemMessage", w, item, [text]]));
        Ok(())
    }
    fn open_shop(&mut self, npc: &usize, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["openShop", npc_name(*npc), w]));
        Ok(())
    }
    fn server_name(&mut self) -> Result<String> {
        Ok(self.state["serverName"].as_str().unwrap().into())
    }
    fn lock(&mut self, p: &usize, ticks: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["lockFor", w, ticks]));
        Ok(())
    }
    fn lock_forever(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["lock", w]));
        Ok(())
    }
    fn unlock(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["unlock", w]));
        Ok(())
    }
    fn animate(&mut self, p: &usize, id: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["animate", w, id]));
        Ok(())
    }
    fn visualize(&mut self, p: &usize, anim: i32, gfx: i32, height: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["visualize", w, anim, gfx, height]));
        Ok(())
    }
    fn animator_reset(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["animatorReset", w]));
        Ok(())
    }
    fn teleport(&mut self, p: &usize, to: Loc) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["teleport", w, loc(to)]));
        Ok(())
    }
    fn teleport_delayed(&mut self, p: &usize, to: Loc, ticks: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["teleportDelayed", w, loc(to), ticks]));
        Ok(())
    }
    fn set_location(&mut self, p: &usize, to: Loc) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["setLocation", w, loc(to)]));
        self.players[*p].location = to;
        Ok(())
    }
    fn location(&mut self, p: &usize) -> Result<Loc> {
        Ok(self.players[*p].location)
    }
    fn is_active(&mut self, p: &usize) -> Result<bool> {
        Ok(self.players[*p].active)
    }
    fn positioned_graphic(
        &mut self,
        p: &usize,
        id: i32,
        height: i32,
        delay: i32,
        to: Loc,
    ) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["graphic", w, id, height, delay, loc(to)]));
        Ok(())
    }
    fn has_item(&mut self, p: &usize, id: i32) -> Result<bool> {
        let pl = &self.players[*p];
        Ok(pl.inventory.contains(&id) || pl.equipment.contains(&id) || pl.bank.contains(&id))
    }
    fn inventory_contains(&mut self, p: &usize, id: i32) -> Result<bool> {
        Ok(self.players[*p].inventory.contains(&id))
    }
    fn equipment_contains(&mut self, p: &usize, id: i32) -> Result<bool> {
        Ok(self.players[*p].equipment.contains(&id))
    }
    fn inventory_remove(&mut self, p: &usize, id: i32) -> Result<bool> {
        let w = self.who(*p);
        self.emit(json!(["invRemove", w, id]));
        let inv = &mut self.players[*p].inventory;
        Ok(match inv.iter().position(|&x| x == id) {
            Some(at) => {
                inv.remove(at);
                true
            }
            None => false,
        })
    }
    fn inventory_add(&mut self, p: &usize, id: i32) -> Result<bool> {
        let w = self.who(*p);
        self.emit(json!(["invAdd", w, id]));
        self.players[*p].inventory.push(id);
        Ok(true)
    }
    fn has_space_for(&mut self, p: &usize, _id: i32) -> Result<bool> {
        Ok(self.players[*p].space)
    }
    fn ground_exists(&mut self, id: i32, to: Loc, _p: &usize) -> Result<bool> {
        Ok(self.state["ground"]
            .as_array()
            .map(|g| g.iter().any(|row| ids(row) == [id, to[0], to[1], to[2]]))
            .unwrap_or(false))
    }
    fn ground_create(&mut self, id: i32, to: Loc, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["groundCreate", id, loc(to), w]));
        Ok(())
    }
    fn ground_destroy(&mut self, item: &(i32, Loc)) -> Result<()> {
        self.emit(json!(["groundDestroy", item.0, loc(item.1)]));
        Ok(())
    }
    fn pickup(&mut self, p: &usize, item: &(i32, Loc)) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["take", w, item.0, loc(item.1)]));
        Ok(())
    }
    fn kolodion_stage(&mut self, p: &usize) -> Result<i32> {
        Ok(self.players[*p].stage)
    }
    fn set_kolodion_stage(&mut self, p: &usize, stage: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["setStage", w, stage]));
        self.players[*p].stage = stage;
        Ok(())
    }
    fn kolodion_boss(&mut self, p: &usize) -> Result<i32> {
        Ok(self.players[*p].boss)
    }
    fn set_kolodion_boss(&mut self, p: &usize, boss: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["setBoss", w, boss]));
        self.players[*p].boss = boss;
        Ok(())
    }
    fn magic_level(&mut self, p: &usize) -> Result<i32> {
        Ok(self.players[*p].magic)
    }
    fn location_attribute(&mut self, p: &usize, key: &str) -> Result<Option<Loc>> {
        Ok(if key == "mb-loc" {
            self.players[*p].mb_loc
        } else {
            None
        })
    }
    fn set_location_attribute(&mut self, p: &usize, key: &str, to: Loc) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["setAttribute", w, key, loc(to)]));
        if key == "mb-loc" {
            self.players[*p].mb_loc = Some(to);
        }
        Ok(())
    }
    fn direction_attribute(&mut self, p: &usize, key: &str) -> Result<Option<Dir>> {
        Ok(if key == "mb-dir" {
            self.players[*p].mb_dir
        } else {
            None
        })
    }
    fn set_direction_attribute(&mut self, p: &usize, key: &str, dir: Dir) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!([
            "setAttribute",
            w,
            key,
            format!("{dir:?}").to_uppercase()
        ]));
        if key == "mb-dir" {
            self.players[*p].mb_dir = Some(dir);
        }
        Ok(())
    }
    fn remove_attribute(&mut self, p: &usize, key: &str) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["removeAttribute", w, key]));
        match key {
            "mb-loc" => self.players[*p].mb_loc = None,
            "mb-dir" => self.players[*p].mb_dir = None,
            _ => {}
        }
        Ok(())
    }
    fn agility_walk(
        &mut self,
        p: &usize,
        start: Loc,
        end: Loc,
        anim: i32,
        message: Option<&str>,
    ) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!([
            "agilityWalk",
            w,
            -1,
            loc(start),
            loc(end),
            anim,
            format!("d:{:016x}", 0f64.to_bits()),
            message
        ]));
        Ok(())
    }
    fn default_animations(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["defaultAnimations", w]));
        Ok(())
    }
    fn sync(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["sync", w]));
        Ok(())
    }
    fn in_zone(&mut self, p: &usize, name: &str) -> Result<bool> {
        Ok(name == ma::ZONE_NAME && self.players[*p].in_arena)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        let rolls = ids(&self.state["rolls"]);
        let v = match rolls.get(self.rolled) {
            Some(&v) => {
                self.rolled += 1;
                v
            }
            None => self.state["rollDefault"].as_i64().unwrap_or(0) as i32,
        };
        self.emit(json!(["random", bound, v]));
        Ok(v)
    }
    fn session_of(&mut self, p: &usize) -> Result<Option<usize>> {
        Ok(self.players[*p].session)
    }
    fn set_session(&mut self, p: &usize, session: Option<usize>) -> Result<()> {
        self.players[*p].session = session;
        Ok(())
    }
    fn npc_new(&mut self, id: i32, to: Loc) -> Result<usize> {
        let n = self.npcs.len();
        self.npcs.push(Npc {
            id,
            at: Some(to),
            class: Class::Plain,
            attacking: false,
            in_combat: false,
        });
        self.emit(json!(["newNpc", npc_name(n), id, loc(to)]));
        Ok(n)
    }
    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        Ok(self.npcs[*n].id)
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        self.npcs[*n].at.ok_or(Error::Null)
    }
    fn npc_walks(&mut self, n: &usize, walks: bool) -> Result<()> {
        self.emit(json!(["walks", npc_name(*n), walks]));
        Ok(())
    }
    fn npc_respawn(&mut self, n: &usize, respawn: bool) -> Result<()> {
        self.emit(json!(["respawn", npc_name(*n), respawn]));
        Ok(())
    }
    fn npc_init(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["init", npc_name(*n)]));
        Ok(())
    }
    fn npc_tick(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["tick", npc_name(*n)]));
        Ok(())
    }
    fn npc_start_death(&mut self, n: &usize, killer: &Who<usize, usize>) -> Result<()> {
        let k = self.entity_name(killer);
        self.emit(json!(["startDeath", npc_name(*n), k]));
        Ok(())
    }
    fn magic_impact(&mut self, n: &usize, victim: &Who<usize, usize>) -> Result<()> {
        let v = self.entity_name(victim);
        self.emit(json!(["magicImpact", npc_name(*n), v]));
        Ok(())
    }
    fn npc_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        self.emit(json!(["chat", npc_name(*n), text]));
        Ok(())
    }
    fn npc_attack(&mut self, n: &usize, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["attack", npc_name(*n), w]));
        Ok(())
    }
    fn npc_is_attacking(&mut self, n: &usize) -> Result<bool> {
        Ok(self.npcs[*n].attacking)
    }
    fn npc_in_combat(&mut self, n: &usize) -> Result<bool> {
        Ok(self.npcs[*n].in_combat)
    }
    fn npc_face_temporary(&mut self, n: &usize, p: &usize, ticks: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["faceTemporary", npc_name(*n), w, ticks]));
        Ok(())
    }
    fn npc_clear(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["clear", npc_name(*n)]));
        Ok(())
    }
    fn npc_animate(&mut self, n: &usize, id: i32) -> Result<()> {
        self.emit(json!(["animate", npc_name(*n), id]));
        Ok(())
    }
    fn npc_death_animation(&mut self, n: &usize) -> Result<()> {
        // The death animation of the NPC's definition: 836 declared.
        self.emit(json!(["forceAnimation", npc_name(*n), 836]));
        Ok(())
    }
    fn npc_lock(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["lock", npc_name(*n)]));
        Ok(())
    }
    fn npc_unlock(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["unlock", npc_name(*n)]));
        Ok(())
    }
    fn npc_pulse_clear(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["pulseClear", npc_name(*n)]));
        Ok(())
    }
    fn npc_walk_reset(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["walkReset", npc_name(*n)]));
        Ok(())
    }
    fn npc_disabled_ticks(&mut self, n: &usize, ticks: i32) -> Result<()> {
        self.emit(json!(["disabledTicks", npc_name(*n), ticks]));
        Ok(())
    }
    fn npc_animator_reset(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["animatorReset", npc_name(*n)]));
        Ok(())
    }
    fn npc_full_restore(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["fullRestore", npc_name(*n)]));
        Ok(())
    }
    fn npc_transform(&mut self, n: &usize, id: i32) -> Result<()> {
        self.emit(json!(["transform", npc_name(*n), id]));
        self.npcs[*n].id = id;
        Ok(())
    }
    fn npc_spell(&mut self, n: &usize, spell: i32) -> Result<()> {
        self.emit(json!(["spell", npc_name(*n), spell]));
        self.emit(json!(["autocast", npc_name(*n), spell]));
        Ok(())
    }
    fn npc_style_magic(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["style", npc_name(*n), "MAGIC"]));
        Ok(())
    }
}

fn failure(e: &Error) -> String {
    match e {
        Error::Null => "Null".into(),
        Error::Index => "Index".into(),
        Error::Cast => "Cast".into(),
        Error::Binding(s) => s.clone(),
    }
}

fn style(op: &Value, key: &str) -> Style {
    match op[key].as_str().unwrap() {
        "MELEE" => Style::Melee,
        "RANGE" => Style::Range,
        "MAGIC" => Style::Magic,
        other => panic!("style {other}"),
    }
}

impl World<'_> {
    fn target(&self, node: &Value) -> Target<(i32, Loc)> {
        let id = i(node, "id");
        let to = if node["at"].is_null() {
            [0, 0, 0]
        } else {
            at(&node["at"])
        };
        match node["kind"].as_str().unwrap() {
            "scenery" => Target::Scenery(Obj { id, at: to }),
            "ground" => Target::Ground { item: (id, to), id },
            _ => Target::Item { id },
        }
    }

    fn boot(&mut self) {
        for [x1, y1, x2, y2] in ma::zone_borders() {
            self.emit(json!([
                "border",
                ma::ZONE_NAME,
                true,
                "RANDOM_EVENTS",
                x1,
                y1,
                x2,
                y2
            ]));
        }
        for (class, list) in [
            ("KolodionNPC", &ma::KOLODION_IDS[..]),
            ("MageArenaNPC", &ma::MAGE_IDS[..]),
        ] {
            // The scan's prototype, constructed without a location
            // (KolodionNPC's constructor sets walks and respawn).
            let n = self.npcs.len();
            if class == "KolodionNPC" {
                self.emit(json!(["walks", npc_name(n), true]));
                self.emit(json!(["respawn", npc_name(n), false]));
            }
            self.npcs.push(Npc {
                id: 0,
                at: None,
                class: Class::Prototype,
                attacking: false,
                in_combat: false,
            });
            for id in list {
                self.emit(json!(["npcClass", class, id]));
            }
        }
        for key in ma::DIALOGUES {
            self.emit(json!(["dialoguePlugin", key]));
        }
        for (kind, id, option) in ma::handlers() {
            self.emit(json!(["handler", kind, id, option]));
        }
        self.booted = true;
    }

    fn step(&mut self, op: &Value) -> Result<Value> {
        let p = op["player"].as_u64().unwrap_or(0) as usize;
        match op["op"].as_str().unwrap() {
            "boot" => {
                self.boot();
                Ok(Value::Null)
            }
            "handle" => {
                let target = self.target(&op["node"]);
                Ok(json!(ma::handle(
                    self,
                    &p,
                    &target,
                    op["option"].as_str().unwrap()
                )?))
            }
            "walk" => {
                let target = self.target(&op["node"]);
                Ok(json!([ma::is_walk(&target), false]))
            }
            "destination" => {
                let d = ma::destination(self, &p, i(op, "id"), at(&op["at"]))?;
                Ok(d.map(loc).unwrap_or(Value::Null))
            }
            "action" => {
                if self.players[p].actions.is_empty() {
                    return Err(Error::Index);
                }
                let action = self.players[p].actions.remove(0);
                ma::action(self, &p, &action)?;
                Ok(Value::Null)
            }
            "pulse" => {
                let n = i(op, "index") as usize;
                let Some(mut pulse) = self.pulses.get(n).cloned() else {
                    return Err(Error::Index);
                };
                let result = ma::pulse(self, &mut pulse);
                self.pulses[n] = pulse;
                Ok(json!(result?))
            }
            "leave" => Ok(json!(ma::zone_leave(
                self,
                &p,
                op["logout"].as_bool().unwrap()
            )?)),
            "attack" => {
                let attacker = self.entity(&op["attacker"]);
                let target = self.entity(&op["target"]);
                Ok(json!(ma::continue_attack(
                    self,
                    &attacker,
                    &target,
                    style(op, "style")
                )?))
            }
            "create" => {
                let s = ma::session_create(self, &p)?;
                self.created.push(s);
                let n = self.arena.sessions[s].kolodion;
                self.npcs[n].class = Class::Kolodion;
                Ok(json!(npc_name(n)))
            }
            "start" | "close" => {
                let s = *self
                    .created
                    .get(i(op, "session") as usize)
                    .ok_or(Error::Index)?;
                if op["op"] == "start" {
                    ma::session_start(self, s)?;
                } else {
                    ma::session_close(self, s)?;
                }
                Ok(Value::Null)
            }
            "session" => Ok(match self.players[p].session {
                Some(s) => json!(npc_name(self.arena.sessions[s].kolodion)),
                None => Value::Null,
            }),
            "kolodion" => {
                let n = ma::kolodion_construct(self, i(op, "id"), at(&op["at"]), None)?;
                self.npcs[n].class = Class::Kolodion;
                Ok(json!(npc_name(n)))
            }
            "mage" => {
                let n = ma::mage_construct(self, i(op, "id"), at(&op["at"]))?;
                self.npcs[n].class = Class::Mage;
                Ok(json!(npc_name(n)))
            }
            "plain" => {
                let n = self.npc_new(i(op, "id"), at(&op["at"]))?;
                Ok(json!(npc_name(n)))
            }
            "npc" => {
                let n = self.npc(op)?;
                self.npcs[n].attacking = op["attacking"].as_bool().unwrap_or(false);
                self.npcs[n].in_combat = op["inCombat"].as_bool().unwrap_or(false);
                Ok(Value::Null)
            }
            "init" => {
                let n = self.npc(op)?;
                match self.npcs[n].class {
                    Class::Kolodion => ma::kolodion_init(self, &n)?,
                    Class::Mage => ma::mage_init(self, &n)?,
                    _ => self.npc_init(&n)?,
                }
                Ok(Value::Null)
            }
            "tick" => {
                let n = self.npc(op)?;
                match self.npcs[n].class {
                    Class::Kolodion => ma::kolodion_tick(self, &n)?,
                    Class::Mage => ma::mage_tick(self, &n)?,
                    _ => self.npc_tick(&n)?,
                }
                Ok(Value::Null)
            }
            "death" => {
                let n = self.npc(op)?;
                let killer = self.entity(&op["killer"]);
                match self.npcs[n].class {
                    Class::Kolodion => ma::kolodion_start_death(self, &n, &killer)?,
                    _ => self.npc_start_death(&n, &killer)?,
                }
                Ok(Value::Null)
            }
            "impact" => {
                let n = self.npc(op)?;
                let victim = self.entity(&op["victim"]);
                match self.npcs[n].class {
                    Class::Kolodion => ma::kolodion_impact(self, &n, &victim)?,
                    // AbstractNPC's swing handler: none.
                    Class::Mage | Class::Prototype => return Err(Error::Null),
                    Class::Plain => return Err(Error::Cast),
                }
                Ok(Value::Null)
            }
            "attackable" => {
                let n = self.npc(op)?;
                let entity = self.entity(&op["entity"]);
                match self.npcs[n].class {
                    Class::Kolodion => Ok(json!(ma::kolodion_attackable(
                        self,
                        &n,
                        &entity,
                        style(op, "style")
                    )?)),
                    Class::Mage | Class::Prototype => Ok(json!(true)),
                    Class::Plain => Err(Error::Cast),
                }
            }
            "select" => {
                let n = self.npc(op)?;
                let target = self.entity(&op["target"]);
                match self.npcs[n].class {
                    Class::Kolodion => Ok(json!(ma::kolodion_can_select(self, &n, &target)?)),
                    Class::Mage => Ok(json!(ma::mage_can_select(self, &n, &target)?)),
                    Class::Prototype => Ok(json!(true)),
                    Class::Plain => Err(Error::Cast),
                }
            }
            "open" => {
                let key = i(op, "key");
                if !self.booted || !ma::DIALOGUES.contains(&key) {
                    return Err(Error::Null);
                }
                let npc = op["npc"].as_u64().map(|n| n as usize);
                let mut d = Dialogue::new(key);
                let result = ma::dialogue_open(self, &p, &mut d, npc);
                self.players[p].dialogue = Some(d);
                Ok(json!(result?))
            }
            "dialogue" => {
                let Some(mut d) = self.players[p].dialogue.take() else {
                    return Err(Error::Null);
                };
                self.ended = false;
                let result = ma::dialogue_handle(self, &p, &mut d, i(op, "button"));
                if !self.ended {
                    self.players[p].dialogue = Some(d);
                }
                Ok(json!(result?))
            }
            "capes" => {
                let god = ma::get_cape(self, &p)?;
                let any = ma::has_any(self, &p)?;
                Ok(json!([god.map(|g| format!("{g:?}").to_uppercase()), any]))
            }
            other => panic!("unknown op {other}"),
        }
    }
}

/// Replays one case: each operation's result (or failure) and its trace.
pub fn replay(case: &Value) -> Value {
    let state = &case["state"];
    let players = state["players"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| Player {
            name: p["name"].as_str().unwrap().into(),
            location: at(&p["location"]),
            active: p["active"].as_bool().unwrap_or(true),
            in_arena: p["inArena"].as_bool().unwrap_or(false),
            magic: p["magic"].as_i64().unwrap_or(1) as i32,
            stage: p["kolodionStage"].as_i64().unwrap_or(0) as i32,
            boss: p["kolodionBoss"].as_i64().unwrap_or(0) as i32,
            inventory: ids(&p["inventory"]),
            equipment: ids(&p["equipment"]),
            bank: ids(&p["bank"]),
            space: p["space"].as_bool().unwrap_or(true),
            mb_loc: p["attributes"].get("mb-loc").map(at),
            mb_dir: p["attributes"]
                .get("mb-dir")
                .map(|d| match d.as_str().unwrap() {
                    "NORTH" => Dir::North,
                    "SOUTH" => Dir::South,
                    "EAST" => Dir::East,
                    "WEST" => Dir::West,
                    other => panic!("direction {other}"),
                }),
            session: None,
            actions: Vec::new(),
            dialogue: None,
        })
        .collect();
    let mut world = World {
        state,
        trace: Vec::new(),
        arena: Arena::default(),
        players,
        npcs: Vec::new(),
        pulses: Vec::new(),
        created: Vec::new(),
        booted: false,
        ended: false,
        rolled: 0,
    };
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut row = serde_json::Map::new();
        match world.step(op) {
            Ok(v) => {
                row.insert("result".into(), v);
            }
            Err(e) => {
                row.insert("throws".into(), json!(failure(&e)));
            }
        }
        row.insert(
            "trace".into(),
            Value::Array(std::mem::take(&mut world.trace)),
        );
        out.push(Value::Object(row));
    }
    Value::Array(out)
}
