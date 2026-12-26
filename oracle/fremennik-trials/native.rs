//! The native side of the Fremennik Trials corpus: replays one case's
//! operations over `world::content::rellekka::{trials_listeners,
//! seers_house}` with a recording world that answers from the case's
//! declared state, as the oracle's adapters do
//! (oracle/fremennik-trials/adapters/oracle/W.java).
use rs09_server::world::content::rellekka::seers_house::{self as sh, IfaceLambda, ListenIface};
use rs09_server::world::content::rellekka::trials_listeners::{
    self as tl, Action, Arg, Attr, Concert, Cont, Error, File, FileKind, Koschei, Lambda, Loc,
    Node, Pulse, Registration, Result, Scen,
};
use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
enum E {
    Player,
    Npc(usize),
}

struct Npc {
    id: i32,
    loc: Option<Loc>,
    attrs: HashMap<String, Attr>,
    active: bool,
    koschei: Option<Koschei>,
    /// Made by the content with the Draugen's id (the replay's Draugen).
    draugen: bool,
}

struct World<'a> {
    state: &'a Value,
    trace: Vec<Value>,
    location: Loc,
    attributes: HashMap<String, Attr>,
    inventory: Vec<(i32, i32)>,
    equipment: Vec<(i32, i32)>,
    npcs: Vec<Npc>,
    handlers: HashMap<String, Lambda>,
    /// InteractionListeners' own keys with the handler's label (its
    /// duplicate checks: the adapter's `W.registered`).
    registered: HashMap<String, String>,
    iface: HashMap<String, IfaceLambda>,
    pulses: Vec<Pulse<E>>,
    scripts: Vec<Concert>,
    file: Option<File>,
    action: Option<Action>,
    session: Option<E>,
    lifepoints: i32,
    prayer: f64,
    draws: usize,
    zone: bool,
}

fn loc(v: &Value) -> Loc {
    let n = |k: usize| v[k].as_i64().unwrap() as i32;
    [n(0), n(1), n(2)]
}
fn strip(key: &str) -> &str {
    key.strip_prefix("/save:").unwrap_or(key)
}
fn attr_json(a: &Attr) -> Value {
    match a {
        Attr::Bool(b) => json!(b),
        Attr::Int(i) => json!(i),
        Attr::Text(t) => json!(t),
    }
}
fn attr_of(v: &Value) -> Attr {
    match v {
        Value::Bool(b) => Attr::Bool(*b),
        Value::Number(n) => Attr::Int(n.as_i64().unwrap() as i32),
        Value::String(s) => Attr::Text(s.clone()),
        other => panic!("attribute {other}"),
    }
}
fn stacks(v: &Value) -> Vec<(i32, i32)> {
    v.as_array().map_or(Vec::new(), |a| {
        a.iter()
            .map(|s| (s[0].as_i64().unwrap() as i32, s[1].as_i64().unwrap() as i32))
            .collect()
    })
}
fn scen_json(s: Scen) -> Value {
    json!(s)
}
fn amount_of(c: &[(i32, i32)], id: i32) -> i32 {
    c.iter().filter(|s| s.0 == id).map(|s| s.1).sum()
}

impl<'a> World<'a> {
    fn new(state: &'a Value) -> Self {
        let p = &state["player"];
        let attributes = p["attributes"].as_object().map_or(HashMap::new(), |o| {
            o.iter()
                .map(|(k, v)| (strip(k).to_string(), attr_of(v)))
                .collect()
        });
        let npcs = state["npcs"].as_array().map_or(Vec::new(), |a| {
            a.iter()
                .map(|n| Npc {
                    id: n[0].as_i64().unwrap() as i32,
                    loc: Some([
                        n[1].as_i64().unwrap() as i32,
                        n[2].as_i64().unwrap() as i32,
                        n[3].as_i64().unwrap() as i32,
                    ]),
                    attrs: HashMap::new(),
                    active: true,
                    koschei: None,
                    draugen: false,
                })
                .collect()
        });
        Self {
            state,
            trace: Vec::new(),
            location: if p["location"].is_array() {
                loc(&p["location"])
            } else {
                [2660, 3660, 0]
            },
            attributes,
            inventory: stacks(&p["inventory"]),
            equipment: stacks(&p["equipment"]),
            npcs,
            handlers: HashMap::new(),
            registered: HashMap::new(),
            iface: HashMap::new(),
            pulses: Vec::new(),
            scripts: Vec::new(),
            file: None,
            action: None,
            session: None,
            lifepoints: p["lifepoints"].as_i64().unwrap_or(10) as i32,
            prayer: p["prayer"].as_f64().unwrap_or(1.0),
            draws: 0,
            zone: false,
        }
    }
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn get(&self, key: &str) -> &Value {
        &self.state["player"][key]
    }
    fn flag(&self, key: &str) -> bool {
        self.get(key) == &json!(true)
    }
    fn int(&self, key: &str, fail: i32) -> i32 {
        self.get(key).as_i64().map_or(fail, |v| v as i32)
    }
    fn listed(&self, key: &str, id: i32) -> bool {
        self.get(key)
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v.as_i64() == Some(i64::from(id))))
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
    fn npc(&mut self, e: &E) -> Result<&mut Npc> {
        match e {
            E::Npc(i) => Ok(&mut self.npcs[*i]),
            E::Player => Err(Error::ClassCast),
        }
    }
    fn attrs(&mut self, e: &E) -> &mut HashMap<String, Attr> {
        match e {
            E::Player => &mut self.attributes,
            E::Npc(i) => &mut self.npcs[*i].attrs,
        }
    }
    fn container(&mut self, c: Cont) -> &mut Vec<(i32, i32)> {
        match c {
            Cont::Inventory => &mut self.inventory,
            Cont::Equipment => &mut self.equipment,
        }
    }
    fn args(args: &[Arg<E>]) -> Value {
        Value::Array(
            args.iter()
                .map(|a| match a {
                    Arg::Entity(e) => Self::name(e),
                    Arg::Scenery(s) => scen_json(*s),
                    Arg::Object(c) => json!(c),
                    Arg::Null => Value::Null,
                })
                .collect(),
        )
    }
}

impl World<'_> {
    fn add_on(&mut self, id: i32, ty: tl::Type, opt: &str, lambda: Lambda) -> Result<()> {
        let key = format!("{id}:{}:{}", ty.name(), opt.to_lowercase());
        if let Some(existing) = self.registered.get(&key) {
            return Err(Error::IllegalState(format!(
                "{opt} for {id} with type {} already defined! Existing use: [class {existing}]",
                ty.name()
            )));
        }
        self.registered.insert(key, lambda.label());
        self.handlers
            .insert(format!("on:{id}:{}", opt.to_lowercase()), lambda);
        Ok(())
    }
    fn add_use(&mut self, used: i32, with: i32, ty: tl::Type, lambda: Lambda) -> Result<()> {
        let key = format!("{used}:{with}:{}", ty.name());
        let alt = format!("{with}:{used}:{}", ty.name());
        if let Some(existing) = self.registered.get(&key).or(self.registered.get(&alt)) {
            return Err(Error::IllegalState(format!(
                "Usewith using {used} with {with} for type {} already in use: [class {existing}",
                ty.name()
            )));
        }
        self.registered.insert(key, lambda.label());
        self.handlers.insert(format!("use:{used}:{with}"), lambda);
        Ok(())
    }
}

impl tl::Listen for World<'_> {
    fn listen(&mut self, _: &'static str, r: Registration) -> Result<()> {
        match r {
            Registration::On {
                ids,
                ty,
                options,
                lambda,
            } => {
                self.emit(json!(["on", ids, ty.name(), options, lambda.label()]));
                for &id in &ids {
                    for o in options {
                        self.add_on(id, ty, o, lambda)?;
                    }
                }
            }
            Registration::UseWith {
                ty,
                used,
                with,
                lambda,
            } => {
                self.emit(json!(["onUseWith", ty.name(), used, with, lambda.label()]));
                for &u in &used {
                    for &w in &with {
                        self.add_use(u, w, ty, lambda)?;
                    }
                }
            }
        }
        Ok(())
    }
}

impl ListenIface for World<'_> {
    fn listen_iface(&mut self, _: &'static str, iface: i32, lambda: IfaceLambda) -> Result<()> {
        let (name, key) = match lambda {
            IfaceLambda::Open => ("ifaceOnOpen", "open"),
            IfaceLambda::Close => ("ifaceOnClose", "close"),
            IfaceLambda::Button => ("ifaceOn", "button"),
        };
        self.emit(json!([name, iface, lambda.label()]));
        self.iface.insert(format!("{key}:{iface}"), lambda);
        Ok(())
    }
}

impl tl::World for World<'_> {
    type E = E;
    fn player(&self) -> E {
        E::Player
    }
    fn is_player(&self, e: &E) -> bool {
        *e == E::Player
    }
    fn location(&mut self, e: &E) -> Result<Loc> {
        match e {
            E::Player => Ok(self.location),
            E::Npc(i) => self.npcs[*i].loc.ok_or(Error::Null),
        }
    }
    fn npc_id(&mut self, e: &E) -> Result<i32> {
        Ok(self.npc(e)?.id)
    }
    fn is_active(&mut self, e: &E) -> Result<bool> {
        Ok(match e {
            E::Player => !self.flag("inactive"),
            E::Npc(i) => self.npcs[*i].active,
        })
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn send_dialogue(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["sendDialogue", text]));
        Ok(())
    }
    fn send_npc_dialogue(&mut self, npc: i32, text: &str, expr: &str, hide: bool) -> Result<()> {
        self.emit(json!(["sendNPCDialogue", npc, text, expr, hide]));
        Ok(())
    }
    fn dialogue_lines(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["dialogueLines", lines]));
        Ok(())
    }
    fn npc_dialogue(
        &mut self,
        npc: i32,
        expr: Option<&str>,
        hide: bool,
        lines: &[&str],
    ) -> Result<()> {
        self.emit(json!(["npcDialogue", npc, expr, hide, lines]));
        Ok(())
    }
    fn entity_dialogue(&mut self, e: Option<&E>, expr: Option<&str>, lines: &[&str]) -> Result<()> {
        self.emit(json!(["entityDialogue", Self::opt_name(e), expr, lines]));
        Ok(())
    }
    fn options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["options", title, options]));
        Ok(())
    }
    fn add_action(&mut self, action: Action) -> Result<()> {
        self.emit(json!(["addAction"]));
        self.action = Some(action);
        Ok(())
    }
    fn close_dialogue(&mut self) -> Result<()> {
        self.emit(json!(["closeDialogue"]));
        Ok(())
    }
    fn open_id(&mut self, key: i32, args: &[Arg<E>]) -> Result<()> {
        self.emit(json!(["openId", key, Self::args(args)]));
        Ok(())
    }
    fn open_file(&mut self, file: FileKind, args: &[Arg<E>]) -> Result<()> {
        self.emit(json!(["openFile", file.class(), Self::args(args)]));
        self.file = Some(File::new(file));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["openInterface", id]));
        Ok(())
    }
    fn close_interface(&mut self) -> Result<()> {
        self.emit(json!(["closeInterface"]));
        Ok(())
    }
    fn varc(&mut self, index: i32, value: i32) -> Result<()> {
        self.emit(json!(["varc", index, value]));
        Ok(())
    }
    fn iface_settings(
        &mut self,
        hash: i32,
        child: i32,
        iface: i32,
        offset: i32,
        len: i32,
    ) -> Result<()> {
        self.emit(json!(["ifaceSettings", hash, child, iface, offset, len]));
        Ok(())
    }
    fn get_attribute(&mut self, e: &E, key: &str) -> Result<Option<Attr>> {
        Ok(self.attrs(e).get(strip(key)).cloned())
    }
    fn set_attribute(&mut self, e: &E, key: &str, value: Attr) -> Result<()> {
        self.emit(json!([
            "setAttribute",
            Self::name(e),
            key,
            attr_json(&value)
        ]));
        self.attrs(e).insert(strip(key).to_string(), value);
        Ok(())
    }
    fn remove_attribute(&mut self, e: &E, key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", Self::name(e), key]));
        self.attrs(e).remove(strip(key));
        Ok(())
    }
    fn increment_attribute(&mut self, e: &E, key: &str, amount: i32) -> Result<()> {
        self.emit(json!(["incrementAttribute", Self::name(e), key, amount]));
        let v = match self.attrs(e).get(strip(key)) {
            None => 0,
            Some(Attr::Int(n)) => *n,
            Some(_) => return Err(Error::ClassCast),
        };
        self.attrs(e)
            .insert(strip(key).to_string(), Attr::Int(v.wrapping_add(amount)));
        Ok(())
    }
    fn amount(&mut self, c: Cont, id: i32) -> Result<i32> {
        Ok(amount_of(self.container(c), id))
    }
    fn stacks(&mut self, c: Cont) -> Result<Vec<(i32, i32)>> {
        Ok(self.container(c).clone())
    }
    fn remove(&mut self, c: Cont, id: i32, amount: i32) -> Result<bool> {
        let s = self.container(c);
        let done = amount_of(s, id) >= amount;
        if done {
            let mut left = amount;
            let mut k = 0;
            while k < s.len() && left > 0 {
                if s[k].0 == id {
                    let t = s[k].1.min(left);
                    s[k].1 -= t;
                    left -= t;
                    if s[k].1 == 0 {
                        s.remove(k);
                        continue;
                    }
                }
                k += 1;
            }
        }
        self.emit(json!(["containerRemove", c.name(), id, amount, done]));
        Ok(done)
    }
    fn add(&mut self, c: Cont, id: i32, amount: i32) -> Result<bool> {
        let done = match c {
            Cont::Inventory => !self.listed("addFails", id),
            Cont::Equipment => true,
        };
        if done {
            self.container(c).push((id, amount));
        }
        self.emit(json!(["containerAdd", c.name(), id, amount, done]));
        Ok(done)
    }
    fn clear_container(&mut self, c: Cont) -> Result<()> {
        self.emit(json!(["containerClear", c.name()]));
        self.container(c).clear();
        Ok(())
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["addItemOrDrop", id, amount]));
        if !self.listed("addFails", id) {
            self.inventory.push((id, amount));
        }
        Ok(())
    }
    fn item_def(&mut self, id: i32) -> Result<(String, i32, i32)> {
        let d = &self.state["defs"][id.to_string()];
        if d.is_null() {
            return Ok(("null".into(), -1, -1));
        }
        Ok((
            d[0].as_str().unwrap().to_string(),
            d[1].as_i64().unwrap() as i32,
            d[2].as_i64().unwrap() as i32,
        ))
    }
    fn lock(&mut self, e: &E) -> Result<()> {
        self.emit(json!(["lock", Self::name(e)]));
        Ok(())
    }
    fn unlock(&mut self, e: &E) -> Result<()> {
        self.emit(json!(["unlock", Self::name(e)]));
        Ok(())
    }
    fn face(&mut self, e: &E, target: Option<&E>) -> Result<()> {
        self.emit(json!(["face", Self::name(e), Self::opt_name(target)]));
        Ok(())
    }
    fn animate(&mut self, e: &E, anim: i32, priority: &str) -> Result<()> {
        self.emit(json!(["animate", Self::name(e), anim, priority]));
        Ok(())
    }
    fn animate_graphics(&mut self, e: &E, anim: i32, priority: &str, gfx: i32) -> Result<()> {
        self.emit(json!([
            "animateGraphics",
            Self::name(e),
            anim,
            priority,
            gfx
        ]));
        Ok(())
    }
    fn api_animate(&mut self, e: &E, anim: i32, forced: bool) -> Result<()> {
        self.emit(json!(["apiAnimate", Self::name(e), anim, forced]));
        Ok(())
    }
    fn chat(&mut self, e: &E, text: &str) -> Result<()> {
        self.emit(json!(["chat", Self::name(e), text]));
        Ok(())
    }
    fn teleport(&mut self, e: &E, to: Loc) -> Result<()> {
        self.emit(json!(["teleport", Self::name(e), to]));
        Ok(())
    }
    fn teleport_location(&mut self, e: &E, to: Loc) -> Result<()> {
        self.emit(json!(["teleportLocation", Self::name(e), to]));
        Ok(())
    }
    fn attack(&mut self, e: &E, target: &E) -> Result<()> {
        self.emit(json!(["attack", Self::name(e), Self::name(target)]));
        Ok(())
    }
    fn move_step(&mut self, e: &E) -> Result<()> {
        self.emit(json!(["moveStep", Self::name(e)]));
        Ok(())
    }
    fn npc_init(&mut self, e: &E) -> Result<()> {
        self.emit(json!(["init", Self::name(e)]));
        Ok(())
    }
    fn clear(&mut self, e: &E) -> Result<()> {
        self.emit(json!(["clear", Self::name(e)]));
        if let E::Npc(i) = e {
            self.npcs[*i].active = false;
        }
        Ok(())
    }
    fn set_walks(&mut self, e: &E, walks: bool) -> Result<()> {
        self.emit(json!(["setWalks", Self::name(e), walks]));
        Ok(())
    }
    fn set_respawn(&mut self, e: &E, respawn: bool) -> Result<()> {
        self.emit(json!(["setRespawn", Self::name(e), respawn]));
        Ok(())
    }
    fn set_never_walks(&mut self, e: &E, never: bool) -> Result<()> {
        self.emit(json!(["setNeverWalks", Self::name(e), never]));
        Ok(())
    }
    fn npc_tick(&mut self, e: &E) -> Result<()> {
        self.emit(json!(["npcTick", Self::name(e)]));
        Ok(())
    }
    fn transform(&mut self, e: &E, id: i32) -> Result<()> {
        self.emit(json!(["transform", Self::name(e), id]));
        self.npc(e)?.id = id;
        Ok(())
    }
    fn open_shop(&mut self, e: &E) -> Result<()> {
        self.emit(json!(["openShop", Self::name(e)]));
        Ok(())
    }
    fn combat_attack(&mut self, e: &E, victim: &E) -> Result<()> {
        self.emit(json!(["combatAttack", Self::name(e), Self::name(victim)]));
        Ok(())
    }
    fn combat_stop(&mut self, e: &E) -> Result<()> {
        self.emit(json!(["combatStop", Self::name(e)]));
        Ok(())
    }
    fn is_attacking(&mut self, e: &E) -> Result<bool> {
        let name = Self::name(e);
        Ok(self.state["attacking"]
            .as_array()
            .is_some_and(|a| a.contains(&name)))
    }
    fn walk_clear(&mut self, e: &E) -> Result<()> {
        self.emit(json!(["walkClear", Self::name(e)]));
        Ok(())
    }
    fn full_restore(&mut self) -> Result<()> {
        self.emit(json!(["fullRestore", "player"]));
        Ok(())
    }
    fn lifepoints(&mut self) -> Result<i32> {
        Ok(self.lifepoints)
    }
    fn prayer_points(&mut self) -> Result<f64> {
        Ok(self.prayer)
    }
    fn decrement_prayer(&mut self, amount: f64) -> Result<()> {
        self.emit(json!(["decrementPrayer", amount]));
        self.prayer -= amount;
        Ok(())
    }
    fn npc_new(&mut self, id: i32, at: Option<Loc>) -> Result<E> {
        self.npcs.push(Npc {
            id,
            loc: at,
            attrs: HashMap::new(),
            active: true,
            koschei: None,
            draugen: id == tl::DRAUGEN,
        });
        let e = E::Npc(self.npcs.len() - 1);
        self.emit(json!(["npcNew", id, Self::name(&e), at]));
        Ok(e)
    }
    fn koschei(&mut self, e: &E) -> Result<&mut Koschei> {
        self.npc(e)?.koschei.as_mut().ok_or(Error::ClassCast)
    }
    fn set_koschei(&mut self, e: &E, k: Koschei) -> Result<()> {
        self.npc(e)?.koschei = Some(k);
        Ok(())
    }
    fn base_start_death(&mut self, e: &E, killer: &E) -> Result<()> {
        self.emit(json!(["startDeath", Self::name(e), Self::name(killer)]));
        Ok(())
    }
    fn base_finalize_death(&mut self, e: &E, killer: &E) -> Result<()> {
        self.emit(json!(["finalizeDeath", Self::name(e), Self::name(killer)]));
        Ok(())
    }
    fn base_send_impact(&mut self, e: &E) -> Result<()> {
        self.emit(json!(["sendImpact", Self::name(e)]));
        Ok(())
    }
    fn session(&mut self) -> Result<Option<E>> {
        Ok(self.session.clone())
    }
    fn add_session(&mut self, koschei: &E) -> Result<()> {
        self.emit(json!(["addExtension", "player", "KoscheiSession"]));
        self.session = Some(koschei.clone());
        Ok(())
    }
    fn remove_session(&mut self) -> Result<()> {
        self.emit(json!(["removeExtension", "player", "KoscheiSession"]));
        self.session = None;
        Ok(())
    }
    fn submit_pulse(&mut self, pulse: Pulse<E>) -> Result<()> {
        self.emit(json!(["submitPulse", pulse.class(), 1]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn queue_script(
        &mut self,
        delay: i32,
        strength: &str,
        persist: bool,
        script: Concert,
    ) -> Result<()> {
        self.emit(json!(["queueScript", "player", delay, strength, persist]));
        self.scripts.push(script);
        Ok(())
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        self.emit(json!(["delayScript", "player", ticks]));
        Ok(false)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.emit(json!(["stopExecuting", "player"]));
        Ok(true)
    }
    fn climb(&mut self, anim: i32, to: Loc) -> Result<()> {
        self.emit(json!(["climb", anim, to]));
        Ok(())
    }
    fn autowalk_door(&mut self, door: Scen) -> Result<bool> {
        self.emit(json!(["autowalkDoor", "player", scen_json(door)]));
        Ok(true)
    }
    fn replace_scenery(&mut self, s: Scen, with: i32) -> Result<()> {
        self.emit(json!(["replaceScenery", scen_json(s), with]));
        Ok(())
    }
    fn get_scenery(&mut self, at: Loc) -> Result<Option<Scen>> {
        self.emit(json!(["getScenery", at]));
        Ok(self.state["scenery"].as_array().and_then(|a| {
            a.iter().find_map(|s| {
                let s = [0, 1, 2, 3].map(|k| s[k].as_i64().unwrap() as i32);
                (s[1..] == at[..]).then_some(s)
            })
        }))
    }
    fn region_objects_shuffled(&mut self, z: i32) -> Result<Vec<Scen>> {
        self.emit(json!(["regionObjects", z]));
        Ok(self.state["region"].as_array().map_or(Vec::new(), |a| {
            a.iter()
                .map(|s| [0, 1, 2, 3].map(|k| s[k].as_i64().unwrap() as i32))
                .filter(|s| s[3] == z)
                .collect()
        }))
    }
    fn local_npcs(&mut self, at: Loc) -> Result<Vec<E>> {
        self.emit(json!(["localNpcs", at]));
        Ok(self.state["local"].as_array().map_or(Vec::new(), |a| {
            a.iter()
                .map(|v| E::Npc(v.as_u64().unwrap() as usize))
                .collect()
        }))
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<E>> {
        Ok(self.state["find"][id.to_string()]
            .as_u64()
            .map(|k| E::Npc(k as usize)))
    }
    fn quest_complete(&mut self) -> Result<bool> {
        Ok(self.flag("complete"))
    }
    fn quest_stage(&mut self) -> Result<i32> {
        Ok(self.int("stage", 0))
    }
    fn quest_points(&mut self) -> Result<i32> {
        Ok(self.int("questPoints", 0))
    }
    fn mastered_skills(&mut self) -> Result<i32> {
        Ok(self
            .get("mastered")
            .as_array()
            .map_or(0, |a| a.len() as i32))
    }
    fn mastered_skill_names(&mut self) -> Result<Vec<String>> {
        Ok(self.get("mastered").as_array().map_or(Vec::new(), |a| {
            a.iter().map(|v| v.as_str().unwrap().to_string()).collect()
        }))
    }
    fn diary_task(&mut self, diary: &str, level: i32, task: i32) -> Result<bool> {
        self.emit(json!(["diaryTask", diary, level, task]));
        Ok(diary == "VARROCK" && level == 1 && task == 1 && self.flag("varrockTask"))
    }
    fn level(&mut self, skill: i32) -> Result<i32> {
        Ok(self.get("levels")[skill.to_string()]
            .as_i64()
            .map_or(1, |v| v as i32))
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        tl::World::level(self, skill)
    }
    fn tele_blocked(&mut self) -> Result<bool> {
        Ok(self.flag("teleBlocked"))
    }
    fn username(&mut self) -> Result<Option<String>> {
        Ok(Some(
            self.get("username")
                .as_str()
                .unwrap_or("fremmy")
                .to_string(),
        ))
    }
    fn is_male(&mut self) -> Result<bool> {
        Ok(self.get("male") != &json!(false))
    }
    fn music(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["music", id]));
        Ok(())
    }
    fn audio(&mut self, id: i32, delay: i32, loops: i32) -> Result<()> {
        self.emit(json!(["audio", id, delay, loops]));
        Ok(())
    }
    fn kotlin_random(&mut self, from: i32, until: i32) -> Result<i32> {
        self.emit(json!(["kotlinRandom", from, until]));
        let d = self.state["kdraws"]
            .as_array()
            .and_then(|a| a.get(self.draws))
            .map_or(0, |v| {
                self.draws += 1;
                v.as_i64().unwrap() as i32
            });
        Ok(from + d)
    }
    fn zone_register(&mut self, name: &str, overlappable: bool, borders: [i32; 5]) -> Result<()> {
        self.emit(json!(["zoneRegister", name, overlappable, borders]));
        Ok(())
    }
    fn zone_configure(&mut self, class: &str) -> Result<()> {
        self.emit(json!(["zoneConfigure", class]));
        Ok(())
    }
}

fn node(v: &Value) -> Option<Node<E>> {
    if v.is_null() {
        return None;
    }
    let n = |a: &Value, k: usize| a[k].as_i64().unwrap() as i32;
    Some(if let Some(s) = v.get("scenery") {
        Node::Scenery([n(s, 0), n(s, 1), n(s, 2), n(s, 3)])
    } else if let Some(i) = v.get("npc") {
        Node::Npc(E::Npc(i.as_u64().unwrap() as usize))
    } else if let Some(i) = v.get("item") {
        Node::Item(n(i, 0), n(i, 1))
    } else if v.get("player").is_some() {
        Node::Player
    } else {
        panic!("unknown node {v}")
    })
}
fn entity(v: &Value) -> E {
    match node(v) {
        Some(Node::Npc(e)) => e,
        Some(Node::Player) => E::Player,
        other => panic!("not an entity: {other:?}"),
    }
}

fn failure(e: Error) -> Value {
    json!(match e {
        Error::Null => "Null".to_string(),
        Error::ClassCast => "ClassCast".into(),
        Error::Index => "Index".into(),
        Error::NumberFormat => "NumberFormat".into(),
        Error::InvalidItem =>
            "java.lang.IllegalStateException: Invalid value passed for item".into(),
        Error::NoSuchElement => "java.util.NoSuchElementException: Collection is empty.".into(),
        Error::IllegalState(m) => format!("java.lang.IllegalStateException: {m}"),
        Error::Binding(s) => panic!("binding error in a replay: {s}"),
    })
}

fn i(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let none = || Ok(json!("none"));
    Ok(match op["op"].as_str().unwrap() {
        "define" => {
            match op["class"].as_str().unwrap() {
                "seerlock" => sh::define_seer_lock(w)?,
                "seers" => sh::define_seers(w)?,
                "hunter" => tl::define_hunter(w)?,
                _ => tl::define_tft(w)?,
            }
            Value::Null
        }
        "on" => {
            let key = format!("on:{}:{}", i(op, "id"), op["option"].as_str().unwrap());
            let Some(&l) = w.handlers.get(&key) else {
                return none();
            };
            let n = node(&op["node"]).expect("a node");
            json!(tl::on(w, l, &n)?)
        }
        "use" => {
            let key = format!("use:{}:{}", i(op, "used"), i(op, "with"));
            let Some(&l) = w.handlers.get(&key) else {
                return none();
            };
            let (u, n) = (
                node(&op["usedNode"]).expect("a used node"),
                node(&op["node"]).expect("a node"),
            );
            json!(tl::use_with(w, l, &u, &n)?)
        }
        "pulse" => {
            let k = i(op, "index") as usize;
            if k >= w.pulses.len() {
                return none();
            }
            let mut p = w.pulses[k].clone();
            let r = tl::pulse(w, &mut p);
            w.pulses[k] = p;
            json!(r?)
        }
        "script" => {
            let k = i(op, "index") as usize;
            if k >= w.scripts.len() {
                return none();
            }
            let c = w.scripts[k].clone();
            json!(tl::concert(w, &c, i(op, "stage"))?)
        }
        "file" => {
            let Some(mut f) = w.file.take() else {
                return none();
            };
            let r = tl::file(w, &mut f, i(op, "button"));
            let stage = f.stage;
            if w.file.is_none() {
                w.file = Some(f);
            }
            r?;
            json!(stage)
        }
        "action" => {
            let Some(a) = w.action.take() else {
                return none();
            };
            tl::action(w, a)?;
            Value::Null
        }
        "ifaceOpen" | "ifaceClose" | "ifaceButton" => {
            let key = match op["op"].as_str().unwrap() {
                "ifaceOpen" => "open:298",
                "ifaceClose" => "close:298",
                _ => "button:298",
            };
            let Some(&l) = w.iface.get(key) else {
                return none();
            };
            json!(match l {
                IfaceLambda::Open => sh::lock_open(w)?,
                IfaceLambda::Close => {
                    let p = tl::World::player(w);
                    sh::lock_close(&mut |k| tl::World::remove_attribute(w, &p, k))?
                }
                IfaceLambda::Button => sh::lock_button(w, i(op, "button"))?,
            })
        }
        "zone" => {
            let call = op["call"].as_str().unwrap();
            if call == "new" {
                tl::zone_new(w)?;
                w.zone = true;
                return Ok(Value::Null);
            }
            if !w.zone {
                return none();
            }
            let who = (!op["who"].is_null()).then(|| entity(&op["who"]));
            json!(if call == "enter" {
                tl::zone_enter(w, who.as_ref())?
            } else {
                tl::zone_leave(w, who.as_ref())?
            })
        }
        "kCreate" => {
            tl::session_create(w)?;
            Value::Null
        }
        "kStart" => {
            tl::session_start(w)?;
            Value::Null
        }
        "kClose" => {
            tl::session_close(w)?;
            Value::Null
        }
        "kNew" | "kConstruct" => {
            if op["op"] == "kConstruct" {
                koschei(w, op)?;
            }
            let e = tl::koschei_new(w, i(op, "id"), loc(&op["at"]), false)?;
            World::name(&e)
        }
        "kInit" => {
            let n = koschei(w, op)?;
            tl::koschei_init(w, &n)?;
            Value::Null
        }
        "kTick" => {
            let n = koschei(w, op)?;
            tl::koschei_tick(w, &n)?;
            Value::Null
        }
        "kStartDeath" => {
            let n = koschei(w, op)?;
            tl::koschei_start_death(w, &n, &entity(&op["killer"]))?;
            Value::Null
        }
        "kImpact" => {
            let n = koschei(w, op)?;
            tl::koschei_send_impact(w, &n)?;
            Value::Null
        }
        "kAttackable" => {
            let n = koschei(w, op)?;
            json!(tl::koschei_attackable(w, &n, &entity(&op["entity"]))?)
        }
        "kSelect" => {
            let n = koschei(w, op)?;
            json!(tl::koschei_select(w, &n, &entity(&op["target"]))?)
        }
        "kIds" => {
            koschei(w, op)?;
            json!(tl::KOSCHEI_IDS)
        }
        "kType" => {
            let n = koschei(w, op)?;
            let ty = tl::World::koschei(w, &n)?.ty;
            ty.map_or(Value::Null, |t| json!(t.name()))
        }
        "dNew" => World::name(&tl::draugen_new(w)?),
        "dInit" => {
            let n = draugen(w, op)?;
            tl::draugen_init(w, &n)?;
            Value::Null
        }
        "dTick" => {
            let n = draugen(w, op)?;
            tl::draugen_tick(w, &n)?;
            Value::Null
        }
        "dDeath" => {
            let n = draugen(w, op)?;
            tl::draugen_death(w, &n, &entity(&op["killer"]))?;
            Value::Null
        }
        "drinking" => {
            let npc = op["npc"].as_u64().map(|k| E::Npc(k as usize));
            let low = op["low"].as_bool();
            w.pulses.push(Pulse::Drinking {
                npc,
                low,
                counter: 0,
            });
            json!(w.pulses.len() - 1)
        }
        "move" => {
            w.location = loc(&op["at"]);
            Value::Null
        }
        "lifepoints" => {
            w.lifepoints = i(op, "value");
            Value::Null
        }
        other => panic!("unknown op {other}"),
    })
}

/// `(KoscheiNPC) W.npcs.get(npc)`.
fn koschei(w: &mut World, op: &Value) -> Result<E> {
    let k = op["npc"].as_u64().unwrap() as usize;
    if w.npcs[k].koschei.is_none() {
        return Err(Error::ClassCast);
    }
    Ok(E::Npc(k))
}
/// `(Draugen) W.npcs.get(npc)`.
fn draugen(w: &mut World, op: &Value) -> Result<E> {
    let k = op["npc"].as_u64().unwrap() as usize;
    if !w.npcs[k].draugen {
        return Err(Error::ClassCast);
    }
    Ok(E::Npc(k))
}

/// Replays one case: its `expected` as the native side makes it.
pub fn replay(case: &Value) -> Value {
    let mut w = World::new(&case["state"]);
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let r = step(&mut w, op);
        let trace = Value::Array(std::mem::take(&mut w.trace));
        out.push(match r {
            Ok(v) => json!({"result": v, "trace": trace}),
            Err(e) => json!({"throws": failure(e), "trace": trace}),
        });
    }
    Value::Array(out)
}
