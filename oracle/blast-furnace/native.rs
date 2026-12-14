//! Replays fixtures/blast-furnace over `world::blast_furnace` with a
//! recording host that answers as the oracle's adapters do (oracle/blast-furnace).
use rs09_server::world::blast_furnace::{
    self as bf, BlastState, Dialogue, Error, Furnace, Host, Loc, OreContainer, PulseKind, Random,
    Registration, Result,
};
use rs09_server::world::smelting::BARS;
use serde_json::{Value, json};
use std::collections::BTreeMap;

type F = Furnace<String, String>;

struct World {
    state: Value,
    trace: Vec<Value>,
    npcs: i32,
    next_pulse: String,
    pulses: BTreeMap<String, (String, PulseKind)>,
    force: Option<(String, PulseKind)>,
    dialogue: Option<(String, Dialogue)>,
    /// The listener's PUMP_SCENERY and PEDAL_SCENERY ids, read at class init.
    cached: BTreeMap<String, i32>,
}

fn key(at: Loc) -> String {
    format!("{},{},{}", at[0], at[1], at[2])
}

fn int(v: &Value) -> i32 {
    v.as_i64()
        .map(|n| n as i32)
        .unwrap_or_else(|| v.as_f64().unwrap() as i32)
}

impl World {
    fn emit(&mut self, v: Value) {
        self.trace.push(v);
    }
    fn player(&mut self, p: &str) -> &mut Value {
        &mut self.state["players"][p]
    }
    fn level_of(&mut self, p: &str, kind: &str, skill: i32) -> i32 {
        self.player(p)[kind].get(skill.to_string()).map_or(1, int)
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
            if left == 0 {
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
    fn draw(&mut self) -> Value {
        let draws = self.state["random"].as_array_mut().unwrap();
        assert!(!draws.is_empty(), "no declared draw");
        draws.remove(0)
    }
}

impl Random for World {
    fn random(&mut self, bound: i32) -> Result<i32> {
        let v = self.draw();
        let value = match v {
            Value::Bool(b) => i32::from(b),
            v => int(&v),
        };
        self.emit(json!(["draw", bound, value]));
        Ok(value)
    }
    fn next_bool(&mut self) -> Result<bool> {
        let v = self.draw();
        let value = match v {
            Value::Bool(b) => b,
            v => int(&v) != 0,
        };
        self.emit(json!(["drawBool", value]));
        Ok(value)
    }
}

impl Host for World {
    type P = String;
    type N = String;
    fn uid(&mut self, p: &String) -> Result<i32> {
        Ok(int(&self.player(p)["uid"]))
    }
    fn location(&mut self, p: &String) -> Result<Loc> {
        let l = &self.player(p)["loc"];
        Ok([int(&l[0]), int(&l[1]), int(&l[2])])
    }
    fn varbit(&mut self, p: &String, id: i32) -> Result<i32> {
        Ok(self.player(p)["varbits"].get(id.to_string()).map_or(0, int))
    }
    fn set_varbit(&mut self, p: &String, id: i32, value: i32, save: bool) -> Result<()> {
        let player = self.player(p);
        if player["varbits"].is_null() {
            player["varbits"] = json!({});
        }
        player["varbits"][id.to_string()] = json!(value);
        self.emit(json!(["varbit", p, id, value, save]));
        Ok(())
    }
    fn static_level(&mut self, p: &String, skill: i32) -> Result<i32> {
        Ok(self.level_of(p, "static", skill))
    }
    fn level(&mut self, p: &String, skill: i32) -> Result<i32> {
        Ok(self.level_of(p, "levels", skill))
    }
    fn reward_xp(&mut self, p: &String, skill: i32, amount: f64) -> Result<()> {
        self.emit(json!(["xp", p, skill, amount]));
        Ok(())
    }
    fn free_slots(&mut self, p: &String) -> Result<i32> {
        Ok(self.free(p))
    }
    fn inventory(&mut self, p: &String) -> Result<Vec<Option<(i32, i32)>>> {
        Ok(self
            .slots(p)
            .iter()
            .map(|s| (!s.is_null()).then(|| (int(&s[0]), int(&s[1]))))
            .collect())
    }
    fn in_inventory(&mut self, p: &String, id: i32, amount: i32) -> Result<bool> {
        Ok(self.total(p, id) >= amount)
    }
    fn in_equipment(&mut self, p: &String, id: i32) -> Result<bool> {
        Ok(self.player(p)["equip"]
            .as_array()
            .is_some_and(|e| e.iter().any(|v| int(v) == id)))
    }
    fn remove_item(&mut self, p: &String, id: i32, amount: i32) -> Result<bool> {
        let ok = self.inv_remove(p, id, amount);
        self.emit(json!(["removeItem", p, id, amount, ok]));
        Ok(ok)
    }
    fn add_item(&mut self, p: &String, id: i32, amount: i32) -> Result<bool> {
        let ok = self.inv_add(p, id, amount);
        self.emit(json!(["addItem", p, id, amount, ok]));
        Ok(ok)
    }
    fn add_item_or_drop(&mut self, p: &String, id: i32) -> Result<()> {
        let ok = self.inv_add(p, id, 1);
        self.emit(json!(["addItemOrDrop", p, id, 1, ok]));
        Ok(())
    }
    fn message(&mut self, p: &String, text: &str) -> Result<()> {
        self.emit(json!(["message", p, text]));
        Ok(())
    }
    fn send_dialogue(&mut self, p: &String, text: &str) -> Result<()> {
        self.emit(json!(["dialogue", p, text]));
        Ok(())
    }
    fn teleport(&mut self, p: &String, to: Loc) -> Result<()> {
        self.emit(json!(["teleport", p, to]));
        Ok(())
    }
    fn animate(&mut self, p: &String, anim: i32) -> Result<()> {
        self.emit(json!(["animate", p, anim]));
        Ok(())
    }
    fn reset_animator(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["resetAnimator", p]));
        Ok(())
    }
    fn face(&mut self, p: &String, at: Loc) -> Result<()> {
        self.emit(json!(["face", p, at]));
        Ok(())
    }
    fn lock(&mut self, p: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", p, ticks]));
        Ok(())
    }
    fn lock_interactions(&mut self, p: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["lockInteractions", p, ticks]));
        Ok(())
    }
    fn clear_pulses(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["clearPulses", p]));
        Ok(())
    }
    fn impact(&mut self, p: &String, amount: i32) -> Result<()> {
        self.emit(json!(["impact", p, amount]));
        Ok(())
    }
    fn max_lifepoints(&mut self, p: &String) -> Result<i32> {
        Ok(int(&self.player(p)["maxLp"]))
    }
    fn run_energy(&mut self, p: &String) -> Result<f64> {
        Ok(self.player(p)["energy"].as_f64().unwrap())
    }
    fn set_run_energy(&mut self, p: &String, energy: f64) -> Result<()> {
        self.player(p)["energy"] = json!(energy);
        self.emit(json!(["runEnergy", p, energy]));
        Ok(())
    }
    fn world_ticks(&mut self) -> Result<i32> {
        Ok(int(&self.state["ticks"]))
    }
    fn open_interface(&mut self, p: &String, id: i32) -> Result<()> {
        self.emit(json!(["openInterface", p, id]));
        Ok(())
    }
    fn animate_interface(&mut self, p: &String, iface: i32, child: i32, anim: i32) -> Result<()> {
        self.emit(json!(["animateInterface", p, iface, child, anim]));
        Ok(())
    }
    fn open_dialogue(&mut self, p: &String, dialogue: Dialogue) -> Result<()> {
        match dialogue {
            Dialogue::Door(fee) => self.emit(json!(["openDialogue", p, "Door", fee])),
            Dialogue::Belt => self.emit(json!(["openDialogue", p, "Belt"])),
        }
        self.dialogue = Some((p.clone(), dialogue));
        Ok(())
    }
    fn submit_pulse(&mut self, p: &String, pulse: PulseKind) -> Result<()> {
        let label = self.next_pulse.clone();
        self.emit(json!(["submitPulse", p, label]));
        self.pulses.insert(label, (p.clone(), pulse));
        Ok(())
    }
    fn force_move(&mut self, p: &String, to: Loc, then: PulseKind) -> Result<()> {
        let start = self.location(p)?;
        self.emit(json!(["forceMove", p, start, to, 0, 30]));
        self.force = Some((p.clone(), then));
        Ok(())
    }
    fn timer_active(&mut self, p: &String) -> Result<bool> {
        Ok(self.player(p)["timer"] == json!(true))
    }
    fn register_timer(&mut self, p: &String) -> Result<()> {
        self.emit(json!([
            "registerTimer",
            p,
            bf::TIMER,
            bf::FEE_ENTRANCE_DURATION
        ]));
        Ok(())
    }
    fn scenery_id(&mut self, at: Loc) -> Result<Option<i32>> {
        Ok(self.state["scenery"].get(key(at)).map(int))
    }
    fn replace_scenery(&mut self, at: Loc, id: i32) -> Result<()> {
        self.state["scenery"][key(at)] = json!(id);
        self.emit(json!(["replaceScenery", at, id, -1]));
        Ok(())
    }
    fn animate_scenery(&mut self, at: Loc, anim: i32) -> Result<()> {
        self.emit(json!(["animateScenery", at, anim]));
        Ok(())
    }
    fn remove_scenery(&mut self, at: Loc) -> Result<()> {
        self.state["scenery"]
            .as_object_mut()
            .unwrap()
            .remove(&key(at));
        self.emit(json!(["removeScenery", at]));
        Ok(())
    }
    fn add_scenery(&mut self, at: Loc) -> Result<()> {
        let id = self.cached[&key(at)];
        self.state["scenery"][key(at)] = json!(id);
        self.emit(json!(["addScenery", at, id]));
        Ok(())
    }
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<String> {
        let label = format!("npc{}", self.npcs);
        self.npcs += 1;
        self.emit(json!(["npc", label, id, at, false]));
        Ok(label)
    }
    fn npc_clear(&mut self, n: &String) -> Result<()> {
        self.emit(json!(["npcClear", n]));
        Ok(())
    }
    fn npc_teleport(&mut self, n: &String, to: Loc) -> Result<()> {
        self.emit(json!(["teleport", n, to]));
        Ok(())
    }
    fn npc_queue_deposit(&mut self, n: &String) -> Result<()> {
        self.emit(json!(["queue", n, 1, "STRONG"]));
        Ok(())
    }
}

impl bf::Chat for World {
    fn chat_topics(&mut self, p: &String, topics: &[(&str, i32)]) -> Result<()> {
        let all: Vec<Value> = topics.iter().map(|(t, s)| json!([t, s, true])).collect();
        self.emit(json!(["topics", p, all]));
        Ok(())
    }
    fn chat_options(&mut self, p: &String, texts: &[&str]) -> Result<()> {
        self.emit(json!(["options", p, texts]));
        Ok(())
    }
    fn chat_end(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["end", p]));
        Ok(())
    }
}

const STATE_FIELDS: [&str; 10] = [
    "disableBreaking",
    "forceBreaking",
    "potPipeBroken",
    "pumpPipeBroken",
    "beltBroken",
    "cogBroken",
    "ticksElapsed",
    "stoveTemp",
    "furnaceTemp",
    "cokeInStove",
];

fn state_json(s: &BlastState) -> Value {
    json!({
        "disableBreaking": s.disable_breaking,
        "forceBreaking": s.force_breaking,
        "potPipeBroken": s.pot_pipe_broken,
        "pumpPipeBroken": s.pump_pipe_broken,
        "beltBroken": s.belt_broken,
        "cogBroken": s.cog_broken,
        "ticksElapsed": s.ticks_elapsed,
        "stoveTemp": s.stove_temp,
        "furnaceTemp": s.furnace_temp,
        "cokeInStove": s.coke_in_stove,
    })
}

fn set_state(s: &mut BlastState, name: &str, v: &Value) {
    assert!(STATE_FIELDS.contains(&name), "{name}");
    let b = || v.as_bool().unwrap();
    match name {
        "disableBreaking" => s.disable_breaking = b(),
        "forceBreaking" => s.force_breaking = b(),
        "potPipeBroken" => s.pot_pipe_broken = b(),
        "pumpPipeBroken" => s.pump_pipe_broken = b(),
        "beltBroken" => s.belt_broken = b(),
        "cogBroken" => s.cog_broken = b(),
        "ticksElapsed" => s.ticks_elapsed = int(v),
        "stoveTemp" => s.stove_temp = int(v),
        "furnaceTemp" => s.furnace_temp = int(v),
        _ => s.coke_in_stove = int(v),
    }
}

fn bar(op: &Value) -> usize {
    BARS.iter().position(|b| b.name == op["bar"]).unwrap()
}

fn snapshot(w: &World, f: &F) -> Value {
    let states: serde_json::Map<String, Value> = f
        .states
        .iter()
        .map(|(uid, s)| {
            (
                uid.to_string(),
                json!({"json": bf::state_json(s), "npcs": s.belt.iter().map(|o| o.npc.clone()).collect::<Vec<_>>()}),
            )
        })
        .collect();
    json!({
        "state": state_json(&f.state),
        "players": f.players,
        "states": states,
        "pumper": f.pumper,
        "pedaler": f.pedaler,
        "players.state": w.state["players"],
        "scenery": w.state["scenery"],
    })
}

fn throws(e: Error) -> Value {
    json!(match e {
        Error::Null => "Null",
        Error::Index => "java.lang.IndexOutOfBoundsException",
        Error::Cast => "java.lang.ClassCastException",
        Error::NumberFormat => "java.lang.NumberFormatException",
        Error::Binding(b) => panic!("binding failure: {b}"),
    })
}

/// BlastFurnaceForemanNPC over the adapters: the base tick recorded, a
/// message of MESSAGES recorded as its membership.
impl bf::ForemanHost for World {
    type N = String;
    fn npc_base_tick(&mut self, npc: &String) -> Result<()> {
        self.emit(json!(["npcTick", npc]));
        Ok(())
    }
    fn foreman_message(&mut self) -> Result<usize> {
        Ok(0)
    }
    fn send_chat(&mut self, npc: &String, message: &str, delay: i32) -> Result<()> {
        let text = if bf::FOREMAN_MESSAGES.contains(&message) {
            "MESSAGES"
        } else {
            message
        };
        self.emit(json!(["sendChat", npc, text, delay]));
        Ok(())
    }
}

struct Replay {
    w: World,
    /// The constructed foreman's label.
    foreman: Option<String>,
    f: F,
    container: OreContainer,
    state: BlastState,
    initialized: bool,
}

impl Replay {
    fn op(&mut self, op: &Value) -> Result<Value> {
        let w = &mut self.w;
        let f = &mut self.f;
        let p = op
            .get("player")
            .and_then(|v| v.as_str())
            .unwrap_or("a")
            .to_string();
        let n = |k: &str| int(&op[k]);
        if let Some(t) = op.get("ticks") {
            w.state["ticks"] = t.clone();
        }
        if let Some(k) = op.get("pulseKind") {
            w.next_pulse = k.as_str().unwrap().to_string();
        }
        Ok(match op["op"].as_str().unwrap() {
            "init" => {
                // BlastFurnaceListeners' companion reads the pump's and the
                // pedals' scenery (`!!`).
                for at in [bf::PEDAL_LOC, bf::PUMP_LOC] {
                    let id = w.scenery_id(at)?.ok_or(Error::Null)?;
                    w.cached.insert(key(at), id);
                }
                self.initialized = true;
                Value::Array(
                    bf::registrations()
                        .into_iter()
                        .map(|r| match r {
                            Registration::On(id, scenery, option, _) => {
                                json!(["on", if scenery { "SCENERY" } else { "ITEM" }, id, option])
                            }
                            Registration::UseWith(used, with) => {
                                json!(["useWith", "SCENERY", used, with])
                            }
                            Registration::Dest(id, _) => json!(["dest", "SCENERY", id]),
                            Registration::IfaceOpen(id) => json!(["iface.open", id]),
                            Registration::IfaceClose(id) => json!(["iface.close", id]),
                            Registration::IfaceOn(id) => json!(["iface.on", id]),
                        })
                        .collect(),
                )
            }
            "set" => {
                let k = op["key"].as_str().unwrap().to_string();
                w.player(&p)[k] = op["value"].clone();
                Value::Null
            }
            "furnace.set" => {
                set_state(&mut f.state, op["key"].as_str().unwrap(), &op["value"]);
                Value::Null
            }
            "pumper" => {
                f.pumper = (!op["player"].is_null()).then_some(p);
                Value::Null
            }
            "pedaler" => {
                f.pedaler = (!op["player"].is_null()).then_some(p);
                Value::Null
            }
            "enter" => {
                bf::area_enter(w, f, &p)?;
                Value::Null
            }
            "leave" => {
                bf::area_leave(w, f, &p)?;
                Value::Null
            }
            "tick" => {
                bf::tick(w, f)?;
                Value::Null
            }
            "save" => match bf::save_player(w, f, &p)? {
                Some(s) => json!({ bf::SAVE_KEY: s }),
                None => json!({}),
            },
            "parse" => {
                bf::parse_player(w, f, &p, &op["data"])?;
                Value::Null
            }
            "placeAll" => {
                bf::place_all_ore(w, f, &p, n("id"), op["account"].as_bool().unwrap())?;
                Value::Null
            }
            "addToBelt" => {
                bf::add_ore_to_belt(w, f, &p, n("id"), n("amount"))?;
                Value::Null
            }
            "process" => json!(bf::process_ores(w, f, &p)?),
            "claim" => json!(bf::claim_bars(w, f, &p, bar(op), n("amount"))?),
            "claimVarbits" => {
                bf::player_state(w, f, &p)?;
                bf::set_bar_claim_varbits(w, f, &p)?;
                Value::Null
            }
            "cool" => {
                bf::cool_bars(w, f, &p)?;
                Value::Null
            }
            "check" => {
                bf::player_state(w, f, &p)?;
                bf::check_bars(w, &p)?;
                Value::Null
            }
            "enterFurnace" => {
                bf::enter(w, &p, op["paid"].as_bool().unwrap())?;
                Value::Null
            }
            "timer" => json!(bf::timer_run(w, &p)?),
            "handle" => {
                let scenery = op["type"] == "SCENERY";
                match bf::listener(n("id"), scenery, op["option"].as_str().unwrap()) {
                    None => json!("unregistered"),
                    Some(h) => json!(bf::handle(w, f, &p, h)?),
                }
            }
            "use" => {
                let (used, target) = (n("used"), n("target"));
                if target == bf::BELT && bf::VALID_ORES.contains(&used) {
                    json!(bf::ore_on_belt(w, f, &p, used)?)
                } else if used == bf::BUCKET_OF_WATER && bf::DISPENSER.contains(&target) {
                    json!(bf::water_on_dispenser(w, f, &p)?)
                } else {
                    json!("unregistered")
                }
            }
            "dest" => {
                let id = n("id");
                let at = bf::registrations()
                    .into_iter()
                    .find_map(|r| match r {
                        Registration::Dest(i, at) if i == id => Some(at),
                        _ => None,
                    })
                    .unwrap();
                json!(at)
            }
            "arrive" => {
                let (q, kind) = w.force.take().unwrap();
                bf::force_move_arrived(w, &q, kind)?;
                Value::Null
            }
            "pulse" => {
                let (q, kind) = w.pulses[op["kind"].as_str().unwrap()].clone();
                let done = bf::pulse(w, f, &q, kind)?;
                if done {
                    bf::pulse_stop(w, f, &q, kind)?;
                }
                json!(done)
            }
            "stop" => {
                let (q, kind) = w.pulses[op["kind"].as_str().unwrap()].clone();
                bf::pulse_stop(w, f, &q, kind)?;
                Value::Null
            }
            "dialogue" => {
                let (q, dialogue) = w.dialogue.clone().unwrap();
                json!(match dialogue {
                    Dialogue::Door(fee) => bf::door_dialogue(w, &q, fee, n("stage"), n("button"))?,
                    Dialogue::Belt => bf::belt_dialogue(w, f, &q, n("stage"))?,
                })
            }
            "iface.open" => json!(match n("id") {
                bf::BAR_STOCK => bf::open_bar_stock(w, f, &p)?,
                _ => bf::open_gauge(w, &p)?,
            }),
            "iface.close" => json!(bf::close_gauge(w, &p)?),
            "iface.button" => json!(bf::bar_stock_button(w, f, &p, n("button"))?),
            "fee" => json!(bf::entrance_fee(
                op["charos"].as_bool().unwrap(),
                n("level")
            )),
            "barFor" => {
                json!(bf::bar_for_ore(n("id"), n("coal"), n("level")).map(|b| BARS[b].name))
            }
            "neededCoal" => json!(bf::needed_coal(bar(op))),
            "foreman.new" => {
                // The prototype, then construct(id, location): each an NPC
                // labelled in creation order.
                w.npcs += 1;
                let label = format!("npc{}", w.npcs);
                w.npcs += 1;
                self.foreman = Some(label.clone());
                json!([[bf::FOREMAN], label, n("id"), op["loc"]])
            }
            "foreman.tick" => {
                let npc = self.foreman.clone().ok_or(Error::Null)?;
                bf::foreman_tick(w, &npc)?;
                Value::Null
            }
            "npcFor" => json!(bf::npc_for_ore(n("id"))),
            "inside" => json!(bf::inside(w.location(&p)?)),
            "c.addOre" => json!(self.container.add_ore(n("id"), n("amount"))?),
            "c.addCoal" => json!(self.container.add_coal(n("amount"))),
            "c.convert" => json!(self.container.convert_to_bars(n("level"))),
            "c.space" => json!(self.container.available_space(n("id"), n("level"))?),
            "c.take" => json!(
                self.container
                    .take_bars(bar(op), n("amount"))
                    .map(|(i, a)| json!([i, a]))
            ),
            "c.amount" => json!(self.container.ore_amount(n("id"))),
            "c.index" => json!(self.container.index_of(n("id"))),
            "c.amounts" => {
                let m: serde_json::Map<String, Value> = self
                    .container
                    .ore_amounts()
                    .into_iter()
                    .map(|(k, v)| (k.to_string(), json!(v)))
                    .collect();
                Value::Object(m)
            }
            "c.total" => json!(self.container.total_bars()),
            "c.has" => json!(self.container.has_any_ore()),
            "c.json" => self.container.to_json(),
            "c.fromJson" => {
                self.container = OreContainer::from_json(&op["data"])?;
                self.container.to_json()
            }
            "s.tick" => {
                self.state.tick(
                    w,
                    op["pumping"].as_bool().unwrap(),
                    op["pedaling"].as_bool().unwrap(),
                )?;
                state_json(&self.state)
            }
            "s.coke" => {
                self.state.add_coke(n("amount"));
                state_json(&self.state)
            }
            "s.set" => {
                set_state(&mut self.state, op["key"].as_str().unwrap(), &op["value"]);
                state_json(&self.state)
            }
            other => panic!("unknown op {other}"),
        })
    }
}

/// Replays one case: the per-operation results the oracle records.
pub fn replay(case: &Value) -> Value {
    let mut r = Replay {
        w: World {
            state: case["state"].clone(),
            trace: Vec::new(),
            npcs: 0,
            next_pulse: "?".into(),
            pulses: BTreeMap::new(),
            force: None,
            dialogue: None,
            cached: BTreeMap::new(),
        },
        foreman: None,
        f: F::default(),
        container: OreContainer::default(),
        state: BlastState::default(),
        initialized: false,
    };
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
        if r.initialized {
            result.insert("snap".into(), snapshot(&r.w, &r.f));
        }
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
