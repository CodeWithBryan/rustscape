//! Alfred Grimhand's Barcrawl (world::content::kandarin::barcrawl,
//! docs/barcrawl.md): the manager, its save hooks, the bar types' data,
//! messages and effects, and the replay of the JVM corpus fixtures/barcrawl
//! (oracle/barcrawl: the original classes over the dialogue content kit)
//! over the kit's recording host.
use rs09_game_core::java_json::Json;
use rs09_server::world::content::kandarin::barcrawl::{
    self as bc, BARS, Effects, Manager, SaveError,
};

#[derive(Default)]
struct Rec {
    calls: Vec<String>,
    hitpoints: i32,
}

impl Effects for Rec {
    type Error = ();
    fn message(&mut self, text: &str) -> Result<(), ()> {
        self.calls.push(format!("message {text}"));
        Ok(())
    }
    fn chat(&mut self, text: &str) -> Result<(), ()> {
        self.calls.push(format!("chat {text}"));
        Ok(())
    }
    fn hit(&mut self, amount: i32) -> Result<(), ()> {
        self.calls.push(format!("hit {amount}"));
        Ok(())
    }
    fn level(&mut self, skill: i32) -> Result<i32, ()> {
        self.calls.push(format!("level {skill}"));
        Ok(self.hitpoints)
    }
    fn update_level(&mut self, skill: i32, amount: i32, maximum: i32) -> Result<(), ()> {
        self.calls
            .push(format!("update {skill} {amount} {maximum}"));
        Ok(())
    }
    fn player_dialogue(&mut self, text: &str) -> Result<(), ()> {
        self.calls.push(format!("dialogue {text}"));
        Ok(())
    }
    fn shake_camera(&mut self) -> Result<(), ()> {
        self.calls.push("shake".into());
        Ok(())
    }
    fn open_card(&mut self) -> Result<(), ()> {
        self.calls.push("open 220".into());
        Ok(())
    }
    fn card_string(&mut self, text: &str, child: i32) -> Result<(), ()> {
        self.calls.push(format!("string {child} {text}"));
        Ok(())
    }
}

#[test]
fn the_types_are_the_originals() {
    let npcs: Vec<&[i32]> = BARS.iter().map(|b| b.npcs).collect();
    assert_eq!(
        npcs,
        [
            &[733][..],
            &[848],
            &[735],
            &[739],
            &[737],
            &[738],
            &[731],
            &[568],
            &[3217, 736],
            &[734]
        ]
    );
    let coins: Vec<i32> = BARS.iter().map(|b| b.coins).collect();
    assert_eq!(coins, [50, 10, 15, 12, 8, 18, 10, 7, 70, 8]);
    assert_eq!(coins.iter().sum::<i32>(), 208);
    // The constants and ids agree with NPCTalkListener's table.
    for (i, (name, ids)) in rs09_server::world::npc_classes::talk::BARCRAWL_TYPES
        .iter()
        .enumerate()
    {
        assert_eq!(BARS[i].constant, *name);
        assert_eq!(BARS[i].npcs, *ids);
        assert_eq!(bc::ordinal_of(name), Some(i));
    }
    assert_eq!(bc::for_id(736), Some(8));
    assert_eq!(bc::for_id(1), None);
    // Two lines of dialogue for the Blue Moon and the Rising Sun only.
    let two: Vec<usize> = (0..10).filter(|&i| BARS[i].dialogue.len() > 1).collect();
    assert_eq!(two, [0, 8]);
}

#[test]
fn the_manager_finishes_resets_and_draws() {
    let mut m = Manager::default();
    assert!(!m.is_finished());
    for i in 0..10 {
        m.complete(i);
    }
    assert!(m.is_finished());
    m.started = true;
    m.reset();
    assert_eq!(m, Manager::default());
    m.complete(0);
    let mut r = Rec::default();
    bc::read(&mut r, &m).unwrap();
    assert_eq!(r.calls[0], "open 220");
    assert_eq!(
        r.calls[1],
        "string 1 <col=0000FF>The Official Alfred Grimhand Barcrawl!"
    );
    assert_eq!(r.calls[2], "string 3 <col=00FF00>BlueMoon Inn - Complete!");
    assert_eq!(
        r.calls[11],
        "string 12 <col=FF0000>Rusty Anchor Inn - Not Completed..."
    );
    for i in 0..10 {
        m.complete(i);
    }
    let mut r = Rec::default();
    bc::read(&mut r, &m).unwrap();
    assert_eq!(
        r.calls,
        ["message You are too drunk to be able to read the barcrawl card."]
    );
}

#[test]
fn the_save_hooks_round_trip_and_fail_as_the_original() {
    let mut m = Manager {
        started: true,
        ..Manager::default()
    };
    m.complete(3);
    let mut root = Json::object();
    m.save(&mut root).unwrap();
    let crawl = root.get("barCrawl").unwrap();
    assert!(matches!(crawl.get("started"), Some(Json::Bool(true))));
    let mut back = Manager::default();
    back.parse(&root).unwrap();
    assert_eq!(back, m);
    // No barCrawl: nothing read.
    let mut fresh = Manager::default();
    fresh.parse(&Json::object()).unwrap();
    assert_eq!(fresh, Manager::default());
    // Eleven bars: the first ten written, then the index fails.
    let mut long = Json::object();
    let mut crawl = Json::object();
    crawl.put("started", Json::Bool(false)).unwrap();
    crawl
        .put("bars", Json::Array(vec![Json::Bool(true); 11]))
        .unwrap();
    long.put("barCrawl", crawl).unwrap();
    let mut m = Manager::default();
    assert_eq!(m.parse(&long), Err(SaveError::Index));
    assert!(m.is_finished());
}

#[test]
fn messages_and_effects_are_the_originals() {
    let run = |ordinal: usize, start: bool, effect: bool| {
        let mut r = Rec {
            hitpoints: 10,
            ..Rec::default()
        };
        if effect {
            bc::effect(&mut r, ordinal).unwrap();
        } else {
            bc::message(&mut r, ordinal, start).unwrap();
        }
        r.calls
    };
    assert_eq!(
        run(0, true, false),
        [
            "message You buy some Uncle Humphrey's Gutrot.",
            "message You drink the Uncle Humphrey's Gutrot."
        ]
    );
    assert_eq!(
        run(0, false, true),
        [
            "chat Blearrgh!",
            "hit 1",
            "update 0 -1 0",
            "update 1 -1 0",
            "update 2 -1 0",
            "update 13 -1 0"
        ]
    );
    // BLUEBERRY_BAR's start: the default "You buy a a ..." (isPlusN false).
    assert_eq!(
        run(1, true, false),
        [
            "message You buy a a Fire Toad Blast.",
            "message Your mouth and throat burns as you gulp it down."
        ]
    );
    // FLYING_HORSE_INN: 15% of the hitpoints level, truncated.
    assert_eq!(run(4, false, true), ["level 3", "hit 1"]);
    // FORESTERS_ARMS: addBonus(player, ATTACK, ...) lowers by 0.
    assert_eq!(
        run(5, false, true),
        [
            "update 1 0 0",
            "update 9 0 0",
            "update 11 0 0",
            "update 8 0 0"
        ]
    );
    assert_eq!(
        run(7, false, false),
        [
            "message Zamo signs your card.",
            "dialogue Mmmmm, dat was luverly..."
        ]
    );
    assert_eq!(run(8, true, false)[0], "shake");
    assert_eq!(
        run(9, false, false),
        ["message The bartender signs your card."]
    );
    assert_eq!(run(9, false, true), ["chat Hiccup!"]);
    assert!(bc::is_plus_n("Apple") && !bc::is_plus_n("Fire"));
    assert!(bc::is_plus_n("Hand of Death") && !bc::is_plus_n("Heart Stopper"));
}

// ------------------------------------------------------------- the corpus

#[path = "../../../oracle/content-kit/hosts.rs"]
mod hosts;
#[path = "../../../oracle/content-kit/dialogue.rs"]
mod kit;
#[path = "../../../oracle/dialogue-dsl/native.rs"]
mod native;

use native::Model;
use rs09_server::world::dialogue::{self as d, Arg, Entity, NodeHandle, Plugin, Registry};
use serde_json::{Value as J, json};

/// The player's attribute the manager lives in.
const INSTANCE: &str = "barcrawl-inst";

/// The login listener's manager, `None` when the player has none (the
/// recording host keeps its state under the kit map's "barcrawl").
fn stored(m: &Model) -> Option<Manager> {
    m.stored_attribute(INSTANCE)?;
    let mut manager = Manager::default();
    if let Some(v) = m.kit.get("barcrawl") {
        manager.started = v["started"].as_bool().unwrap();
        for (i, b) in v["bars"].as_array().unwrap().iter().enumerate() {
            manager.bars[i] = b.as_bool().unwrap();
        }
    }
    Some(manager)
}

/// Writes the player's manager back; a fresh one (no attribute) is dropped.
fn store(m: &mut Model, manager: &Manager) {
    if m.stored_attribute(INSTANCE).is_some() {
        let value = json!({"started": manager.started, "bars": manager.bars.to_vec()});
        m.kit.insert("barcrawl".into(), value);
    }
}

/// `BarcrawlManager.getInstance(player)`: the attribute read (the Player
/// stand-in's getAttribute), then the stored manager or `None` for a fresh.
fn instance(m: &mut Model) -> d::Result<Option<Manager>> {
    m.emit("getAttribute", vec![json!(0), json!(INSTANCE)])?;
    Ok(stored(m))
}

/// The pulses GameWorld.Pulser keeps: (delay, drink ordinal or `None` for
/// the Rising Sun's camera reset).
fn submit(m: &mut Model, delay: i32, drink: Option<usize>) -> d::Result<()> {
    m.emit("submitPulse", vec![json!(delay)])?;
    let pulses = m.kit.entry("barcrawlPulses").or_insert_with(|| json!([]));
    pulses.as_array_mut().unwrap().push(json!([delay, drink]));
    Ok(())
}

/// What the oracle's stand-ins record for BarcrawlType's and the card's
/// calls on the player; `null` is a fresh manager's null player (every call
/// a NullPointerException).
struct Recorder<'a> {
    m: &'a mut Model,
    null: bool,
}

impl Recorder<'_> {
    fn emit(&mut self, name: &str, args: Vec<J>) -> d::Result<()> {
        if self.null {
            return Err(d::Error::Null);
        }
        self.m.emit(name, args)
    }
}

impl Effects for Recorder<'_> {
    type Error = d::Error;
    fn message(&mut self, text: &str) -> d::Result<()> {
        self.emit("dispatch", vec![json!(0)])?;
        self.emit("dmessage", vec![json!(0), json!(text)])
    }
    fn messages(&mut self, texts: &[&str]) -> d::Result<()> {
        self.emit("dispatch", vec![json!(0)])?;
        for t in texts {
            self.emit("dmessage", vec![json!(0), json!(t)])?;
        }
        Ok(())
    }
    fn chat(&mut self, text: &str) -> d::Result<()> {
        self.emit("sendChat", vec![json!(0), json!(text)])
    }
    fn hit(&mut self, amount: i32) -> d::Result<()> {
        self.emit(
            "manualHit",
            vec![json!(0), json!(0), json!(amount), json!("NORMAL")],
        )
    }
    fn level(&mut self, skill: i32) -> d::Result<i32> {
        self.emit("skillLevel", vec![json!(0), json!(skill)])?;
        let fresh = if skill == 3 { 10 } else { 1 };
        Ok(self.m.source["skills"][skill.to_string()]
            .as_i64()
            .map_or(fresh, |v| v as i32))
    }
    fn update_level(&mut self, skill: i32, amount: i32, maximum: i32) -> d::Result<()> {
        self.emit(
            "updateLevel",
            vec![json!(0), json!(skill), json!(amount), json!(maximum)],
        )
    }
    fn player_dialogue(&mut self, text: &str) -> d::Result<()> {
        self.emit("interpreter", vec![json!(0)])?;
        let interp = self.m.interp.clone();
        let entity: Entity<Model> = bc::player_entity(&self.m.node.clone());
        let lines = rs09_server::world::content::java_plugin::lines(&[text]);
        interp
            .send_dialogues_for(self.m, Some(&entity), -1, &lines)
            .map(|_| ())
    }
    fn shake_camera(&mut self) -> d::Result<()> {
        self.emit("camera", camera("SHAKE"))?;
        submit(self.m, 3, None)
    }
    fn open_card(&mut self) -> d::Result<()> {
        self.emit("manager", vec![json!(0)])?;
        self.emit("openInterface", vec![json!(0), json!(bc::COMPONENT)])
    }
    fn card_string(&mut self, text: &str, child: i32) -> d::Result<()> {
        self.emit("dispatch", vec![json!(0)])?;
        self.emit(
            "text",
            vec![json!(0), json!(text), json!(bc::COMPONENT), json!(child)],
        )
    }
}

/// `CameraContext(player, type, 4, 4, 1, 4, 4)` as PacketRepository records it.
fn camera(kind: &str) -> Vec<J> {
    let mut args = vec![json!("CameraViewPacket"), json!(0), json!(kind)];
    args.extend([4, 4, 1, 4, 4].map(|v| json!(v)));
    args
}

fn recorder(m: &mut Model) -> Recorder<'_> {
    Recorder { m, null: false }
}

impl bc::BarcrawlHost for Model {
    fn barcrawl(&mut self, _: &NodeHandle) -> d::Result<Manager> {
        Ok(instance(self)?.unwrap_or_default())
    }
    fn set_barcrawl(&mut self, _: &NodeHandle, manager: Manager) -> d::Result<()> {
        store(self, &manager);
        Ok(())
    }
    fn barcrawl_message(&mut self, _: &NodeHandle, ordinal: usize, start: bool) -> d::Result<()> {
        bc::message(&mut recorder(self), ordinal, start)
    }
    fn barcrawl_drink(&mut self, _: &NodeHandle, ordinal: usize) -> d::Result<()> {
        self.emit("lock", vec![json!(0), json!(6)])?;
        submit(self, 6, Some(ordinal))
    }
}

/// A save hook's exception, or a recorded call's failure.
enum HookError {
    Save(SaveError),
    Call(d::Error),
}
impl From<SaveError> for HookError {
    fn from(e: SaveError) -> Self {
        HookError::Save(e)
    }
}
fn hook_error(e: HookError) -> d::Error {
    match e {
        HookError::Call(e) => e,
        HookError::Save(SaveError::Cast) => d::Error::Cast,
        HookError::Save(SaveError::Null) => d::Error::Null,
        HookError::Save(SaveError::Index) => d::Error::Index,
    }
}

fn to_serde(v: &Json) -> J {
    match v {
        Json::Null => J::Null,
        Json::Bool(b) => json!(b),
        Json::Int(i) => json!(i),
        Json::Double(f) => json!(f),
        Json::Text(t) => json!(t),
        Json::Array(a) => J::Array(a.iter().map(to_serde).collect()),
        Json::Object(o) => J::Object(o.iter().map(|(k, v)| (k.clone(), to_serde(v))).collect()),
    }
}

/// The oracle's own actions (oracle/barcrawl/ops).
fn extra(m: &mut Model, a: &J) -> Option<d::Result<J>> {
    Some(match a["op"].as_str()? {
        "login" => login(m),
        "parse" => parse(m, &a["save"]),
        "save" => save(m),
        "read" => read(m),
        "talkBar" => talk_bar(m, a["id"].as_i64().unwrap() as i32),
        "bar" => bar(m, a),
        "pulses" => pulses(m),
        _ => return None,
    })
}

/// `new BarcrawlManager().login(player)`: a new manager in the attribute.
fn login(m: &mut Model) -> d::Result<J> {
    let args = vec![json!(0), json!(INSTANCE), json!("BarcrawlManager")];
    m.emit("setAttribute", args)?;
    m.store_attribute(INSTANCE, Some(json!("BarcrawlManager")));
    m.kit.remove("barcrawl");
    Ok(J::Null)
}

/// `parsePlayer(player, save)`.
fn parse(m: &mut Model, save: &J) -> d::Result<J> {
    let root = rs09_game_core::java_json::parse(&save.to_string()).unwrap();
    let present = m.stored_attribute(INSTANCE).is_some();
    let mut manager = stored(m).unwrap_or_default();
    let result = manager.parse_with(&root, || {
        m.emit("getAttribute", vec![json!(0), json!(INSTANCE)])
            .map_err(HookError::Call)
    });
    if present {
        store(m, &manager);
    }
    result.map(|_| J::Null).map_err(hook_error)
}

/// `savePlayer(player, save)`: the save it writes.
fn save(m: &mut Model) -> d::Result<J> {
    let manager = instance(m)?.unwrap_or_default();
    let mut root = Json::Object(Vec::new());
    manager
        .save(&mut root)
        .map_err(|e| hook_error(HookError::Save(e)))?;
    Ok(to_serde(&root))
}

/// `BarcrawlManager.getInstance(player).read()`.
fn read(m: &mut Model) -> d::Result<J> {
    match instance(m)? {
        Some(manager) => bc::read(&mut recorder(m), &manager)?,
        None => bc::read(&mut Recorder { m, null: true }, &Manager::default())?,
    }
    Ok(J::Null)
}

/// NPCTalkListener's barcrawl talk: `open("barcrawl dialogue", id,
/// BarcrawlType.forId(id))`.
fn talk_bar(m: &mut Model, id: i32) -> d::Result<J> {
    let args: Vec<Arg<Model>> = match bc::for_id(id) {
        Some(ordinal) => bc::talk_args(id, ordinal),
        None => vec![Arg::Int(id), Arg::Null],
    };
    let key: Vec<u16> = bc::DIALOGUE_KEY.encode_utf16().collect();
    let interp = m.interp.clone();
    Ok(json!(interp.open(
        m,
        Registry::<Model>::dialogue_key(&key),
        &args
    )?))
}

/// A type's `message(player, start)` or `effect(player)`.
fn bar(m: &mut Model, a: &J) -> d::Result<J> {
    let ordinal = bc::ordinal_of(a["type"].as_str().unwrap()).unwrap();
    if a["call"] == "effect" {
        bc::effect(&mut recorder(m), ordinal)?;
    } else {
        bc::message(&mut recorder(m), ordinal, a["start"] == json!(true))?;
    }
    Ok(J::Null)
}

/// The kept pulses, the least delay first: the drink's `message(false)` and
/// `effect`, the camera's reset.
fn pulses(m: &mut Model) -> d::Result<J> {
    let mut ran = 0;
    loop {
        let Some(list) = m
            .kit
            .get_mut("barcrawlPulses")
            .and_then(J::as_array_mut)
            .filter(|l| !l.is_empty())
        else {
            return Ok(json!(ran));
        };
        let mut next = 0;
        for i in 1..list.len() {
            if list[i][0].as_i64() < list[next][0].as_i64() {
                next = i;
            }
        }
        let pulse = list.remove(next);
        m.emit("runPulse", vec![pulse[0].clone()])?;
        match pulse[1].as_u64() {
            Some(ordinal) => {
                bc::message(&mut recorder(m), ordinal as usize, false)?;
                bc::effect(&mut recorder(m), ordinal as usize)?;
            }
            None => m.emit("camera", camera("RESET"))?,
        }
        ran += 1;
    }
}

fn prototype(class: &str) -> Option<Plugin<Model>> {
    match class {
        bc::DIALOGUE_CLASS => Some(bc::dialogue_prototype()),
        bc::GUARD_CLASS => Some(bc::guard_prototype()),
        _ => None,
    }
}

/// The JVM corpus (fixtures/barcrawl) replayed over the kit's recording
/// host with this port's manager, types and both dialogues.
#[test]
fn replays_the_original_barcrawl() {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/barcrawl");
    let read = |name: &str| std::fs::read_to_string(fixture.join(name)).unwrap();
    let corpus: &'static str = Box::leak(read("oracle.jsonl").into_boxed_str());
    kit::replay_extended(
        "barcrawl",
        corpus,
        &read("provenance.json"),
        prototype,
        extra,
    );
}
