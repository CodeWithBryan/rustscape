//! Native replay of the agility corpus (AgilityHandler, AgilityCourse, the
//! Gnome Stronghold, Barbarian Outpost and Wilderness courses and the first
//! AgilityShortcut classes).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result, log, kept pulses and course must equal the
//! original's.
use rs09_game_core::random::JavaRandom;
use rs09_server::definitions::item::Shared;
use rs09_server::pulses;
use rs09_server::world::agility::{
    self as ag, After, AgilityCourse, AgilityMovement, AgilityPulse, BARB_CLASS, BARB_GUARD_CLASS,
    CourseHandle, Error, GNOME_CLASS, Host, Logout, Result, Scenery, Target, WILD_CLASS, Walk,
};
use rs09_server::world::agility_brimhaven::{self as br, BrimHost, BrimPulse, Camera, Placed};
use rs09_server::world::agility_grapples::{self as gr, Class, Handler, Instance, Listen};
use rs09_server::world::agility_pyramid::{
    self as py, BlockHandle, MovingBlock, Object, PyramidHost, PyramidPulse, Trap,
};
use rs09_server::world::agility_shortcuts::{self as sc, Shortcut, ShortcutHost, ShortcutPulse};
use rs09_server::world::agility_werewolf::{self as ww, Attr, HintTarget};
use rs09_server::world::brimhaven_dungeon::{self as bd, DungeonPulse};
use rs09_server::world::drop_tables::random::ThreadLocalRandom;
use rs09_server::world::force_movement::{
    self as fm, AnimationHandle, Direction, ForceMoveCtx, Location, Node, Priority, Statics,
};
use rs09_server::world::yanille_dungeon as ya;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};

/// `System.currentTimeMillis()` in the replay: one fixed instant (the
/// corpus's start times are `ago` milliseconds before it, half a second off a
/// whole second, so the original's few milliseconds of run time never change
/// a counted second).
const NOW: i64 = 1_800_000_000_000;

const PLAYER: Node = 0;
const HANDLER: &str = "content.global.skill.agility.AgilityHandler";

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

fn loc(l: Option<Location>) -> Value {
    l.map_or(Value::Null, |l| json!(l))
}

fn place(v: &Value) -> Option<Location> {
    let a = v.as_array()?;
    Some([
        a[0].as_i64().unwrap() as i32,
        a[1].as_i64().unwrap() as i32,
        a[2].as_i64().unwrap() as i32,
    ])
}

#[derive(Clone)]
enum Kept {
    Pulse(AgilityPulse),
    Movement(AgilityMovement),
    /// A ForceMovement submitted by its own `run`.
    Plain(fm::Handle),
    Shortcut(ShortcutPulse),
    /// One of the pyramid's anonymous Pulses.
    Pyramid(PyramidPulse),
    /// One of the Brimhaven arena's anonymous Pulses.
    Brim(BrimPulse),
    /// One of BrimhavenUtils' anonymous Pulses.
    Dungeon(DungeonPulse),
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    random: JavaRandom,
    statics: Statics,
    kept: Vec<Kept>,
    course: Option<CourseHandle>,
    trainers: [bool; 5],
    pipes: [i32; 2],
    logout: BTreeMap<String, Logout>,
    /// BarbarianOutpostCourse's companion `ropeDelay`, 0 in each case.
    rope: i32,
    /// The course whose `configure` registers the options.
    registrar: &'static str,
    /// The shortcuts put on scenery definitions, by id and option.
    shortcuts: BTreeMap<(i32, String), Shortcut>,
    shortcut_statics: sc::Statics,
    /// WildernessCourse's companion `ropeDelay`, 0 in each case.
    wild_rope: i32,
    /// The scripts queued this case, with what each captured.
    scripts: Vec<Script>,
    /// The TunnelShortcut objects' `offset` fields, made by each configure.
    tunnel_offsets: [i32; 3],
    /// The ids UseWithHandler.addHandler was given.
    uses: Vec<i32>,
    /// The listener object "listener_define" made.
    listener: Option<Instance>,
    /// The listeners' handlers by "SCENERY:id:option" ("dest:" first for an override).
    listeners: BTreeMap<String, Handler>,
    /// What the sources printed this operation.
    printed: String,
    /// The moving blocks the case made (node `NPC_BASE + i`).
    blocks: Vec<BlockHandle>,
    /// AgilityPyramidZone.LOCATION_TRAPS' moving block entries.
    traps: BTreeMap<Location, BlockHandle>,
    /// The player's direction once set.
    facing: Option<Direction>,
    /// The spawn of each moving block.
    spawns: Vec<Location>,
    /// BrimhavenArena's LOCATION_TRAPS, DISPENSERS and sawBladeActive.
    brim_traps: BTreeMap<Location, br::Trap>,
    dispensers: [Option<Location>; 24],
    saw: bool,
    /// RandomFunction.randomize's answers given so far.
    randomized: usize,
    /// The werewolf classes' NPCs (node `NPC_BASE + i`): the case's "locals"
    /// first, then each `new NPC(id)`, with the id and the location set.
    ww_npcs: Vec<(i32, Option<Location>)>,
    /// The werewolf classes' handlers by "TYPE:id:option".
    ww_listeners: BTreeMap<String, ww::Handler>,
    /// ContentAPI's attribute store.
    store: HashMap<(Node, String), Attr>,
    /// The case's SkullballBehavior.
    behavior: ww::Behavior,
    /// Kotlin's Random.Default over the case's "tlrSeed".
    tlr: ThreadLocalRandom,
    /// RandomFunction.random(double, double)'s answers given so far.
    drawn: usize,
    /// BrimhavenDungeonListeners' handlers by "TYPE:id:option".
    bd_listeners: BTreeMap<String, bd::Handler>,
    ya_listeners: BTreeMap<String, ya::Handler>,
    /// The case's Boolean "store" values (the player's), until removed.
    flags: HashMap<String, bool>,
}

/// The nodes of the NPCs a case makes.
const NPC_BASE: Node = 100;

/// A queued script's lambda.
#[derive(Clone)]
enum Script {
    /// The werewolf courses'.
    Werewolf(ww::Script),
    /// WildernessCourse's stepping stones: `fail`.
    Wild(bool),
    /// SteppingStoneShortcut's: the destination and the offset.
    Stepping(Location, (i32, i32)),
    /// StileShortcut's and the grapples'.
    Listener(gr::Script),
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    fn at(&self) -> Location {
        place(&self.state["at"]).unwrap()
    }
    /// Whether the case's "quests" lists the quest as complete.
    fn quest(&self, name: &str) -> bool {
        self.state
            .get("quests")
            .and_then(Value::as_array)
            .is_some_and(|q| q.iter().any(|v| v == name))
    }
    /// Whether the case's "equipped" lists the item.
    fn equipped(&self, id: i32) -> bool {
        self.state
            .get("equipped")
            .and_then(Value::as_array)
            .is_some_and(|e| e.iter().any(|v| v == id))
    }
    fn label(&self, node: Node) -> Value {
        if node >= NPC_BASE {
            return json!(format!("n{}", node - NPC_BASE));
        }
        assert_eq!(node, PLAYER, "only the player is an entity here");
        json!("p")
    }
    fn int_entry(&self, key: &str, id: i32, fail: i32) -> i32 {
        self.state
            .get(key)
            .and_then(|m| m.get(id.to_string()))
            .and_then(Value::as_i64)
            .map_or(fail, |v| v as i32)
    }
    fn keep(&mut self, kept: Kept) -> String {
        if let Kept::Movement(m) = &kept
            && let Some(at) = self
                .kept
                .iter()
                .position(|k| matches!(k, Kept::Movement(o) if o.fm.same(&m.fm)))
        {
            return format!("k{at}");
        }
        if let Kept::Plain(m) = &kept
            && let Some(at) = self
                .kept
                .iter()
                .position(|k| matches!(k, Kept::Plain(o) if o.same(m)))
        {
            return format!("k{at}");
        }
        self.kept.push(kept);
        format!("k{}", self.kept.len() - 1)
    }
    fn describe(&self) -> Value {
        let class = |n: u8| format!("{HANDLER}${n}");
        Value::Array(
            self.kept
                .iter()
                .map(|k| match k {
                    Kept::Pulse(p) => match p {
                        AgilityPulse::Fail { delay, .. } => json!([class(2), delay]),
                        AgilityPulse::Delayed { delay, .. } => json!([class(5), delay]),
                        AgilityPulse::Climb { delay, .. } => json!([class(6), delay]),
                        AgilityPulse::Approach { walk } => json!([class(7), 1, walk.start]),
                        AgilityPulse::Walk { delay, .. } => json!([class(8), delay]),
                        AgilityPulse::Swim { counter } => {
                            json!([format!("{BARB_CLASS}$getSwimPulse$1"), 1, counter])
                        }
                        AgilityPulse::WildEntrance { counter, .. } => {
                            json!([format!("{WILD_CLASS}$handleEntranceObstacle$1"), 1, counter])
                        }
                        AgilityPulse::WildPipe { counter } => {
                            json!([format!("{WILD_CLASS}$handlePipe$1"), 1, counter])
                        }
                        AgilityPulse::WildLogFail => {
                            json!([format!("{WILD_CLASS}$handleLogBalance$1"), 5])
                        }
                        AgilityPulse::WildRockReset => {
                            json!([format!("{WILD_CLASS}$handleRockClimb$1"), 4])
                        }
                    },
                    Kept::Plain(m) => {
                        let f = m.read();
                        let pulse = f.pulse.read();
                        json!([
                            "core.game.node.entity.impl.ForceMovement",
                            pulse.delay,
                            pulse.running,
                            f.commence_speed,
                            f.path_speed,
                            f.direction.map(Direction::name)
                        ])
                    }
                    Kept::Shortcut(p) => json!([p.class(), p.delay()]),
                    Kept::Brim(p) => json!([p.class(), p.delay()]),
                    Kept::Dungeon(p) => json!([p.class(), p.delay()]),
                    Kept::Pyramid(p) => match p.counter() {
                        Some(c) => json!([p.class(), p.delay(), c]),
                        None => json!([p.class(), p.delay()]),
                    },
                    Kept::Movement(m) => {
                        let n = match m.after {
                            After::FailWalk { .. } => 1,
                            After::ForceWalk { delayed: false, .. } => 3,
                            After::ForceWalk { delayed: true, .. } => 4,
                        };
                        let f = m.fm.read();
                        let pulse = f.pulse.read();
                        json!([
                            class(n),
                            pulse.delay,
                            pulse.running,
                            f.commence_speed,
                            f.path_speed,
                            f.direction.map(Direction::name)
                        ])
                    }
                })
                .collect(),
        )
    }
    fn course_state(&self) -> Value {
        self.course.as_ref().map_or(Value::Null, |c| {
            let c = c.read();
            json!([c.class, c.passed])
        })
    }
}

impl fm::Host for World {
    fn is_player(&self, entity: Node) -> bool {
        entity == PLAYER
    }
    fn location(&mut self, entity: Node) -> pulses::Result<Option<Location>> {
        let row = json!(["location", self.label(entity)]);
        self.emit(row);
        Ok(Some(self.at()))
    }
    fn animate(
        &mut self,
        entity: Node,
        animation: Option<&AnimationHandle>,
    ) -> pulses::Result<bool> {
        let anim = animation.map_or(Value::Null, |a| {
            let a = a.read();
            json!([a.id, a.priority.name()])
        });
        let row = json!(["animate", self.label(entity), anim]);
        self.emit(row);
        Ok(true)
    }
    fn set_disabled_ticks(&mut self, entity: Node, ticks: i32) -> pulses::Result<()> {
        let row = json!(["disabled_ticks", self.label(entity), ticks]);
        self.emit(row);
        Ok(())
    }
    fn register_force_move(&mut self, entity: Node, c: ForceMoveCtx) -> pulses::Result<bool> {
        let row = json!([
            "register_mask",
            self.label(entity),
            "ForceMove",
            [
                c.start,
                c.dest,
                c.start_arrive,
                c.dest_arrive,
                c.direction.name()
            ]
        ]);
        self.emit(row);
        Ok(true)
    }
    fn update_region(
        &mut self,
        entity: Node,
        start: Location,
        destination: Location,
        forced: bool,
    ) -> pulses::Result<bool> {
        let row = json!([
            "update_region",
            self.label(entity),
            start,
            destination,
            forced
        ]);
        self.emit(row);
        Ok(true)
    }
    fn set_teleport_location(&mut self, entity: Node, at: Option<Location>) -> pulses::Result<()> {
        let row = json!(["teleport_location", self.label(entity), loc(at)]);
        self.emit(row);
        Ok(())
    }
    fn lock(&mut self, entity: Node) -> pulses::Result<()> {
        let row = json!(["lock", self.label(entity)]);
        self.emit(row);
        Ok(())
    }
    fn unlock(&mut self, entity: Node) -> pulses::Result<()> {
        let row = json!(["unlock", self.label(entity)]);
        self.emit(row);
        Ok(())
    }
    fn submit(&mut self, m: &fm::Handle) -> pulses::Result<()> {
        // ForceMovement.run of a shortcut: GameWorld.getPulser().submit.
        let k = self.keep(Kept::Plain(m.clone()));
        self.emit(json!(["submit", k]));
        Ok(())
    }
    fn node_active(&mut self, _: Node) -> pulses::Result<bool> {
        panic!("Pulse.update is not driven")
    }
    fn exception(&mut self, _: &pulses::Error) -> pulses::Result<()> {
        panic!("Pulse.update is not driven")
    }
}

impl Host for World {
    fn player(&self) -> Node {
        PLAYER
    }
    fn player_location(&mut self) -> Result<Location> {
        self.emit(json!(["location", "p"]));
        Ok(self.at())
    }
    fn level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["level", skill]));
        Ok(self.number("level"))
    }
    fn lifepoints(&mut self) -> Result<i32> {
        self.emit(json!(["lifepoints"]));
        Ok(self.number("lifepoints"))
    }
    fn random(&mut self) -> Result<f64> {
        Ok(self.random.next_double())
    }
    fn message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["message", message]));
        Ok(())
    }
    fn api_message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["api_message", message]));
        Ok(())
    }
    fn add_experience(&mut self, skill: i32, xp: f64) -> Result<()> {
        self.emit(json!(["experience", skill, bits(xp), true]));
        Ok(())
    }
    fn impact(&mut self, hit: i32) -> Result<()> {
        self.emit(json!(["impact", "p", hit, "NORMAL"]));
        Ok(())
    }
    fn force_animate(&mut self, id: i32, priority: Priority) -> Result<()> {
        self.emit(json!(["force_animate", "p", id, priority.name()]));
        Ok(())
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["duration", id]));
        Ok(self.state["durations"]
            .get(id.to_string())
            .and_then(Value::as_i64)
            .map_or(1, |d| d as i32))
    }
    fn teleport(&mut self, dest: Location) -> Result<bool> {
        self.emit(json!(["teleport", "p", dest, "INSTANT"]));
        Ok(true)
    }
    fn lock_for(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock_for", "p", ticks]));
        Ok(())
    }
    fn logout_put(&mut self, key: &str, action: Logout) -> Result<()> {
        self.emit(json!(["logout_put", key]));
        self.logout.insert(key.into(), action);
        Ok(())
    }
    fn logout_remove(&mut self, key: &str) -> Result<()> {
        self.emit(json!(["logout_remove", key]));
        self.logout.remove(key);
        Ok(())
    }
    fn submit_pulse(&mut self, pulse: AgilityPulse) -> Result<()> {
        // `fail` submits through ContentAPI's submitWorldPulse.
        let world = matches!(pulse, AgilityPulse::Fail { .. });
        let k = self.keep(Kept::Pulse(pulse));
        self.emit(json!([if world { "world_pulse" } else { "submit" }, k]));
        Ok(())
    }
    fn submit_movement(&mut self, movement: AgilityMovement) -> Result<()> {
        let k = self.keep(Kept::Movement(movement));
        self.emit(json!(["submit", k]));
        Ok(())
    }
    fn run_approach(&mut self, pulse: AgilityPulse) -> Result<()> {
        let k = self.keep(Kept::Pulse(pulse));
        self.emit(json!(["run_pulse", k, "STANDARD"]));
        Ok(())
    }
    fn walking_reset(&mut self) -> Result<()> {
        self.emit(json!(["walk_reset"]));
        Ok(())
    }
    fn walking_add_path(&mut self, x: i32, y: i32, run_disabled: bool) -> Result<()> {
        self.emit(json!(["add_path", x, y, run_disabled]));
        Ok(())
    }
    fn walking_size(&mut self) -> Result<i32> {
        let size = self.number("queue");
        self.emit(json!(["queue_size", size]));
        Ok(size)
    }
    fn set_render(&mut self, animation: Option<i32>) -> Result<()> {
        self.emit(json!(["render", animation]));
        Ok(())
    }
    fn appearance_sync(&mut self) -> Result<()> {
        self.emit(json!(["sync"]));
        Ok(())
    }
    fn set_run_energy(&mut self, energy: f64) -> Result<()> {
        self.emit(json!(["run_energy", bits(energy)]));
        Ok(())
    }
    fn course(&mut self) -> Result<Option<CourseHandle>> {
        self.emit(json!(["get_extension"]));
        Ok(self.course.clone())
    }
    fn set_course(&mut self, course: CourseHandle) -> Result<()> {
        let class = course.read().class;
        self.emit(json!(["add_extension", class]));
        self.course = Some(course);
        Ok(())
    }
    fn trainer_chat(&mut self, index: usize, text: &str) -> Result<()> {
        if !self.trainers[index] {
            return Err(Error::Null);
        }
        self.emit(json!(["chat", format!("n{index}"), text]));
        Ok(())
    }
    fn face_location(&mut self, at: Location) -> Result<()> {
        self.emit(json!(["face", "p", at]));
        Ok(())
    }
    fn world_ticks(&mut self) -> Result<i32> {
        self.emit(json!(["ticks"]));
        Ok(self.number("ticks"))
    }
    fn used_pipe(&mut self, index: usize) -> Result<i32> {
        Ok(self.pipes[index])
    }
    fn set_used_pipe(&mut self, index: usize, value: i32) -> Result<()> {
        self.pipes[index] = value;
        Ok(())
    }
    fn statics(&self) -> Statics {
        self.statics.clone()
    }
    fn create_trainer(&mut self, index: usize, id: i32, at: Location) -> Result<()> {
        self.trainers[index] = true;
        self.emit(json!(["npc_create", id, at]));
        Ok(())
    }
    fn trainer_init(&mut self, index: usize) -> Result<()> {
        self.emit(json!(["npc_init", format!("n{index}")]));
        Ok(())
    }
    fn trainer_walk_radius(&mut self, index: usize, radius: i32) -> Result<()> {
        self.emit(json!(["walk_radius", format!("n{index}"), radius]));
        Ok(())
    }
    fn register_option(&mut self, id: i32, option: &str) -> Result<()> {
        self.emit(json!([
            "handler",
            id,
            format!("option:{option}"),
            self.registrar
        ]));
        Ok(())
    }
    fn set_location(&mut self, at: Location) -> Result<()> {
        self.emit(json!(["set_location", "p", at]));
        Ok(())
    }
    fn teleport_location(&mut self, at: Location) -> Result<()> {
        self.emit(json!(["teleport_location", "p", at]));
        Ok(())
    }
    fn player_animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["animate", "p", [id, "MID"]]));
        Ok(())
    }
    fn graphics(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["graphics", "p", id]));
        Ok(())
    }
    fn manual_hit(&mut self, hit: i32) -> Result<()> {
        self.emit(json!(["manual_hit", "p", "p", hit, "NORMAL"]));
        Ok(())
    }
    fn scenery_animation(&mut self, object: Scenery, id: i32) -> Result<()> {
        self.emit(json!([
            "scenery_animation",
            object.id,
            object.location,
            [id, "MID"],
            true
        ]));
        Ok(())
    }
    fn barcrawl_finished(&mut self) -> Result<bool> {
        self.emit(json!(["barcrawl_finished"]));
        Ok(self.state["barcrawl"][0] == true)
    }
    fn barcrawl_started(&mut self) -> Result<bool> {
        self.emit(json!(["barcrawl_started"]));
        Ok(self.state["barcrawl"][1] == true)
    }
    fn barcrawl_read(&mut self) -> Result<()> {
        self.emit(json!(["barcrawl_read"]));
        Ok(())
    }
    fn open_dialogue(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["open_dialogue", id]));
        Ok(())
    }
    fn autowalk_door(&mut self, door: Scenery) -> Result<()> {
        self.emit(json!(["autowalk_door", "p", door.id, door.location]));
        Ok(())
    }
    fn rope_delay(&mut self) -> Result<i32> {
        Ok(self.rope)
    }
    fn set_rope_delay(&mut self, value: i32) -> Result<()> {
        self.rope = value;
        Ok(())
    }
    fn register_item_option(&mut self, id: i32, option: &str) -> Result<()> {
        self.emit(json!([
            "item_handler",
            id,
            format!("option:{option}"),
            BARB_CLASS
        ]));
        Ok(())
    }
    fn register_npc_option(&mut self, id: i32, option: &str) -> Result<()> {
        self.emit(json!([
            "npc_handler",
            id,
            format!("option:{option}"),
            BARB_CLASS
        ]));
        Ok(())
    }
    fn define_guard_dialogue(&mut self) -> Result<()> {
        self.emit(json!(["define_plugin", BARB_GUARD_CLASS]));
        Ok(())
    }
    fn send_dialogue(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["send_dialogue", [text]]));
        Ok(())
    }
    fn wild_rope_delay(&mut self) -> Result<i32> {
        Ok(self.wild_rope)
    }
    fn set_wild_rope_delay(&mut self, value: i32) -> Result<()> {
        self.wild_rope = value;
        Ok(())
    }
    fn teleport_wildy(&mut self, at: Location) -> Result<bool> {
        self.emit(json!(["teleporter_send", "p", at, "INSTANT", 1 << 16 | 8]));
        Ok(true)
    }
    fn region_object(&mut self, at: Location) -> Result<Option<Scenery>> {
        self.emit(json!(["get_object", at]));
        let key = format!("{},{},{}", at[0], at[1], at[2]);
        Ok(self
            .state
            .get("objects")
            .and_then(|o| o.get(&key))
            .and_then(Value::as_i64)
            .map(|id| Scenery {
                id: id as i32,
                location: at,
            }))
    }
    fn animator_reset(&mut self) -> Result<()> {
        self.emit(json!(["animator_reset", "p"]));
        Ok(())
    }
    fn queue_stones(&mut self, delay: i32, fail: bool) -> Result<()> {
        self.scripts.push(Script::Wild(fail));
        let s = format!("s{}", self.scripts.len() - 1);
        self.emit(json!(["queue_script", "p", delay, "SOFT", false, s]));
        Ok(())
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        self.emit(json!(["delay_script", "p", ticks]));
        Ok(false)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.emit(json!(["stop_executing", "p"]));
        Ok(true)
    }
}

fn failure(e: &Error) -> &'static str {
    match e {
        Error::Null => "Null",
        Error::Index => "Index",
        Error::Cast => "Cast",
        Error::Binding(b) => panic!("binding failure {b}"),
    }
}

fn n(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}
fn d(op: &Value, key: &str) -> f64 {
    op[key].as_f64().unwrap()
}
fn text(op: &Value, key: &str) -> Option<String> {
    op[key].as_str().map(str::to_string)
}
fn anim(op: &Value) -> Option<AnimationHandle> {
    op["anim"].as_i64().map(|id| ag::animation(id as i32))
}
fn direction(op: &Value) -> Option<Direction> {
    op["direction"]
        .as_str()
        .map(|d| Direction::value_of(d).unwrap())
}
fn scenery(op: &Value) -> Scenery {
    Scenery {
        id: n(op, "id"),
        location: place(&op["loc"]).unwrap(),
    }
}

/// The node of a barbarian operation: a scenery, or an item or NPC of the
/// declared id.
fn target(op: &Value) -> Target {
    match op["node"].as_str() {
        Some("item") => Target::Item(n(op, "id")),
        Some("npc") => Target::Npc(n(op, "id")),
        _ => Target::Scenery(scenery(op)),
    }
}

fn object(op: &Value) -> Object {
    Object {
        id: n(op, "id"),
        location: place(&op["loc"]).unwrap(),
        rotation: op["rot"].as_i64().unwrap_or(0) as i32,
    }
}

fn brim_object(op: &Value) -> br::Object {
    br::Object {
        id: n(op, "id"),
        location: place(&op["loc"]).unwrap(),
        rotation: n(op, "rot"),
    }
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let barb = op["barb"] == true;
    let wild = op["wild"] == true;
    let pyramid = op["pyramid"] == true;
    let brim = op["brim"] == true;
    Ok(match op["op"].as_str().unwrap() {
        "configure" if brim => {
            w.registrar = br::COURSE_CLASS;
            br::course_configure(w)?;
            json!(br::COURSE_CLASS)
        }
        "handle" if brim => json!(br::course_handle(w, brim_object(op))?),
        "destination" if brim => loc(br::course_destination(brim_object(op))?),
        "arena_configure" => {
            br::arena_configure(w)?;
            json!(true)
        }
        "arena_enter" => json!(br::arena_enter(w)?),
        "arena_leave" => json!(br::arena_leave(w, op["logout"] == true)?),
        "arena_interact" => {
            let object = op.get("id").map(|_| brim_object(op));
            json!(br::arena_interact(w, object)?)
        }
        "arena_move" => json!(br::arena_move(
            w,
            place(&op["loc"]).unwrap(),
            place(&op["dest"]).unwrap()
        )?),
        "arena_update" => {
            br::arena_location_update(w)?;
            Value::Null
        }
        "ticket_configure" => {
            br::ticket_configure(w)?;
            json!(true)
        }
        "ticket_handle" => json!(br::ticket_handle(w, n(op, "button"))?),
        "configure" if pyramid => {
            w.registrar = py::PYRAMID_CLASS;
            py::configure(w)?;
            json!(py::PYRAMID_CLASS)
        }
        "handle" if pyramid => json!(py::handle(w, object(op))?),
        "destination" if pyramid => loc(py::destination(w, object(op))?),
        "getCourse" if pyramid => json!(ag::get_course(w, py::PYRAMID_CLASS)?.read().class),
        "extension" if pyramid => {
            w.course = Some(Shared::new(py::course()));
            Value::Null
        }
        "zone_configure" => {
            py::zone_configure(w)?;
            json!(true)
        }
        "zone_enter" => json!(py::zone_enter(w)?),
        "zone_move" => json!(py::zone_move(
            w,
            place(&op["loc"]).unwrap(),
            place(&op["dest"]).unwrap()
        )?),
        "add_config" => {
            py::add_config(w, n(op, "id"), n(op, "value"), op["save"] == true)?;
            Value::Null
        }
        "transform_level" => loc(Some(py::transform_level(place(&op["loc"]).unwrap()))),
        "block_npc" => {
            let node = NPC_BASE + w.blocks.len();
            let block = Shared::new(MovingBlock {
                node,
                id: n(op, "id"),
                next_move: 0,
                moving: false,
            });
            w.blocks.push(block.clone());
            w.spawns.push(place(&op["loc"]).unwrap());
            py::block_init(w, &block)?;
            w.label(node)
        }
        "npc_tick" | "check_block" => {
            let Some(block) = w.blocks.get(n(op, "k") as usize).cloned() else {
                return Ok(json!("no npc"));
            };
            if op["op"] == "npc_tick" {
                py::block_tick(w, &block)?;
            } else {
                py::check_block(w, &block)?;
            }
            Value::Null
        }
        "configure" if wild => {
            w.registrar = WILD_CLASS;
            ag::wild_configure(w)?;
            json!(WILD_CLASS)
        }
        "handle" if wild => json!(ag::wild_handle(w, scenery(op))?),
        "destination" if wild => loc(ag::wild_destination(scenery(op))),
        "getCourse" if wild => json!(ag::get_course(w, WILD_CLASS)?.read().class),
        "extension" if wild => {
            w.course = Some(Shared::new(AgilityCourse::wilderness()));
            Value::Null
        }
        "script" => match w.scripts.get(n(op, "k") as usize).cloned() {
            Some(Script::Werewolf(s)) => json!(ww::script(w, &s, n(op, "stage"))?),
            None => json!("no script"),
            Some(Script::Wild(fail)) => json!(ag::wild_stones(w, n(op, "stage"), fail)?),
            Some(Script::Stepping(dest, offset)) => json!(sc::stepping_script(w, dest, offset)?),
            Some(Script::Listener(s)) => {
                let mut instance = w.listener.take();
                let result = gr::script(w, instance.as_mut(), s, n(op, "stage"));
                w.listener = instance;
                json!(result?)
            }
        },
        "listener_define" if op["class"] == ya::CLASS => {
            w.ya_listeners.clear();
            ya::define_listeners(w)?;
            Value::Null
        }
        "listener_on" if !w.ya_listeners.is_empty() => {
            let key = format!("SCENERY:{}:{}", n(op, "id"), text(op, "option").unwrap());
            let Some(handler) = w.ya_listeners.get(&key).copied() else {
                return Ok(json!("none"));
            };
            let target = ya::Target {
                id: n(op, "id"),
                location: place(&op["loc"]).unwrap(),
                rotation: n(op, "rot"),
            };
            json!(ya::handle(w, handler, target)?)
        }
        "listener_define" if op["class"] == bd::CLASS => {
            w.bd_listeners.clear();
            bd::define_listeners(w)?;
            Value::Null
        }
        "listener_on" if !w.bd_listeners.is_empty() => {
            let kind = op["type"].as_str().unwrap_or("SCENERY");
            let key = format!("{kind}:{}:{}", n(op, "id"), text(op, "option").unwrap());
            let Some(handler) = w.bd_listeners.get(&key).copied() else {
                return Ok(json!("none"));
            };
            let target = if kind == "NPC" {
                let k = n(op, "npc") as usize;
                bd::Target::Npc(
                    (k < w.ww_npcs.len())
                        .then_some(NPC_BASE + k)
                        .ok_or(Error::Null)?,
                )
            } else {
                bd::Target::Scenery {
                    id: n(op, "id"),
                    location: place(&op["loc"]).unwrap(),
                    rotation: n(op, "rot"),
                }
            };
            json!(bd::handle(w, handler, target)?)
        }
        "listener_define" if op["class"] == ww::COURSE_CLASS => {
            w.ww_listeners.clear();
            ww::define_listeners(w, ww::Class::Course)?;
            Value::Null
        }
        "listener_overrides" => {
            ww::define_destination_overrides(w)?;
            Value::Null
        }
        "listener_on" | "listener_dest" if !w.ww_listeners.is_empty() => {
            let dest = op["op"] == "listener_dest";
            let kind = op["type"].as_str().unwrap_or("SCENERY");
            let key = format!(
                "{}{kind}:{}:{}",
                if dest { "dest:" } else { "" },
                n(op, "id"),
                text(op, "option").unwrap()
            );
            let Some(handler) = w.ww_listeners.get(&key).copied() else {
                return Ok(json!("none"));
            };
            if dest {
                loc(Some(ww::stone_destination(scenery(op).location)?))
            } else if kind == "NPC" {
                let k = n(op, "npc") as usize;
                let npc = (k < w.ww_npcs.len())
                    .then_some(NPC_BASE + k)
                    .ok_or(Error::Null)?;
                json!(ww::handle(w, handler, None, Some(npc))?)
            } else {
                json!(ww::handle(w, handler, Some(scenery(op)), None)?)
            }
        }
        "area_borders" => {
            let class = text(op, "class").unwrap();
            json!(match class.as_str() {
                ww::COURSE_CLASS => ww::course_borders(),
                ww::SKULLBALL_COURSE_CLASS => ww::skullball_borders(),
                _ => ww::behavior_borders(),
            })
        }
        "area_leave" => {
            let entity = w.ww_entity(op).ok_or(Error::Null)?;
            let logout = op["logout"] == true;
            match text(op, "class").unwrap().as_str() {
                ww::COURSE_CLASS => ww::course_area_leave(w, entity, logout)?,
                ww::SKULLBALL_COURSE_CLASS => ww::skullball_area_leave(w, entity)?,
                _ => ww::behavior_area_leave(w, entity)?,
            }
            Value::Null
        }
        "skull_start" => {
            ww::start_ball(w)?;
            Value::Null
        }
        "skull_clear" => {
            ww::clear_ball(w)?;
            Value::Null
        }
        "skull_tick" => {
            let ball = w.ww_entity(op).ok_or(Error::Null)?;
            let mut b = std::mem::take(&mut w.behavior);
            let result = ww::tick(w, &mut b, ball);
            w.behavior = b;
            json!(result?)
        }
        "skull_removal" => {
            w.ww_entity(op).ok_or(Error::Null)?;
            ww::on_removal(&mut w.behavior);
            Value::Null
        }
        "skull_show" => {
            let ball = w.ww_entity(op).ok_or(Error::Null)?;
            ww::show_goal(w, ball)?;
            Value::Null
        }
        "skull_define" => {
            ww::define_listeners(w, ww::Class::Skullball)?;
            Value::Null
        }
        "npc_place" => {
            let k = n(op, "k") as usize;
            if k >= w.ww_npcs.len() {
                return Ok(json!("no npc"));
            }
            w.ww_npcs[k].1 = place(&op["loc"]);
            Value::Null
        }
        "skull_clear_time" => {
            w.behavior.clear_time = n(op, "value");
            Value::Null
        }
        "skull_started" => {
            let ago = op["ago"].as_i64().unwrap();
            w.store
                .insert((PLAYER, ww::START_TIME.into()), Attr::Millis(NOW - ago));
            Value::Null
        }
        "calc" => json!([ww::calc_time(w)?, ww::calc_exp(w)?]),
        "listener_define" => {
            let class = Class::by_name(&text(op, "class").unwrap()).unwrap();
            let mut instance = gr::construct(w, class)?;
            w.listener = None;
            let defined = gr::define_listeners(w, class);
            instance.class = class;
            w.listener = Some(instance);
            defined?;
            Value::Null
        }
        "listener_on" | "listener_dest" => {
            let dest = op["op"] == "listener_dest";
            let key = format!(
                "{}SCENERY:{}:{}",
                if dest { "dest:" } else { "" },
                n(op, "id"),
                text(op, "option").unwrap()
            );
            let Some(handler) = w.listeners.get(&key).copied() else {
                return Ok(json!("none"));
            };
            let object = scenery(op);
            if dest {
                loc(Some(gr::stile_destination(w, object, n(op, "rot"))?))
            } else {
                let mut instance = w.listener.take().unwrap();
                let result = gr::handle(w, &mut instance, handler, object);
                w.listener = Some(instance);
                json!(result?)
            }
        }
        "shortcut_use" => {
            if !w.uses.contains(&n(op, "id")) {
                return Ok(json!("no handler"));
            }
            let with = (op["with"] != "npc").then(|| scenery(op));
            json!(sc::rope_swing_use(w, with, n(op, "item"))?)
        }
        "set" => {
            for (k, v) in op["state"].as_object().unwrap() {
                w.state.insert(k.clone(), v.clone());
            }
            Value::Null
        }
        "configure" if barb => {
            w.registrar = BARB_CLASS;
            ag::barbarian_configure(w)?;
            json!(BARB_CLASS)
        }
        "configure" => {
            w.registrar = GNOME_CLASS;
            ag::gnome_configure(w)?;
            json!(GNOME_CLASS)
        }
        "handle" if barb => json!(ag::barbarian_handle(w, target(op))?),
        "handle" => json!(ag::gnome_handle(w, scenery(op))?),
        "destination" if barb => loc(ag::barbarian_destination(target(op))),
        "destination" => loc(ag::gnome_destination(w, scenery(op))?),
        "getCourse" => {
            let class = if barb { BARB_CLASS } else { GNOME_CLASS };
            json!(ag::get_course(w, class)?.read().class)
        }
        "extension" => {
            w.course = if op["gnome"] == true {
                Some(Shared::new(AgilityCourse::gnome()))
            } else if barb {
                Some(Shared::new(AgilityCourse::barbarian()))
            } else {
                None
            };
            Value::Null
        }
        "flag" => {
            let course = w.course.clone().ok_or(Error::Null)?;
            ag::flag(w, &course, n(op, "index"))?;
            Value::Null
        }
        "hit" => json!(ag::hit_amount(w)?),
        "hasFailed" => json!(ag::has_failed(w, n(op, "level"), d(op, "chance"))?),
        "failWalk" => {
            let message = text(op, "message");
            ag::fail_walk(
                w,
                n(op, "delay"),
                place(&op["start"]),
                place(&op["end"]),
                place(&op["dest"]),
                anim(op),
                n(op, "speed"),
                n(op, "hit"),
                message.as_deref(),
                direction(op),
            )?;
            Value::Null
        }
        "fail" => {
            let message = text(op, "message");
            let a = op["anim"].as_i64().map(|id| (id as i32, Priority::Mid));
            ag::fail(
                w,
                place(&op["dest"]).unwrap(),
                a,
                n(op, "hit"),
                message.as_deref(),
            )?;
            Value::Null
        }
        "forceWalk" => {
            let message = text(op, "message");
            let (index, start, end) = (n(op, "index"), place(&op["start"]), place(&op["end"]));
            let (speed, xp) = (n(op, "speed"), d(op, "xp"));
            if op.get("delay").is_some() {
                let delay = n(op, "delay");
                ag::force_walk_delayed(
                    w,
                    index,
                    start,
                    end,
                    anim(op),
                    speed,
                    xp,
                    message.as_deref(),
                    delay,
                )?;
            } else {
                let dir = direction(op);
                ag::force_walk(
                    w,
                    index,
                    start,
                    end,
                    anim(op),
                    speed,
                    xp,
                    message.as_deref(),
                    dir,
                )?;
            }
            Value::Null
        }
        "climb" => {
            let message = text(op, "message");
            let delay = op.get("delay").map_or(2, |_| n(op, "delay"));
            let (index, dest, xp) = (n(op, "index"), place(&op["dest"]), d(op, "xp"));
            ag::climb(w, index, anim(op), dest, xp, message.as_deref(), delay)?;
            Value::Null
        }
        "walk" => {
            ag::walk(
                w,
                Walk {
                    course_index: n(op, "index"),
                    start: place(&op["start"]).unwrap(),
                    end: place(&op["end"]).unwrap(),
                    animation: op["anim"].as_i64().map(|a| a as i32),
                    experience: d(op, "xp"),
                    message: text(op, "message"),
                    infinite_run: op["infinite"] == true,
                },
            )?;
            Value::Null
        }
        "setObstacleFlag" => {
            ag::set_obstacle_flag(w, n(op, "index"))?;
            Value::Null
        }
        "pulse" => {
            let k = n(op, "k") as usize;
            let Some(kept) = w.kept.get(k).cloned() else {
                return Ok(json!("no pulse"));
            };
            match kept {
                Kept::Pulse(mut p) => {
                    let done = ag::pulse(w, &mut p);
                    w.kept[k] = Kept::Pulse(p);
                    json!(done?)
                }
                Kept::Movement(m) => json!(fm::pulse(&mut Fm(w), &m.fm).map_err(Error::from)?),
                Kept::Plain(m) => json!(fm::pulse(&mut Fm(w), &m).map_err(Error::from)?),
                Kept::Shortcut(mut p) => {
                    let done = sc::pulse(w, &mut p);
                    w.kept[k] = Kept::Shortcut(p);
                    json!(done?)
                }
                Kept::Pyramid(mut p) => {
                    let done = py::pulse(w, &mut p);
                    w.kept[k] = Kept::Pyramid(p);
                    json!(done?)
                }
                Kept::Brim(mut p) => {
                    let done = br::pulse(w, &mut p);
                    w.kept[k] = Kept::Brim(p);
                    json!(done?)
                }
                Kept::Dungeon(mut p) => {
                    let done = bd::pulse(w, &mut p);
                    w.kept[k] = Kept::Dungeon(p);
                    json!(done?)
                }
            }
        }
        "stop" => {
            let k = n(op, "k") as usize;
            let Some(kept) = w.kept.get(k).cloned() else {
                return Ok(json!("no pulse"));
            };
            match kept {
                // Pulse.stop(): the running flag only, which these pulses do not show.
                Kept::Pulse(_) | Kept::Shortcut(_) | Kept::Pyramid(_) | Kept::Brim(_) => {}
                Kept::Movement(m) => ag::movement_stop(w, &m)?,
                Kept::Plain(m) => fm::stop(&mut Fm(w), &m).map_err(Error::from)?,
                Kept::Dungeon(p) => bd::stop(w, &p)?,
            }
            Value::Null
        }
        "shortcut_configure" => {
            let class = text(op, "class").unwrap();
            if class == sc::CLASSES[8] {
                w.tunnel_offsets = sc::TUNNELS.map(|t| t.2);
            }
            sc::configure(w, &class)?;
            Value::Null
        }
        "shortcut_handle" | "shortcut_destination" => {
            let key = (n(op, "id"), text(op, "option").unwrap());
            let Some(&s) = w.shortcuts.get(&key) else {
                return Ok(json!("no handler"));
            };
            if op["op"] == "shortcut_handle" {
                let rotation = op["rot"].as_i64().unwrap_or(0) as i32;
                json!(sc::handle(w, s, scenery(op), rotation)?)
            } else {
                let rotation = op["rot"].as_i64().unwrap_or(0) as i32;
                loc(sc::destination(w, s, scenery(op), rotation)?)
            }
        }
        "logout" => {
            let key = text(op, "key").unwrap();
            let Some(action) = w.logout.get(&key).cloned() else {
                return Ok(json!("none"));
            };
            ag::logout(w, &action)?;
            Value::Null
        }
        other => panic!("unknown op {other}"),
    })
}

impl ShortcutHost for World {
    fn diary_finish(&mut self, kind: usize, level: i32, index: i32) -> Result<()> {
        self.emit(json!(["diary_finish", kind, level, index]));
        Ok(())
    }
    fn diary_complete(&mut self, kind: usize, level: i32, index: i32) -> Result<bool> {
        self.emit(json!(["diary_complete", kind, level, index]));
        Ok(self.state.get("diary") == Some(&Value::Bool(true)))
    }
    fn diary_update(&mut self, kind: usize, level: i32, index: i32, complete: bool) -> Result<()> {
        self.emit(json!(["diary_update", kind, level, index, complete]));
        Ok(())
    }
    fn submit_shortcut_pulse(&mut self, pulse: ShortcutPulse) -> Result<()> {
        let k = self.keep(Kept::Shortcut(pulse));
        self.emit(json!(["submit", k]));
        Ok(())
    }
    fn register_shortcut(&mut self, shortcut: Shortcut, id: i32, option: &str) -> Result<()> {
        self.emit(json!([
            "handler",
            id,
            format!("option:{option}"),
            shortcut.class()
        ]));
        self.shortcuts.insert((id, option.to_string()), shortcut);
        Ok(())
    }
    fn shortcut_statics(&self) -> sc::Statics {
        self.shortcut_statics.clone()
    }
    fn animate_after(&mut self, animation: &AnimationHandle, delay: i32) -> Result<()> {
        let (id, priority) = {
            let a = animation.read();
            (a.id, a.priority)
        };
        self.emit(json!(["animate_after", "p", [id, priority.name()], delay]));
        Ok(())
    }
    fn has_requirement(&mut self, quest: &str, message: bool) -> Result<bool> {
        self.emit(json!(["has_requirement", quest, message]));
        Ok(self.quest(quest))
    }
    fn quest_complete(&mut self, quest: &str) -> Result<bool> {
        self.emit(json!(["quest_complete", quest]));
        Ok(self.quest(quest))
    }
    fn has_level(&mut self, skill: i32, level: i32) -> Result<bool> {
        self.emit(json!(["has_level", skill, level]));
        Ok(self.number("level") >= level)
    }
    fn tunnel_offset(&mut self, index: usize) -> Result<i32> {
        Ok(self.tunnel_offsets[index])
    }
    fn set_tunnel_offset(&mut self, index: usize, value: i32) -> Result<()> {
        self.tunnel_offsets[index] = value;
        Ok(())
    }
    fn debug(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["debug", text]));
        Ok(())
    }
    fn close_all_interfaces(&mut self) -> Result<()> {
        self.emit(json!(["close_all_interfaces", "p"]));
        Ok(())
    }
    fn lock_teleport(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock_teleport", "p", ticks]));
        Ok(())
    }
    fn queue_stepping(&mut self, delay: i32, dest: Location, offset: (i32, i32)) -> Result<()> {
        self.scripts.push(Script::Stepping(dest, offset));
        let s = format!("s{}", self.scripts.len() - 1);
        self.emit(json!(["queue_script", "p", delay, "SOFT", false, s]));
        Ok(())
    }
    fn register_use_with(&mut self, shortcut: Shortcut, id: i32, kind: i32) -> Result<()> {
        self.emit(json!(["use_with_handler", id, kind, shortcut.class()]));
        self.uses.push(id);
        Ok(())
    }
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32> {
        self.emit(json!(["random_function", a, b]));
        Ok(self
            .state
            .get("rf")
            .and_then(Value::as_i64)
            .map_or(a, |v| v as i32))
    }
}

impl gr::Host for World {
    fn listen(
        &mut self,
        kind: Listen,
        class: Class,
        ids: &[i32],
        options: &[&str],
        handler: Handler,
    ) -> Result<()> {
        let lambda = format!("{}{}", class.name(), handler.lambda(class));
        self.emit(json!([
            "listen",
            kind.name(),
            class.name(),
            "SCENERY",
            ids,
            options,
            lambda
        ]));
        for id in ids {
            for o in options {
                let prefix = if kind == Listen::DestIds { "dest:" } else { "" };
                self.listeners.insert(
                    format!("{prefix}SCENERY:{id}:{}", o.to_lowercase()),
                    handler,
                );
            }
        }
        Ok(())
    }
    fn flag_instant(&mut self, class: Class) -> Result<()> {
        self.emit(json!(["flag_instant", class.name()]));
        Ok(())
    }
    fn add_path_own(&mut self, x: i32, y: i32) -> Result<()> {
        self.emit(json!(["add_path_own", x, y]));
        Ok(())
    }
    fn animation_cycles(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["animation_cycles", id]));
        Ok(self
            .state
            .get("cycles")
            .and_then(|c| c.get(id.to_string()))
            .and_then(Value::as_i64)
            .map_or(1, |v| v as i32))
    }
    fn force_move(
        &mut self,
        start: Location,
        dest: Location,
        start_arrive: i32,
        dest_arrive: i32,
        dir: Option<Direction>,
        anim: i32,
    ) -> Result<()> {
        self.emit(json!([
            "force_move",
            "p",
            start,
            dest,
            start_arrive,
            dest_arrive,
            dir.map(Direction::name),
            anim,
            false
        ]));
        Ok(())
    }
    fn queue_listener_script(&mut self, delay: i32, script: gr::Script) -> Result<()> {
        self.scripts.push(Script::Listener(script));
        let s = format!("s{}", self.scripts.len() - 1);
        self.emit(json!(["queue_script", "p", delay, "SOFT", false, s]));
        Ok(())
    }
    fn activity_start(&mut self, name: &str, login: bool) -> Result<bool> {
        self.emit(json!(["activity_start", name, "p", login]));
        Ok(true)
    }
    fn activity_leave(&mut self, name: &str, logout: bool) -> Result<bool> {
        self.emit(json!(["activity_get", name]));
        self.emit(json!(["activity_leave", name, "p", logout]));
        Ok(true)
    }
    fn in_equipment(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["in_equipment", id, amount]));
        Ok(self.equipped(id))
    }
    fn any_in_equipment(&mut self, ids: &[i32]) -> Result<bool> {
        self.emit(json!(["any_in_equipment", ids]));
        Ok(ids.iter().any(|id| self.equipped(*id)))
    }
    fn has_level_dyn(&mut self, skill: i32, level: i32) -> Result<bool> {
        self.emit(json!(["has_level_dyn", skill, level]));
        let have = self
            .state
            .get("levels")
            .and_then(|l| l.get(skill.to_string()))
            .and_then(Value::as_i64)
            .map_or_else(|| self.number("level"), |v| v as i32);
        Ok(have >= level)
    }
    fn in_borders(&mut self, sw_x: i32, sw_y: i32, ne_x: i32, ne_y: i32) -> Result<bool> {
        self.emit(json!(["in_borders", "p", sw_x, sw_y, ne_x, ne_y]));
        let at = self.at();
        Ok(sw_x.min(ne_x) <= at[0]
            && sw_y.min(ne_y) <= at[1]
            && sw_x.max(ne_x) >= at[0]
            && sw_y.max(ne_y) >= at[1])
    }
    fn api_force_walk(&mut self, dest: Location, kind: &str) -> Result<()> {
        self.emit(json!(["api_force_walk", "p", dest, kind]));
        Ok(())
    }
    fn api_dialogue(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["api_dialogue", message]));
        Ok(())
    }
    fn dialogue_lines(&mut self, lines: &[String]) -> Result<()> {
        self.emit(json!(["dialogue_lines", lines]));
        Ok(())
    }
    fn replace_scenery(&mut self, s: Scenery, with: i32, ticks: i32) -> Result<()> {
        self.emit(json!([
            "replace_scenery",
            s.id,
            s.location,
            with,
            ticks,
            null
        ]));
        Ok(())
    }
    fn api_face(&mut self, at: Location, duration: i32) -> Result<()> {
        self.emit(json!(["api_face", "p", at, duration]));
        Ok(())
    }
    fn visualize(&mut self, animation: i32, graphics: i32, height: i32) -> Result<()> {
        self.emit(json!([
            "visualize",
            "p",
            [animation, "MID"],
            graphics,
            height
        ]));
        Ok(())
    }
    fn get_scenery(&mut self, at: Location) -> Result<Option<Scenery>> {
        self.emit(json!(["get_scenery", at]));
        let key = format!("{},{},{}", at[0], at[1], at[2]);
        Ok(self
            .state
            .get("objects")
            .and_then(|o| o.get(&key))
            .and_then(Value::as_i64)
            .map(|id| Scenery {
                id: id as i32,
                location: at,
            }))
    }
    fn single_tab(&mut self) -> Result<Option<i32>> {
        self.emit(json!(["single_tab"]));
        Ok(self
            .state
            .get("single_tab")
            .and_then(Value::as_i64)
            .map(|v| v as i32))
    }
    fn open_overlay(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["open_overlay", id]));
        Ok(())
    }
    fn minimap_state(&mut self, state: i32) -> Result<()> {
        self.emit(json!(["packet", "MinimapState", ["p", state]]));
        Ok(())
    }
    fn remove_tabs(&mut self, tabs: &[i32]) -> Result<()> {
        self.emit(json!(["remove_tabs", tabs]));
        Ok(())
    }
    fn restore_tabs(&mut self) -> Result<()> {
        self.emit(json!(["restore_tabs"]));
        Ok(())
    }
    fn open_tab(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["open_tab", id]));
        Ok(())
    }
    fn close_overlay(&mut self) -> Result<()> {
        self.emit(json!(["close_overlay", "p"]));
        Ok(())
    }
    fn close_interface(&mut self) -> Result<()> {
        self.emit(json!(["close_interface", "p"]));
        Ok(())
    }
    fn print(&mut self, text: &str) -> Result<()> {
        self.printed.push_str(text);
        self.printed.push('\n');
        Ok(())
    }
}

/// The world as a plain `force_movement::Host` for a movement's own `pulse`.
struct Fm<'a>(&'a mut World);
impl fm::Host for Fm<'_> {
    fn is_player(&self, e: Node) -> bool {
        self.0.is_player(e)
    }
    fn location(&mut self, e: Node) -> pulses::Result<Option<Location>> {
        fm::Host::location(self.0, e)
    }
    fn animate(&mut self, e: Node, a: Option<&AnimationHandle>) -> pulses::Result<bool> {
        self.0.animate(e, a)
    }
    fn set_disabled_ticks(&mut self, e: Node, t: i32) -> pulses::Result<()> {
        self.0.set_disabled_ticks(e, t)
    }
    fn register_force_move(&mut self, e: Node, c: ForceMoveCtx) -> pulses::Result<bool> {
        self.0.register_force_move(e, c)
    }
    fn update_region(
        &mut self,
        e: Node,
        s: Location,
        d: Location,
        f: bool,
    ) -> pulses::Result<bool> {
        self.0.update_region(e, s, d, f)
    }
    fn set_teleport_location(&mut self, e: Node, l: Option<Location>) -> pulses::Result<()> {
        self.0.set_teleport_location(e, l)
    }
    fn lock(&mut self, e: Node) -> pulses::Result<()> {
        fm::Host::lock(self.0, e)
    }
    fn unlock(&mut self, e: Node) -> pulses::Result<()> {
        self.0.unlock(e)
    }
    fn submit(&mut self, m: &fm::Handle) -> pulses::Result<()> {
        self.0.submit(m)
    }
    fn node_active(&mut self, n: Node) -> pulses::Result<bool> {
        self.0.node_active(n)
    }
    fn exception(&mut self, e: &pulses::Error) -> pulses::Result<()> {
        self.0.exception(e)
    }
}

pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let seed = state["seed"].as_i64().unwrap();
    let mut w = World {
        state,
        trace: Vec::new(),
        random: JavaRandom::new(seed),
        statics: Statics::default(),
        kept: Vec::new(),
        course: None,
        trainers: [false; 5],
        pipes: [0; 2],
        logout: BTreeMap::new(),
        rope: 0,
        registrar: GNOME_CLASS,
        shortcuts: BTreeMap::new(),
        shortcut_statics: sc::Statics::default(),
        wild_rope: 0,
        scripts: Vec::new(),
        tunnel_offsets: [0; 3],
        uses: Vec::new(),
        listener: None,
        listeners: BTreeMap::new(),
        printed: String::new(),
        blocks: Vec::new(),
        traps: BTreeMap::new(),
        facing: None,
        spawns: Vec::new(),
        brim_traps: BTreeMap::new(),
        dispensers: [None; 24],
        saw: false,
        randomized: 0,
        ww_npcs: Vec::new(),
        ww_listeners: BTreeMap::new(),
        store: HashMap::new(),
        behavior: ww::Behavior::default(),
        tlr: ThreadLocalRandom::new(0),
        drawn: 0,
        bd_listeners: BTreeMap::new(),
        ya_listeners: BTreeMap::new(),
        flags: HashMap::new(),
    };
    if let Some(seed) = w.state.get("tlrSeed").and_then(Value::as_i64) {
        w.tlr = ThreadLocalRandom::new(seed);
    }
    for local in w
        .state
        .get("locals")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let id = local[0].as_i64().unwrap() as i32;
        w.ww_npcs
            .push((id, place(&json!([local[1], local[2], local[3]]))));
    }
    if let Some(store) = w.state.get("store").and_then(Value::as_object).cloned() {
        for (k, v) in store {
            if let Some(flag) = v.as_bool() {
                w.flags.insert(k, flag);
                continue;
            }
            w.store
                .insert((PLAYER, k), Attr::Int(v.as_i64().unwrap() as i32));
        }
    }
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(e) => {
                result.insert("throws".into(), json!(failure(&e)));
            }
        }
        if !w.printed.is_empty() {
            let printed = std::mem::take(&mut w.printed);
            w.emit(json!(["stdout", printed]));
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        result.insert("pulses".into(), w.describe());
        result.insert("course".into(), w.course_state());
        out.push(Value::Object(result));
    }
    Value::Array(out)
}

impl PyramidHost for World {
    fn play_audio(&mut self, id: i32, delay: i32, loops: i32) -> Result<()> {
        self.emit(json!(["audio", "p", id, delay, loops]));
        Ok(())
    }
    fn varp(&mut self, index: i32) -> Result<i32> {
        self.emit(json!(["varp", index]));
        Ok(self.int_entry("varps", index, 0))
    }
    fn set_varp(&mut self, index: i32, value: i32, save: bool) -> Result<()> {
        self.emit(json!(["set_varp", index, value, save]));
        Ok(())
    }
    fn scenery_varbit(&mut self, object_id: i32) -> Result<i32> {
        self.emit(json!(["scenery_varbit", object_id]));
        Ok(self.int_entry("object_varbits", object_id, -1))
    }
    fn varbit_value(&mut self, varbit: i32) -> Result<i32> {
        self.emit(json!(["varbit", varbit]));
        Ok(self.int_entry("varbits", varbit, 0))
    }
    fn varbit_start_bit(&mut self, varbit: i32) -> Result<i32> {
        Ok(self.int_entry("start_bits", varbit, 0))
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["static_level", skill]));
        Ok(self
            .state
            .get("static")
            .and_then(Value::as_i64)
            .map_or_else(|| self.number("level"), |v| v as i32))
    }
    fn add_experience_unmodified(&mut self, skill: i32, xp: f64) -> Result<()> {
        self.emit(json!(["experience", skill, bits(xp), false]));
        Ok(())
    }
    fn send_dialogue_lines(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["send_dialogue", lines]));
        Ok(())
    }
    fn climb_to(&mut self, destination: Option<Location>) -> Result<()> {
        self.emit(json!(["climb", null, loc(destination), []]));
        Ok(())
    }
    fn top_grabbed(&mut self) -> Result<bool> {
        self.emit(json!(["top_grabbed"]));
        Ok(self.state.get("top") == Some(&json!(true)))
    }
    fn set_top_grabbed(&mut self, grabbed: bool) -> Result<()> {
        self.emit(json!(["set_top_grabbed", grabbed]));
        Ok(())
    }
    fn inventory_add(&mut self, id: i32) -> Result<bool> {
        self.emit(json!(["inventory_add", id]));
        Ok(true)
    }
    fn item_message(&mut self, id: i32, lines: &[&str]) -> Result<()> {
        self.emit(json!(["item_message", id, lines]));
        Ok(())
    }
    fn play_jingle(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["jingle", id]));
        Ok(())
    }
    fn default_animations(&mut self) -> Result<()> {
        self.emit(json!(["default_animations"]));
        Ok(())
    }
    fn set_direction(&mut self, direction: Direction) -> Result<()> {
        self.emit(json!(["set_direction", "p", direction.name()]));
        self.facing = Some(direction);
        Ok(())
    }
    fn direction(&mut self) -> Result<Option<Direction>> {
        self.emit(json!(["direction", "p"]));
        Ok(self.facing.or_else(|| {
            self.state
                .get("facing")
                .and_then(Value::as_str)
                .and_then(Direction::value_of)
        }))
    }
    fn attribute_int(&mut self, key: &str, fail: i32) -> Result<i32> {
        self.emit(json!(["attribute", "p", key]));
        Ok(self
            .state
            .get("attributes")
            .and_then(|a| a.get(key))
            .and_then(Value::as_i64)
            .map_or(fail, |v| v as i32))
    }
    fn set_attribute_int(&mut self, key: &str, value: i32) -> Result<()> {
        self.emit(json!(["set_attribute", "p", key, value]));
        Ok(())
    }
    fn movement_locked(&mut self) -> Result<bool> {
        self.emit(json!(["movement_locked", "p"]));
        Ok(self.state.get("locked") == Some(&json!(true)))
    }
    fn local_players(&mut self, at: Location, distance: i32) -> Result<Vec<Node>> {
        self.emit(json!(["local_players", at, distance]));
        Ok(if self.state.get("local") == Some(&json!(true)) {
            vec![PLAYER]
        } else {
            Vec::new()
        })
    }
    fn switch_player(&mut self, _: Node) -> Result<Node> {
        Ok(PLAYER)
    }
    fn rotated_object(&mut self, at: Location) -> Result<Option<Object>> {
        self.emit(json!(["get_object", at]));
        let key = format!("{},{},{}", at[0], at[1], at[2]);
        let Some(v) = self.state.get("objects").and_then(|o| o.get(&key)) else {
            return Ok(None);
        };
        Ok(Some(match v.as_array() {
            Some(a) => Object {
                id: a[0].as_i64().unwrap() as i32,
                location: at,
                rotation: a[1].as_i64().unwrap() as i32,
            },
            // Scenery(id, location): no rotation given leaves the direction null.
            None => return Err(Error::Null),
        }))
    }
    fn submit_pyramid_pulse(&mut self, pulse: PyramidPulse) -> Result<()> {
        let k = self.keep(Kept::Pyramid(pulse));
        self.emit(json!(["submit", k]));
        Ok(())
    }
    fn trap(&mut self, at: Location) -> Result<Option<Trap>> {
        if let Some(b) = self.traps.get(&at) {
            return Ok(Some(Trap::Moving(b.clone())));
        }
        Ok(py::BLOCK_SETS
            .iter()
            .any(|(_, tiles)| tiles.contains(&at))
            .then_some(Trap::Rolling))
    }
    fn put_trap(&mut self, at: Location, trap: Trap) -> Result<()> {
        if let Trap::Moving(b) = trap {
            self.traps.insert(at, b);
        }
        Ok(())
    }
    fn npc_location(&mut self, npc: Node) -> Result<Option<Location>> {
        self.emit(json!(["location", self.label(npc)]));
        Ok(Some(match self.state.get("npc_at") {
            Some(at) => place(at).unwrap(),
            None => self.spawn(npc),
        }))
    }
    fn npc_spawn(&mut self, npc: Node) -> Result<Option<Location>> {
        self.emit(json!(["spawn_location", self.label(npc)]));
        Ok(Some(self.spawn(npc)))
    }
    fn npc_walk_reset(&mut self, _: Node) -> Result<()> {
        self.emit(json!(["walk_reset"]));
        Ok(())
    }
    fn npc_add_path(&mut self, _: Node, x: i32, y: i32) -> Result<()> {
        self.emit(json!(["add_path_own", x, y]));
        Ok(())
    }
    fn npc_tick_super(&mut self, npc: Node) -> Result<()> {
        self.emit(json!(["npc_tick", self.label(npc)]));
        Ok(())
    }
    fn npc_init_super(&mut self, npc: Node) -> Result<()> {
        self.emit(json!(["npc_init", self.label(npc)]));
        Ok(())
    }
    fn define_plugin(&mut self, class: &str) -> Result<()> {
        self.emit(json!(["define_plugin", class]));
        Ok(())
    }
    fn zone_uid(&mut self, uid: i32) -> Result<()> {
        self.emit(json!(["zone_uid", uid]));
        Ok(())
    }
    fn zone_register(&mut self, borders: [i32; 4]) -> Result<()> {
        self.emit(json!(["zone_register", borders]));
        Ok(())
    }
}

impl World {
    /// The spawn each "block_npc" op gave, by its node.
    fn spawn(&self, npc: Node) -> Location {
        self.spawns[npc - NPC_BASE]
    }
}

impl World {
    /// The case's "objects" entry at `at`: an id, [id, rotation] or [id, rotation, type].
    fn placed(&self, at: Location) -> Option<Placed> {
        let key = format!("{},{},{}", at[0], at[1], at[2]);
        let v = self.state.get("objects")?.get(&key)?;
        Some(match v.as_array() {
            Some(a) => Placed {
                id: a[0].as_i64().unwrap() as i32,
                location: at,
                rotation: a[1].as_i64().unwrap() as i32,
                kind: a.get(2).map_or(10, |k| k.as_i64().unwrap() as i32),
            },
            None => Placed {
                id: v.as_i64().unwrap() as i32,
                location: at,
                rotation: 0,
                kind: 10,
            },
        })
    }
    fn flag(&self, key: &str) -> bool {
        self.state.get(key) == Some(&json!(true))
    }
    fn tickets(&self) -> i32 {
        self.state
            .get("tickets")
            .and_then(Value::as_i64)
            .map_or(0, |v| v as i32)
    }
}

impl BrimHost for World {
    fn karamja_glove(&mut self) -> Result<i32> {
        self.emit(json!(["karamja_glove"]));
        Ok(self
            .state
            .get("glove")
            .and_then(Value::as_i64)
            .map_or(-1, |v| v as i32))
    }
    fn attribute_bool(&mut self, key: &str, fail: bool) -> Result<bool> {
        self.emit(json!(["attribute", "p", key]));
        Ok(self
            .state
            .get("attributes")
            .and_then(|a| a.get(key))
            .and_then(Value::as_bool)
            .unwrap_or(fail))
    }
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()> {
        self.emit(json!(["set_attribute", "p", key, value]));
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.emit(json!(["remove_attribute", "p", key]));
        Ok(())
    }
    fn randomize(&mut self, value: i32) -> Result<i32> {
        self.emit(json!(["randomize", value]));
        let answer = self
            .state
            .get("rz")
            .and_then(Value::as_array)
            .and_then(|a| a.get(self.randomized))
            .and_then(Value::as_i64);
        Ok(match answer {
            Some(v) => {
                self.randomized += 1;
                v as i32
            }
            None => 0,
        })
    }
    fn remove_hint_icon(&mut self, slot: i32) -> Result<()> {
        self.emit(json!(["remove_hint_icon", slot]));
        Ok(())
    }
    fn height_hint_icon(&mut self, target: Option<Location>, height: i32) -> Result<i32> {
        self.emit(json!(["hint_icon", loc(target), height]));
        Ok(self
            .state
            .get("icon")
            .and_then(Value::as_i64)
            .map_or(0, |v| v as i32))
    }
    fn open_overlay(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["open_overlay", id]));
        Ok(())
    }
    fn close_overlay(&mut self) -> Result<()> {
        self.emit(json!(["close_overlay_manager"]));
        Ok(())
    }
    fn climb_animated(&mut self, animation: i32, destination: Location) -> Result<()> {
        self.emit(json!(["climb", [animation, "MID"], destination, []]));
        Ok(())
    }
    fn inventory_add_amount(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventory_add", id, amount]));
        Ok(self.state.get("add") != Some(&json!(false)))
    }
    fn ground_item(&mut self, id: i32, amount: i32, at: Location) -> Result<()> {
        self.emit(json!(["ground_item", id, amount, at]));
        Ok(())
    }
    fn inventory_contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventory_contains", id, amount]));
        Ok(self.tickets() >= amount)
    }
    fn inventory_contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventory_contains_item", id, amount]));
        Ok(self.tickets() >= amount)
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventory_remove", id, amount]));
        Ok(self.state.get("remove") != Some(&json!(false)))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.emit(json!(["item_name", id]));
        Ok(self
            .state
            .get("names")
            .and_then(|n| n.get(id.to_string()))
            .and_then(Value::as_str)
            .unwrap_or("null")
            .to_string())
    }
    fn zone_region(&mut self, region: i32) -> Result<()> {
        self.emit(json!(["zone_region", region]));
        Ok(())
    }
    fn region_active(&mut self, region: i32) -> Result<bool> {
        self.emit(json!(["region_active", region]));
        Ok(self.flag("active"))
    }
    fn region_players(&mut self, region: i32, plane: i32) -> Result<Vec<Node>> {
        self.emit(json!(["region_players", region, plane]));
        let on = self
            .state
            .get("planes")
            .and_then(Value::as_array)
            .is_some_and(|a| a.iter().any(|v| v == plane));
        Ok(if on { vec![PLAYER] } else { Vec::new() })
    }
    fn placed_object(&mut self, at: Location) -> Result<Option<Placed>> {
        self.emit(json!(["get_object", at]));
        Ok(self.placed(at))
    }
    fn replace_object(
        &mut self,
        remove: Placed,
        id: i32,
        rotation: i32,
        kind: i32,
        ticks: Option<i32>,
    ) -> Result<bool> {
        self.emit(json!([
            "replace",
            remove.id,
            remove.location,
            id,
            rotation,
            kind,
            remove.location,
            ticks
        ]));
        Ok(true)
    }
    fn charge(&mut self, object: br::Object) -> Result<i32> {
        let at = object.location;
        self.emit(json!(["charge", at]));
        let key = format!("{},{},{}", at[0], at[1], at[2]);
        Ok(self
            .state
            .get("charges")
            .and_then(|c| c.get(&key))
            .and_then(Value::as_i64)
            .map_or(1000, |v| v as i32))
    }
    fn set_charge(&mut self, object: Placed, charge: i32) -> Result<()> {
        self.emit(json!(["set_charge", object.location, charge]));
        Ok(())
    }
    fn submit_brim_pulse(&mut self, pulse: BrimPulse) -> Result<()> {
        let k = self.keep(Kept::Brim(pulse));
        self.emit(json!(["submit", k]));
        Ok(())
    }
    fn brim_trap(&mut self, at: Location) -> Result<Option<br::Trap>> {
        Ok(self.brim_traps.get(&at).copied())
    }
    fn put_brim_trap(&mut self, at: Location, trap: br::Trap) -> Result<()> {
        self.brim_traps.insert(at, trap);
        Ok(())
    }
    fn dispenser(&mut self, index: i32) -> Result<Option<Location>> {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.dispensers.get(i).copied())
            .ok_or(Error::Index)
    }
    fn set_dispenser(&mut self, index: usize, at: Location) -> Result<()> {
        self.dispensers[index] = Some(at);
        Ok(())
    }
    fn saw_blade_active(&mut self) -> Result<bool> {
        Ok(self.saw)
    }
    fn set_saw_blade_active(&mut self, active: bool) -> Result<()> {
        self.saw = active;
        Ok(())
    }
    fn pulse_clear(&mut self) -> Result<()> {
        self.emit(json!(["pulse_clear"]));
        Ok(())
    }
    fn moving_pulse(&mut self) -> Result<bool> {
        self.emit(json!(["moving_pulse"]));
        Ok(self.flag("moving"))
    }
    fn clear_minimap_flag(&mut self) -> Result<()> {
        self.emit(json!(["packet", "ClearMinimapFlag", ["p"]]));
        Ok(())
    }
    fn camera(
        &mut self,
        kind: Camera,
        x: i32,
        y: i32,
        height: i32,
        speed: i32,
        zoom_speed: i32,
    ) -> Result<()> {
        self.emit(json!([
            "packet",
            "CameraViewPacket",
            ["p", kind.name(), x, y, height, speed, zoom_speed]
        ]));
        Ok(())
    }
    fn projectile(&mut self, start: Location, end: Location, args: [i32; 7]) -> Result<()> {
        let mut row = vec![json!("projectile"), json!(start), json!(end)];
        row.extend(args.iter().map(|a| json!(a)));
        self.emit(Value::Array(row));
        Ok(())
    }
    fn graphics_at(&mut self, id: i32, at: Location) -> Result<()> {
        self.emit(json!(["graphics_at", id, at]));
        Ok(())
    }
    fn animate_delayed(&mut self, id: i32, delay: i32) -> Result<()> {
        self.emit(json!(["animate", "p", [id, "MID"], delay]));
        Ok(())
    }
    fn update_level(&mut self, skill: i32, amount: i32, maximum: i32) -> Result<()> {
        self.emit(json!(["update_level", skill, amount, maximum]));
        Ok(())
    }
    fn component_plugin(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["component_plugin", id, br::TICKET_CLASS]));
        Ok(())
    }
}

impl World {
    /// A werewolf op's entity: "p" (or none) the player, else the k-th NPC.
    fn ww_entity(&self, op: &Value) -> Option<Node> {
        match &op["entity"] {
            Value::Null => Some(PLAYER),
            Value::String(p) if p == "p" => Some(PLAYER),
            v => {
                let k = v.as_u64().unwrap() as usize;
                (k < self.ww_npcs.len()).then_some(NPC_BASE + k)
            }
        }
    }
    fn levels(&self, skill: i32) -> i32 {
        self.state
            .get("levels")
            .and_then(|l| l.get(skill.to_string()))
            .and_then(Value::as_i64)
            .map_or_else(|| self.number("level"), |v| v as i32)
    }
    fn held(&self, id: i32) -> i32 {
        self.int_entry("held", id, 0)
    }
    fn npc_index(&self, n: Node) -> Result<usize> {
        n.checked_sub(NPC_BASE)
            .filter(|k| *k < self.ww_npcs.len())
            .ok_or_else(|| Error::Binding(format!("unknown npc {n}")))
    }
    fn attr_value(&self, v: &Attr) -> Value {
        match v {
            Attr::Node(n) => self.label(*n),
            Attr::Int(i) => json!(i),
            Attr::Millis(_) => json!("millis"),
        }
    }
}

impl ww::Host for World {
    fn ww_listen(
        &mut self,
        kind: Listen,
        class: ww::Class,
        ids: &[i32],
        options: &[&str],
        handler: ww::Handler,
    ) -> Result<()> {
        let kind_name = if class == ww::Class::Skullball {
            "NPC"
        } else {
            "SCENERY"
        };
        self.emit(json!([
            "listen",
            kind.name(),
            class.name(),
            kind_name,
            ids,
            options,
            handler.lambda()
        ]));
        for id in ids {
            for o in options {
                let prefix = if kind == Listen::DestIds { "dest:" } else { "" };
                self.ww_listeners.insert(
                    format!("{prefix}{kind_name}:{id}:{}", o.to_lowercase()),
                    handler,
                );
            }
        }
        Ok(())
    }
    fn npc_dialogue(
        &mut self,
        npc: i32,
        message: &str,
        expression: &str,
        hide: bool,
    ) -> Result<()> {
        self.emit(json!(["npc_dialogue", npc, message, expression, hide]));
        Ok(())
    }
    fn local_npcs(&mut self, at: Location, distance: i32) -> Result<Vec<Node>> {
        self.emit(json!(["local_npcs", at, distance]));
        let count = self
            .state
            .get("locals")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        Ok((0..count).map(|k| NPC_BASE + k).collect())
    }
    fn local_npcs_ids(&mut self, entity: Node, ids: &[i32]) -> Result<Vec<Node>> {
        let row = json!(["local_npcs_ids", self.label(entity), ids]);
        self.emit(row);
        let count = self
            .state
            .get("locals")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        Ok((0..count)
            .filter(|k| ids.contains(&self.ww_npcs[*k].0))
            .map(|k| NPC_BASE + k)
            .collect())
    }
    fn local_npc(&mut self, entity: Node, id: i32) -> Result<Option<Node>> {
        let row = json!(["local_npc", self.label(entity), id]);
        self.emit(row);
        let count = self
            .state
            .get("locals")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        Ok((0..count)
            .find(|k| self.ww_npcs[*k].0 == id)
            .map(|k| NPC_BASE + k))
    }
    fn entity_location(&mut self, entity: Node) -> Result<Location> {
        let row = json!(["location", self.label(entity)]);
        self.emit(row);
        if entity == PLAYER {
            return Ok(self.at());
        }
        let k = self.npc_index(entity)?;
        Ok(self.ww_npcs[k].1.unwrap_or_else(|| self.at()))
    }
    fn npc_id(&mut self, npc: Node) -> Result<i32> {
        let k = self.npc_index(npc)?;
        Ok(self.ww_npcs[k].0)
    }
    fn api_chat(&mut self, entity: Node, message: &str, delay: i32) -> Result<()> {
        let row = json!(["api_chat", self.label(entity), message, delay]);
        self.emit(row);
        Ok(())
    }
    fn entity_face(&mut self, entity: Node, at: Location) -> Result<()> {
        let row = json!(["api_face", self.label(entity), at, -1]);
        self.emit(row);
        Ok(())
    }
    fn entity_animate(&mut self, entity: Node, id: i32) -> Result<()> {
        let row = json!(["animate", self.label(entity), [id, "MID"]]);
        self.emit(row);
        Ok(())
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["in_inventory", id, amount]));
        Ok(self.held(id) >= amount)
    }
    fn remove_item(&mut self, id: i32) -> Result<bool> {
        self.emit(json!(["remove_item", id]));
        Ok(self.held(id) >= 1)
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        self.emit(json!(["reward_xp", skill, bits(xp)]));
        Ok(())
    }
    fn dyn_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["dyn_level", skill]));
        Ok(self.levels(skill))
    }
    fn weight(&mut self) -> Result<f64> {
        self.emit(json!(["weight"]));
        Ok(self
            .state
            .get("weight")
            .and_then(Value::as_f64)
            .unwrap_or(0.0))
    }
    fn random_double(&mut self, a: f64, b: f64) -> Result<f64> {
        self.emit(json!(["random_double", bits(a), bits(b)]));
        let all = self
            .state
            .get("rd")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let v = all.get(self.drawn).and_then(Value::as_f64);
        if v.is_some() {
            self.drawn += 1;
        }
        Ok(v.unwrap_or(a))
    }
    fn kotlin_next_int(&mut self, until: i32) -> Result<i32> {
        self.tlr
            .next_int(until)
            .ok_or_else(|| Error::Binding("nextInt bound".into()))
    }
    fn kotlin_next_int_range(&mut self, from: i32, until: i32) -> Result<i32> {
        self.tlr
            .next_int_range(from, until)
            .ok_or_else(|| Error::Binding("nextInt range".into()))
    }
    fn ground_item(&mut self, id: i32, amount: i32, at: Location) -> Result<()> {
        self.emit(json!(["ground_item", "p", id, amount, at]));
        Ok(())
    }
    fn projectile_at(
        &mut self,
        from: Location,
        to: Location,
        id: i32,
        start_height: i32,
        end_height: i32,
        delay: i32,
        speed: i32,
        angle: i32,
    ) -> Result<()> {
        self.emit(json!([
            "projectile_at",
            from,
            to,
            id,
            start_height,
            end_height,
            delay,
            speed,
            angle
        ]));
        Ok(())
    }
    fn queue_ww_script(&mut self, delay: i32, script: ww::Script) -> Result<()> {
        self.scripts.push(Script::Werewolf(script));
        let s = format!("s{}", self.scripts.len() - 1);
        self.emit(json!(["queue_script", "p", delay, "SOFT", false, s]));
        Ok(())
    }
    fn npc_new(&mut self, id: i32) -> Result<Node> {
        self.ww_npcs.push((id, None));
        let node = NPC_BASE + self.ww_npcs.len() - 1;
        let row = json!(["npc_new", self.label(node), id]);
        self.emit(row);
        Ok(node)
    }
    fn npc_respawn(&mut self, npc: Node, respawn: bool) -> Result<()> {
        let row = json!(["npc_respawn", self.label(npc), respawn]);
        self.emit(row);
        Ok(())
    }
    fn npc_walks(&mut self, npc: Node, walks: bool) -> Result<()> {
        let row = json!(["npc_walks", self.label(npc), walks]);
        self.emit(row);
        Ok(())
    }
    fn npc_set_location(&mut self, npc: Node, at: Location) -> Result<()> {
        let row = json!(["set_location", self.label(npc), at]);
        self.emit(row);
        let k = self.npc_index(npc)?;
        self.ww_npcs[k].1 = Some(at);
        Ok(())
    }
    fn npc_set_direction(&mut self, npc: Node, direction: Direction) -> Result<()> {
        let row = json!(["set_direction", self.label(npc), direction.name()]);
        self.emit(row);
        Ok(())
    }
    fn npc_walk_radius(&mut self, npc: Node, radius: i32) -> Result<()> {
        let row = json!(["walk_radius", self.label(npc), radius]);
        self.emit(row);
        Ok(())
    }
    fn npc_init(&mut self, npc: Node) -> Result<()> {
        let row = json!(["npc_init", self.label(npc)]);
        self.emit(row);
        Ok(())
    }
    fn npc_lock(&mut self, npc: Node, ticks: i32) -> Result<()> {
        let row = json!(["lock_for", self.label(npc), ticks]);
        self.emit(row);
        Ok(())
    }
    fn npc_walk_reset(&mut self, _: Node) -> Result<()> {
        self.emit(json!(["walk_reset"]));
        Ok(())
    }
    fn npc_add_path(&mut self, _: Node, x: i32, y: i32) -> Result<()> {
        self.emit(json!(["add_path_own", x, y]));
        Ok(())
    }
    fn npc_clear(&mut self, npc: Node) -> Result<()> {
        let row = json!(["npc_clear", self.label(npc)]);
        self.emit(row);
        Ok(())
    }
    fn hint_icon(&mut self, target: HintTarget) -> Result<()> {
        let v = match target {
            HintTarget::Entity(n) => self.label(n),
            HintTarget::Scenery(s) => json!(["scenery", s.id, s.location]),
        };
        self.emit(json!(["hint_icon", v]));
        Ok(())
    }
    fn hint_icon_at(&mut self, at: Location, height: i32) -> Result<()> {
        self.emit(json!(["hint_icon_at", at, height]));
        Ok(())
    }
    fn clear_hint_icon(&mut self) -> Result<()> {
        self.emit(json!(["clear_hint_icon"]));
        Ok(())
    }
    fn api_attribute(&mut self, entity: Node, key: &str) -> Result<Option<Attr>> {
        let row = json!(["api_attribute", self.label(entity), key]);
        self.emit(row);
        Ok(self.store.get(&(entity, key.to_string())).cloned())
    }
    fn api_set_attribute(&mut self, entity: Node, key: &str, value: Attr) -> Result<()> {
        let row = json!([
            "api_set_attribute",
            self.label(entity),
            key,
            self.attr_value(&value)
        ]);
        self.emit(row);
        self.store.insert((entity, key.to_string()), value);
        Ok(())
    }
    fn api_remove_attribute(&mut self, entity: Node, key: &str) -> Result<()> {
        let row = json!(["api_remove_attribute", self.label(entity), key]);
        self.emit(row);
        self.store.remove(&(entity, key.to_string()));
        if entity == PLAYER {
            self.flags.remove(key);
        }
        Ok(())
    }
    fn animate_scenery(&mut self, scenery: Scenery, id: i32) -> Result<()> {
        self.emit(json!(["animate_scenery", scenery.id, scenery.location, id]));
        Ok(())
    }
    fn interface_text(&mut self, text: &str, iface: i32, child: i32) -> Result<()> {
        self.emit(json!(["interface_text", text, iface, child]));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["open_interface", id]));
        Ok(())
    }
    fn is_male(&mut self) -> Result<bool> {
        self.emit(json!(["is_male"]));
        Ok(self.state.get("male") != Some(&json!(false)))
    }
    fn username(&mut self, _: Node) -> Result<String> {
        self.emit(json!(["username"]));
        Ok(self
            .state
            .get("username")
            .and_then(Value::as_str)
            .unwrap_or("p")
            .to_string())
    }
    fn teleport_permitted(&mut self, at: Location) -> Result<bool> {
        self.emit(json!(["teleport_permitted", at]));
        let key = format!("{},{},{}", at[0], at[1], at[2]);
        Ok(!self
            .state
            .get("blocked")
            .and_then(Value::as_array)
            .is_some_and(|b| b.iter().any(|v| v == &json!(key))))
    }
    fn now_millis(&mut self) -> Result<i64> {
        Ok(NOW)
    }
    fn animation_definition_duration(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["animation_definition", id]));
        Ok(self.state["durations"]
            .get(id.to_string())
            .and_then(Value::as_i64)
            .map_or(1, |v| v as i32))
    }
}

impl bd::Host for World {
    fn bd_listen(&mut self, r: &bd::Registration) -> Result<()> {
        let options: Vec<&str> = r.options.to_vec();
        self.emit(json!([
            "listen",
            if r.single { "on" } else { "on_ids" },
            bd::CLASS,
            r.kind.name(),
            r.ids,
            options,
            r.handler.lambda()
        ]));
        for id in r.ids {
            for o in r.options {
                let key = format!("{}:{id}:{}", r.kind.name(), o.to_lowercase());
                self.bd_listeners.insert(key, r.handler);
            }
        }
        Ok(())
    }
    fn attribute_flag(&mut self, key: &str, default: bool) -> Result<bool> {
        self.emit(json!(["api_attribute", "p", key]));
        Ok(self.flags.get(key).copied().unwrap_or(default))
    }
    fn remove_flag(&mut self, key: &str) -> Result<()> {
        ww::Host::api_remove_attribute(self, PLAYER, key)
    }
    fn diary_all_complete(&mut self, kind: usize) -> Result<bool> {
        self.emit(json!(["diary_all", kind]));
        Ok(self.state.get("diary_all") == Some(&json!(true)))
    }
    fn bd_climb(&mut self, animation: Option<i32>, destination: Location) -> Result<()> {
        let anim = animation.map_or(Value::Null, |a| json!([a, "MID"]));
        self.emit(json!(["climb", anim, destination, []]));
        Ok(())
    }
    fn open_npc_dialogue(&mut self, id: i32, npc: Node, stage: i32) -> Result<()> {
        let row = json!(["open_dialogue_args", id, [self.label(npc), stage]]);
        self.emit(row);
        Ok(())
    }
    fn submit_dungeon_pulse(&mut self, pulse: DungeonPulse) -> Result<()> {
        let k = self.keep(Kept::Dungeon(pulse));
        self.emit(json!(["submit", k]));
        Ok(())
    }
    fn run_dungeon_pulse(&mut self, pulse: DungeonPulse) -> Result<()> {
        let k = self.keep(Kept::Dungeon(pulse));
        self.emit(json!(["run_pulse", k, "STANDARD"]));
        Ok(())
    }
    fn hatchet(&mut self) -> Result<Option<i32>> {
        self.emit(json!(["hatchet"]));
        Ok(self
            .state
            .get("hatchet")
            .and_then(Value::as_i64)
            .map(|a| a as i32))
    }
    fn replace_for(
        &mut self,
        id: i32,
        location: Location,
        rotation: i32,
        to: i32,
        ticks: i32,
    ) -> Result<bool> {
        self.emit(json!([
            "replace", id, location, to, rotation, 10, location, ticks
        ]));
        Ok(true)
    }
}

impl ya::Host for World {
    fn ya_listen(&mut self, r: &ya::Registration) -> Result<()> {
        let options: Vec<&str> = r.options.to_vec();
        self.emit(json!([
            "listen",
            if r.single { "on" } else { "on_ids" },
            ya::CLASS,
            "SCENERY",
            r.ids,
            options,
            r.handler.lambda()
        ]));
        for id in r.ids {
            for o in r.options {
                let key = format!("SCENERY:{id}:{}", o.to_lowercase());
                self.ya_listeners.insert(key, r.handler);
            }
        }
        Ok(())
    }
    fn ya_zone(&mut self) -> Result<()> {
        Ok(())
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.emit(json!(["free_slots"]));
        Ok(self
            .state
            .get("free")
            .and_then(Value::as_i64)
            .map_or(28, |v| v as i32))
    }
    fn poison_self(&mut self, severity: i32) -> Result<()> {
        self.emit(json!(["apply_poison", "p", "p", severity]));
        Ok(())
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["add_item_or_drop", id, amount]));
        Ok(())
    }
}
