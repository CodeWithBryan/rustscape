//! Native replay of the farming corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result, log, patches and varbits must equal the
//! original's. The original's patch map is a HashMap whose order is the
//! enum constants' identity hashes: before each operation the native map is
//! put in the order the original's last snapshot listed.
use rs09_server::{
    definitions::item_config::json::{self as java_json, Json},
    world::farming::{
        CompostType, Crops, Error, FarmingPatch, Host, Level, Patch, PatchDefinition, PatchType,
        Plantable, Result,
        actions::{self, Actions, FarmPulse, Script},
        compost::{self, BinPulse, Compost, CompostBins},
        data,
        dig::{DigTalk, DigUp},
        farmers::{self, Expression, PayDialogue, Talk, Topic},
        leprechaun::{self, Held, Input, InputKind, Noting, Pending, Store},
        patch_zone::{self as zone, PatchZone, SpiritHost},
        sacks::{self, Sacks},
        seedlings::{self, Garden, Nursery, Seedlings, Stumps},
    },
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

/// The synthetic patch definitions (`FarmingPatch.nodeMap`): by varbit, the
/// last node of `patchNodes` that carries it.
pub struct Defs {
    by_varbit: HashMap<i32, PatchDefinition>,
    /// A node's declared varbit (`SceneryDefinition.varbitID`).
    varbits: HashMap<i32, i32>,
    /// A node's declared children (`SceneryDefinition.childrenIds`).
    children: HashMap<i32, Vec<i32>>,
    items: Map<String, Value>,
    durations: Map<String, Value>,
}
impl Defs {
    pub fn new(defs: &Value) -> Self {
        let nodes = defs["nodes"].as_object().unwrap();
        let names = defs["names"].as_object().unwrap();
        let name_of = |id: i64| -> String {
            if let Some(node) = nodes.get(&id.to_string()) {
                return node["name"].as_str().unwrap().into();
            }
            names
                .get(&id.to_string())
                .and_then(Value::as_str)
                .unwrap_or("null")
                .into()
        };
        let mut by_varbit = HashMap::new();
        let varbits = nodes
            .iter()
            .map(|(id, n)| (id.parse().unwrap(), n["varbit"].as_i64().unwrap() as i32))
            .collect();
        for node in data::patch_nodes() {
            let (varbit, name, children) = match nodes.get(&node.to_string()) {
                Some(n) => (
                    n["varbit"].as_i64().unwrap() as i32,
                    n["name"].as_str().unwrap().to_string(),
                    n["children"].as_array().map(|c| {
                        c.iter()
                            .map(|id| {
                                let id = id.as_i64().unwrap();
                                (id as i32, name_of(id))
                            })
                            .collect()
                    }),
                ),
                None => (-1, "null".into(), None),
            };
            by_varbit.insert(varbit, PatchDefinition { name, children });
        }
        let children = nodes
            .iter()
            .filter_map(|(id, n)| {
                let c = n["children"].as_array()?;
                Some((
                    id.parse().unwrap(),
                    c.iter().map(|v| v.as_i64().unwrap() as i32).collect(),
                ))
            })
            .collect();
        Self {
            by_varbit,
            varbits,
            children,
            items: defs["items"].as_object().cloned().unwrap_or_default(),
            durations: defs["durations"].as_object().cloned().unwrap_or_default(),
        }
    }
}

pub struct World<'d> {
    state: Map<String, Value>,
    trace: Vec<Value>,
    defs: &'d Defs,
    pulses: Vec<FarmPulse>,
    scripts: Vec<Script>,
    bin_pulses: Vec<BinPulse>,
    /// The Compost timer, once started or loaded.
    compost: Option<Compost>,
    /// The input dialogue's handler (`sendInputDialogue`), kept after a run.
    pending: Option<Pending>,
    /// The DialogueFile opened (or made by the driver), its NPC and stage.
    file: Option<PayDialogue>,
    file_npc: Option<i32>,
    file_stage: i32,
    /// A SpiritDialogue opened (or made by the driver) in place of the
    /// pay dialogue: its `firstDialogue`.
    spirit: Option<bool>,
    /// The case's FarmingPatchZone, made on first use.
    zone: Option<PatchZone<usize>>,
    /// The DigUpPatchDialogue the driver opened.
    dig: Option<DigUp>,
    /// The `on` options registered (FarmerPayOptionHandler).
    pay_listened: bool,
    /// SeedlingListener's two use-with handlers registered.
    seed_listened: bool,
    /// The SeedlingGrowth and StumpGrowth timers, once started or loaded.
    seedlings: Option<Seedlings>,
    stumps: Option<Stumps>,
}
impl World<'_> {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn varbits(&mut self) -> &mut Map<String, Value> {
        self.state
            .get_mut("varbits")
            .unwrap()
            .as_object_mut()
            .unwrap()
    }
}

impl Host for World<'_> {
    fn varbit(&mut self, id: i32) -> Result<i32> {
        Ok(self
            .varbits()
            .get(&id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32)
    }
    fn set_varbit(&mut self, id: i32, value: i32) -> Result<()> {
        self.varbits().insert(id.to_string(), json!(value));
        self.emit(json!(["setVarbit", id, value, false]));
        Ok(())
    }
    fn now(&mut self) -> Result<i64> {
        Ok(self.state["clock"].as_i64().unwrap())
    }
    fn minute(&mut self) -> Result<i32> {
        Ok(self.state["minute"].as_i64().unwrap() as i32)
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        let draws = self.state.get_mut("draws").unwrap().as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Binding("draws exhausted".into()));
        }
        let v = (draws.remove(0).as_i64().unwrap() as i32).rem_euclid(bound);
        self.emit(json!(["random", bound, v]));
        Ok(v)
    }
    fn log(&mut self, origin: &str, level: Level, message: &str) -> Result<()> {
        self.emit(json!(["log", origin, level.name(), message]));
        Ok(())
    }
    fn username(&mut self) -> Result<String> {
        Ok(self.state["username"].as_str().unwrap().into())
    }
    fn debug(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["debug", message]));
        Ok(())
    }
    fn patch_definition(&mut self, varbit: i32) -> Result<Option<PatchDefinition>> {
        Ok(self.defs.by_varbit.get(&varbit).cloned())
    }
}

impl World<'_> {
    fn held(&mut self) -> &mut Map<String, Value> {
        self.state.get_mut("held").unwrap().as_object_mut().unwrap()
    }
    fn amount(&mut self, id: i32) -> i32 {
        self.held()
            .get(&id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32
    }
    fn take(&mut self, id: i32, amount: i32) -> bool {
        let held = self.amount(id);
        let ok = held >= amount;
        if ok {
            self.held().insert(id.to_string(), json!(held - amount));
        }
        ok
    }
    fn flag(&self, key: &str) -> bool {
        self.state.get(key) == Some(&Value::Bool(true))
    }
}

impl Actions for World<'_> {
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn dialogue(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["dialogue", text]));
        Ok(())
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["animate", id]));
        Ok(())
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(self
            .defs
            .durations
            .get(&id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32)
    }
    fn reset_animator(&mut self) -> Result<()> {
        self.emit(json!(["resetAnimator"]));
        Ok(())
    }
    fn audio(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["audio", id]));
        Ok(())
    }
    fn face_patch(&mut self) -> Result<()> {
        self.emit(json!(["face"]));
        Ok(())
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let held = self.amount(id);
        self.held().insert(id.to_string(), json!(held + amount));
        self.emit(json!(["add", id, amount]));
        Ok(true)
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["addOrDrop", id, amount]));
        Ok(())
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let ok = self.take(id, amount);
        self.emit(json!(["remove", id, amount, ok]));
        Ok(ok)
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let ok = self.take(id, amount);
        self.emit(json!(["inventoryRemove", id, amount, ok]));
        Ok(ok)
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        Ok(self.amount(id) >= amount)
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        Ok(self.amount(id))
    }
    fn has_space_for(&mut self, _: i32, _: i32) -> Result<bool> {
        Ok(self.flag("space"))
    }
    fn reward_xp(&mut self, xp: f64) -> Result<()> {
        self.emit(json!(["xp", actions::FARMING, bits(xp)]));
        Ok(())
    }
    fn level(&mut self) -> Result<i32> {
        Ok(self.state["level"].as_i64().unwrap() as i32)
    }
    fn my_arms_requirement(&mut self) -> Result<bool> {
        Ok(self.flag("myArms"))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        // `W.itemName`: the case's own names first.
        if let Some(name) = self
            .state
            .get("itemNames")
            .and_then(|n| n.get(id.to_string()))
            .and_then(Value::as_str)
        {
            return Ok(name.into());
        }
        Ok(self
            .defs
            .items
            .get(&id.to_string())
            .and_then(Value::as_str)
            .unwrap_or("null")
            .into())
    }
    fn object_varbit(&mut self, id: i32) -> Result<i32> {
        Ok(*self.defs.varbits.get(&id).unwrap_or(&-1))
    }
    fn seers_task_done(&mut self, _: i32, _: i32) -> Result<bool> {
        Ok(self.flag("taskDone"))
    }
    fn finish_task(&mut self, diary: &str, level: i32, task: i32) -> Result<()> {
        self.emit(json!(["finishTask", diary, level, task]));
        Ok(())
    }
    fn wolpertinger(&mut self) -> Result<bool> {
        Ok(!self.flag("ent") && self.flag("wolp"))
    }
    fn hatchet_animation(&mut self) -> Result<Option<i32>> {
        Ok(self
            .state
            .get("hatchet")
            .and_then(Value::as_i64)
            .map(|v| v as i32))
    }
    fn giant_ent(&mut self) -> Result<bool> {
        Ok(self.flag("ent"))
    }
    fn dig_up_dialogue(&mut self, _: FarmingPatch) -> Result<()> {
        self.emit(json!(["openDialogue", actions::DIG_UP_DIALOGUE]));
        Ok(())
    }
    fn queue(&mut self, script: Script) -> Result<()> {
        self.emit(json!(["queue", 0, "WEAK", false]));
        self.scripts.push(script);
        Ok(())
    }
    fn submit(&mut self, pulse: FarmPulse) -> Result<()> {
        self.emit(json!(["pulse", pulse.delay]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        self.emit(json!(["delayScript", ticks]));
        Ok(false)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.emit(json!(["stopExecuting"]));
        Ok(true)
    }
    fn inventory_full(&mut self) -> Result<bool> {
        Ok(self.flag("full"))
    }
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<bool> {
        let held = self.amount(id);
        self.held().insert(id.to_string(), json!(held + amount));
        self.emit(json!(["inventoryAdd", id, amount]));
        Ok(true)
    }
    fn start_compost(&mut self) -> Result<()> {
        // getOrStartTimer<Compost>: onRegister only keeps the player.
        self.emit(json!(["startTimer", "Compost"]));
        Ok(())
    }
    fn submit_bin(&mut self, pulse: BinPulse) -> Result<()> {
        self.emit(json!(["pulse", pulse.delay]));
        self.bin_pulses.push(pulse);
        Ok(())
    }
}

impl Store for World<'_> {
    fn set_saved_varbit(&mut self, id: i32, value: i32) -> Result<()> {
        self.varbits().insert(id.to_string(), json!(value));
        self.emit(json!(["setVarbit", id, value, true]));
        Ok(())
    }
    fn open_single_tab(&mut self, component: i32) -> Result<()> {
        self.emit(json!(["openSingleTab", component]));
        Ok(())
    }
    fn close_tab_interface(&mut self) -> Result<()> {
        self.emit(json!(["closeTabInterface"]));
        Ok(())
    }
    fn message(&mut self, text: &str) -> Result<()> {
        Actions::message(self, text)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        if let Some(name) = self
            .state
            .get("itemNames")
            .and_then(|n| n.get(id.to_string()))
            .and_then(Value::as_str)
        {
            return Ok(name.into());
        }
        Actions::item_name(self, id)
    }
    fn free_slots(&mut self) -> Result<i32> {
        Ok(self.state["freeSlots"].as_i64().unwrap() as i32)
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        Actions::has_space_for(self, id, amount)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        Actions::add_item(self, id, amount)
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        Actions::remove_item(self, id, amount)
    }
    fn in_inventory(&mut self, id: i32) -> Result<bool> {
        Actions::in_inventory(self, id, 1)
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        Actions::amount_in_inventory(self, id)
    }
    fn inventory_items(&mut self) -> Result<Vec<Held>> {
        Ok(self.state["slots"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_i64)
            .map(|id| Held {
                id: id as i32,
                amount: 1,
            })
            .collect())
    }
    fn input(&mut self, kind: InputKind, prompt: &str, pending: Pending) -> Result<()> {
        self.emit(json!(["input", kind.name(), prompt]));
        self.pending = Some(pending);
        Ok(())
    }
    fn noting(&mut self, id: i32) -> Result<Noting> {
        let noted = self
            .state
            .get("noted")
            .and_then(Value::as_array)
            .is_some_and(|n| n.contains(&json!(id)));
        let note_id = self
            .state
            .get("notes")
            .and_then(|n| n.get(id.to_string()))
            .and_then(Value::as_i64)
            .unwrap_or(-1) as i32;
        Ok(Noting {
            unnoted: !noted,
            note_id,
        })
    }
    fn npc_dialogue(&mut self, npc: i32, expression: i32, message: &str) -> Result<()> {
        self.emit(json!(["npcDialogue", npc, expression, message]));
        Ok(())
    }
    fn item_dialogue(&mut self, id: i32, message: &str) -> Result<()> {
        self.emit(json!(["itemDialogue", id, message]));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["openInterface", id]));
        Ok(())
    }
    fn vinesweeper_teleport(&mut self, npc: i32) -> Result<()> {
        self.emit(json!(["vinesweeperTeleport", npc]));
        Ok(())
    }
}

impl Talk for World<'_> {
    fn stage(&mut self) -> Result<i32> {
        Ok(self.file_stage)
    }
    fn set_stage(&mut self, stage: i32) -> Result<()> {
        self.file_stage = stage;
        Ok(())
    }
    fn npc(&mut self, expression: Option<Expression>, lines: &[&str]) -> Result<()> {
        let text = lines.join("|");
        match expression {
            None => {
                if let Some(id) = self.file_npc {
                    let e = if id > 8591 { 594 } else { 9844 };
                    self.emit(json!(["npc", id, e, text]));
                }
            }
            Some(e) => {
                let id = self.file_npc.unwrap_or(0);
                self.emit(json!(["npc", id, e.animation_id(), text]));
            }
        }
        Ok(())
    }
    fn player(&mut self, expression: Option<Expression>, lines: &[&str]) -> Result<()> {
        let e = expression.map_or(-1, Expression::animation_id);
        self.emit(json!(["player", e, lines.join("|")]));
        Ok(())
    }
    fn show_topics(&mut self, topics: &[Topic], title: &str) -> Result<bool> {
        let rows: Vec<Value> = topics
            .iter()
            .map(|t| json!([t.expression.animation_id(), t.text, t.stage, t.skip_player]))
            .collect();
        self.emit(json!(["topics", title, rows]));
        if topics.is_empty() {
            return Ok(true);
        }
        if topics.len() == 1 {
            self.file_stage = topics[0].stage;
            self.player(None, &[topics[0].text])?;
        }
        Ok(false)
    }
    fn plain_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["plainDialogue", lines.join("|")]));
        Ok(())
    }
    fn noting(&mut self, id: i32) -> Result<Noting> {
        Store::noting(self, id)
    }
    fn jungle_potion_stage(&mut self) -> Result<i32> {
        Ok(self
            .state
            .get("questStage")
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32)
    }
    fn is_male(&mut self) -> Result<bool> {
        Ok(self.flag("male"))
    }
    fn open_pay_dialogue(&mut self, dialogue: PayDialogue, npc: i32) -> Result<()> {
        self.emit(json!(["openDialogue", farmers::DIALOGUE_SIMPLE_NAME, npc]));
        self.file = Some(dialogue);
        self.file_npc = Some(npc);
        self.file_stage = 0;
        Ok(())
    }
}

impl DigTalk for World<'_> {
    fn options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["options", title, options.join("|")]));
        Ok(())
    }
    fn end(&mut self) -> Result<()> {
        self.emit(json!(["end"]));
        Ok(())
    }
}

impl Sacks for World<'_> {
    fn message(&mut self, text: &str) -> Result<()> {
        Actions::message(self, text)
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        Ok(self.amount(id) >= amount)
    }
    fn amount(&mut self, id: i32) -> Result<i32> {
        Ok(World::amount(self, id))
    }
    fn has_space_for(&mut self, _: i32, _: i32) -> Result<bool> {
        Ok(self.flag("space"))
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let held = World::amount(self, id);
        let ok = held > 0 && held >= amount;
        if ok {
            self.take(id, amount.max(0));
        }
        self.emit(json!(["invRemove", id, amount, ok]));
        Ok(ok)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<bool> {
        Actions::inventory_add(self, id, amount)
    }
}

impl Nursery for World<'_> {
    fn add_seedling(&mut self, watered: i32) -> Result<()> {
        if self.seedlings.is_none() {
            self.emit(json!(["startTimer", "SeedlingGrowth"]));
            self.seedlings = Some(Seedlings::default());
        }
        let now = self.now()?;
        self.seedlings.as_mut().unwrap().add_seedling(now, watered);
        Ok(())
    }
}

impl World<'_> {
    fn banked(&self, id: i32) -> i32 {
        self.state
            .get("bank")
            .and_then(|b| b.get(id.to_string()))
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32
    }
}

impl Garden for World<'_> {
    fn inventory_slot(&mut self, id: i32) -> Result<Option<i32>> {
        Ok(self
            .state
            .get("slots")
            .and_then(Value::as_array)
            .and_then(|slots| {
                slots
                    .iter()
                    .position(|v| v.as_i64() == Some(i64::from(id)))
                    .map(|i| i as i32)
            }))
    }
    fn inventory_replace(&mut self, id: i32, slot: i32) -> Result<()> {
        self.emit(json!(["invReplace", id, 1, slot]));
        Ok(())
    }
    fn bank_holds(&mut self, id: i32) -> Result<bool> {
        Ok(self.banked(id) > 0)
    }
    fn bank_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let held = self.banked(id);
        let ok = held > 0 && held >= amount;
        if ok {
            self.state["bank"][id.to_string()] = json!(held - amount);
        }
        self.emit(json!(["bankRemove", id, amount, ok]));
        Ok(ok)
    }
    fn bank_add(&mut self, id: i32) -> Result<bool> {
        let held = self.banked(id);
        self.state["bank"][id.to_string()] = json!(held + 1);
        self.emit(json!(["bankAdd", id, 1]));
        Ok(true)
    }
}

/// SeedlingListener's, SeedlingGrowth's and StumpGrowth's ops.
fn seedling_step(op: &Value, w: &mut World, slot: &mut Option<Crops>) -> Result<Value> {
    let num = |k: &str| op[k].as_i64().unwrap() as i32;
    let text = |k: &str| op[k].as_str().unwrap();
    Ok(match op["op"].as_str().unwrap() {
        "seedListen" => {
            w.emit(json!(["register", "ITEM", seedlings::TREE_SEEDS.len(), 1]));
            w.emit(json!([
                "register",
                "ITEM",
                seedlings::TREE_SEEDLINGS.len(),
                seedlings::WATERING_CANS.len()
            ]));
            w.seed_listened = true;
            let seeds: Vec<i32> = seedlings::TREE_SEEDS.iter().map(|(s, _)| *s).collect();
            json!([
                [seeds, [seedlings::PLANT_POT]],
                [seedlings::TREE_SEEDLINGS, seedlings::WATERING_CANS]
            ])
        }
        "seedUse" => {
            let used = (num("item"), num("amount"));
            let with = (num("other"), num("otherAmount"));
            match (w.seed_listened, num("index")) {
                (true, 0) => json!(seedlings::add_seed_to_pot(w, used, with)?),
                (true, 1) => json!(seedlings::water_seedling(w, used, with)?),
                _ => return Err(Error::Index),
            }
        }
        "seedling" => json!(seedlings::seedling_of(num("item"))),
        "seedTimers" => json!([
            [seedlings::SEEDLING_IDENTIFIER, seedlings::INTERVAL, true],
            [seedlings::STUMP_IDENTIFIER, seedlings::INTERVAL, true]
        ]),
        "seedAdd" => {
            let now = w.now()?;
            w.seedlings
                .get_or_insert_with(Seedlings::default)
                .add_seedling(now, num("item"));
            Value::Null
        }
        "seedRun" => {
            let mut timer = w.seedlings.take().ok_or(Error::Null)?;
            let r = timer.run(w);
            w.seedlings = Some(timer);
            json!(r?)
        }
        "seedSave" => {
            let mut root = Json::object();
            w.seedlings.as_ref().ok_or(Error::Null)?.save(&mut root)?;
            json!(root.text())
        }
        "seedLoad" => {
            // The timer is put and registered before the data is parsed.
            let timer = w.seedlings.insert(Seedlings::default());
            // json-simple's Long.valueOf of a too-long integer.
            let root = java_json::parse(text("data")).map_err(|e| {
                assert_eq!(e.kind, java_json::ErrorKind::Number, "{e:?}");
                Error::Number
            })?;
            timer.parse(&root)?;
            Value::Null
        }
        "stumpAdd" => {
            let now = w.now()?;
            w.stumps
                .get_or_insert_with(Stumps::default)
                .add_stump(now, num("varbit"), num("ttl"));
            Value::Null
        }
        "stumpRun" => {
            let mut timer = w.stumps.take().ok_or(Error::Null)?;
            let r = timer.run(w, |w, fp| {
                let c = crops(slot, w)?;
                let i = c.get_patch(fp, true).expect("an added patch");
                c.patches[i].1.regrow_if_tree_stump(w)
            });
            w.stumps = Some(timer);
            json!(r?)
        }
        "stumpSave" => {
            let mut root = Json::object();
            w.stumps.as_ref().ok_or(Error::Null)?.save(&mut root)?;
            json!(root.text())
        }
        "stumpLoad" => {
            // The timer is put and registered before the data is parsed.
            let timer = w.stumps.insert(Stumps::default());
            // json-simple's Long.valueOf of a too-long integer.
            let root = java_json::parse(text("data")).map_err(|e| {
                assert_eq!(e.kind, java_json::ErrorKind::Number, "{e:?}");
                Error::Number
            })?;
            timer.parse(&root)?;
            Value::Null
        }
        other => panic!("unknown op {other}"),
    })
}

/// SackBasketOptionHandler's ops (`sackListen`, `sack`, `sackFor`).
fn sack_step(op: &Value, w: &mut World) -> Result<Value> {
    let num = |k: &str| op[k].as_i64().unwrap() as i32;
    Ok(match op["op"].as_str().unwrap() {
        "sackListen" => {
            for (id, key) in sacks::handler_keys() {
                w.emit(json!(["handler", id, key, sacks::SIMPLE_NAME]));
            }
            Value::Null
        }
        "sack" => {
            let item = op["item"].as_i64().map(|i| (i as i32, num("amount")));
            json!(sacks::handle(w, item, op["option"].as_str().unwrap())?)
        }
        "sackFor" => {
            let id = num("item");
            match sacks::Container::for_id(id) {
                None => Value::Null,
                Some(c) => {
                    let all = c.containers();
                    json!([
                        sacks::BASKETS_AND_SACKS[c.0].0,
                        all.first() == Some(&id),
                        all.last() == Some(&id),
                        c.which(id)
                    ])
                }
            }
        }
        other => panic!("unknown op {other}"),
    })
}

/// DigUpPatchDialogue's ops (`digOpen`, `digHandle`).
fn dig_step(op: &Value, w: &mut World, slot: &mut Option<Crops>) -> Result<Value> {
    Ok(match op["op"].as_str().unwrap() {
        "digOpen" => {
            let fp = farming_patch(op["patch"].as_str().unwrap());
            let c = crops(slot, w)?;
            let mut d = DigUp::default();
            w.dig = Some(d);
            let r = d.open(w, c, fp);
            w.dig = Some(d);
            json!([r?, d.stage])
        }
        "digHandle" => {
            let mut d = w.dig.ok_or(Error::Null)?;
            let r = d.handle(w, op["button"].as_i64().unwrap() as i32);
            w.dig = Some(d);
            json!([r?, d.stage])
        }
        other => panic!("unknown op {other}"),
    })
}

/// The farmers' ops (`payListen`, `pay`, `payFile`, `fileHandle`).
fn pay_step(op: &Value, w: &mut World, slot: &mut Option<Crops>) -> Result<Value> {
    let num = |k: &str| op[k].as_i64().unwrap() as i32;
    Ok(match op["op"].as_str().unwrap() {
        "payListen" => {
            for (options, _) in farmers::PAY_OPTIONS {
                w.emit(json!(["on", "NPC", options.join("|")]));
            }
            w.pay_listened = true;
            Value::Null
        }
        "pay" => {
            let option = op["option"].as_str().unwrap();
            let index = farmers::PAY_OPTIONS
                .iter()
                .find(|(o, _)| o.contains(&option))
                .filter(|_| w.pay_listened)
                .ok_or(Error::Null)?
                .1;
            let npc = num("npc");
            match farmers::pay_target(npc, index)? {
                None => json!(false),
                Some(fp) => {
                    let c = crops(slot, w)?;
                    json!(farmers::attempt_pay(w, c, fp, npc)?)
                }
            }
        }
        "payFile" => {
            w.spirit = None;
            let fp = farming_patch(op["patch"].as_str().unwrap());
            let c = crops(slot, w)?;
            c.get_patch(fp, true);
            w.file = Some(PayDialogue::new(fp, op["quick"].as_bool() == Some(true)));
            w.file_npc = op["npc"].as_i64().map(|n| n as i32);
            w.file_stage = 0;
            Value::Null
        }
        "fileHandle" => {
            if op["stage"].is_i64() {
                w.file_stage = num("stage");
            }
            let mut file = w.file.ok_or(Error::Null)?;
            let c = crops(slot, w)?;
            let done = file.handle(w, c);
            w.file = Some(file);
            done?;
            json!(w.file_stage)
        }
        other => panic!("unknown op {other}"),
    })
}

impl zone::Host for World<'_> {
    type Player = usize;
    type Npc = i32;
    fn static_level(&mut self, player: &usize) -> Result<i32> {
        self.emit(json!(["statLevel", zone::FARMING, *player]));
        Ok(self.state["zone"][*player]["level"].as_i64().unwrap() as i32)
    }
    fn is_artificial(&mut self, player: &usize) -> Result<bool> {
        Ok(self.state["zone"][*player]["artificial"] == Value::Bool(true))
    }
    fn npc_new(&mut self, id: i32) -> Result<i32> {
        Ok(id)
    }
    fn set_npc_location_to(&mut self, npc: &i32, player: &usize) -> Result<()> {
        self.emit(json!(["location", *player]));
        self.emit(json!(["npcLocation", *npc]));
        Ok(())
    }
    fn npc_init(&mut self, npc: &i32) -> Result<()> {
        self.emit(json!(["npcInit", *npc]));
        Ok(())
    }
    fn npc_move_step(&mut self, npc: &i32) -> Result<()> {
        self.emit(json!(["npcMoveStep", *npc]));
        Ok(())
    }
    fn npc_face(&mut self, npc: &i32, player: &usize) -> Result<()> {
        self.emit(json!(["npcFace", *npc, *player]));
        Ok(())
    }
    fn open_spirit_dialogue(&mut self, _: &usize, first: bool, npc: &i32) -> Result<()> {
        self.emit(json!(["openDialogue", "SpiritDialogue", *npc]));
        self.spirit = Some(first);
        self.file = None;
        self.file_npc = Some(*npc);
        self.file_stage = 0;
        Ok(())
    }
}

impl SpiritHost for World<'_> {
    fn stage(&mut self) -> Result<i32> {
        Ok(self.file_stage)
    }
    fn set_stage(&mut self, stage: i32) -> Result<()> {
        self.file_stage = stage;
        Ok(())
    }
    fn npcl(&mut self, expression: Expression, message: &str) -> Result<()> {
        let id = self.file_npc.unwrap_or(0);
        self.emit(json!(["npcl", id, expression.animation_id(), message]));
        Ok(())
    }
    fn end(&mut self) -> Result<()> {
        zone::spirit_end(self)
    }
    fn base_end(&mut self) -> Result<()> {
        self.emit(json!(["end"]));
        Ok(())
    }
    fn has_npc(&mut self) -> Result<bool> {
        Ok(self.file_npc.is_some())
    }
    fn poof_clear(&mut self) -> Result<()> {
        let id = self.file_npc.ok_or(Error::Null)?;
        self.emit(json!(["poofClear", id]));
        Ok(())
    }
}

/// FarmingPatchZone's ops (`zoneEnter`, `zoneTick`, ...) and `spiritFile`.
fn zone_step(op: &Value, w: &mut World) -> Result<Value> {
    let num = |k: &str| op[k].as_i64().unwrap() as i32;
    // An entity of the op: a zone player by index, or None for an NPC.
    let who = if op["npc"].is_i64() {
        None
    } else {
        op["player"].as_u64().map(|n| n as usize)
    };
    let mut z = w.zone.take().unwrap_or_default();
    let result = match op["op"].as_str().unwrap() {
        "zoneBorders" => Ok(json!(zone::borders())),
        "zoneEnter" => z.area_enter(w, who.as_ref()).map(|()| Value::Null),
        "zoneLeave" => {
            z.area_leave(who.as_ref());
            Ok(Value::Null)
        }
        "zoneTick" => (|| {
            for _ in 0..num("times") {
                z.tick(w)?;
            }
            Ok(Value::Null)
        })(),
        "zoneMap" => Ok(json!(
            z.players
                .iter()
                .map(|(p, t)| json!([p, t]))
                .collect::<Vec<_>>()
        )),
        "spiritFile" => {
            w.spirit = Some(op["first"] == Value::Bool(true));
            w.file = None;
            w.file_npc = op["npc"].as_i64().map(|n| n as i32);
            w.file_stage = 0;
            Ok(Value::Null)
        }
        other => panic!("unknown op {other}"),
    };
    w.zone = Some(z);
    result
}

/// The tool leprechaun ops (`leprechaunListen`, `storeButton`, `note`, ...).
fn leprechaun_step(op: &Value, w: &mut World) -> Result<Value> {
    let num = |k: &str| op[k].as_i64().unwrap() as i32;
    Ok(match op["op"].as_str().unwrap() {
        "leprechaunListen" => {
            // ToolLeprechaunInterface, LeprechaunNoter, ToolLeprechaunHandler.
            w.emit(json!(["ifaceOpen", leprechaun::FARMING_TOOLS]));
            w.emit(json!(["ifaceClose", leprechaun::FARMING_TOOLS]));
            w.emit(json!(["ifaceOn", leprechaun::FARMING_TOOLS]));
            w.emit(json!(["ifaceOn", leprechaun::TOOLS_SIDE]));
            w.emit(json!(["registerAny", "NPC", leprechaun::LEPRECHAUNS.len()]));
            for id in leprechaun::LEPRECHAUNS {
                for key in leprechaun::HANDLER_OPTIONS {
                    w.emit(json!(["handler", id, key, leprechaun::HANDLER_SIMPLE_NAME]));
                }
            }
            Value::Null
        }
        "storeOpen" => json!(leprechaun::on_open(w)?),
        "storeClose" => json!(leprechaun::on_close(w)?),
        "storeButton" => {
            let (opcode, button) = (num("opcode"), num("button"));
            if num("component") == leprechaun::FARMING_TOOLS {
                json!(leprechaun::withdraw_button(w, opcode, button)?)
            } else {
                json!(leprechaun::deposit_button(w, opcode, button)?)
            }
        }
        "storeInput" => {
            let pending = w.pending.ok_or_else(|| Error::Binding("no input".into()))?;
            let value = match &op["value"] {
                Value::String(s) => Input::Text(s.clone()),
                v => Input::Int(v.as_i64().unwrap() as i32),
            };
            leprechaun::input(w, pending, &value)?;
            Value::Null
        }
        "note" => json!(leprechaun::note(w, num("item"), num("npc"))?),
        "leprechaun" => {
            let npc = op["npc"].as_i64().map(|n| n as i32);
            json!(leprechaun::handle(w, npc, op["option"].as_str().unwrap())?)
        }
        other => panic!("unknown op {other}"),
    })
}

fn bin_fields(b: &compost::CompostBin) -> Value {
    json!({
        "bin": b.bin.ordinal(),
        "items": b.items,
        "super": b.is_super_compost,
        "tomatoes": b.is_tomatoes,
        "closed": b.is_closed,
        "finishedTime": b.finished_time,
        "finished": b.is_finished,
    })
}

fn bin_named(name: &str) -> CompostBins {
    *CompostBins::ALL.iter().find(|b| b.name() == name).unwrap()
}

/// The bin and timer ops (`binListen`, `binUse`, `binOption`, ...).
fn bin_step(op: &Value, w: &mut World) -> Result<Value> {
    let num = |k: &str| op[k].as_i64().unwrap();
    let name = |k: &str| op[k].as_str().unwrap();
    let mut slot = w.compost.take();
    let result = (|| -> Result<Value> {
        Ok(match name("op") {
            "binListen" => {
                let used = compost::allowed_nodes();
                let with: Vec<i32> = compost::BIN_NODES.collect();
                w.emit(json!(["register", "SCENERY", used.len(), with.len()]));
                for id in compost::OPTION_BINS {
                    let children = w.defs.children.get(&id).cloned().ok_or(Error::Null)?;
                    for child in children {
                        for o in compost::OPTIONS {
                            w.emit(json!(["handler", child, o, "CompostBinOptionHandler"]));
                        }
                    }
                }
                json!([used, with])
            }
            "binUse" => {
                let used = (num("item") as i32, num("amount") as i32);
                json!(compost::use_with(w, &mut slot, used, num("object") as i32)?)
            }
            "binOption" => json!(compost::option(
                w,
                &mut slot,
                num("object") as i32,
                name("option")
            )?),
            "binStart" => {
                compost::bin_for_player(w, &mut slot, bin_named(name("bin")))?;
                Value::Null
            }
            "binCall" => {
                let c = slot.as_mut().ok_or(Error::Null)?;
                let handle = c.get_bin(bin_named(name("bin")));
                let mut b = compost::lock(&handle);
                match name("method") {
                    "addItem" => {
                        b.add_id(w, num("arg") as i32)?;
                        Value::Null
                    }
                    "addItems" => {
                        b.add_item(w, num("arg") as i32, num("amount") as i32)?;
                        Value::Null
                    }
                    "close" => {
                        b.close(w)?;
                        Value::Null
                    }
                    "open" => {
                        b.open(w)?;
                        Value::Null
                    }
                    "takeItem" => json!(b.take_item(w)?),
                    "finish" => {
                        b.finish();
                        Value::Null
                    }
                    "convert" => {
                        b.convert(w)?;
                        Value::Null
                    }
                    "reset" => {
                        b.reset(w)?;
                        Value::Null
                    }
                    "updateBit" => {
                        b.update_bit(w)?;
                        Value::Null
                    }
                    "isReady" => json!(b.is_ready(w)?),
                    "isFull" => json!(b.is_full()),
                    "isDefaultState" => json!(b.is_default_state()),
                    "checkSuperCompostItem" => {
                        json!(compost::is_super_compost_item(num("arg") as i32))
                    }
                    other => panic!("unknown method {other}"),
                }
            }
            "binRun" => json!(slot.as_mut().ok_or(Error::Null)?.run(w)?),
            "binDelay" => {
                slot.as_ref().ok_or(Error::Null)?;
                json!(Compost::initial_delay())
            }
            "binSave" => {
                let mut root = Json::object();
                slot.as_ref().ok_or(Error::Null)?.save(&mut root)?;
                json!(root.text())
            }
            "binLoad" => {
                slot = Some(Compost::default());
                let root = java_json::parse(name("data")).unwrap();
                slot.as_mut().unwrap().parse(w, &root)?;
                Value::Null
            }
            "binPulse" => {
                let index = num("index") as usize;
                let mut pulse = w.bin_pulses.get(index).ok_or(Error::Index)?.clone();
                let done = pulse.pulse(w);
                let delay = pulse.delay;
                w.bin_pulses[index] = pulse;
                json!([done?, delay])
            }
            other => panic!("unknown op {other}"),
        })
    })();
    w.compost = slot;
    result
}

fn failure(e: &Error) -> String {
    match e {
        Error::Null => "Null".into(),
        Error::Number => "Number".into(),
        Error::Index => "Index".into(),
        Error::Cast => "Cast".into(),
        Error::Binding(m) => m.clone(),
    }
}

fn fields(p: &Patch) -> Value {
    json!({
        "patch": p.patch.ordinal(),
        "plantable": p.plantable.map_or(-1, |p| p.ordinal()),
        "stage": p.current_growth_stage,
        "diseased": p.is_diseased,
        "dead": p.is_dead,
        "watered": p.is_watered,
        "nextGrowth": p.next_growth,
        "harvestAmt": p.harvest_amt,
        "checkHealth": p.is_check_health,
        "diseaseMod": p.disease_mod,
        "compost": p.compost.ordinal(),
        "protectionPaid": p.protection_paid,
        "cropLives": p.crop_lives,
    })
}

fn by_name<T: Copy>(name: &str, all: impl Iterator<Item = T>, f: impl Fn(T) -> &'static str) -> T {
    all.into_iter().find(|t| f(*t) == name).unwrap()
}
fn farming_patch(name: &str) -> FarmingPatch {
    by_name(name, FarmingPatch::all(), |p| p.name())
}
fn plantable(name: &str) -> Plantable {
    by_name(name, Plantable::all(), |p| p.row().name)
}

/// `getOrStartTimer<CropGrowth>`: the case's one timer, started (logged,
/// registered with its empty catch-up) when missing.
fn crops<'c>(slot: &'c mut Option<Crops>, w: &mut World) -> Result<&'c mut Crops> {
    if slot.is_none() {
        w.emit(json!(["startTimer", "CropGrowth"]));
        let mut c = Crops::default();
        c.on_register(w)?;
        *slot = Some(c);
    }
    Ok(slot.as_mut().unwrap())
}

fn data_dump() -> Value {
    let types: Vec<Value> = PatchType::ALL
        .iter()
        .map(|t| json!([t.name(), t.stage_growth_time(), t.display_name()]))
        .collect();
    let compost: Vec<Value> = CompostType::ALL.iter().map(|c| json!(c.name())).collect();
    let item = |i: Option<(i32, i32)>| i.map_or(Value::Null, |(id, n)| json!([id, n]));
    let plantables: Vec<Value> = Plantable::all()
        .map(|p| {
            let r = p.row();
            json!([
                r.name,
                r.item_id,
                r.display_name,
                r.value,
                r.stages,
                bits(r.planting_xp),
                bits(r.harvest_xp),
                bits(r.check_health_xp),
                r.required_level,
                r.applicable_patch.name(),
                r.harvest_item,
                item(r.protection_item),
                r.protection_flower.map(|f| f.row().name),
                item(r.protection_item_secondary),
                item(r.protection_item_tertiary)
            ])
        })
        .collect();
    let patches: Vec<Value> = FarmingPatch::all()
        .map(|p| json!([p.name(), p.varbit(), p.patch_type().name()]))
        .collect();
    let for_item: Vec<Value> = Plantable::all()
        .map(|p| json!(Plantable::for_item_id(p.row().item_id).map(|f| f.row().name)))
        .collect();
    json!({
        "patchTypes": types,
        "compost": compost,
        "plantables": plantables,
        "patches": patches,
        "nodes": data::patch_nodes(),
        "forItem": for_item,
    })
}

fn step(op: &Value, w: &mut World, slot: &mut Option<Crops>) -> Result<Value> {
    let name = |key: &str| op[key].as_str().unwrap();
    let num = |key: &str| op[key].as_i64().unwrap();
    match op["op"].as_str().unwrap() {
        "data" => Ok(data_dump()),
        "clock" => {
            w.state.insert("clock".into(), op["value"].clone());
            Ok(Value::Null)
        }
        "minute" => {
            w.state.insert("minute".into(), op["value"].clone());
            Ok(Value::Null)
        }
        "varbit" => {
            let id = op["id"].to_string();
            w.varbits().insert(id, op["value"].clone());
            Ok(Value::Null)
        }
        "get" => {
            let fp = farming_patch(name("patch"));
            let add = op["add"] == Value::Bool(true);
            let c = crops(slot, w)?;
            Ok(match c.get_patch(fp, add) {
                Some(i) => fields(&c.patches[i].1),
                None => fields(&Patch::new(fp)),
            })
        }
        "run" => Ok(json!(slot.as_mut().ok_or(Error::Null)?.run(w)?)),
        "register" => {
            slot.as_mut().ok_or(Error::Null)?.on_register(w)?;
            Ok(Value::Null)
        }
        "delay" => Ok(json!(Crops::initial_delay(w)?)),
        "save" => {
            let mut root = Json::object();
            slot.as_ref().ok_or(Error::Null)?.save(w, &mut root)?;
            Ok(json!(root.text()))
        }
        "load" => {
            *slot = Some(Crops::default());
            let root = java_json::parse(name("data")).unwrap();
            let c = slot.as_mut().unwrap();
            c.parse(w, &root)?;
            if op["register"] == Value::Bool(true) {
                c.on_register(w)?;
            }
            Ok(Value::Null)
        }
        "set" => {
            let fp = farming_patch(name("patch"));
            let c = crops(slot, w)?;
            let i = c.get_patch(fp, true).unwrap();
            let p = &mut c.patches[i].1;
            for (key, v) in op["fields"].as_object().unwrap() {
                match key.as_str() {
                    "plantable" => p.plantable = v.as_str().map(plantable),
                    "stage" => p.current_growth_stage = v.as_i64().unwrap() as i32,
                    "diseased" => p.is_diseased = v.as_bool().unwrap(),
                    "dead" => p.is_dead = v.as_bool().unwrap(),
                    "watered" => p.is_watered = v.as_bool().unwrap(),
                    "nextGrowth" => p.next_growth = v.as_i64().unwrap(),
                    "harvestAmt" => p.harvest_amt = v.as_i64().unwrap() as i32,
                    "checkHealth" => p.is_check_health = v.as_bool().unwrap(),
                    "diseaseMod" => p.disease_mod = v.as_i64().unwrap() as i32,
                    "compost" => {
                        p.compost = *CompostType::ALL
                            .iter()
                            .find(|c| c.name() == v.as_str().unwrap())
                            .unwrap()
                    }
                    "protectionPaid" => p.protection_paid = v.as_bool().unwrap(),
                    "cropLives" => p.crop_lives = v.as_i64().unwrap() as i32,
                    other => panic!("unknown field {other}"),
                }
            }
            Ok(Value::Null)
        }
        "call" => {
            let fp = farming_patch(name("patch"));
            let c = crops(slot, w)?;
            let i = c.get_patch(fp, true).unwrap();
            let method = name("method");
            if method == "update" {
                c.update(w, i)?;
                return Ok(Value::Null);
            }
            if method == "isFlowerProtected" {
                let flower = c.flower(i);
                return Ok(json!(c.patches[i].1.is_flower_protected(flower)));
            }
            let p = &mut c.patches[i].1;
            Ok(match method {
                "plant" => {
                    p.plant(w, plantable(name("arg")))?;
                    Value::Null
                }
                "updateBit" => {
                    p.update_bit(w)?;
                    Value::Null
                }
                "cureDisease" => {
                    p.cure_disease(w)?;
                    Value::Null
                }
                "water" => {
                    p.water(w)?;
                    Value::Null
                }
                "clear" => {
                    p.clear(w)?;
                    Value::Null
                }
                "setNewHarvestAmount" => {
                    p.set_new_harvest_amount();
                    Value::Null
                }
                "rollLivesDecrement" => {
                    p.roll_lives_decrement(
                        w,
                        num("level") as i32,
                        op["magic"] == Value::Bool(true),
                    )?;
                    Value::Null
                }
                "regrowIfTreeStump" => {
                    p.regrow_if_tree_stump(w)?;
                    Value::Null
                }
                "setCurrentState" => {
                    p.set_current_state(w, num("arg") as i32)?;
                    Value::Null
                }
                "setVisualState" => {
                    p.set_visual_state(w, num("arg") as i32)?;
                    Value::Null
                }
                "ensureStateSanity" => json!(p.ensure_state_sanity(w, num("arg") as i32)?),
                "getFruitOrBerryCount" => json!(p.fruit_or_berry_count(w)?),
                "getStageGrowthMinutes" => json!(p.stage_growth_minutes()),
                "isWeedy" => json!(p.is_weedy(w)?),
                "isEmptyAndWeeded" => json!(p.is_empty_and_weeded(w)?),
                "isChoppedFruitTree" => json!(p.is_chopped_fruit_tree(w)?),
                "isGrown" => json!(p.is_grown()),
                "isCheckable" => json!(p.is_checkable()),
                "isFertilized" => json!(p.is_fertilized()),
                other => panic!("unknown method {other}"),
            })
        }
        "hold" => {
            let id = op["id"].to_string();
            w.held().insert(id, op["amount"].clone());
            Ok(Value::Null)
        }
        "state" => {
            w.state.insert(name("key").into(), op["value"].clone());
            Ok(Value::Null)
        }
        "listen" => {
            // UseWithPatchHandler.defineListeners, then the two
            // OptionHandlers' newInstance.
            let used = actions::allowed_nodes();
            let with = data::patch_nodes();
            w.emit(json!(["register", "SCENERY", used.len(), with.len()]));
            for option in actions::HARVEST_OPTIONS {
                w.emit(json!(["setOptionHandler", option]));
            }
            w.emit(json!(["setOptionHandler", "inspect"]));
            w.emit(json!(["setOptionHandler", "check-health"]));
            for option in actions::PICK_OPTIONS.iter().chain(&actions::CHOP_OPTIONS) {
                w.emit(json!(["setOptionHandler", option]));
            }
            Ok(json!([used, with]))
        }
        "use" => {
            let c = crops(slot, w)?;
            let used = (num("item") as i32, num("amount") as i32);
            Ok(json!(actions::use_with(w, c, used, num("object") as i32)?))
        }
        "harvest" => {
            let c = crops(slot, w)?;
            Ok(json!(actions::harvest(w, c, num("object") as i32)?))
        }
        "check" => {
            let c = crops(slot, w)?;
            Ok(json!(actions::check_health(w, c, num("object") as i32)?))
        }
        "pick" => {
            let c = crops(slot, w)?;
            Ok(json!(actions::pick(w, c, num("object") as i32)?))
        }
        "chop" => {
            let c = crops(slot, w)?;
            Ok(json!(actions::chop(w, c, num("object") as i32)?))
        }
        "inspect" => {
            let c = crops(slot, w)?;
            Ok(json!(actions::inspect(w, c, num("object") as i32)?))
        }
        "pulse" => {
            let c = crops(slot, w)?;
            let index = num("index") as usize;
            let mut pulse = w.pulses.get(index).ok_or(Error::Index)?.clone();
            let done = pulse.pulse(w, c);
            let delay = pulse.delay;
            w.pulses[index] = pulse;
            Ok(json!([done?, delay]))
        }
        "script" => {
            let c = crops(slot, w)?;
            let script = w
                .scripts
                .get(num("index") as usize)
                .ok_or(Error::Index)?
                .clone();
            Ok(json!(actions::script(w, c, &script, num("stage") as i32)?))
        }
        other if other.starts_with("bin") => bin_step(op, w),
        "fileHandle" if w.spirit.is_some() => {
            if op["stage"].is_i64() {
                w.file_stage = num("stage") as i32;
            }
            let first = w.spirit.unwrap();
            zone::spirit_handle(w, first)?;
            Ok(json!(w.file_stage))
        }
        other if other.starts_with("zone") || other == "spiritFile" => zone_step(op, w),
        "payListen" | "pay" | "payFile" | "fileHandle" => pay_step(op, w, slot),
        "digOpen" | "digHandle" => dig_step(op, w, slot),
        "sackListen" | "sack" | "sackFor" => sack_step(op, w),
        other if other.starts_with("seed") || other.starts_with("stump") => {
            seedling_step(op, w, slot)
        }
        "leprechaunListen" | "storeOpen" | "storeClose" | "storeButton" | "storeInput" | "note"
        | "leprechaun" => leprechaun_step(op, w),
        other => panic!("unknown op {other}"),
    }
}

/// Puts the native map in the original's order (`patches` of the last
/// snapshot), keeping patches the snapshot did not list at the end.
fn reorder(c: &mut Crops, order: &[i64]) {
    c.patches.sort_by_key(|(fp, _)| {
        order
            .iter()
            .position(|o| *o == i64::from(fp.ordinal()))
            .unwrap_or(usize::MAX)
    });
}

fn sorted(v: &Value) -> Value {
    match v {
        Value::Array(rows) => {
            let mut rows = rows.clone();
            rows.sort_by_key(|r| r["patch"].as_i64().unwrap());
            Value::Array(rows)
        }
        other => other.clone(),
    }
}

/// Replays one case; returns the operations' rows in the corpus's form,
/// with each row's `patches` sorted by patch (the original's order is the
/// HashMap's, replayed through [`reorder`]).
pub fn replay(case: &Value, defs: &Defs) -> Vec<(Value, Value)> {
    let mut w = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
        defs,
        pulses: Vec::new(),
        scripts: Vec::new(),
        bin_pulses: Vec::new(),
        compost: None,
        pending: None,
        file: None,
        file_npc: None,
        file_stage: 0,
        spirit: None,
        zone: None,
        pay_listened: false,
        dig: None,
        seed_listened: false,
        seedlings: None,
        stumps: None,
    };
    let mut bin_order: Vec<i64> = Vec::new();
    let mut slot: Option<Crops> = None;
    let mut out = Vec::new();
    let expected = case["expected"].as_array().unwrap();
    let mut order: Vec<i64> = Vec::new();
    for (n, op) in case["ops"].as_array().unwrap().iter().enumerate() {
        if let Some(c) = slot.as_mut() {
            reorder(c, &order);
        }
        if let Some(c) = w.compost.as_mut() {
            c.bins.sort_by_key(|(b, _)| {
                bin_order
                    .iter()
                    .position(|o| *o == i64::from(b.ordinal()))
                    .unwrap_or(usize::MAX)
            });
        }
        w.trace.clear();
        let mut row = Map::new();
        match step(op, &mut w, &mut slot) {
            Ok(v) => {
                row.insert("result".into(), v);
            }
            Err(e) => {
                row.insert("throws".into(), json!(failure(&e)));
            }
        }
        row.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        row.insert(
            "patches".into(),
            slot.as_ref().map_or(Value::Null, |c| {
                Value::Array(c.values().map(fields).collect())
            }),
        );
        if let Some(c) = w.compost.as_ref() {
            let mut bins: Vec<Value> = c
                .bins
                .iter()
                .map(|(_, b)| bin_fields(&compost::lock(b)))
                .collect();
            bins.sort_by_key(|b| b["bin"].as_i64().unwrap());
            row.insert("bins".into(), Value::Array(bins));
        }
        if let Some(t) = w.seedlings.as_ref() {
            let rows: Vec<Value> = t
                .seedlings
                .iter()
                .map(|s| json!([s.id, s.ttl, s.sapling]))
                .collect();
            row.insert("seedlings".into(), Value::Array(rows));
        }
        if let Some(t) = w.stumps.as_ref() {
            let rows: Vec<Value> = t.stumps.iter().map(|s| json!([s.varbit, s.ttl])).collect();
            row.insert("stumps".into(), Value::Array(rows));
        }
        row.insert("varbits".into(), w.state["varbits"].clone());
        let mut e = expected[n].clone();
        if let Some(rows) = e.get_mut("bins").and_then(Value::as_array_mut) {
            bin_order = rows.iter().map(|r| r["bin"].as_i64().unwrap()).collect();
            rows.sort_by_key(|r| r["bin"].as_i64().unwrap());
        }
        if let Some(rows) = e["patches"].as_array() {
            order = rows.iter().map(|r| r["patch"].as_i64().unwrap()).collect();
        }
        let p = sorted(&e["patches"]);
        e["patches"] = p;
        let mut a = Value::Object(row);
        let p = sorted(&a["patches"]);
        a["patches"] = p;
        out.push((e, a));
    }
    out
}
