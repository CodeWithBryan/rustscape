//! Replays the familiar dialogue corpus over `world::summoning::dialogues`
//! with a recording world that answers as the oracle's adapters do.
use rs09_server::world::summoning::dialogues::{self as d, Error, Result, Speaker, Step};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Default)]
struct Node {
    kind: String,
    id: i32,
    owner: Option<String>,
    item_id: i32,
    summoning: i32,
    room: bool,
    teleport: bool,
    familiar: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Plugin {
    Familiar,
    Dismiss,
    Teleporter(d::Teleporter),
    Beaver,
}

struct World {
    nodes: BTreeMap<String, Node>,
    draws: Vec<i32>,
    trace: Vec<Value>,
    stage: i32,
    npc: Option<String>,
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn me(&self) -> &Node {
        &self.nodes["p"]
    }
    fn draw(&mut self) -> Result<i32> {
        if self.draws.is_empty() {
            return Err(Error::Binding("no draw left".into()));
        }
        Ok(self.draws.remove(0))
    }
}

impl d::Host for World {
    type Node = String;
    fn player(&mut self) -> Result<String> {
        Ok("p".into())
    }
    fn stage(&mut self) -> i32 {
        self.stage
    }
    fn set_stage(&mut self, stage: i32) {
        self.stage = stage;
    }
    fn npc(&mut self) -> Option<String> {
        self.npc.clone()
    }
    fn set_npc(&mut self, npc: Option<String>) {
        self.npc = npc;
    }
    fn is_familiar(&mut self, node: &String) -> Result<bool> {
        Ok(matches!(self.nodes[node].kind.as_str(), "familiar" | "pet"))
    }
    fn owner(&mut self, familiar: &String) -> Result<Option<String>> {
        Ok(self.nodes[familiar].owner.clone())
    }
    fn same(&mut self, a: &String, b: &String) -> bool {
        a == b
    }
    fn packet_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["packetMessage", text]));
        Ok(())
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["sendMessage", text]));
        Ok(())
    }
    fn send_dialogues(
        &mut self,
        speaker: Speaker<String>,
        expression: Option<rs09_server::world::dialogue::FacialExpression>,
        lines: &[&str],
    ) -> Result<()> {
        let who = match speaker {
            Speaker::Player => "player".to_owned(),
            Speaker::Npc(n) => format!("@{n}"),
        };
        self.emit(json!([
            "dialogue",
            who,
            expression.map(|e| e.name()),
            lines
        ]));
        Ok(())
    }
    fn send_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["options", title, options]));
        Ok(())
    }
    fn end(&mut self) -> Result<()> {
        self.emit(json!(["end"]));
        Ok(())
    }
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32> {
        self.emit(json!(["random", a, b]));
        self.draw()
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        self.emit(json!(["random", max]));
        self.draw()
    }
    fn familiar(&mut self) -> Result<Option<String>> {
        Ok(self.me().familiar.clone())
    }
    fn start_following(&mut self, familiar: &String) -> Result<()> {
        self.emit(json!(["startFollowing", format!("@{familiar}")]));
        Ok(())
    }
    fn is_pet(&mut self, familiar: &String) -> Result<bool> {
        Ok(self.nodes[familiar].kind == "pet")
    }
    fn pet_item_id(&mut self, pet: &String) -> Result<i32> {
        Ok(self.nodes[pet].item_id)
    }
    fn remove_details(&mut self, item_id: i32) -> Result<()> {
        self.emit(json!(["removeDetails", item_id]));
        Ok(())
    }
    fn dismiss(&mut self) -> Result<()> {
        self.emit(json!(["dismiss"]));
        Ok(())
    }
    fn check_teleport(&mut self, level: i32) -> Result<bool> {
        self.emit(json!(["checkTeleport", level]));
        Ok(self.me().teleport)
    }
    fn teleport_normal(&mut self, location: [i32; 3]) -> Result<()> {
        self.emit(json!(["teleport", location, "NORMAL"]));
        Ok(())
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        assert_eq!(skill, d::SUMMONING);
        Ok(self.me().summoning)
    }
    fn open_graahk_file(&mut self, npc: Option<String>) -> Result<()> {
        let args: Vec<String> = npc.iter().map(|n| format!("@{n}")).collect();
        self.emit(json!(["openDialogue", "SpiritGraahkDialogueFile", args]));
        // The recording labeller: the declarations in order, exec run once.
        for step in d::GRAAHK_FILE {
            match *step {
                Step::Exec => {
                    self.emit(json!(["exec"]));
                    let draw = d::Host::random(self, 4)?;
                    if let Some(label) = d::graahk_label(draw) {
                        self.emit(json!(["loadLabel", label]));
                    }
                }
                Step::Label(name) => self.emit(json!(["label", [name]])),
                Step::Player(e, lines) => self.emit(json!(["labelPlayer", e.name(), lines])),
                Step::Npc(e, lines) => self.emit(json!(["labelNpc", e.name(), lines])),
            }
        }
        Ok(())
    }
}

impl d::OptionHost for World {
    type Node = String;
    fn open_dialogue(&mut self, id: i32, npc: &String) -> Result<bool> {
        self.emit(json!(["open", id, [format!("@{npc}")]]));
        Ok(true)
    }
    fn as_npc(&mut self, node: &String) -> Result<String> {
        match self.nodes[node].kind.as_str() {
            "familiar" | "pet" | "npc" => Ok(node.clone()),
            _ => Err(Error::Cast),
        }
    }
    fn id(&mut self, node: &String) -> Result<i32> {
        Ok(self.nodes[node].id)
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["animate", id]));
        Ok(())
    }
    fn teleport(&mut self, location: [i32; 3]) -> Result<()> {
        self.emit(json!(["playerTeleport", location]));
        Ok(())
    }
    fn inventory_add(&mut self, id: i32) -> Result<bool> {
        self.emit(json!(["inventoryAdd", id, 1]));
        Ok(self.me().room)
    }
    fn packet_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["packetMessage", text]));
        Ok(())
    }
    fn replace_scenery(&mut self, scenery: &String, id: i32, ticks: i32) -> Result<()> {
        self.emit(json!(["replaceScenery", format!("@{scenery}"), id, ticks]));
        Ok(())
    }
}

fn plugin(name: &str) -> Plugin {
    match name {
        "familiar" => Plugin::Familiar,
        "dismiss" => Plugin::Dismiss,
        "lava" => Plugin::Teleporter(d::Teleporter::LavaTitan),
        "kyatt" => Plugin::Teleporter(d::Teleporter::Kyatt),
        "graahk" => Plugin::Teleporter(d::Teleporter::Graahk),
        "beaver" => Plugin::Beaver,
        other => panic!("{other}"),
    }
}

fn ids(plugin: Plugin) -> Vec<i32> {
    match plugin {
        Plugin::Familiar => d::FAMILIAR_DIALOGUE_IDS.to_vec(),
        Plugin::Dismiss => vec![d::dialogue_key(d::DISMISS_DIALOGUE)],
        Plugin::Teleporter(d::Teleporter::LavaTitan) => d::LAVA_TITAN_DIALOGUE.to_vec(),
        Plugin::Teleporter(d::Teleporter::Kyatt) => d::KYATT_DIALOGUE.to_vec(),
        Plugin::Teleporter(d::Teleporter::Graahk) => d::GRAAHK_DIALOGUE.to_vec(),
        Plugin::Beaver => d::BEAVER_DIALOGUE.to_vec(),
    }
}

type Keys = &'static [(i32, &'static str)];

fn registrations(world: &mut World, class: &str) {
    let (name, npcs, scenery): (&str, Keys, Keys) = match class {
        "lavaOption" => (d::LAVA_TITAN_OPTION_CLASS, &d::LAVA_TITAN_OPTIONS, &[]),
        "graahkOption" => (d::GRAAHK_OPTION_CLASS, &d::GRAAHK_OPTIONS, &[]),
        "kyattOption" => (
            d::KYATT_OPTION_CLASS,
            &d::KYATT_NPC_OPTIONS,
            &d::KYATT_SCENERY_OPTIONS,
        ),
        other => panic!("{other}"),
    };
    for (id, key) in npcs {
        world.emit(json!(["npcHandler", id, key, name]));
    }
    for (id, key) in scenery {
        world.emit(json!(["sceneryHandler", id, key, name]));
    }
}

fn error_name(e: &Error) -> &'static str {
    match e {
        Error::Null => "Null",
        Error::Cast => "Cast",
        Error::Index => "Index",
        Error::Binding(_) => "Binding",
    }
}

pub fn replay(case: &Value) -> Value {
    let state = &case["state"];
    let mut nodes = BTreeMap::new();
    for (key, n) in state["nodes"].as_object().unwrap() {
        let s = |k: &str| n.get(k).and_then(Value::as_str).map(str::to_owned);
        let i = |k: &str| n.get(k).and_then(Value::as_i64).map_or(0, |v| v as i32);
        let b = |k: &str, d: bool| n.get(k).and_then(Value::as_bool).unwrap_or(d);
        nodes.insert(
            key.clone(),
            Node {
                kind: s("kind").unwrap(),
                id: n.get("id").and_then(Value::as_i64).map_or(-1, |v| v as i32),
                owner: s("owner"),
                item_id: i("itemId"),
                summoning: i("summoning"),
                room: b("room", false),
                teleport: b("teleport", true),
                familiar: s("familiar"),
            },
        );
    }
    let mut world = World {
        nodes,
        draws: state["draws"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_i64().unwrap() as i32)
            .collect(),
        trace: vec![],
        stage: 0,
        npc: None,
    };
    let mut current: Option<Plugin> = None;
    let mut out = vec![];
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let kind = op["op"].as_str().unwrap();
        let class = op.get("class").and_then(Value::as_str).unwrap_or("");
        let result: Result<Value> = match kind {
            "new" => {
                current = Some(plugin(class));
                world.stage = 0;
                world.npc = None;
                Ok(Value::Null)
            }
            "open" => {
                let args: Vec<String> = op["args"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap().to_owned())
                    .collect();
                match current.unwrap() {
                    Plugin::Familiar => d::familiar_open(&mut world, &args),
                    Plugin::Dismiss => d::dismiss_open(&mut world),
                    Plugin::Teleporter(t) => d::teleporter_open(&mut world, t, &args),
                    Plugin::Beaver => d::beaver_open(&mut world, &args),
                }
                .map(Value::Bool)
            }
            "handle" => {
                let button = op["button"].as_i64().unwrap() as i32;
                match current.unwrap() {
                    Plugin::Familiar => d::familiar_handle(&mut world),
                    Plugin::Dismiss => d::dismiss_handle(&mut world, button),
                    Plugin::Teleporter(t) => d::teleporter_handle(&mut world, t, button),
                    Plugin::Beaver => d::beaver_handle(&mut world),
                }
                .map(Value::Bool)
            }
            "ids" => Ok(json!(ids(plugin(class)))),
            "register" => {
                registrations(&mut world, class);
                Ok(Value::Null)
            }
            "option" => {
                let node = op["node"].as_str().unwrap().to_owned();
                match class {
                    "lavaOption" => d::lava_titan_option(&mut world, &node),
                    "graahkOption" => d::graahk_option(&mut world, &node),
                    "kyattOption" => d::kyatt_option(&mut world, &node),
                    other => panic!("{other}"),
                }
                .map(Value::Bool)
            }
            "key" => Ok(json!(d::dialogue_key(op["name"].as_str().unwrap()))),
            other => panic!("{other}"),
        };
        let mut row = Map::new();
        match result {
            Ok(v) => {
                row.insert("result".into(), v);
            }
            Err(e) => {
                row.insert("throws".into(), json!(error_name(&e)));
            }
        }
        row.insert("trace".into(), Value::Array(world.trace.clone()));
        if current.is_some() {
            row.insert("stage".into(), json!(world.stage));
            row.insert(
                "npc".into(),
                json!(world.npc.as_ref().map(|n| format!("@{n}"))),
            );
        }
        out.push(Value::Object(row));
    }
    Value::Array(out)
}
