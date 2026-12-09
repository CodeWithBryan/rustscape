//! The native side of the prayer-altar corpus: replays one case's operations
//! over `world::prayer_altar` with a recording host that answers from the
//! case's declared state, as the oracle's adapters do (oracle/prayer-altar).
use rs09_server::world::prayer_altar::{self as altar, Host, Result};
use serde_json::{Value, json};

struct World<'a> {
    state: &'a Value,
    trace: Vec<Value>,
    defined: bool,
    queued: bool,
}

impl World<'_> {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn level(&self, skill: i32) -> i32 {
        self.state["levels"][skill.to_string()]
            .as_i64()
            .map_or(if skill == 3 { 10 } else { 1 }, |v| v as i32)
    }
}

impl Host for World<'_> {
    fn has_requirement(&mut self, quest: &str) -> Result<bool> {
        self.emit(json!(["hasRequirement", quest, true]));
        Ok(self.state["requirement"] == json!(true))
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["staticLevel", skill]));
        Ok(self.level(skill))
    }
    fn prayer_points(&mut self) -> Result<f64> {
        let v = self.state["prayerPoints"].as_f64().unwrap();
        self.emit(json!(["prayerPoints", format!("d:{:016x}", v.to_bits())]));
        Ok(v)
    }
    fn message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["message", message]));
        Ok(())
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", ticks]));
        Ok(())
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["animate", id, false]));
        Ok(())
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        // playAudio(player, id): the defaults delay 0, loops 1, no location,
        // the default radius.
        self.emit(json!(["audio", id, 0, 1, true, 8]));
        Ok(())
    }
    fn set_level(&mut self, skill: i32, level: i32) -> Result<()> {
        self.emit(json!(["setLevel", skill, level]));
        Ok(())
    }
    fn dispatch_recharge(&mut self) -> Result<()> {
        // The altar's id is the interacted node's: the replay passes it in
        // `pray_at`, recorded by the caller below.
        Ok(())
    }
    fn queue_trap(&mut self, delay: i32) -> Result<()> {
        self.emit(json!(["queueScript", delay, "STRONG", false]));
        self.queued = true;
        Ok(())
    }
    fn teleport(&mut self, to: [i32; 3]) -> Result<()> {
        self.emit(json!(["teleport", to, "INSTANT"]));
        Ok(())
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.emit(json!(["stopExecuting"]));
        Ok(true)
    }
    fn quest_stage(&mut self, quest: &str) -> Result<i32> {
        self.emit(json!(["getQuestStage", quest]));
        Ok(self.state["questStages"][quest].as_i64().unwrap_or(0) as i32)
    }
    fn set_quest_stage(&mut self, quest: &str, stage: i32) -> Result<()> {
        self.emit(json!(["setQuestStage", quest, stage]));
        Ok(())
    }
    fn send_dialogue(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["dialogue", message]));
        Ok(())
    }
}

/// `dispatch_recharge` records the altar's id, which the host does not
/// carry: a wrapper that adds it.
struct AtAltar<'w, 'a> {
    world: &'w mut World<'a>,
    altar: i32,
}
impl Host for AtAltar<'_, '_> {
    fn has_requirement(&mut self, quest: &str) -> Result<bool> {
        self.world.has_requirement(quest)
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        self.world.static_level(skill)
    }
    fn prayer_points(&mut self) -> Result<f64> {
        self.world.prayer_points()
    }
    fn message(&mut self, message: &str) -> Result<()> {
        self.world.message(message)
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.world.lock(ticks)
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.world.animate(id)
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        self.world.play_audio(id)
    }
    fn set_level(&mut self, skill: i32, level: i32) -> Result<()> {
        self.world.set_level(skill, level)
    }
    fn dispatch_recharge(&mut self) -> Result<()> {
        self.world
            .emit(json!(["dispatch", "PrayerPointsRechargeEvent", self.altar]));
        Ok(())
    }
    fn queue_trap(&mut self, delay: i32) -> Result<()> {
        self.world.queue_trap(delay)
    }
    fn teleport(&mut self, to: [i32; 3]) -> Result<()> {
        self.world.teleport(to)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.world.stop_executing()
    }
    fn quest_stage(&mut self, quest: &str) -> Result<i32> {
        self.world.quest_stage(quest)
    }
    fn set_quest_stage(&mut self, quest: &str, stage: i32) -> Result<()> {
        self.world.set_quest_stage(quest, stage)
    }
    fn send_dialogue(&mut self, message: &str) -> Result<()> {
        self.world.send_dialogue(message)
    }
}

/// Every operation's `{result, trace}`, as the oracle writes them.
pub fn replay(case: &Value) -> Value {
    let mut world = World {
        state: &case["state"],
        trace: Vec::new(),
        defined: false,
        queued: false,
    };
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let result = match op["op"].as_str().unwrap() {
            "define" => {
                // defineListeners: the two registrations, recorded as made.
                world.emit(json!(["listen", altar::ALTARS.to_vec(), 1, altar::OPTIONS]));
                world.emit(json!([
                    "listen",
                    [altar::CHAOS_ALTAR_CHECK],
                    1,
                    [altar::CHECK_OPTION]
                ]));
                world.defined = true;
                Value::Null
            }
            "interact" => {
                let id = op["id"].as_i64().unwrap() as i32;
                let option = op["option"].as_str().unwrap().to_lowercase();
                if !world.defined {
                    json!("none")
                } else if altar::ALTARS.contains(&id) && altar::OPTIONS.contains(&option.as_str()) {
                    json!(
                        altar::pray_at(
                            &mut AtAltar {
                                world: &mut world,
                                altar: id
                            },
                            id
                        )
                        .unwrap()
                    )
                } else if id == altar::CHAOS_ALTAR_CHECK && option == altar::CHECK_OPTION {
                    json!(altar::check(&mut world).unwrap())
                } else {
                    json!("none")
                }
            }
            "queued" => {
                if world.queued {
                    json!(altar::trap(&mut world).unwrap())
                } else {
                    json!("none")
                }
            }
            other => panic!("unknown op {other}"),
        };
        out.push(json!({"result": result, "trace": world.trace.clone()}));
    }
    Value::Array(out)
}
