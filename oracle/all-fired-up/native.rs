//! The native side of the All Fired Up corpus: replays one case's
//! operations over `world::all_fired_up` with a recording host that answers
//! from the case's declared state, as the oracle's adapters do
//! (oracle/all-fired-up).
use rs09_server::world::all_fired_up::{
    self as afu, Beacon, Error, Expr, Held, Level, Loc, Quest, QuestFile, Result, Roald, Script,
    Speaker, Tender,
};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};

enum Dlg {
    Tender(Tender),
    Roald(Roald),
}

#[derive(Default)]
struct Player {
    name: String,
    at: Loc,
    levels: HashMap<i32, i32>,
    held: [BTreeMap<i32, i32>; 3],
    attributes: BTreeMap<String, Value>,
    varbits: BTreeMap<i32, i32>,
    quests: BTreeMap<i32, i32>,
    requirements: Vec<String>,
    script: Option<Script>,
    timer: Option<[i32; 14]>,
    dialogue: Option<Dlg>,
}

struct World<'a> {
    state: &'a Value,
    trace: Vec<Value>,
    players: Vec<Player>,
    booted: bool,
    closed: bool,
}

fn loc(l: Loc) -> Value {
    json!([l[0], l[1], l[2]])
}
fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}
fn ints(v: &Value) -> BTreeMap<i32, i32> {
    v.as_object()
        .map(|o| {
            o.iter()
                .map(|(k, v)| (k.parse().unwrap(), v.as_i64().unwrap() as i32))
                .collect()
        })
        .unwrap_or_default()
}
fn key(k: &str) -> &str {
    k.strip_prefix("/save:").unwrap_or(k)
}
fn ordinal(q: Quest) -> i32 {
    match q {
        Quest::AllFiredUp => 143,
        Quest::TheLostTribe => 70,
        Quest::PriestInPeril => 85,
        Quest::ShieldOfArrav => 16,
    }
}
fn held_index(h: Held) -> usize {
    match h {
        Held::Inventory => 0,
        Held::Bank => 1,
        Held::Equipment => 2,
    }
}

impl World<'_> {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn who(&self, p: usize) -> String {
        self.players[p].name.clone()
    }
}

impl afu::Host for World<'_> {
    type P = usize;
    fn level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        Ok(*self.players[*p].levels.get(&skill).unwrap_or(&1))
    }
    fn static_level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        self.level(p, skill)
    }
    fn location(&mut self, p: &usize) -> Result<Loc> {
        Ok(self.players[*p].at)
    }
    fn amount(&mut self, p: &usize, held: Held, id: i32) -> Result<i32> {
        Ok(*self.players[*p].held[held_index(held)]
            .get(&id)
            .unwrap_or(&0))
    }
    fn remove(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let have = *self.players[*p].held[0].get(&id).unwrap_or(&0);
        let ok = have >= amount;
        if ok {
            self.players[*p].held[0].insert(id, have - amount);
        }
        let w = self.who(*p);
        self.emit(json!(["remove", w, "inventory", id, amount, ok]));
        Ok(ok)
    }
    fn add(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let ok = self.state["inventoryFull"] != json!(true);
        if ok {
            *self.players[*p].held[0].entry(id).or_insert(0) += amount;
        }
        let w = self.who(*p);
        self.emit(json!(["add", w, "inventory", id, amount, ok]));
        Ok(ok)
    }
    fn ground_create(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["groundCreate", w, id, amount]));
        Ok(())
    }
    fn item_message(&mut self, p: &usize, id: i32, lines: &[&str]) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["itemMessage", w, id, lines]));
        Ok(())
    }
    fn quest_finish(&mut self, p: &usize, quest: Quest) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["questFinish", w, quest.name()]));
        Ok(())
    }
    fn attribute_int(&mut self, p: &usize, k: &str) -> Result<Option<i32>> {
        Ok(self.players[*p]
            .attributes
            .get(key(k))
            .map(|v| v.as_i64().unwrap() as i32))
    }
    fn attribute_bool(&mut self, p: &usize, k: &str) -> Result<Option<bool>> {
        Ok(self.players[*p]
            .attributes
            .get(key(k))
            .map(|v| v.as_bool().unwrap()))
    }
    fn set_attribute_int(&mut self, p: &usize, k: &str, value: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["setAttribute", w, k, value]));
        self.players[*p]
            .attributes
            .insert(key(k).into(), json!(value));
        Ok(())
    }
    fn set_attribute_bool(&mut self, p: &usize, k: &str, value: bool) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["setAttribute", w, k, value]));
        self.players[*p]
            .attributes
            .insert(key(k).into(), json!(value));
        Ok(())
    }
    fn remove_attribute(&mut self, p: &usize, k: &str) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["removeAttribute", w, k]));
        self.players[*p].attributes.remove(key(k));
        Ok(())
    }
    fn varbit(&mut self, p: &usize, id: i32) -> Result<i32> {
        Ok(*self.players[*p].varbits.get(&id).unwrap_or(&0))
    }
    fn set_varbit(&mut self, p: &usize, id: i32, value: i32, save: bool) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["varbit", w, id, value, save]));
        self.players[*p].varbits.insert(id, value);
        Ok(())
    }
    fn quest_stage(&mut self, p: &usize, quest: Quest) -> Result<i32> {
        Ok(*self.players[*p].quests.get(&ordinal(quest)).unwrap_or(&0))
    }
    fn set_quest_stage(&mut self, p: &usize, quest: Quest, stage: i32) -> Result<()> {
        let old = self.quest_stage(p, quest)?;
        let w = self.who(*p);
        if old < stage {
            self.emit(json!(["questStage", w, quest.name(), stage]));
            self.players[*p].quests.insert(ordinal(quest), stage);
        } else {
            self.emit(json!(["questStageWarning", w, quest.name(), old, stage]));
        }
        Ok(())
    }
    fn sync_quest_tab(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["syncTab", w]));
        Ok(())
    }
    fn has_requirement(&mut self, p: &usize, quest: Quest) -> Result<bool> {
        let met = self.players[*p]
            .requirements
            .iter()
            .any(|r| r == quest.name());
        let w = self.who(*p);
        self.emit(json!(["hasRequirement", w, quest.name(), true, met]));
        Ok(met)
    }
    fn debug(&mut self, p: &usize, text: &str) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["debug", w, text]));
        Ok(())
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["message", w, text]));
        Ok(())
    }
    fn dialogue(&mut self, p: &usize, lines: &[String]) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["dialogue", w, lines]));
        Ok(())
    }
    fn entity_dialogue(
        &mut self,
        p: &usize,
        who: Speaker,
        expression: Option<Expr>,
        lines: &[&str],
    ) -> Result<()> {
        let w = self.who(*p);
        let speaker = match who {
            Speaker::Player => w.clone(),
            Speaker::Npc(id) => format!("npc:{id}"),
        };
        self.emit(json!([
            "entityDialogue",
            w,
            speaker,
            expression.map(Expr::name),
            lines
        ]));
        Ok(())
    }
    fn options(&mut self, p: &usize, title: &str, options: &[&str]) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["options", w, title, options]));
        Ok(())
    }
    fn close(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["close", w]));
        self.closed = true;
        Ok(())
    }
    fn shown_npc(&mut self, _: &usize, id: i32) -> Result<()> {
        self.emit(json!(["shownNpc", format!("npc:{id}")]));
        Ok(())
    }
    fn load_file(&mut self, p: &usize, class: &str) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["loadFile", w, class]));
        Ok(())
    }
    fn quest_file_handle(
        &mut self,
        _: &usize,
        file: QuestFile,
        stage: i32,
        button: i32,
    ) -> Result<()> {
        let row = match file {
            QuestFile::Arrav => json!(["fileHandle", file.class(), stage, button]),
            QuestFile::AllFiredUp(q) | QuestFile::PriestInPeril(q) => {
                json!(["fileHandle", file.class(), q, stage, button])
            }
        };
        self.emit(row);
        Ok(())
    }
    fn lock(&mut self, p: &usize, ticks: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["lock", w, ticks]));
        Ok(())
    }
    fn animate(&mut self, p: &usize, anim: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["animate", w, anim]));
        Ok(())
    }
    fn animation_duration(&mut self, anim: i32) -> Result<i32> {
        Ok(self.state["durations"][anim.to_string()]
            .as_i64()
            .map_or(1, |v| v as i32))
    }
    fn queue_script(&mut self, p: &usize, delay: i32, script: Script) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["queueScript", w, delay, "SOFT", false]));
        self.players[*p].script = Some(script);
        Ok(())
    }
    fn delay_script(&mut self, p: &usize, ticks: i32) -> Result<bool> {
        let w = self.who(*p);
        self.emit(json!(["delayScript", w, ticks]));
        Ok(false)
    }
    fn stop_executing(&mut self, p: &usize) -> Result<bool> {
        let w = self.who(*p);
        self.emit(json!(["stopExecuting", w]));
        Ok(true)
    }
    fn add_experience(&mut self, p: &usize, skill: i32, xp: f64) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["xp", w, skill, bits(xp)]));
        Ok(())
    }
    fn timer(&mut self, p: &usize) -> Result<Option<[i32; 14]>> {
        Ok(self.players[*p].timer)
    }
    fn start_timer(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["startTimer", w, "AFUTimer"]));
        self.players[*p].timer = Some([0; 14]);
        Ok(())
    }
    fn set_timer(&mut self, p: &usize, ticks: [i32; 14]) -> Result<()> {
        self.players[*p].timer = Some(ticks);
        Ok(())
    }
    fn force_movement(
        &mut self,
        p: &usize,
        start: Loc,
        destination: Loc,
        start_anim: i32,
        anim: i32,
        direction: &str,
        speed: i32,
    ) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!([
            "forceMovement",
            w,
            loc(start),
            loc(destination),
            start_anim,
            anim,
            direction,
            speed
        ]));
        Ok(())
    }
    fn force_end_animation(&mut self, p: &usize, anim: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["forceEndAnimation", w, anim]));
        Ok(())
    }
    fn log(&mut self, origin: &str, level: Level, text: &str) -> Result<()> {
        let level = match level {
            Level::Warn => "WARN",
            Level::Err => "ERR",
        };
        self.emit(json!(["log", origin, level, text]));
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Ok(self.state["names"][id.to_string()]
            .as_str()
            .unwrap_or("null")
            .to_owned())
    }
}

fn snapshot(w: &World<'_>, p: usize) -> Value {
    let pl = &w.players[p];
    let ints = |m: &BTreeMap<i32, i32>, skip_zero: bool| {
        let mut o = Map::new();
        for (k, v) in m {
            if !skip_zero || *v != 0 {
                o.insert(k.to_string(), json!(v));
            }
        }
        Value::Object(o)
    };
    let attributes: Map<String, Value> = pl.attributes.clone().into_iter().collect();
    json!({
        "varbits": ints(&pl.varbits, false),
        "attributes": attributes,
        "quests": ints(&pl.quests, false),
        "inventory": ints(&pl.held[0], true),
        "timer": pl.timer.is_some(),
        "dialogue": pl.dialogue.as_ref().map(|d| match d {
            Dlg::Tender(_) => "BeaconTenderDialogue",
            Dlg::Roald(_) => "KingRoaldDialogue",
        }),
    })
}

fn timer_snapshot(t: &[i32; 14]) -> Value {
    json!({
        "beacons": t.to_vec(),
        "lit": afu::lit_beacons(t),
        "bonus": bits(afu::bonus_experience(t)),
    })
}

fn step(w: &mut World<'_>, op: &Value) -> Result<Value> {
    let p = op["player"].as_u64().unwrap_or(0) as usize;
    let at = |v: &Value| -> Loc {
        [
            v[0].as_i64().unwrap() as i32,
            v[1].as_i64().unwrap() as i32,
            v[2].as_i64().unwrap() as i32,
        ]
    };
    match op["op"].as_str().unwrap() {
        "boot" => {
            w.emit(json!(["listen", null, "SCENERY", ["add-logs", "light"]]));
            w.emit(json!(["listen", afu::REPAIR_IDS, "SCENERY", ["repair"]]));
            w.emit(json!(["listen", afu::CLIMB_IDS, "SCENERY", ["climb"]]));
            w.booted = true;
            Ok(Value::Null)
        }
        "interact" => {
            let id = op["id"].as_i64().unwrap() as i32;
            let option = op["option"].as_str().unwrap().to_lowercase();
            let target = at(&op["at"]);
            if !w.booted || op["type"] != "SCENERY" {
                return Ok(json!("none"));
            }
            let r = if option == "repair" && afu::REPAIR_IDS.contains(&id) {
                afu::repair_option(w, &p)?
            } else if option == "climb" && afu::CLIMB_IDS.contains(&id) {
                afu::climb_option(w, &p, target)?
            } else if option == "add-logs" || option == "light" {
                afu::beacon_option(w, &p, target)?
            } else {
                return Ok(json!("none"));
            };
            Ok(json!(r))
        }
        "script" => {
            let Some(script) = w.players[p].script else {
                return Ok(json!("none"));
            };
            let stage = op["stage"].as_i64().unwrap() as i32;
            let done = afu::script(w, &p, script, stage)?;
            if done {
                w.players[p].script = None;
            }
            Ok(json!(done))
        }
        "talk" => {
            let npc = op["npc"].as_i64().unwrap() as i32;
            if !w.booted {
                return Ok(json!(false));
            }
            w.closed = false;
            let opened = if afu::TENDER_IDS.contains(&npc) {
                let mut d = Tender::default();
                let r = afu::tender_open(w, &p, &mut d, npc);
                w.players[p].dialogue = Some(Dlg::Tender(d));
                r?
            } else if afu::ROALD_IDS.contains(&npc) {
                let mut d = Roald::default();
                let r = afu::roald_open(w, &p, &mut d, npc);
                w.players[p].dialogue = Some(Dlg::Roald(d));
                r?
            } else {
                return Ok(json!(false));
            };
            if !opened || w.closed {
                w.players[p].dialogue = None;
            }
            Ok(json!(opened))
        }
        "handle" => {
            let Some(mut d) = w.players[p].dialogue.take() else {
                return Ok(json!("none"));
            };
            let button = op["button"].as_i64().unwrap() as i32 - 1;
            w.closed = false;
            let closing = match &d {
                Dlg::Tender(t) => t.stage == afu::END_DIALOGUE,
                Dlg::Roald(r) => r.closing(),
            };
            if closing {
                let name = w.who(p);
                w.emit(json!(["endClose", name]));
                w.emit(json!(["close", name]));
                return Ok(Value::Null);
            }
            let result = match &mut d {
                Dlg::Tender(t) => afu::tender_handle(w, &p, t, button).map(|b| json!(b)),
                Dlg::Roald(r) => afu::roald_handle(w, &p, r, button).map(|b| json!(b)),
            };
            if !w.closed {
                w.players[p].dialogue = Some(d);
            }
            result
        }
        "timerRun" => {
            let Some(mut t) = w.players[p].timer else {
                return Ok(json!("none"));
            };
            let r = afu::timer_run(w, &p, &mut t);
            w.players[p].timer = Some(t);
            Ok(json!(r?))
        }
        "timerAdd" => {
            let Some(mut t) = w.players[p].timer else {
                return Ok(json!("none"));
            };
            let r = afu::add_time(
                &mut t,
                op["index"].as_i64().unwrap() as i32,
                op["logs"].as_i64().unwrap() as i32,
                op["num"].as_i64().unwrap() as i32,
            );
            w.players[p].timer = Some(t);
            r?;
            Ok(Value::Null)
        }
        "timerParse" => {
            let mut t = [0; 14];
            for (i, v) in op["beacons"].as_array().unwrap().iter().enumerate() {
                t[i] = v.as_i64().unwrap() as i32;
            }
            w.players[p].timer = Some(t);
            Ok(Value::Null)
        }
        "timer" => Ok(w.players[p]
            .timer
            .as_ref()
            .map_or(json!("none"), timer_snapshot)),
        "beacon" => {
            let b = afu::for_location(w, at(&op["at"]))?;
            let s = afu::state(w, &p, b)?;
            Ok(json!({"beacon": b.name(), "state": afu::STATES[s as usize]}))
        }
        "repaired" => {
            let b = Beacon::for_name(op["beacon"].as_str().unwrap()).unwrap();
            Ok(json!(afu::is_repaired(w, &p, b)?))
        }
        "player" => Ok(snapshot(w, p)),
        other => panic!("unknown op {other}"),
    }
}

/// Every operation's result and trace, as the oracle writes them.
pub fn replay(case: &Value) -> Value {
    let state = &case["state"];
    let players = state["players"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            let a = &s["at"];
            Player {
                name: s["name"].as_str().unwrap().into(),
                at: [
                    a[0].as_i64().unwrap() as i32,
                    a[1].as_i64().unwrap() as i32,
                    a[2].as_i64().unwrap() as i32,
                ],
                levels: ints(&s["levels"]).into_iter().collect(),
                held: [
                    ints(&s["inventory"]),
                    ints(&s["bank"]),
                    ints(&s["equipment"]),
                ],
                attributes: s["attributes"]
                    .as_object()
                    .map(|o| o.clone().into_iter().collect())
                    .unwrap_or_default(),
                varbits: ints(&s["varbits"]),
                quests: ints(&s["quests"]),
                requirements: s["requirements"]
                    .as_array()
                    .map(|a| a.iter().map(|r| r.as_str().unwrap().into()).collect())
                    .unwrap_or_default(),
                ..Player::default()
            }
        })
        .collect();
    let mut w = World {
        state,
        trace: vec![],
        players,
        booted: false,
        closed: false,
    };
    let mut out = vec![];
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let result = step(&mut w, op);
        let trace = std::mem::take(&mut w.trace);
        out.push(match result {
            Ok(v) => json!({"result": v, "trace": trace}),
            Err(Error::Null) => json!({"throws": "Null", "trace": trace}),
            Err(Error::Index) => json!({"throws": "Index", "trace": trace}),
            Err(Error::Binding(e)) => json!({"throws": e, "trace": trace}),
        });
    }
    Value::Array(out)
}
