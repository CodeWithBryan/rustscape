//! Native replay of the construction house corpus: `construction::build`
//! (the house and dungeon regions built from the rooms) and
//! `construction::visit` (entering, leaving, building mode and HouseZone)
//! over the real native scene, `dynamic_region` and `regionspec` with the
//! exported cache regions, with recording stand-ins for what the oracle's
//! adapters record (attributes, interfaces, varps, music, messages, logout
//! listeners, the pulser). A player's arrival at its teleport target edits
//! the chunk player lists as Support.place does; that and the pulser queue
//! are scaffolding, not the port.
use super::regions::{Bindings, MemoryAssets, cache, hex};
use rs09_protocol::{buffer::Reader, game::Direction as Wire};
use rs09_server::{
    definitions::scenery as defs,
    player::persisted::poh_storage,
    world::{
        chunk::HandleChunk,
        construction::{
            self, Error, Manager, Result,
            bedroom::{self, Bedroom},
            benches::{self, Benches, Clockbench, Opened, Repair, Tools},
            build::{Builder, Regions, dynamic_error},
            chapel::{self, Chapel, Offering},
            furnish::{self, BuildPulse, Furnish, Spot},
            guide::{self, Guide},
            halls::{self, CockatriceFile, Halls},
            kitchen::{self, ContainerFile, Kitchen},
            portal::{self, Portals},
            rooms::{self, Next, Removal, RoomBuild, Rooms},
            seats::{self, SeatPulse, Seats},
            servant::{self, Expression, Fetch, Return, Servants, Speaker, Talk},
            stairs::{self, Nfroom, Stairs},
            storage::{self, Storage},
            study::{self, Study, StudyPulse, TabletPulse, TelescopePulse},
            town::{self, Town},
            visit::{self, House, Visit},
            workshop::{self, Arrival, Script, Workshop},
        },
        doors::{self, Location},
        dynamic_region as dynamic, dynamic_scene, ground_item,
        landscape::{Chunks, Mapscape},
        player_walk::{NodeHandle, State},
        region, region_activity,
        scene::{Assets, Scene, World},
        zones::{self, Borders, EntityKind, Monitor, Zone},
    },
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    sync::OnceLock,
};

fn num(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}
fn coords(l: Option<&Location>) -> Value {
    l.map_or(Value::Null, |l| json!(l.coordinates()))
}
fn region_of(l: &Location) -> i32 {
    let [x, y, _] = l.coordinates();
    ((x >> 6) << 8) | (y >> 6)
}
fn borders_value(b: Option<&Borders>) -> Value {
    b.map_or(Value::Null, |b| {
        json!([
            b.south_west_x(),
            b.south_west_y(),
            b.north_east_x(),
            b.north_east_y()
        ])
    })
}
fn sha16(text: &str) -> String {
    hex(&Sha256::digest(text.as_bytes()))[..16].to_owned()
}
/// A zones error as the construction library reports it.
fn ze(e: zones::Error) -> Error {
    match e {
        zones::Error::Null => Error::Null,
        other => dynamic_error(other),
    }
}
/// The adapters' `String.valueOf` of a non-primitive attribute value.
fn java_string(v: &Value) -> Value {
    if let Some(o) = v.get("object") {
        return json!(format!("{{object={}}}", o.as_str().unwrap()));
    }
    if let Some(l) = v.get("location") {
        let l: Vec<String> = l
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c.to_string())
            .collect();
        return json!(format!("{{location=[{}]}}", l.join(", ")));
    }
    for key in ["class", "long"] {
        if let Some(c) = v.get(key) {
            return json!(format!(
                "{{{key}={}}}",
                c.as_str().map_or_else(|| c.to_string(), str::to_owned)
            ));
        }
    }
    for key in ["scenery", "hotspot", "ints"] {
        if let Some(l) = v.get(key) {
            let l: Vec<String> = l
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c.as_str().map_or_else(|| c.to_string(), str::to_owned))
                .collect();
            return json!(format!("{{{key}=[{}]}}", l.join(", ")));
        }
    }
    v.clone()
}

struct Player {
    node: NodeHandle,
    location: Option<Location>,
    teleport: Option<Location>,
    attributes: BTreeMap<String, Value>,
    logout: BTreeMap<String, Option<Location>>,
    /// The furnishing model (oracle.Inventory, the skills, the rights).
    inventory: [Option<(i32, i32)>; 28],
    level: i32,
    admin: bool,
    staff: bool,
    /// The con:hsobject attribute's node.
    hotspot_object: Option<doors::Handle>,
    /// The servant model: the appearance, the ironman mode, oracle.Bank.
    male: bool,
    ironman: String,
    bank: BTreeMap<i32, i32>,
    /// The chapel model: the direction (Direction.get's value).
    direction: i32,
    /// The study model: the spellbook, the bones-to-peaches flag, worn items.
    spellbook: i32,
    peaches: bool,
    equipment: Vec<i32>,
    /// The costume room model: the POH storage state and the open box.
    poh: poh_storage::State,
    storage_box: Option<usize>,
}
impl Player {
    fn contains(&self, id: i32, amount: i32) -> bool {
        let mut count = 0;
        for &(i, a) in self.inventory.iter().flatten() {
            if i == id {
                count += a;
                if count >= amount {
                    return true;
                }
            }
        }
        false
    }
    fn add(&mut self, id: i32, amount: i32) -> bool {
        if let Some(slot) = self.inventory.iter_mut().flatten().find(|(i, _)| *i == id) {
            slot.1 += amount;
            return true;
        }
        if let Some(slot) = self.inventory.iter_mut().find(|s| s.is_none()) {
            *slot = Some((id, amount));
            return true;
        }
        false
    }
    fn take(&mut self, id: i32, amount: i32) -> bool {
        if !self.contains(id, amount) {
            return false;
        }
        let mut left = amount;
        for slot in self.inventory.iter_mut() {
            if left == 0 {
                break;
            }
            let Some((i, a)) = *slot else { continue };
            if i != id {
                continue;
            }
            let take = left.min(a);
            left -= take;
            *slot = if a == take { None } else { Some((i, a - take)) };
        }
        true
    }
}

enum Pending {
    /// HouseManager$1: the load interface closed.
    Close(String),
    /// HouseZone$1: the house torn down.
    Teardown(House, i32, i32),
    /// BuildingUtils$1 on the player's pulse manager, with its ticks.
    Build(String, BuildPulse, i32),
    /// HouseManager$2: the servant spawned.
    Spawn(String, House),
    /// HouseServantDialogue$1 or $2 with the ticks left.
    Return(String, House, Return, i32),
    /// BoneOfferPlugin$1 on the player's pulse manager.
    Offering(String, Offering),
    /// SceneryBuilder$2: the constructed object, the ticks passed and the delay.
    Restore(doors::Handle, i32, i32),
    /// LecternPlugin$handle$1 on the world pulser.
    Study(String, StudyPulse),
    /// TeleTabInterface's Pulse(1) on the player's pulse manager.
    Tablets(String, TabletPulse),
    /// TelescopePlugin's Pulse(2, player), with the ticks passed.
    Telescope(String, TelescopePulse, i32),
    /// ClimbPohLadder's Pulse(1) on the world pulser: the climb's plane
    /// difference and the ladder.
    Climb(String, i32, doors::Handle),
    /// ChairBenchPlugin$1 on the player's pulse manager, with the ticks
    /// passed.
    Seat(String, SeatPulse, i32),
    /// FireplacePlugin$1 on the world pulser, with the ticks passed.
    Fire(String, doors::Handle, i32),
}

/// A servant NPC (the Servant object of a house's manager).
#[derive(Clone, Default)]
struct ServantNpc {
    name: String,
    location: Option<Location>,
    invisible: bool,
    moving: bool,
    last_fetch: Option<(i32, Fetch)>,
}

/// What building an instance reaches beyond the scene: only its error log.
pub struct Rest {
    events: Vec<Value>,
}
fn outside<T>(what: &str) -> zones::Result<T> {
    Err(zones::Error::Binding(format!(
        "{what} is outside this corpus"
    )))
}
impl<A: Assets> dynamic::Build<A> for Rest {
    fn update_scene_graph(&mut self, _: &mut Scene<A>, _: &NodeHandle) -> zones::Result<()> {
        outside("a scene update")
    }
    fn npc_location(&mut self, _: &mut Scene<A>, _: &NodeHandle) -> zones::Result<Location> {
        outside("an NPC")
    }
    fn copy_npc(&mut self, _: &mut Scene<A>, _: &NodeHandle, _: Location) -> zones::Result<()> {
        outside("an NPC")
    }
    fn log_error(&mut self, _: &mut Scene<A>, message: &str) -> zones::Result<()> {
        self.events.push(json!(["log", "ERR", message]));
        Ok(())
    }
}

pub struct Model {
    scene: Scene<MemoryAssets>,
    services: Bindings,
    rest: Rest,
    state: State,
    players: BTreeMap<String, Player>,
    by_node: HashMap<usize, String>,
    houses: BTreeMap<String, House>,
    zones: BTreeMap<String, Zone<Model>>,
    queue: Vec<Pending>,
    multiway: Option<Zone<Model>>,
    frames: Vec<String>,
    diagnostics: usize,
    furnish: bool,
    random: Vec<i32>,
    randoms: usize,
    /// The open dialogue.
    dialogue: Option<(String, Dialogue)>,
    /// BuildRoomDialogue and RemovalDialogue are registered.
    rooms: bool,
    /// The getStaticLevel answer.
    static_level: i32,
    /// HouseServantPlugin and HouseServantDialogue are registered.
    servants: bool,
    /// Support.npcName's counter, the NPCs by name (id), the guild NPCs by
    /// label and each house's servant NPC by owner.
    copies: usize,
    npc_ids: HashMap<String, i32>,
    guild: BTreeMap<String, String>,
    servant_npcs: BTreeMap<String, ServantNpc>,
    /// The servant dialogue being handled ended (`end()` closed it).
    ended: bool,
    /// BoneOfferPlugin, ShieldBlessingPlugin and BurnerListener are
    /// registered; the "randomBetween" answer.
    chapel: bool,
    random_between: Option<i32>,
    study: bool,
    /// PortalChamberPlugin and its dialogues registered.
    portal: bool,
    star_ticks: i32,
    /// The "desertTreasure" answer.
    desert_treasure: bool,
    /// WorkbenchListeners, FlatpackListener and StaySeated registered, the
    /// case's answers and Support's tick model: the queued scripts (player,
    /// script, stage, wait), the forceMoves and the seated timers.
    workshop: bool,
    /// StaircasePlugin (with its dialogues) registered; the interpreters'
    /// actions (player, position, plane).
    stairs: bool,
    /// ChairBenchPlugin and FireplacePlugin registered.
    seats: bool,
    /// ClockPlugin, ShavingStandHandler, WardrobeHandler and CombatRing
    /// registered; the minute the case's "minute" op set.
    bedroom: bool,
    minute: i32,
    /// The kitchen's four listeners registered; the open AbstractContainer.
    kitchen: bool,
    file: Option<OpenFile>,
    /// StorageOptionPlugin and StorageInterface registered.
    storage: bool,
    /// MountedGlory and MountedCockatriceHead registered.
    halls: bool,
    /// ToolsPlugin, ClockmakersBenchPlugin, ArmourStand and EaselListener
    /// registered.
    benches: bool,
    /// PortalOptionPlugin registered; the player of the open input prompt
    /// (sendInputDialogue's kept handler).
    town: bool,
    input: Option<String>,
    /// ConstructionGuideBook registered.
    guide: bool,
    actions: Vec<(String, Action)>,
    answers: Value,
    scripts: Vec<(String, Script, i32, i32)>,
    moves: Vec<(String, Location, Arrival)>,
    timers: std::collections::BTreeSet<String>,
    close_listeners: bool,
}

/// An interpreter's DialogueAction: StaircasePlugin's removal (position,
/// plane) or a treasure chest's choice (the box).
enum Action {
    Remove([i32; 2], i32),
    Chest(usize),
    /// EaselListener's products.
    Easel,
}

/// Which DialogueFile is open.
#[derive(Clone)]
enum Body {
    /// An AbstractContainer of `OpenFile::id`.
    Container,
    /// The cockatrice head's: the owner's, or a guest's of the owner's name.
    Cockatrice(Option<String>),
    /// EnchantedJewelleryDialogueFile over the charged glory.
    Jewellery,
}

/// The open DialogueFile (an AbstractContainer): its player, container,
/// stage and the interpreter's active topics.
struct OpenFile {
    player: String,
    body: Body,
    id: i32,
    stage: i32,
    topics: Vec<(String, i32)>,
}

/// The open dialogue plugin.
enum Dialogue {
    /// RemoveDialogue's object.
    Decoration(doors::Handle),
    Room(Box<RoomBuild>),
    Removal(Removal),
    Servant(Talk<String>),
    /// DirectPortalDialogue.
    Direct,
    /// PortalChamberDialogue at its stage.
    Chamber(i32),
    /// ClimbPohLadder with its ladder.
    Climb(doors::Handle),
    /// StaircasePlugin's BuildDialogue.
    Nfroom(Box<Nfroom>),
    /// ToolsPlugin's ToolDialogue.
    Tools(Tools),
    /// ClockmakersBenchPlugin's ClockmakerBenchDialogue.
    Clockbench(Clockbench),
    /// ArmourStand's RepairDialogue at its stage.
    Repair(Repair, i32),
    /// PortalOptionPlugin's PortalDialogue at its stage.
    Town(i32),
}
macro_rules! world {
    ($m:expr) => {
        $m.scene.context(&mut $m.services)
    };
}

impl Model {
    fn emit(&mut self, name: &str, args: Vec<Value>) {
        let mut e = vec![json!(name)];
        e.extend(args);
        self.rest.events.push(Value::Array(e));
    }
    fn player(&mut self, name: &str) -> &mut Player {
        self.players.get_mut(name).unwrap()
    }
    fn owner_of(&self, house: &House) -> String {
        self.houses
            .iter()
            .find(|(_, h)| h.same(house))
            .map(|(o, _)| o.clone())
            .unwrap()
    }
    fn zone_of(&self, house: &House) -> Zone<Model> {
        self.zones[&self.owner_of(house)].clone()
    }
    /// The chunk of a location in a dynamic region of the cache, if any
    /// (the player lists of plain regions are not observed).
    fn dynamic_chunk(&self, l: &Location) -> Option<HandleChunk> {
        let r = self.scene.regions.get(&region_of(l))?.clone();
        if !dynamic::is_dynamic(&r) {
            return None;
        }
        let [x, y, z] = l.coordinates();
        let chunks = r.read().chunks.clone()?;
        let column = &chunks.read()[((x & 63) >> 3) as usize];
        column[((y & 63) >> 3) as usize][z as usize].clone()
    }
    /// Support.place: off the old chunk's list, onto the new one's.
    fn place(&mut self, name: &str, to: Option<Location>) {
        let (node, from) = {
            let p = &self.players[name];
            (p.node.clone(), p.location.clone())
        };
        if let Some(c) = from.as_ref().and_then(|l| self.dynamic_chunk(l)) {
            c.read().players.remove(&Some(node.clone()));
        }
        if let Some(c) = to.as_ref().and_then(|l| self.dynamic_chunk(l)) {
            c.read().players.add(Some(node));
        }
        self.player(name).location = to;
    }
    fn location_arg(&self, v: &Value) -> Result<Option<Location>> {
        if v.is_null() {
            return Ok(None);
        }
        if v[0] == "BASE" || v[0] == "DBASE" {
            // Support.location: a house never built is a NullPointerException.
            let regions = self.houses["owner"].regions();
            let house = if v[0] == "BASE" {
                regions.house
            } else {
                regions.dungeon
            }
            .ok_or(Error::Null)?;
            let [x, y, z] = dynamic::base_location(&house).coordinates();
            let dz = v.get(3).map_or(0, num);
            return Ok(Some(Location::new(x + num(&v[1]), y + num(&v[2]), z + dz)));
        }
        Ok(Some(Location::new(num(&v[0]), num(&v[1]), num(&v[2]))))
    }
    /// Support.object: `RegionManager.getObject(x, y, z, id, -1)`.
    fn object_arg(&mut self, a: &Value) -> Result<Option<doors::Handle>> {
        let l = self.location_arg(&a["location"])?.ok_or(Error::Null)?;
        let id = a.get("id").map_or(-1, num);
        world!(self).object(l, id, -1).map_err(dynamic_error)
    }
    fn scenery_value(o: &doors::Handle) -> Value {
        let o = o.read();
        let [x, y, z] = o.location.coordinates();
        json!({ "scenery": [o.id, x, y, z] })
    }
    fn set_attribute(&mut self, player: &str, key: &str, v: Value) {
        self.emit(
            "setAttribute",
            vec![json!(player), json!(key), java_string(&v)],
        );
        self.player(player).attributes.insert(key.into(), v);
    }

    fn act(&mut self, a: &Value) -> Result<Value> {
        let op = a["op"].as_str().unwrap();
        let p = a
            .get("player")
            .and_then(Value::as_str)
            .unwrap_or("owner")
            .to_owned();
        let owner = a
            .get("house")
            .and_then(Value::as_str)
            .unwrap_or("owner")
            .to_owned();
        let house = self.houses[&owner].clone();
        Ok(match op {
            "createAt" => {
                let mut m = house.manager.read().clone();
                m.create_new_house_at(self, num(&a["location"]) as usize)?;
                *house.manager.write() = m;
                Value::Null
            }
            "room" => {
                let style = house.manager.read().style;
                let mut room =
                    construction::Room::configure(self, num(&a["properties"]) as usize, style)?;
                room.rotation = num(&a["rotation"]);
                for s in a["spots"].as_array().unwrap() {
                    room.hotspots[num(&s[0]) as usize].decoration_index = num(&s[1]);
                }
                let z = num(&a["z"]) as usize;
                let mut m = house.manager.write();
                m.rooms[z][num(&a["x"]) as usize][num(&a["y"]) as usize] = Some(room);
                if z == 3 {
                    m.has_dungeon = true;
                }
                Value::Null
            }
            "redecorate" => {
                let mut m = house.manager.read().clone();
                m.redecorate(self, num(&a["style"]) as usize)?;
                *house.manager.write() = m;
                Value::Null
            }
            "crest" => {
                house.manager.write().crest = num(&a["crest"]) as usize;
                Value::Null
            }
            "construct" => json!(visit::construct(self, &house)?.read().id()),
            "enterLocation" => coords(visit::enter_location(self, &house)?.as_ref()),
            "isLoaded" => json!(visit::is_loaded(self, &house)?),
            "isInHouse" => json!(visit::is_in_house(self, &house, &p)?),
            "roomAt" => {
                let l = self.location_arg(&a["location"])?.ok_or(Error::Null)?;
                let regions = house.regions();
                let m = house.manager.read();
                json!(m.room_at(&regions, &l)?.map(|r| r.properties().name))
            }
            "hotspotAt" => {
                let l = self.location_arg(&a["location"])?.ok_or(Error::Null)?;
                let regions = house.regions();
                let m = house.manager.read();
                json!(m.hotspot_at(&regions, &l, num(&a["id"]))?)
            }
            "hasExit" => {
                let m = house.manager.read().clone();
                let mut w = world!(self);
                json!(m.has_exit(
                    &mut w,
                    num(&a["z"]),
                    num(&a["x"]),
                    num(&a["y"]),
                    num(&a["direction"])
                )?)
            }
            "preEnter" => {
                visit::pre_enter(self, &house, &p, a["build"].as_bool().unwrap())?;
                Value::Null
            }
            "enter" => {
                visit::enter(self, &house, &p, a["build"].as_bool().unwrap())?;
                Value::Null
            }
            "postEnter" => {
                visit::post_enter(self, &house, &p, a["build"].as_bool().unwrap())?;
                Value::Null
            }
            "toggle" => {
                visit::toggle_building_mode(self, &house, &p, a["enable"].as_bool().unwrap())?;
                Value::Null
            }
            "leave" => {
                visit::leave(self, &p)?;
                Value::Null
            }
            "expel" => {
                visit::expel_guests(self, &house, &p)?;
                Value::Null
            }
            "reload" => {
                visit::reload(self, &house, &p, a["build"].as_bool().unwrap())?;
                Value::Null
            }
            "enterDungeon" => {
                visit::enter_dungeon(self, &house, &p)?;
                Value::Null
            }
            "arrive" => {
                let to = self.player(&p).teleport.take();
                self.place(&p, to.clone());
                coords(to.as_ref())
            }
            "place" => {
                let to = self.location_arg(&a["location"])?;
                self.place(&p, to);
                Value::Null
            }
            "zoneEnter" => json!(visit::zone_enter(self, &house, &p)?),
            "zoneLeave" => json!(visit::zone_leave(
                self,
                &house,
                &p,
                a["logout"].as_bool().unwrap()
            )?),
            "zoneDeath" => json!(visit::zone_death(self, &p)?),
            "zoneMove" => json!(visit::zone_move(self, &p)?),
            "logout" => {
                let key = a["key"].as_str().unwrap();
                match self.player(&p).logout.get(key).cloned() {
                    None => json!(false),
                    Some(exit) => {
                        // The listener: `p.setLocation(exit)`.
                        self.emit("setLocation", vec![json!(p), coords(exit.as_ref())]);
                        self.player(&p).location = exit;
                        json!(true)
                    }
                }
            }
            "attr" => {
                let key = a["key"].as_str().unwrap().to_owned();
                let mut v = a["value"].clone();
                if let Some(h) = v.get("house") {
                    v = json!({ "object": format!("house:{}", h.as_str().unwrap()) });
                }
                if v.is_null() {
                    if key == furnish::ATTRIBUTE_HOTSPOT_OBJ {
                        self.player(&p).hotspot_object = None;
                    }
                    self.player(&p).attributes.remove(&key);
                } else {
                    self.player(&p).attributes.insert(key, v);
                }
                Value::Null
            }
            "tick" => {
                for _ in 0..num(&a["count"]) {
                    for pending in std::mem::take(&mut self.queue) {
                        match pending {
                            Pending::Close(name) => self.emit("closeInterface", vec![json!(name)]),
                            Pending::Teardown(house, region, dungeon) => {
                                visit::teardown(self, &house, region, dungeon)?
                            }
                            Pending::Spawn(name, house) => {
                                if let Err(e) = servant::spawn(self, &name, &house) {
                                    let _ = e;
                                    self.rest.events.push(json!(["stackTrace"]));
                                }
                            }
                            Pending::Return(name, house, pulse, ticks) => {
                                if ticks > 1 {
                                    self.queue
                                        .push(Pending::Return(name, house, pulse, ticks - 1));
                                    continue;
                                }
                                if servant::returned(self, &name, &house, pulse).is_err() {
                                    self.rest.events.push(json!(["stackTrace"]));
                                }
                            }
                            Pending::Study(name, mut pulse) => match pulse.pulse(self, &name) {
                                Ok(true) => {}
                                Ok(false) => self.queue.push(Pending::Study(name, pulse)),
                                Err(_) => self.rest.events.push(json!(["stackTrace"])),
                            },
                            Pending::Tablets(name, mut pulse) => match pulse.pulse(self, &name) {
                                Ok(true) => {}
                                Ok(false) => self.queue.push(Pending::Tablets(name, pulse)),
                                Err(_) => self.rest.events.push(json!(["stackTrace"])),
                            },
                            Pending::Seat(name, pulse, passed) => {
                                if passed + 1 < 2 {
                                    self.queue.push(Pending::Seat(name, pulse, passed + 1));
                                    continue;
                                }
                                match pulse.pulse(self, &name) {
                                    Ok(false) => self.queue.push(Pending::Seat(name, pulse, 0)),
                                    Ok(true) => {}
                                    Err(_) => self.rest.events.push(json!(["stackTrace"])),
                                }
                            }
                            Pending::Fire(name, object, passed) => {
                                if passed + 1 < 2 {
                                    self.queue.push(Pending::Fire(name, object, passed + 1));
                                    continue;
                                }
                                if seats::fire_pulse(self, &name, &object).is_err() {
                                    self.rest.events.push(json!(["stackTrace"]));
                                }
                            }
                            Pending::Climb(name, dz, object) => {
                                if stairs::climb(self, &name, dz, &object).is_err() {
                                    self.rest.events.push(json!(["stackTrace"]));
                                }
                            }
                            Pending::Telescope(name, pulse, passed) => {
                                if passed + 1 < 2 {
                                    self.queue.push(Pending::Telescope(name, pulse, passed + 1));
                                    continue;
                                }
                                if pulse.pulse(self, &name).is_err() {
                                    self.rest.events.push(json!(["stackTrace"]));
                                }
                            }
                            Pending::Offering(name, mut pulse) => {
                                // Pulse(1): the body every tick.
                                let done = match pulse.pulse(self, &name) {
                                    Ok(done) => done,
                                    Err(_) => {
                                        self.rest.events.push(json!(["stackTrace"]));
                                        true
                                    }
                                };
                                if !done {
                                    self.queue.push(Pending::Offering(name, pulse));
                                }
                            }
                            Pending::Restore(object, passed, delay) => {
                                if passed + 1 < delay {
                                    self.queue.push(Pending::Restore(object, passed + 1, delay));
                                    continue;
                                }
                                // replace(constructed, constructed.getReplaced()).
                                let previous = object.read().replaced.clone();
                                rs09_server::world::scenery::replace(
                                    &mut world!(self),
                                    Some(&object),
                                    previous.as_ref(),
                                    Default::default(),
                                )
                                .map_err(dynamic_error)?;
                            }
                            Pending::Build(name, mut pulse, ticks) => {
                                // Pulse.update: the hotspot object's check, then
                                // every third tick the body.
                                if !pulse.object.read().active {
                                    continue;
                                }
                                if ticks + 1 < 3 {
                                    self.queue.push(Pending::Build(name, pulse, ticks + 1));
                                    continue;
                                }
                                let done = match pulse.pulse(self, &name) {
                                    Ok(done) => done,
                                    Err(_) => {
                                        self.rest.events.push(json!(["stackTrace"]));
                                        true
                                    }
                                };
                                if !done {
                                    self.queue.push(Pending::Build(name, pulse, 0));
                                }
                            }
                        }
                    }
                    if self.workshop || self.kitchen || self.halls {
                        self.workshop_tick()?;
                    }
                }
                json!(self.queue.len())
            }
            "use" => {
                // FlatpackListener's onUseWith(SCENERY) on every hotspot
                // object, if the item is a flatpack.
                let object = self.object_arg(a)?.ok_or(Error::Null)?;
                let id = object.read().id;
                let item = num(&a["item"]);
                if self.benches && id == benches::BANNER_EASEL {
                    // EaselListener's onUseWith of the bolt of cloth.
                    return Ok(if item == benches::BOLT_OF_CLOTH {
                        json!(benches::banner(self, &p)?)
                    } else {
                        Value::Null
                    });
                }
                if self.kitchen {
                    // BeerBarrelInteraction's and StoveInteraction's onUseWith.
                    if kitchen::BARRELS.iter().any(|(b, _)| *b == id) {
                        return Ok(if item == kitchen::BEER_GLASS {
                            json!(kitchen::fill_glass(self, &p, item, &object)?)
                        } else {
                            Value::Null
                        });
                    }
                    if kitchen::VALID_STOVES.contains(&id) {
                        return Ok(if item == kitchen::FULL_KETTLE {
                            json!(kitchen::place_kettle(self, &p, item, &object)?)
                        } else {
                            Value::Null
                        });
                    }
                }
                if !self.workshop
                    || !workshop::hotspot_objects().contains(&id)
                    || !workshop::flatpacks().contains(&item)
                {
                    return Ok(Value::Null);
                }
                json!(workshop::use_flatpack(self, &p, item, &object)?)
            }
            "close" => {
                let interface = num(&a["interface"]);
                if !self.close_listeners {
                    return Ok(Value::Null);
                }
                match interface {
                    workshop::WORKBENCH_INTERFACE => json!(workshop::workbench_closed(self, &p)?),
                    furnish::BUILD_INTERFACE => json!(workshop::build_closed(self, &p)?),
                    _ => Value::Null,
                }
            }
            "option" => {
                let object = self.object_arg(a)?;
                let option = a["option"].as_str().unwrap().to_owned();
                json!(furnish::handle_option(self, &p, object.as_ref(), &option)?)
            }
            "button" => {
                let interface = a.get("interface").map_or(396, num);
                if interface == 402 {
                    return Ok(json!(rooms::room_button(self, &p, num(&a["button"]))?));
                }
                if interface == storage::INTERFACE {
                    return Ok(json!(storage::button(self, &p, num(&a["button"]))?));
                }
                if interface == study::TABLET_INTERFACE {
                    return Ok(json!(study::button(self, &p, num(&a["button"]))?));
                }
                if interface == workshop::WORKBENCH_INTERFACE {
                    return Ok(json!(workshop::category_button(
                        self,
                        &p,
                        num(&a["button"])
                    )?));
                }
                assert_eq!(
                    interface, 396,
                    "only the build and room interfaces are replayed"
                );
                json!(furnish::build_button(
                    self,
                    &p,
                    num(&a["button"]),
                    a.get("slot").map_or(0, num)
                )?)
            }
            "dialogue" => {
                let button = num(&a["button"]);
                let Some((name, mut dialogue)) = self.dialogue.take() else {
                    return Ok(Value::Null);
                };
                if let Dialogue::Town(stage) = dialogue {
                    // Dropped before `handle`, whose first `end()` is recorded.
                    self.emit("dialogueEnd", vec![json!(name)]);
                    town::choice(self, &name, stage, button)?;
                    return Ok(json!(true));
                }
                // Without the room dialogues the open dialogue is dropped
                // before `handle`; with them it stays open unless `end()`
                // closes it (also when `handle` throws).
                if let Dialogue::Direct | Dialogue::Chamber(_) = dialogue {
                    // Kept open unless `end()` closes it or another opens.
                    self.ended = false;
                    let stage = match dialogue {
                        Dialogue::Chamber(stage) => Some(stage),
                        _ => None,
                    };
                    let handled = match stage {
                        Some(stage) => portal::chamber_handle(self, &name, stage, button).map(Some),
                        None => portal::direct_handle(self, &name, button).map(|()| None),
                    };
                    if !self.ended && self.dialogue.is_none() {
                        let next = match &handled {
                            Ok(next) => *next,
                            Err(_) => stage,
                        };
                        self.dialogue =
                            Some((name, next.map_or(Dialogue::Direct, Dialogue::Chamber)));
                    }
                    handled?;
                    return Ok(json!(true));
                }
                if let Dialogue::Climb(ladder) = &dialogue {
                    // Kept open unless `end()` closes it.
                    self.ended = false;
                    let ladder = ladder.clone();
                    let handled = stairs::climb_handle(self, &name, &ladder, button);
                    if !self.ended && self.dialogue.is_none() {
                        self.dialogue = Some((name, dialogue));
                    }
                    handled?;
                    return Ok(json!(true));
                }
                if let Dialogue::Nfroom(build) = &mut dialogue {
                    self.ended = false;
                    let handled = build.handle(self, &name, button);
                    match handled {
                        Ok(Next::End) => {
                            self.emit("dialogueEnd", vec![json!(name)]);
                        }
                        _ => {
                            if self.dialogue.is_none() {
                                self.dialogue = Some((name, dialogue));
                            }
                        }
                    }
                    handled?;
                    return Ok(json!(true));
                }
                if let Dialogue::Tools(_) | Dialogue::Clockbench(_) | Dialogue::Repair(..) =
                    dialogue
                {
                    // Kept open unless `end()` closes it.
                    self.ended = false;
                    let handled = match &mut dialogue {
                        Dialogue::Tools(state) => {
                            benches::tools_handle_button(self, &name, state, button).map(|_| ())
                        }
                        Dialogue::Clockbench(state) => {
                            benches::clockbench_handle_button(self, &name, state, button)
                                .map(|_| ())
                        }
                        Dialogue::Repair(repair, stage) => {
                            let repair = *repair;
                            benches::repair_handle(self, &name, &repair, *stage, button)
                                .map(|next| *stage = next)
                        }
                        _ => unreachable!(),
                    };
                    if !self.ended && self.dialogue.is_none() {
                        self.dialogue = Some((name, dialogue));
                    }
                    handled?;
                    return Ok(json!(true));
                }
                if let Dialogue::Servant(talk) = &mut dialogue {
                    self.ended = false;
                    let handled = talk.handle(self, &name, button);
                    if !self.ended && self.dialogue.is_none() {
                        self.dialogue = Some((name, dialogue));
                    }
                    handled?;
                    return Ok(json!(true));
                }
                let next = match &mut dialogue {
                    Dialogue::Decoration(object) => {
                        let object = object.clone();
                        furnish::remove_answer(self, &name, &object, button).map(|_| Next::End)
                    }
                    Dialogue::Room(build) => build.handle(self, &name, button),
                    Dialogue::Removal(removal) => removal.handle(self, &name, button),
                    Dialogue::Servant(_)
                    | Dialogue::Direct
                    | Dialogue::Chamber(_)
                    | Dialogue::Climb(_)
                    | Dialogue::Nfroom(_)
                    | Dialogue::Tools(_)
                    | Dialogue::Clockbench(_)
                    | Dialogue::Repair(..)
                    | Dialogue::Town(_) => {
                        unreachable!()
                    }
                };
                let keep = (self.rooms || self.stairs) && self.dialogue.is_none();
                match next {
                    Err(e) => {
                        if keep {
                            self.dialogue = Some((name, dialogue));
                        }
                        return Err(e);
                    }
                    Ok(Next::End) => {
                        self.emit("dialogueEnd", vec![json!(name)]);
                        if let (true, Dialogue::Room(build)) = (self.rooms, &mut dialogue) {
                            build.close(self)?;
                        }
                        json!(true)
                    }
                    Ok(next) => {
                        if keep {
                            self.dialogue = Some((name, dialogue));
                        }
                        json!(next == Next::Open)
                    }
                }
            }
            "servant" => {
                if a["type"].is_null() {
                    house.manager.write().servant = None;
                    return Ok(Value::Null);
                }
                let kind = num(&a["type"]) as usize;
                self.new_servant(&house, kind)?;
                house.manager.write().servant = Some(construction::house::Servant {
                    kind,
                    uses: a.get("uses").map_or(0, num),
                    item: a.get("item").map(|i| (num(&i[0]), num(&i[1]))),
                    greet: a["greet"] == json!(true),
                });
                Value::Null
            }
            "npc" => {
                let name = self.npc_new(num(&a["id"]));
                self.guild
                    .insert(a["label"].as_str().unwrap().to_owned(), name.clone());
                json!(name)
            }
            "talk" => {
                let npc = self.npc_arg(a, &owner)?;
                let id = self.npc_ids[&npc];
                json!(self.open_talk(&p, &npc, id, None)?)
            }
            "useWith" => {
                let npc = self.npc_arg(a, &owner)?;
                let item = a.get("item").map(num);
                json!(servant::use_with(
                    self,
                    Some(&npc),
                    item,
                    |m, id, npc, item| {
                        m.open_talk(&p, npc, id, Some((true, Some((item, 1)))))
                            .map(|_| ())
                    }
                )?)
            }
            "useOn" => {
                // UseWithHandler.run: the first handler whose items allow it.
                let object = self.object_arg(a)?;
                let item = num(&a["item"]);
                if self.benches {
                    // ArmourStand, the only OBJECT_TYPE handler registered
                    // (a new Item: its charge 1000).
                    return Ok(if benches::repairable_items().contains(&item) {
                        json!(benches::armour_stand(self, &p, item, 1000)?)
                    } else {
                        Value::Null
                    });
                }
                if chapel::OFFERED.contains(&item) {
                    json!(chapel::offer(
                        self,
                        &p,
                        item,
                        object.as_ref().ok_or(Error::Null)?
                    )?)
                } else if [chapel::HOLY_ELIXIR, chapel::SPIRIT_SHIELD].contains(&item) {
                    json!(chapel::bless(self, &p)?)
                } else {
                    Value::Null
                }
            }
            "interact" => {
                let object = self.object_arg(a)?.ok_or(Error::Null)?;
                let id = object.read().id;
                let option = a["option"].as_str().unwrap_or_default();
                if chapel::BURNERS.contains(&id) && a["option"] == "light" {
                    json!(chapel::light(self, &p, &object)?)
                } else if self.kitchen
                    && kitchen::registrations()
                        .iter()
                        .any(|(_, i, o)| *i == id && *o == option)
                {
                    json!(if option == "take-kettle" {
                        kitchen::take_kettle(self, &p, &object)?
                    } else {
                        kitchen::search(self, &p, &object)?
                    })
                } else if self.benches && benches::easel_registrations().contains(&(id, option)) {
                    json!(benches::easel(self, &p, id)?)
                } else if self.halls
                    && halls::registrations()
                        .iter()
                        .any(|(_, i, o)| *i == id && *o == option)
                {
                    json!(if id == halls::MOUNTED_GLORY {
                        halls::glory(self, &p, &object, option)?
                    } else {
                        halls::talk_to(self, &p)?
                    })
                } else if self.workshop
                    && workshop::WORKBENCHES.contains(&id)
                    && a["option"] == "work-at"
                {
                    json!(workshop::work_at(self, &p, &object)?)
                } else if self.workshop
                    && workshop::WORKBENCHES.contains(&id)
                    && a["option"] == "upgrade"
                {
                    json!(workshop::upgrade(self, &p, &object)?)
                } else {
                    Value::Null
                }
            }
            "town" => {
                // The option handler on the portal's definition, if
                // PortalOptionPlugin put one there.
                let id = num(&a["id"]);
                let option = a["option"].as_str().unwrap();
                if !self.town || !town::registrations().contains(&(id, option)) {
                    return Ok(Value::Null);
                }
                json!(town::handle(self, &p, id, option)?)
            }
            "item" => {
                // An `on(ITEM)` listener: ConstructionGuideBook's "read".
                if !self.guide
                    || num(&a["id"]) != guide::CONSTRUCTION_GUIDE
                    || a["option"] != "read"
                {
                    return Ok(Value::Null);
                }
                json!(guide::read(self, &p)?)
            }
            "input" => {
                // The kept handler, once, on its own player.
                let Some(holder) = self.input.take() else {
                    return Ok(Value::Null);
                };
                town::friend(self, &holder, a["value"].as_str().unwrap())?;
                json!(true)
            }
            "door" => {
                // The option handler on the scenery's definition:
                // ConstructionDoorPlugin's options on its ids, else none.
                let object = self.object_arg(a)?.ok_or(Error::Null)?;
                let id = object.read().id;
                let option = a["option"].as_str().unwrap();
                if self.study && study::LECTERNS.contains(&id) && option == "study" {
                    return Ok(json!(study::study(self, &p, id)?));
                }
                if self.study && study::TELESCOPES.contains(&id) && option == "observe" {
                    return Ok(json!(study::observe(self, &p, &object)?));
                }
                if self.benches
                    && benches::option_registrations()
                        .iter()
                        .any(|(i, o, _)| *i == id && *o == option)
                {
                    return Ok(json!(if benches::TOOL_STORES.contains(&id) {
                        benches::tools_handle(self, &p, id)?
                    } else {
                        benches::clockbench_handle(self, &p, &object)?
                    }));
                }
                if self.storage && storage::registrations().contains(&(id, option)) {
                    return Ok(json!(storage::handle(self, &p, &object, option)?));
                }
                if self.bedroom && bedroom::registered(id, option) {
                    return Ok(json!(bedroom::handle(self, &p, &object, option)?));
                }
                if self.seats && seats::registrations().contains(&(id, option)) {
                    return Ok(json!(if option == "light" {
                        seats::light(self, &p, &object)?
                    } else {
                        seats::sit(self, &p, &object)?
                    }));
                }
                if self.stairs && stairs::registered(id, option) {
                    return Ok(json!(stairs::handle(self, &p, &object, option)?));
                }
                if self.portal {
                    return Ok(if portal::registered(id, option) {
                        json!(portal::handle(self, &p, &object, option)?)
                    } else {
                        Value::Null
                    });
                }
                let registered = !self.study
                    && construction::door::registrations()
                        .into_iter()
                        .any(|(door, options)| door == id && options.contains(&option));
                if registered {
                    let node = self.players[&p].node.node;
                    json!(
                        construction::door::handle(&mut DoorHost(self), node, &object, option)
                            .map_err(|e| match e {
                                doors::Error::Null => Error::Null,
                                other => Error::Service(format!("{other:?}")),
                            })?
                    )
                } else {
                    Value::Null
                }
            }
            "action" => {
                // PacketProcessor's ContinueOption with no open dialogue:
                // the player's first action, with the child id.
                if self.dialogue.is_some() {
                    return Ok(Value::Null);
                }
                let Some(at) = self.actions.iter().position(|(n, ..)| *n == p) else {
                    return Ok(json!(false));
                };
                match self.actions.remove(at).1 {
                    Action::Remove(pos, z) => {
                        stairs::removal_action(self, &p, pos, z, num(&a["button"]))?
                    }
                    Action::Chest(b) => storage::chest_action(self, &p, b, num(&a["button"]))?,
                    Action::Easel => benches::easel_action(self, &p, num(&a["button"]))?,
                }
                json!(true)
            }
            "storage" => {
                // The POH storage state: each non-empty family's ids.
                let mut out = serde_json::Map::new();
                let mut families: Vec<_> = storage::Family::ALL.iter().collect();
                families.sort_by_key(|f| f.name());
                for f in families {
                    let ids = &self.players[&p].poh.containers[f.index()].stored;
                    if !ids.is_empty() {
                        out.insert(f.name().into(), json!(ids));
                    }
                }
                Value::Object(out)
            }
            "file" => {
                // ContinueOption into the interpreter's handle.
                if self.file.is_none() {
                    return Ok(Value::Null);
                }
                self.file_handle(num(&a["button"]))?;
                json!(true)
            }
            "minute" => {
                self.minute = num(&a["value"]);
                Value::Null
            }
            "stopPulses" => {
                // PulseManager.clear: the named pulse class stopped.
                let mut stopped = 0;
                for pending in std::mem::take(&mut self.queue) {
                    match pending {
                        Pending::Seat(name, pulse, _)
                            if a["class"] == json!(seats::SEAT_PULSE_CLASS) =>
                        {
                            stopped += 1;
                            pulse.stop(self, &name)?;
                        }
                        other => self.queue.push(other),
                    }
                }
                json!(stopped)
            }
            "face" => {
                self.player(&p).direction = num(&a["direction"]);
                Value::Null
            }
            "bank" => {
                self.player(&p)
                    .bank
                    .insert(num(&a["id"]), num(&a["amount"]));
                Value::Null
            }
            "take" => {
                let (id, amount) = (num(&a["id"]), a.get("amount").map_or(1, num));
                self.emit("remove", vec![json!(p), json!(id), json!(amount)]);
                self.player(&p).take(id, amount);
                Value::Null
            }
            "give" => {
                self.player(&p)
                    .add(num(&a["id"]), a.get("amount").map_or(1, num));
                Value::Null
            }
            "level" => {
                self.player(&p).level = num(&a["level"]);
                Value::Null
            }
            "objectAt" => self
                .object_arg(a)?
                .map_or(Value::Null, |o| Self::scenery_value(&o)),
            "decorationOf" => {
                let object = self.object_arg(a)?.ok_or(Error::Null)?;
                let own = self.houses[&p].clone();
                furnish::decoration_of(self, &own, &p, &object)?.map_or(Value::Null, |d| {
                    json!(construction::tables::DECORATIONS[d].name)
                })
            }
            other => panic!("unknown op {other}"),
        })
    }

    // ------------------------------------------------------------ snapshot
    fn house_value(&self, owner: &str, house: &House) -> Value {
        let m = house.manager.read();
        let mut rooms = vec![];
        for z in 0..4 {
            for x in 0..8 {
                for y in 0..8 {
                    let Some(r) = &m.rooms[z][x][y] else { continue };
                    let spots: Vec<_> = r
                        .hotspots
                        .iter()
                        .map(|s| json!([s.current_x, s.current_y, s.decoration_index]))
                        .collect();
                    rooms.push(json!([z, x, y, r.properties().name, r.rotation, spots]));
                }
            }
        }
        let regions = house.regions();
        json!({
            "owner": owner,
            "location": m.location,
            "style": m.style,
            "crest": m.crest,
            "buildingMode": m.building_mode,
            "locked": m.locked,
            "dungeon": m.has_dungeon,
            "rooms": rooms,
            "house": regions.house.map(|r| r.read().id()),
            "dungeonRegion": regions.dungeon.map(|r| r.read().id()),
        })
    }
    /// Support.servantValue.
    fn servant_value(&self, owner: &str, house: &House) -> Value {
        let Some(s) = house.manager.read().servant.clone() else {
            return Value::Null;
        };
        let npc = self.servant_npcs[owner].clone();
        json!({
            "type": construction::tables::SERVANTS[s.kind].name,
            "uses": s.uses,
            "item": s.item.map(|(i, a)| json!([i, a])),
            "greet": s.greet,
            "npc": npc.name,
            "location": coords(npc.location.as_ref()),
            "invisible": npc.invisible,
            "lastFetch": npc.last_fetch.map(|(i, _)| json!({ "item": [i, 1] })),
            "lastFetchType": npc.last_fetch.map(|(_, f)| f.name()),
        })
    }
    fn objects(r: &region::Handle) -> String {
        use std::fmt::Write;
        let mut s = String::new();
        let chunks = r.read().chunks.clone().unwrap();
        for z in 0..4 {
            for x in 0..8 {
                for y in 0..8 {
                    let c = chunks.read()[x][y][z].clone().unwrap();
                    let c = c.read();
                    let [bx, by, bz] = c.base.coordinates();
                    let [cx, cy, cz] = c.current_base.coordinates();
                    writeln!(
                        s,
                        "chunk {x} {y} {z} rot {} base {bx},{by},{bz} current {cx},{cy},{cz}",
                        c.rotation
                    )
                    .unwrap();
                    let st = c.static_objects.read();
                    let dy = c.objects.read();
                    for ox in 0..8 {
                        for oy in 0..8 {
                            for i in 0..st[ox][oy].len() {
                                for (layer, o) in [('s', &st[ox][oy][i]), ('d', &dy[ox][oy][i])] {
                                    if let Some(o) = o {
                                        let o = o.read();
                                        let [lx, ly, lz] = o.location.coordinates();
                                        writeln!(
                                            s,
                                            "{layer} {ox} {oy} {i} {} {} {} {lx},{ly},{lz}{}",
                                            o.id,
                                            o.shape,
                                            o.rotation,
                                            if o.constructed { " c" } else { "" }
                                        )
                                        .unwrap();
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        s
    }
    /// RegionManager.getClippingFlag and getProjectileFlag over the region.
    fn clipping(&self, r: &region::Handle) -> String {
        use std::fmt::Write;
        let [bx, by, _] = dynamic::base_location(r).coordinates();
        let has_flags = r.read().has_flags;
        let mut s = String::new();
        for z in 0..4 {
            for x in bx..bx + 64 {
                for y in by..by + 64 {
                    let key = (z << 22) | ((x >> 3) << 11) | (y >> 3);
                    let index = ((x & 7) * 8 + (y & 7)) as usize;
                    let flag = |p: bool| {
                        if !has_flags {
                            return -1;
                        }
                        self.scene
                            .flags
                            .get(&(key, p))
                            .map_or(0, |f| f.read()[index])
                    };
                    write!(s, "{} {} ", flag(false), flag(true)).unwrap();
                }
                s.push('\n');
            }
        }
        s
    }
    fn snapshot(&mut self) -> serde_json::Map<String, Value> {
        let houses: Vec<_> = self
            .houses
            .iter()
            .map(|(o, h)| {
                let mut v = self.house_value(o, h);
                if self.servants {
                    v["servant"] = self.servant_value(o, h);
                }
                v
            })
            .collect();
        let mut ids: Vec<_> = self.scene.regions.keys().copied().collect();
        ids.sort();
        let mut regions = vec![];
        for id in ids {
            let r = self.scene.regions[&id].clone();
            if !dynamic::is_dynamic(&r) {
                continue;
            }
            let zones: Vec<_> = region_activity::region_zones::<Model>(&r)
                .unwrap()
                .values()
                .iter()
                .map(|z| {
                    let label = self
                        .zones
                        .iter()
                        .find(|(_, zone)| zone.same(z.zone()))
                        .map_or_else(
                            || json!(z.zone().name()),
                            |(o, _)| json!(format!("zone:{o}")),
                        );
                    json!([label, borders_value(Some(z.borders()))])
                })
                .collect();
            let linked = dynamic::linked(&r)
                .unwrap()
                .map(|l| json!(l.iter().map(|r| r.read().id()).collect::<Vec<_>>()));
            let objects = Self::objects(&r);
            let clipping = self.clipping(&r);
            if let Ok(dir) = std::env::var("CONSTRUCTION_HOUSE_NATIVE_DUMP") {
                let dir = std::path::Path::new(&dir);
                std::fs::write(dir.join(format!("{id}-objects.txt")), &objects).unwrap();
                std::fs::write(dir.join(format!("{id}-clipping.txt")), &clipping).unwrap();
            }
            let (build, loaded) = {
                let g = r.read();
                (g.build, g.loaded)
            };
            regions.push(json!({
                "id": id,
                "template": dynamic::region_id(&r),
                "base": coords(Some(&dynamic::base_location(&r))),
                "borders": borders_value(dynamic::borders(&r).unwrap().as_ref()),
                "build": build,
                "active": region_activity::is_active(&r),
                "loaded": loaded,
                "zones": zones,
                "linked": linked,
                "parent": dynamic::parent(&r).unwrap().map(|p| p.read().id()),
                "objects": sha16(&objects),
                "clipping": sha16(&clipping),
            }));
        }
        let reserved: Vec<_> = self
            .scene
            .reserved_areas
            .values()
            .iter()
            .map(|b| borders_value(Some(b)))
            .collect();
        let players: Vec<_> = self
            .players
            .iter()
            .map(|(name, p)| {
                let mut v = json!({
                    "name": name,
                    "location": coords(p.location.as_ref()),
                    "teleport": coords(p.teleport.as_ref()),
                    "attributes": p.attributes,
                    "logout": p.logout.keys().collect::<Vec<_>>(),
                    "lastScene": null,
                });
                if self.servants {
                    v["bank"] = json!(
                        p.bank
                            .iter()
                            .map(|(i, a)| json!([i, a]))
                            .collect::<Vec<_>>()
                    );
                }
                if self.furnish || self.servants || self.chapel || self.study || self.portal {
                    let items: Vec<_> = p
                        .inventory
                        .iter()
                        .enumerate()
                        .filter_map(|(i, s)| s.map(|(id, a)| json!([i, id, a])))
                        .collect();
                    v["inventory"] = json!(items);
                }
                v
            })
            .collect();
        let mut s = serde_json::Map::new();
        s.insert("houses".into(), json!(houses));
        s.insert("regions".into(), json!(regions));
        s.insert("reserved".into(), json!(reserved));
        s.insert("queue".into(), json!(self.queue.len()));
        s.insert("players".into(), json!(players));
        s.insert("events".into(), json!(self.rest.events));
        s.insert("frames".into(), json!(self.frames));
        s
    }
}

// ---------------------------------------------------------------- the world's services

impl region::Context for Model {
    fn archive_id(&mut self, name: &str) -> region::Result<i32> {
        region::Context::archive_id(&mut world!(self), name)
    }
    fn mapscape_bytes(&mut self, group: i32) -> region::Result<Option<Vec<u8>>> {
        region::Context::mapscape_bytes(&mut world!(self), group)
    }
    fn xtea(&mut self, region: i32) -> region::Result<[u32; 4]> {
        region::Context::xtea(&mut world!(self), region)
    }
    fn landscape_bytes(&mut self, group: i32, key: [u32; 4]) -> region::Result<Option<Vec<u8>>> {
        region::Context::landscape_bytes(&mut world!(self), group, key)
    }
    fn parse_mapscape(&mut self, r: &region::Handle, m: &Mapscape, b: &[u8]) -> region::Result<()> {
        region::Context::parse_mapscape(&mut world!(self), r, m, b)
    }
    fn parse_landscape(
        &mut self,
        r: &region::Handle,
        c: Option<Chunks>,
        m: &Mapscape,
        b: &[u8],
        build: bool,
    ) -> region::Result<()> {
        region::Context::parse_landscape(&mut world!(self), r, c, m, b, build)
    }
    fn clip_mapscape(
        &mut self,
        r: &region::Handle,
        c: Option<Chunks>,
        m: &Mapscape,
    ) -> region::Result<()> {
        region::Context::clip_mapscape(&mut world!(self), r, c, m)
    }
    fn object(
        &mut self,
        l: Location,
        id: i32,
        shape: i32,
    ) -> region::Result<Option<doors::Handle>> {
        region::Context::object(&mut world!(self), l, id, shape)
    }
    fn remove(&mut self, h: &doors::Handle) -> region::Result<()> {
        region::Context::remove(&mut world!(self), h)
    }
    fn add(&mut self, h: &doors::Handle) -> region::Result<()> {
        region::Context::add(&mut world!(self), h)
    }
    fn exception(&mut self, e: &region::Error, id: Option<i32>) -> region::Result<()> {
        region::Context::exception(&mut world!(self), e, id)
    }
}
impl region_activity::Host for Model {
    fn submit_pulse(&mut self, _: &rs09_server::pulses::Handle) -> zones::Result<()> {
        outside("a region activity pulse")
    }
    fn npc_active(&mut self, _: &NodeHandle) -> zones::Result<bool> {
        outside("an NPC")
    }
    fn add_renderable_npc(&mut self, _: &NodeHandle) -> zones::Result<()> {
        outside("an NPC")
    }
    fn npc_region_inactivity(&mut self, _: &NodeHandle) -> zones::Result<()> {
        outside("an NPC")
    }
    fn log_error(&mut self, message: &str) -> zones::Result<()> {
        self.emit("log", vec![json!("ERR"), json!(message)]);
        Ok(())
    }
    fn chunk_region(&mut self, region_id: i32) -> zones::Result<region::Handle> {
        Ok(self.scene.region(region_id))
    }
}
impl dynamic::Host for Model {
    type Zones = Model;
    fn reserved_areas(&mut self) -> zones::Result<dynamic::Reserved> {
        Ok(self.scene.reserved_areas.clone())
    }
    fn multiway_zone(&mut self) -> zones::Result<Zone<Model>> {
        if self.multiway.is_none() {
            self.multiway = Some(Zone::new(Some("Multicombat"), true, &[], Label));
        }
        Ok(self.multiway.clone().unwrap())
    }
    fn remove_region(&mut self, id: i32) -> zones::Result<Option<region::Handle>> {
        Ok(self.scene.regions.remove(&id))
    }
    fn is_familiar(&mut self, _: &NodeHandle) -> zones::Result<bool> {
        Ok(false)
    }
    fn recall_familiar(&mut self, _: &NodeHandle) -> zones::Result<()> {
        outside("a familiar")
    }
    fn clear_npc(&mut self, _: &NodeHandle) -> zones::Result<()> {
        outside("an NPC")
    }
    fn destroy_ground_item(&mut self, _: Option<&ground_item::Handle>) -> zones::Result<()> {
        outside("a ground item")
    }
}
/// The stand-in zone objects (HouseZone's own members are `visit`'s): the
/// replay calls the zone's enter/leave/move/death itself.
struct Label;
impl zones::Behavior<Model> for Label {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
fn unused<T>() -> zones::Result<T> {
    outside("this zone service")
}
impl zones::Host for Model {
    type Target = ();
    type Opaque = ();
    fn kind(&mut self, _: &NodeHandle) -> zones::Result<EntityKind> {
        Ok(EntityKind::Player)
    }
    fn monitor(&mut self, _: &NodeHandle) -> zones::Result<Monitor<Self>> {
        unused()
    }
    fn region(&mut self, region_id: i32) -> zones::Result<region::Handle> {
        Ok(self.scene.region(region_id))
    }
    fn target_entity(&mut self, _: &()) -> zones::Result<Option<NodeHandle>> {
        unused()
    }
    fn location(&mut self, entity: &NodeHandle) -> zones::Result<Option<Location>> {
        let name = self.by_node[&entity.node].clone();
        Ok(self.players[&name].location.clone())
    }
    fn is_artificial(&mut self, _: &NodeHandle) -> zones::Result<bool> {
        unused()
    }
    fn entity_update_location(
        &mut self,
        _: &NodeHandle,
        _: Option<&Location>,
    ) -> zones::Result<()> {
        unused()
    }
    fn set_invisible(&mut self, _: &NodeHandle, _: bool) -> zones::Result<()> {
        unused()
    }
    fn entity_continue_attack(
        &mut self,
        _: &NodeHandle,
        _: &NodeHandle,
        _: Option<&()>,
        _: bool,
    ) -> zones::Result<bool> {
        unused()
    }
    fn skull_wilderness(&mut self, _: &NodeHandle) -> zones::Result<bool> {
        unused()
    }
    fn skull_level(&mut self, _: &NodeHandle) -> zones::Result<i32> {
        unused()
    }
    fn packet_message(&mut self, _: &NodeHandle, _: &str) -> zones::Result<()> {
        unused()
    }
    fn player_message(&mut self, _: &NodeHandle, _: &str) -> zones::Result<()> {
        unused()
    }
    fn has_timer(&mut self, _: &NodeHandle, _: &str) -> zones::Result<bool> {
        unused()
    }
    fn teleport_locked(&mut self, _: &NodeHandle) -> zones::Result<bool> {
        unused()
    }
    fn target_item_id(&mut self, _: Option<&()>) -> zones::Result<i32> {
        unused()
    }
    fn now_millis(&mut self) -> zones::Result<i64> {
        unused()
    }
    fn multi_zone(&mut self, _: &NodeHandle) -> zones::Result<bool> {
        unused()
    }
    fn entity_ignore_multi(&mut self, _: &NodeHandle, _: &NodeHandle) -> zones::Result<bool> {
        unused()
    }
    fn familiar_owner(&mut self, _: &NodeHandle) -> zones::Result<Option<NodeHandle>> {
        unused()
    }
    fn combat_attacker(&mut self, _: &NodeHandle) -> zones::Result<Option<NodeHandle>> {
        unused()
    }
    fn combat_time(&mut self, _: &NodeHandle) -> zones::Result<Option<i64>> {
        unused()
    }
    fn active(&mut self, _: &NodeHandle) -> zones::Result<bool> {
        Ok(true)
    }
    fn id(&mut self, _: &NodeHandle) -> zones::Result<i32> {
        unused()
    }
    fn music_playing(&mut self, _: &NodeHandle) -> zones::Result<bool> {
        unused()
    }
    fn music_play_default(&mut self, _: &NodeHandle) -> zones::Result<()> {
        unused()
    }
    fn music_unlock(&mut self, _: &NodeHandle, _: i32, _: Option<bool>) -> zones::Result<()> {
        unused()
    }
    fn random_next_int(&mut self, _: i32) -> zones::Result<i32> {
        unused()
    }
    fn fresh_random_next_int(&mut self, _: i32) -> zones::Result<i32> {
        unused()
    }
    fn teleport_permitted(&mut self, _: &Location) -> zones::Result<bool> {
        unused()
    }
}

impl construction::Host for Model {
    fn region_load(&mut self, id: i32) -> Result<()> {
        let r = self.scene.region(id);
        region::load(&mut world!(self), &r, Some(true)).map_err(dynamic_error)
    }
    fn log(&mut self, _: &str, level: &str, message: &str) {
        self.emit("log", vec![json!(level), json!(message)]);
    }
    fn static_level(&mut self, _: i32) -> Result<i32> {
        Err(Error::Service("no level is read in this corpus".into()))
    }
}
impl Builder for Model {
    type A = MemoryAssets;
    type S = Bindings;
    type B = Rest;
    fn with_world<T>(
        &mut self,
        f: impl FnOnce(&mut World<'_, MemoryAssets, Bindings>, &mut Rest) -> Result<T>,
    ) -> Result<T> {
        let mut w = self.scene.context(&mut self.services);
        f(&mut w, &mut self.rest)
    }
    fn flag_active(&mut self, region: &region::Handle) -> Result<()> {
        dynamic::flag_active(self, region).map_err(ze)
    }
    fn link(&mut self, house: &region::Handle, dungeon: &region::Handle) -> Result<()> {
        dynamic::link(self, house, std::slice::from_ref(dungeon)).map_err(ze)
    }
    fn configure_zone(&mut self, _: &Regions) -> Result<()> {
        Err(Error::Service(
            "visit::construct configures the zone".into(),
        ))
    }
}
impl Visit for Model {
    type P = String;
    fn own_house(&mut self, player: &String) -> Result<House> {
        Ok(self.houses[player].clone())
    }
    fn entry_house(&mut self, player: &String) -> Result<Option<House>> {
        Ok(self.players[player]
            .attributes
            .get("poh_entry")
            .and_then(|v| v["object"].as_str())
            .and_then(|o| o.strip_prefix("house:"))
            .map(|o| self.houses[o].clone()))
    }
    fn set_entry_house(&mut self, player: &String, house: &House) -> Result<()> {
        let v = json!({ "object": format!("house:{}", self.owner_of(house)) });
        self.emit(
            "setAttribute",
            vec![json!(player), json!("poh_entry"), java_string(&v)],
        );
        self.player(player).attributes.insert("poh_entry".into(), v);
        Ok(())
    }
    fn set_original_location(&mut self, player: &String, location: Option<Location>) -> Result<()> {
        let v = location.map_or(Value::Null, |l| json!({ "location": l.coordinates() }));
        self.emit(
            "setAttribute",
            vec![
                json!(player),
                json!(visit::ORIGINAL_LOCATION),
                java_string(&v),
            ],
        );
        self.player(player)
            .attributes
            .insert(visit::ORIGINAL_LOCATION.into(), v);
        Ok(())
    }
    fn remove_original_location(&mut self, player: &String) -> Result<()> {
        // ContentAPI removeAttribute strips "/save:" before removing.
        self.emit(
            "removeAttribute",
            vec![json!(player), json!("original-loc")],
        );
        self.player(player).attributes.remove("original-loc");
        Ok(())
    }
    fn attribute(&mut self, player: &String, key: &str) -> Result<bool> {
        Ok(self.players[player].attributes.get(key) == Some(&json!(true)))
    }
    fn location(&mut self, player: &String) -> Result<Option<Location>> {
        Ok(self.players[player].location.clone())
    }
    fn teleport_location(&mut self, player: &String) -> Result<Option<Location>> {
        Ok(self.players[player].teleport.clone())
    }
    fn set_teleport(&mut self, player: &String, location: Option<Location>) -> Result<()> {
        self.emit(
            "teleportLocation",
            vec![json!(player), coords(location.as_ref())],
        );
        self.player(player).teleport = location;
        Ok(())
    }
    fn lock(&mut self, player: &String, ticks: i32) -> Result<()> {
        self.emit("lock", vec![json!(player), json!(ticks)]);
        Ok(())
    }
    fn debug(&mut self, player: &String, text: &str) -> Result<()> {
        self.emit("debug", vec![json!(player), json!(text)]);
        Ok(())
    }
    fn message(&mut self, player: &String, text: &str) -> Result<()> {
        self.emit("message", vec![json!(player), json!(text)]);
        Ok(())
    }
    fn animate_reset(&mut self, player: &String) -> Result<()> {
        self.emit("animate", vec![json!(player), json!(-1)]);
        Ok(())
    }
    fn open_load_interface(&mut self, player: &String) -> Result<()> {
        self.emit(
            "openComponent",
            vec![json!(player), json!(visit::LOAD_INTERFACE)],
        );
        self.emit(
            "playAudio",
            vec![
                json!(player),
                json!(visit::TELEPORT_SOUND),
                json!(0),
                json!(1),
                Value::Null,
            ],
        );
        self.emit(
            "submit",
            vec![
                json!("content.global.skill.construction.HouseManager$1"),
                json!(1),
            ],
        );
        self.queue.push(Pending::Close(player.clone()));
        Ok(())
    }
    fn spawn_servant(&mut self, player: &String, house: &House) -> Result<()> {
        self.emit(
            "submit",
            vec![
                json!("content.global.skill.construction.HouseManager$2"),
                json!(1),
            ],
        );
        self.queue
            .push(Pending::Spawn(player.clone(), house.clone()));
        Ok(())
    }
    fn set_varp(&mut self, player: &String, varp: i32, value: i32) -> Result<()> {
        self.emit(
            "setVarp",
            vec![json!(player), json!(varp), json!(value), json!(false)],
        );
        Ok(())
    }
    fn unlock_music(&mut self, player: &String, id: i32) -> Result<()> {
        self.emit("musicUnlock", vec![json!(player), json!(id), json!(true)]);
        Ok(())
    }
    fn unseat(&mut self, player: &String, forced: bool) -> Result<()> {
        workshop::unseat(self, player, forced)
    }
    fn players_on(&mut self, region: &region::Handle, z: usize) -> Result<Vec<String>> {
        dynamic::assemble_player_list(region, z)
            .map_err(ze)?
            .into_iter()
            .map(|n| n.map(|n| self.by_node[&n.node].clone()).ok_or(Error::Null))
            .collect()
    }
    fn region_at(&mut self, location: &Location) -> Result<region::Handle> {
        Ok(self.scene.region(region_of(location)))
    }
    fn is_active(&mut self, region: &region::Handle) -> Result<bool> {
        Ok(region_activity::is_active(region))
    }
    fn register_region(&mut self, house: &House, id: i32) -> Result<()> {
        self.zone_of(house).register_region(self, id).map_err(ze)
    }
    fn unregister_region(&mut self, house: &House, id: i32) -> Result<()> {
        self.zone_of(house).unregister_region(self, id).map_err(ze)
    }
    fn register_logout(&mut self, player: &String, exit: Option<Location>) -> Result<()> {
        self.emit(
            "logoutListener",
            vec![json!(player), json!(visit::LOGOUT_KEY)],
        );
        self.player(player)
            .logout
            .insert(visit::LOGOUT_KEY.into(), exit);
        Ok(())
    }
    fn clear_logout(&mut self, player: &String) -> Result<()> {
        self.emit(
            "removeLogoutListener",
            vec![json!(player), json!(visit::LOGOUT_KEY)],
        );
        self.player(player).logout.remove(visit::LOGOUT_KEY);
        Ok(())
    }
    fn remove_timer(&mut self, player: &String, identifier: &str) -> Result<()> {
        self.emit("removeTimer", vec![json!(player), json!(identifier)]);
        if identifier == visit::STAY_SEATED && self.timers.remove(player) {
            workshop::removed(self, player)?;
        }
        Ok(())
    }
    fn remove_all(&mut self, player: &String, item: i32, beast_of_burden: bool) -> Result<()> {
        let container = if beast_of_burden { "BoB" } else { "INVENTORY" };
        self.emit(
            "removeAll",
            vec![json!(player), json!(item), json!(container)],
        );
        Ok(())
    }
    fn stop_moving(&mut self, player: &String) -> Result<()> {
        self.emit("pulsesClear", vec![json!(player)]);
        self.emit("walkingReset", vec![json!(player)]);
        self.emit("write", vec![]);
        let mut wire = vec![];
        dynamic_scene::clear_minimap_flag()
            .write(Wire::ServerToClient, None, &mut wire)
            .map_err(|e| Error::Service(format!("{e:?}")))?;
        self.frames.push(hex(&wire));
        Ok(())
    }
    fn submit_teardown(&mut self, house: &House, region: i32, dungeon: i32) -> Result<()> {
        self.emit(
            "submit",
            vec![
                json!("content.global.skill.construction.HouseZone$1"),
                json!(1),
            ],
        );
        self.queue
            .push(Pending::Teardown(house.clone(), region, dungeon));
        Ok(())
    }
    fn remove_region(&mut self, id: i32) -> Result<()> {
        dynamic::remove_region(self, id).map_err(ze)
    }
    fn region_by_id(&mut self, id: i32) -> Result<region::Handle> {
        Ok(self.scene.region(id))
    }
    fn flag_inactive(&mut self, region: &region::Handle) -> Result<()> {
        dynamic::flag_inactive(self, region, false)
            .map(|_| ())
            .map_err(ze)
    }
}

impl Furnish for Model {
    fn send_string(
        &mut self,
        player: &String,
        interface: i32,
        child: i32,
        text: &str,
    ) -> Result<()> {
        self.emit(
            "string",
            vec![json!(player), json!(interface), json!(child), json!(text)],
        );
        Ok(())
    }
    fn send_items(
        &mut self,
        player: &String,
        interface: i32,
        child: i32,
        key: i32,
        items: &[Option<i32>],
    ) -> Result<()> {
        self.emit(
            "container",
            vec![
                json!(player),
                json!(interface),
                json!(child),
                json!(key),
                json!(items),
            ],
        );
        Ok(())
    }
    fn open_component(&mut self, player: &String, id: i32) -> Result<()> {
        self.emit("openComponent", vec![json!(player), json!(id)]);
        if self.study && id == study::TABLET_INTERFACE {
            // InterfaceManager.open: TeleTabInterface's onOpen(400).
            let opened = study::opened(self, player)?;
            self.emit("onOpen", vec![json!(player), json!(id), json!(opened)]);
        }
        Ok(())
    }
    fn close_interface(&mut self, player: &String) -> Result<()> {
        self.emit("closeInterface", vec![json!(player)]);
        Ok(())
    }
    fn level(&mut self, player: &String, _: i32) -> Result<i32> {
        Ok(self.players[player].level)
    }
    fn player_static_level(&mut self, _: &String, skill: i32) -> Result<i32> {
        // The Skills adapter: recorded, answered as the case says (1).
        self.emit("staticLevel", vec![json!(skill)]);
        Ok(self.static_level)
    }
    fn contains(&mut self, player: &String, id: i32, amount: i32) -> Result<bool> {
        Ok(self.players[player].contains(id, amount))
    }
    fn remove(&mut self, player: &String, id: i32, amount: i32) -> Result<bool> {
        self.emit("remove", vec![json!(player), json!(id), json!(amount)]);
        Ok(self.player(player).take(id, amount))
    }
    fn remove_all_of(&mut self, player: &String, items: &[(i32, i32)]) -> Result<bool> {
        let mut all = true;
        for &(id, amount) in items {
            if !self.remove(player, id, amount)? {
                all = false;
            }
        }
        Ok(all)
    }
    fn slot_of(&mut self, player: &String, id: i32) -> Result<Option<i32>> {
        Ok(self.players[player]
            .inventory
            .iter()
            .position(|s| s.is_some_and(|(i, _)| i == id))
            .map(|s| s as i32))
    }
    fn replace_slot(&mut self, player: &String, id: i32, slot: i32) -> Result<()> {
        self.emit("replace", vec![json!(player), json!(id), json!(slot)]);
        self.player(player).inventory[slot as usize] = Some((id, 1));
        Ok(())
    }
    fn add_or_drop(&mut self, player: &String, id: i32, amount: i32) -> Result<()> {
        self.emit(
            "addItemOrDrop",
            vec![json!(player), json!(id), json!(amount)],
        );
        self.player(player).add(id, amount);
        Ok(())
    }
    fn is_admin(&mut self, player: &String) -> Result<bool> {
        Ok(self.players[player].admin)
    }
    fn is_staff(&mut self, player: &String) -> Result<bool> {
        Ok(self.players[player].staff)
    }
    fn animate(&mut self, player: &String, id: i32) -> Result<()> {
        self.emit("animate", vec![json!(player), json!(id)]);
        Ok(())
    }
    fn unlock(&mut self, player: &String) -> Result<()> {
        self.emit("unlock", vec![json!(player)]);
        Ok(())
    }
    fn add_experience(&mut self, _: &String, skill: i32, xp: f64) -> Result<()> {
        // String.valueOf(double) of a whole number.
        self.emit(
            "experience",
            vec![json!(skill), json!(format!("{xp:.1}")), json!(true)],
        );
        Ok(())
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        let v = self.random.get(self.randoms).copied().unwrap_or(1);
        self.randoms += 1;
        self.emit("random", vec![json!(max), json!(v)]);
        Ok(v)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.emit("itemName", vec![json!(id)]);
        Ok(format!("item {id}"))
    }
    fn requirement_name(&mut self, id: i32) -> Result<String> {
        Ok(format!("item {id}"))
    }
    fn dialogue_lines(&mut self, player: &String, lines: &[&str]) -> Result<()> {
        self.emit("dialogueLines", vec![json!(player), json!(lines)]);
        Ok(())
    }
    fn set_hotspot(&mut self, player: &String, spot: Spot) -> Result<()> {
        let v = json!({ "hotspot": [player, spot.z, spot.x, spot.y, spot.index] });
        self.set_attribute(player, furnish::ATTRIBUTE_HOTSPOT, v);
        Ok(())
    }
    fn set_hotspot_object(
        &mut self,
        player: &String,
        object: Option<&doors::Handle>,
    ) -> Result<()> {
        let v = object.map_or(Value::Null, Self::scenery_value);
        self.set_attribute(player, furnish::ATTRIBUTE_HOTSPOT_OBJ, v);
        self.player(player).hotspot_object = object.cloned();
        Ok(())
    }
    fn hotspot(&mut self, player: &String) -> Result<Option<Spot>> {
        Ok(self.players[player]
            .attributes
            .get(furnish::ATTRIBUTE_HOTSPOT)
            .and_then(|v| v.get("hotspot"))
            .map(|h| Spot {
                z: num(&h[1]) as usize,
                x: num(&h[2]) as usize,
                y: num(&h[3]) as usize,
                index: num(&h[4]) as usize,
            }))
    }
    fn hotspot_object(&mut self, player: &String) -> Result<Option<doors::Handle>> {
        Ok(self.players[player].hotspot_object.clone())
    }
    fn flatpack_mode(&mut self, player: &String) -> Result<bool> {
        self.attribute(player, furnish::ATTRIBUTE_FLATPACK_MODE)
    }
    fn run_build(&mut self, player: &String, pulse: BuildPulse) -> Result<()> {
        self.emit(
            "runPulse",
            vec![
                json!(player),
                json!("content.global.skill.construction.BuildingUtils$1"),
                json!(3),
            ],
        );
        self.queue.push(Pending::Build(player.clone(), pulse, 0));
        Ok(())
    }
    fn open_remove_decoration(&mut self, player: &String, object: &doors::Handle) -> Result<()> {
        self.emit(
            "openDialogue",
            vec![
                json!(player),
                json!("con:removedec"),
                json!([Self::scenery_value(object)]),
            ],
        );
        self.emit(
            "options",
            vec![
                json!(player),
                json!("Really remove it?"),
                json!(["Yes", "No"]),
            ],
        );
        self.dialogue = Some((player.clone(), Dialogue::Decoration(object.clone())));
        Ok(())
    }
    fn open_remove_room(&mut self, player: &String, pos: [i32; 2]) -> Result<()> {
        self.emit(
            "openDialogue",
            vec![
                json!(player),
                json!("con:remove"),
                json!(["room", { "ints": pos }]),
            ],
        );
        if !self.rooms {
            // RemovalDialogue is not registered in this case.
            self.emit("unknownDialogue", vec![json!("con:remove")]);
            return Ok(());
        }
        self.dialogue = None;
        if let Some(removal) = Removal::open(self, player, pos, None)? {
            self.dialogue = Some((player.clone(), Dialogue::Removal(removal)));
        }
        Ok(())
    }
}

impl Rooms for Model {
    fn plain_message(&mut self, player: &String, text: &str) -> Result<()> {
        self.emit(
            "plainMessage",
            vec![json!(player), json!(false), json!([text])],
        );
        Ok(())
    }
    fn send_options(&mut self, player: &String, title: &str, options: &[&str]) -> Result<()> {
        self.emit("options", vec![json!(player), json!(title), json!(options)]);
        Ok(())
    }
    fn open_room_dialogue(&mut self, player: &String, properties: usize) -> Result<()> {
        let name = construction::tables::ROOMS[properties].name;
        self.emit(
            "openDialogue",
            vec![json!(player), json!("con:room"), json!([{ "room": name }])],
        );
        // `dialogue = newInstance(p)`, then `open(args)` (always true).
        self.dialogue = Some((
            player.clone(),
            Dialogue::Room(Box::new(RoomBuild::stopped(0))),
        ));
        let build = RoomBuild::open(self, player, properties)?;
        self.dialogue = Some((player.clone(), Dialogue::Room(Box::new(build))));
        Ok(())
    }
}

impl Model {
    /// `new NPC(id)`: Support.npcName.
    fn npc_new(&mut self, id: i32) -> String {
        self.copies += 1;
        let name = format!("npc{}", self.copies);
        self.emit("npcNew", vec![json!(name), json!(id)]);
        self.npc_ids.insert(name.clone(), id);
        name
    }
    /// Support.npcArg: "servant" (the house's servant) or a guild label.
    fn npc_arg(&self, a: &Value, owner: &str) -> Result<String> {
        match a.get("npc").and_then(Value::as_str).unwrap_or("servant") {
            "servant" => {
                if self.houses[owner].manager.read().servant.is_none() {
                    return Err(Error::Null);
                }
                Ok(self.servant_npcs[owner].name.clone())
            }
            label => Ok(self.guild[label].clone()),
        }
    }
    fn servant_npc(&mut self, house: &House) -> &mut ServantNpc {
        let owner = self.owner_of(house);
        self.servant_npcs.get_mut(&owner).unwrap()
    }
    /// DialogueInterpreter.open(id, npc[, true, item]): the NPC's walking
    /// queue reset and pulses cleared, then HouseServantDialogue's open.
    fn open_talk(
        &mut self,
        player: &String,
        npc: &String,
        id: i32,
        used: Option<(bool, Option<(i32, i32)>)>,
    ) -> Result<bool> {
        self.emit("walkingReset", vec![json!(npc)]);
        self.emit("pulsesClear", vec![json!(npc)]);
        if let Some(s) = self.servant_npcs.values_mut().find(|s| &s.name == npc) {
            s.moving = false;
        }
        let mut args = vec![json!({ "npc": npc })];
        if let Some((sawmill, logs)) = used {
            args.push(json!(sawmill));
            args.push(logs.map_or(Value::Null, |(i, a)| json!({ "item": [i, a] })));
        }
        self.emit(
            "openDialogueId",
            vec![json!(player), json!(id), json!(args)],
        );
        if !self.servants || !servant::SERVANT_IDS.contains(&id) {
            return Ok(false);
        }
        self.dialogue = None;
        let talk = Talk::open(self, player, npc.clone(), used)?;
        self.dialogue = Some((player.clone(), Dialogue::Servant(talk)));
        Ok(true)
    }
}

impl Servants for Model {
    type Npc = String;
    fn npc_id(&mut self, npc: &String) -> Result<i32> {
        Ok(self.npc_ids[npc])
    }
    fn ultimate_restricted(&mut self, player: &String) -> Result<bool> {
        let mode = self.players[player].ironman.clone();
        if mode == "ULTIMATE" {
            self.emit(
                "message",
                vec![json!(player), json!("You can't do that as an Ironman.")],
            );
            return Ok(true);
        }
        Ok(false)
    }
    fn npc_says(
        &mut self,
        player: &String,
        house: &House,
        speaker: Speaker<String>,
        expression: Option<Expression>,
        lines: &[&str],
    ) -> Result<()> {
        let name = match speaker {
            Speaker::Npc(npc) => npc,
            Speaker::Servant => self.servant_npc(house).name.clone(),
        };
        let id = self.npc_ids[&name];
        self.emit(
            "dialogues",
            vec![
                json!(player),
                json!(name),
                json!(id),
                json!(expression.map(Expression::name)),
                json!(lines),
            ],
        );
        Ok(())
    }
    fn npc_id_says(
        &mut self,
        player: &String,
        id: i32,
        expression: Option<Expression>,
        lines: &[&str],
    ) -> Result<()> {
        self.emit(
            "npcDialogue",
            vec![
                json!(player),
                json!(id),
                json!(expression.map(Expression::name)),
                json!(lines),
            ],
        );
        Ok(())
    }
    fn player_says(&mut self, player: &String, lines: &[&str]) -> Result<()> {
        self.emit(
            "dialogues",
            vec![
                json!(player),
                json!(player),
                json!(-1),
                Value::Null,
                json!(lines),
            ],
        );
        Ok(())
    }
    fn plain_dialogue(&mut self, player: &String, lines: &[&str]) -> Result<()> {
        self.emit("dialogue", vec![json!(player), json!(lines)]);
        Ok(())
    }
    fn end_dialogue(&mut self, player: &String) -> Result<()> {
        self.emit("dialogueEnd", vec![json!(player)]);
        self.ended = true;
        self.dialogue = None;
        Ok(())
    }
    fn is_male(&mut self, player: &String) -> Result<bool> {
        Ok(self.players[player].male)
    }
    fn free_slots(&mut self, player: &String) -> Result<i32> {
        Ok(self.players[player]
            .inventory
            .iter()
            .filter(|s| s.is_none())
            .count() as i32)
    }
    fn amount(&mut self, player: &String, id: i32) -> Result<i32> {
        Ok(self.players[player]
            .inventory
            .iter()
            .flatten()
            .filter(|(i, _)| *i == id)
            .map(|(_, a)| a)
            .sum())
    }
    fn add(&mut self, player: &String, id: i32, amount: i32) -> Result<bool> {
        Ok(self.player(player).add(id, amount))
    }
    fn bank_amount(&mut self, player: &String, id: i32) -> Result<i32> {
        Ok(self.players[player].bank.get(&id).copied().unwrap_or(0))
    }
    fn bank_remove(&mut self, player: &String, id: i32, amount: i32) -> Result<bool> {
        self.emit("bankRemove", vec![json!(player), json!(id), json!(amount)]);
        let bank = &mut self.player(player).bank;
        let held = bank.get(&id).copied().unwrap_or(0);
        if held < amount {
            return Ok(false);
        }
        if held == amount {
            bank.remove(&id);
        } else {
            bank.insert(id, held - amount);
        }
        Ok(true)
    }
    fn servant_item_name(&mut self, id: i32) -> Result<String> {
        Ok(format!("item {id}"))
    }
    fn new_servant(&mut self, house: &House, kind: usize) -> Result<()> {
        let name = self.npc_new(construction::tables::SERVANTS[kind].npc_id);
        let owner = self.owner_of(house);
        self.servant_npcs.insert(
            owner,
            ServantNpc {
                name,
                ..ServantNpc::default()
            },
        );
        Ok(())
    }
    fn last_fetch(&mut self, house: &House) -> Result<Option<(i32, Fetch)>> {
        Ok(self.servant_npc(house).last_fetch)
    }
    fn set_last_fetch(&mut self, house: &House, item: i32, fetch: Fetch) -> Result<()> {
        let name = self.servant_npc(house).name.clone();
        self.emit(
            "setAttribute",
            vec![
                json!(name),
                json!("con:lastfetch"),
                json!(format!("{{item=[{item}, 1]}}")),
            ],
        );
        self.emit(
            "setAttribute",
            vec![json!(name), json!("con:lastfetchtype"), json!(fetch.name())],
        );
        self.servant_npc(house).last_fetch = Some((item, fetch));
        Ok(())
    }
    fn servant_follow(&mut self, house: &House, _: &String) -> Result<()> {
        let npc = self.servant_npc(house);
        npc.moving = true;
        let name = npc.name.clone();
        self.emit(
            "runPulse",
            vec![
                json!(name),
                json!("content.global.skill.construction.npc.HouseServantDialogue$3"),
                json!("STANDARD"),
            ],
        );
        Ok(())
    }
    fn servant_moving(&mut self, house: &House) -> Result<bool> {
        Ok(self.servant_npc(house).moving)
    }
    fn servant_stop(&mut self, house: &House) -> Result<()> {
        let npc = self.servant_npc(house);
        npc.moving = false;
        let name = npc.name.clone();
        self.emit("pulsesClear", vec![json!(name), json!("STANDARD")]);
        Ok(())
    }
    fn servant_invisible(&mut self, house: &House, invisible: bool) -> Result<()> {
        let npc = self.servant_npc(house);
        npc.invisible = invisible;
        let name = npc.name.clone();
        self.emit("setInvisible", vec![json!(name), json!(invisible)]);
        Ok(())
    }
    fn servant_lock_movement(&mut self, house: &House, ticks: i32) -> Result<()> {
        let name = self.servant_npc(house).name.clone();
        self.emit("lockMovement", vec![json!(name), json!(ticks)]);
        Ok(())
    }
    fn servant_unlock_movement(&mut self, house: &House) -> Result<()> {
        let name = self.servant_npc(house).name.clone();
        self.emit("unlockMovement", vec![json!(name)]);
        Ok(())
    }
    fn servant_dismiss(&mut self, house: &House) -> Result<()> {
        let npc = self.servant_npc(house);
        npc.location = Some(Location::new(0, 0, 0));
        let name = npc.name.clone();
        self.emit("npcClear", vec![json!(name)]);
        self.emit("setLocation", vec![json!(name), json!([0, 0, 0])]);
        Ok(())
    }
    fn servant_spawn(
        &mut self,
        house: &House,
        location: Option<Location>,
        radius: i32,
    ) -> Result<()> {
        let npc = self.servant_npc(house);
        npc.location = location.clone();
        let name = npc.name.clone();
        self.emit("setLocation", vec![json!(name), coords(location.as_ref())]);
        self.emit("npcWalkRadius", vec![json!(name), json!(radius)]);
        self.emit("npcWalks", vec![json!(name), json!(true)]);
        self.emit("npcInit", vec![json!(name)]);
        Ok(())
    }
    fn submit_return(
        &mut self,
        player: &String,
        house: &House,
        delay: i32,
        pulse: Return,
    ) -> Result<()> {
        let class = match pulse {
            Return::Sawmill(_) => "content.global.skill.construction.npc.HouseServantDialogue$1",
            Return::Bank(_) => "content.global.skill.construction.npc.HouseServantDialogue$2",
        };
        self.emit("submit", vec![json!(class), json!(delay)]);
        self.queue
            .push(Pending::Return(player.clone(), house.clone(), pulse, delay));
        Ok(())
    }
    fn open_servant(&mut self, player: &String, house: &House) -> Result<()> {
        let npc = self.servant_npc(house).name.clone();
        let id = self.npc_ids[&npc];
        self.open_talk(player, &npc, id, None).map(|_| ())
    }
}

fn error_name(e: &Error) -> String {
    match e {
        Error::Null => "Null".into(),
        Error::Index => "Index".into(),
        Error::IllegalArgument => "IllegalArgument".into(),
        other => panic!("unexpected native error {other:?}"),
    }
}

static CACHE: OnceLock<super::regions::Cache> = OnceLock::new();

pub fn evaluate(input: &Value, cache_text: &str) -> Value {
    let cache = CACHE.get_or_init(|| cache(cache_text));
    struct Log;
    impl defs::LogContext for Log {
        fn log(&mut self, _: &mut defs::Registry, s: String) -> defs::Result<()> {
            panic!("unexpected definition diagnostic: {s}")
        }
    }
    let mut definitions = defs::Registry::default();
    for (id, data) in &cache.definitions {
        let h = definitions
            .decode(&mut Log, *id, &mut Reader::new(data))
            .unwrap();
        definitions.definitions.insert(*id, h);
    }
    let mut model = Model {
        scene: Scene::new(MemoryAssets(cache), definitions, doors::Registry::default()),
        services: Bindings,
        rest: Rest { events: vec![] },
        state: State::default(),
        players: BTreeMap::new(),
        by_node: HashMap::new(),
        houses: BTreeMap::new(),
        zones: BTreeMap::new(),
        queue: vec![],
        multiway: None,
        frames: vec![],
        diagnostics: 0,
        furnish: input["furnish"] == json!(true),
        random: input["random"]
            .as_array()
            .map_or(vec![], |r| r.iter().map(num).collect()),
        randoms: 0,
        dialogue: None,
        rooms: input["rooms"] == json!(true),
        static_level: input["answers"]["staticLevel"]
            .as_i64()
            .map_or(1, |v| v as i32),
        servants: input["servants"] == json!(true),
        copies: 0,
        npc_ids: HashMap::new(),
        guild: BTreeMap::new(),
        servant_npcs: BTreeMap::new(),
        ended: false,
        chapel: input["chapel"] == json!(true),
        study: input["study"] == json!(true),
        portal: input["portal"] == json!(true),
        random_between: input["answers"]["randomBetween"].as_i64().map(|v| v as i32),
        star_ticks: input["answers"]["starTicks"]
            .as_i64()
            .map_or(0, |v| v as i32),
        desert_treasure: input["answers"]["desertTreasure"] == json!(true),
        workshop: input["workshop"] == json!(true),
        stairs: input["stairs"] == json!(true),
        seats: input["seats"] == json!(true),
        bedroom: input["bedroom"] == json!(true),
        minute: 0,
        kitchen: input["kitchen"] == json!(true),
        storage: input["storage"] == json!(true),
        halls: input["halls"] == json!(true),
        benches: input["benches"] == json!(true),
        town: input["town"] == json!(true),
        guide: input["guide"] == json!(true),
        input: None,
        file: None,
        actions: Vec::new(),
        answers: input["answers"].clone(),
        scripts: vec![],
        moves: vec![],
        timers: Default::default(),
        close_listeners: input["workshop"] == json!(true),
    };
    for p in input["players"].as_array().unwrap() {
        let name = p["name"].as_str().unwrap().to_owned();
        let node = model.state.add_npc_at(-1, None, [1, 2, 3, 4]);
        let node = model.state.retain_node(node).unwrap();
        model.by_node.insert(node.node, name.clone());
        model.players.insert(
            name.clone(),
            Player {
                node,
                location: None,
                teleport: None,
                attributes: BTreeMap::new(),
                logout: BTreeMap::new(),
                inventory: [None; 28],
                level: p.get("level").map_or(1, num),
                admin: p["admin"] == json!(true),
                staff: p["staff"] == json!(true),
                hotspot_object: None,
                male: p.get("male") != Some(&json!(false)),
                ironman: p["ironman"].as_str().unwrap_or("NONE").to_owned(),
                bank: p
                    .get("bank")
                    .and_then(Value::as_object)
                    .into_iter()
                    .flatten()
                    .map(|(k, v)| (k.parse().unwrap(), num(v)))
                    .collect(),
                direction: p.get("direction").map_or(-1, num),
                spellbook: p.get("spellbook").map_or(192, num),
                peaches: p["peaches"] == json!(true),
                equipment: p
                    .get("equipment")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .map(num)
                    .collect(),
                poh: poh_storage::State::default(),
                storage_box: None,
            },
        );
        if let Some(attributes) = p.get("attributes").and_then(Value::as_object) {
            for (k, v) in attributes {
                model.player(&name).attributes.insert(k.clone(), v.clone());
            }
        }
        for item in p
            .get("inventory")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            model.player(&name).add(num(&item[0]), num(&item[1]));
        }
        model
            .houses
            .insert(name.clone(), House::new(Manager::default()));
        model
            .zones
            .insert(name.clone(), Zone::new(Some("poh-zone"), true, &[], Label));
        let l = &p["location"];
        model.place(
            &name,
            Some(Location::new(num(&l[0]), num(&l[1]), num(&l[2]))),
        );
    }
    let mut steps = vec![];
    for a in input["ops"].as_array().unwrap() {
        model.rest.events.clear();
        model.frames.clear();
        let result = match model.act(a) {
            Ok(v) => json!({ "value": v }),
            Err(e) => json!({ "error": error_name(&e) }),
        };
        let diagnostics = model.scene.diagnostics.len();
        for _ in model.diagnostics..diagnostics {
            model.rest.events.push(json!(["stackTrace"]));
        }
        model.diagnostics = diagnostics;
        let mut s = model.snapshot();
        s.insert("result".into(), result);
        steps.push(Value::Object(s));
    }
    Value::Array(steps)
}

/// `String.hashCode()`.
fn java_hash(text: &str) -> i32 {
    text.encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
}

impl Stairs for Model {
    fn replace_transformed(
        &mut self,
        object: &doors::Handle,
        id: i32,
        ticks: Option<i32>,
    ) -> Result<()> {
        use rs09_server::world::scenery::{self, ReplaceMode};
        let (location, shape, rotation) = {
            let o = object.read();
            (o.location.clone(), o.shape, o.rotation)
        };
        let mut world = world!(self);
        let construct =
            scenery::Context::construct(&mut world, id, location.clone(), shape, rotation)
                .map_err(dynamic_error)?;
        let Some(ticks) = ticks else {
            scenery::replace(
                &mut world,
                Some(object),
                Some(&construct),
                Default::default(),
            )
            .map_err(dynamic_error)?;
            return Ok(());
        };
        scenery::replace(
            &mut world,
            Some(object),
            Some(&construct),
            ReplaceMode::Temporary {
                clip: true,
                ticks: -1,
            },
        )
        .map_err(dynamic_error)?;
        let constructed = world
            .object(location, id, -1)
            .map_err(dynamic_error)?
            .ok_or(Error::Null)?;
        self.emit(
            "submit",
            vec![
                json!("core.game.node.scenery.SceneryBuilder$2"),
                json!(ticks),
            ],
        );
        self.queue.push(Pending::Restore(constructed, 0, ticks));
        Ok(())
    }
    fn plain_lines(&mut self, player: &String, lines: &[&str]) -> Result<()> {
        self.emit(
            "plainMessage",
            vec![json!(player), json!(false), json!(lines)],
        );
        Ok(())
    }
    fn open_removal_at(&mut self, player: &String, pos: [i32; 2], plane: i32) -> Result<()> {
        self.emit(
            "openDialogue",
            vec![
                json!(player),
                json!(rooms::REMOVAL_DIALOGUE),
                json!([null, { "ints": pos }, plane]),
            ],
        );
        self.dialogue = None;
        if let Some(removal) = Removal::open(self, player, pos, Some(plane))? {
            self.dialogue = Some((player.clone(), Dialogue::Removal(removal)));
        }
        Ok(())
    }
    fn add_removal_action(&mut self, player: &String, pos: [i32; 2], z: i32) -> Result<()> {
        self.emit("addAction", vec![json!(player)]);
        self.actions.push((player.clone(), Action::Remove(pos, z)));
        Ok(())
    }
    fn open_climb_dialogue(&mut self, player: &String, object: &doors::Handle) -> Result<()> {
        let house = self.entry_house(player)?.ok_or(Error::Null)?;
        let label = format!("house:{}", self.owner_of(&house));
        self.emit(
            "openDialogue",
            vec![
                json!(player),
                json!(stairs::CLIMB_DIALOGUE),
                json!([{ "object": label }, Self::scenery_value(object)]),
            ],
        );
        self.dialogue = Some((player.clone(), Dialogue::Climb(object.clone())));
        stairs::climb_open(self, player)
    }
    fn open_build_dialogue(
        &mut self,
        player: &String,
        mut build: Nfroom,
        object: &doors::Handle,
    ) -> Result<()> {
        let room = build
            .room
            .as_ref()
            .map(|_| json!({ "class": "content.global.skill.construction.Room" }));
        self.emit(
            "openDialogue",
            vec![
                json!(player),
                json!(stairs::BUILD_DIALOGUE),
                json!([
                    build.plane,
                    build.x,
                    build.y,
                    room,
                    Self::scenery_value(object)
                ]),
            ],
        );
        self.dialogue = None;
        let opened = build.open(self, player);
        self.dialogue = Some((player.clone(), Dialogue::Nfroom(Box::new(build))));
        opened
    }
    fn submit_climb(&mut self, player: &String, dz: i32, object: &doors::Handle) -> Result<()> {
        let class = if dz > 0 {
            stairs::CLIMB_UP_PULSE
        } else {
            stairs::CLIMB_DOWN_PULSE
        };
        self.emit("submit", vec![json!(class), json!(1)]);
        self.queue
            .push(Pending::Climb(player.clone(), dz, object.clone()));
        Ok(())
    }
    fn end_stairs_dialogue(&mut self, player: &String) -> Result<()> {
        self.emit("dialogueEnd", vec![json!(player)]);
        self.ended = true;
        self.dialogue = None;
        Ok(())
    }
}

impl Portals for Model {
    fn close_single_tab(&mut self, player: &String) -> Result<()> {
        self.emit("closeSingleTab", vec![json!(player)]);
        Ok(())
    }
    fn dp_id(&mut self, player: &String) -> Result<i32> {
        match self.players[player].attributes.get(portal::DP_ID) {
            None => Ok(1),
            Some(v) => v.as_i64().map(|v| v as i32).ok_or(Error::Cast),
        }
    }
    fn set_dp_id(&mut self, player: &String, id: i32) -> Result<()> {
        self.emit(
            "setAttribute",
            vec![json!(player), json!(portal::DP_ID), json!(id)],
        );
        self.player(player)
            .attributes
            .insert(portal::DP_ID.into(), json!(id));
        Ok(())
    }
    fn ardougne_teleport(&mut self, player: &String) -> Result<bool> {
        Study::ardougne_unlocked(self, player)
    }
    fn desert_treasure(&mut self, player: &String) -> Result<bool> {
        let done = self.desert_treasure;
        self.emit(
            "questComplete",
            vec![json!(player), json!("DESERT_TREASURE"), json!(done)],
        );
        Ok(done)
    }
    fn end_portal_dialogue(&mut self, player: &String) -> Result<()> {
        self.emit("dialogueEnd", vec![json!(player)]);
        self.ended = true;
        self.dialogue = None;
        Ok(())
    }
    fn open_direct_dialogue(&mut self, player: &String) -> Result<()> {
        let key = (1 << 16) | java_hash(portal::DIRECT_DIALOGUE);
        self.emit("openDialogueId", vec![json!(player), json!(key), json!([])]);
        self.dialogue = Some((player.clone(), Dialogue::Direct));
        portal::direct_open(self, player)
    }
    fn open_chamber_dialogue(&mut self, player: &String) -> Result<()> {
        self.emit(
            "openDialogueId",
            vec![json!(player), json!(portal::CHAMBER_DIALOGUE), json!([])],
        );
        let stage = portal::chamber_open(self, player)?;
        self.dialogue = Some((player.clone(), Dialogue::Chamber(stage)));
        Ok(())
    }
}

impl Study for Model {
    fn set_lectern(&mut self, player: &String, id: i32) -> Result<()> {
        self.emit(
            "setAttribute",
            vec![json!(player), json!(study::LECTERN_ATTRIBUTE), json!(id)],
        );
        self.player(player)
            .attributes
            .insert(study::LECTERN_ATTRIBUTE.into(), json!(id));
        Ok(())
    }
    fn lectern(&mut self, player: &String) -> Result<Option<i32>> {
        Ok(self.players[player]
            .attributes
            .get(study::LECTERN_ATTRIBUTE)
            .and_then(Value::as_i64)
            .map(|v| v as i32))
    }
    fn spellbook(&mut self, player: &String) -> Result<i32> {
        Ok(self.players[player].spellbook)
    }
    fn bones_to_peaches(&mut self, player: &String) -> Result<bool> {
        Ok(self.players[player].peaches)
    }
    fn ardougne_unlocked(&mut self, player: &String) -> Result<bool> {
        Ok(self.players[player]
            .attributes
            .get("/save:Ardougne:teleport")
            == Some(&json!(true)))
    }
    fn equipment_has_any(&mut self, player: &String, ids: &[i32]) -> Result<bool> {
        Ok(ids
            .iter()
            .any(|i| self.players[player].equipment.contains(i)))
    }
    fn lock_forever(&mut self, player: &String) -> Result<()> {
        self.emit("lock", vec![json!(player)]);
        Ok(())
    }
    fn submit_study(&mut self, player: &String, pulse: StudyPulse) -> Result<()> {
        self.emit(
            "submit",
            vec![
                json!("content.global.skill.construction.decoration.study.LecternPlugin$handle$1"),
                json!(1),
            ],
        );
        self.queue.push(Pending::Study(player.clone(), pulse));
        Ok(())
    }
    fn run_tablets(&mut self, player: &String, pulse: TabletPulse) -> Result<()> {
        self.emit("runPulse", vec![json!(player), json!("content.global.skill.construction.decoration.study.LecternPlugin$TeleTabInterface$defineInterfaceListeners$2$1"), json!(1)]);
        self.queue.push(Pending::Tablets(player.clone(), pulse));
        Ok(())
    }
    fn varrock_diary(&mut self, player: &String) -> Result<()> {
        self.emit(
            "diary",
            vec![json!(player), json!("VARROCK"), json!(2), json!(8)],
        );
        Ok(())
    }
    fn star_ticks(&mut self) -> Result<i32> {
        Ok(self.star_ticks)
    }
    fn study_random(&mut self, min: i32, max: i32) -> Result<i32> {
        let v = self.random_between.unwrap_or(min);
        self.emit("randomBetween", vec![json!(min), json!(max), json!(v)]);
        Ok(v)
    }
    fn submit_telescope(&mut self, player: &String, pulse: TelescopePulse) -> Result<()> {
        self.emit(
            "submit",
            vec![
                json!(
                    "content.global.skill.construction.decoration.study.TelescopePlugin$handle$1$1"
                ),
                json!(2),
            ],
        );
        self.queue
            .push(Pending::Telescope(player.clone(), pulse, 0));
        Ok(())
    }
    fn telescope_dialogue(&mut self, player: &String, lines: &[&str]) -> Result<()> {
        self.emit("dialogue", vec![json!(player), json!(lines)]);
        Ok(())
    }
}

/// `DoorActionHandler.open` and `getSecondDoor` over the house scene:
/// SceneryBuilder's temporary replace with its restore pulse on the
/// fixed-order pulser.
struct DoorHost<'a>(&'a mut Model);
macro_rules! no_door {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty;)*) => {
        $(fn $name(&mut self, $($arg: $ty),*) -> doors::Result<$ret> {
            Err(doors::Error::Binding(concat!("ConstructionDoorPlugin does not reach ", stringify!($name)).into()))
        })*
    };
}
impl doors::Context for DoorHost<'_> {
    fn object(&mut self, l: Location, shape: i32) -> doors::Result<Option<doors::Handle>> {
        doors::Context::object(&mut world!(self.0), l, shape)
    }
    fn construct(
        &mut self,
        id: i32,
        l: Location,
        shape: i32,
        rotation: i32,
    ) -> doors::Result<doors::Handle> {
        doors::Context::construct(&mut world!(self.0), id, l, shape, rotation)
    }
    fn replace(
        &mut self,
        remove: &doors::Handle,
        construct: doors::Handle,
        ticks: Option<i32>,
        clip: bool,
    ) -> doors::Result<bool> {
        use rs09_server::world::scenery::{self, ReplaceMode};
        let fail = |e: rs09_server::world::scenery::Error| doors::Error::Binding(format!("{e:?}"));
        let ticks = ticks.ok_or(doors::Error::Null)?;
        let (location, id, shape) = {
            let c = construct.read();
            (c.location.clone(), c.id, c.shape)
        };
        let mut world = world!(self.0);
        let done = scenery::replace(
            &mut world,
            Some(remove),
            Some(&construct),
            ReplaceMode::Temporary { clip, ticks: -1 },
        )
        .map_err(fail)?;
        if !done || ticks < 0 {
            return Ok(done);
        }
        let constructed = world
            .object(location, id, shape)
            .map_err(|e| doors::Error::Binding(e.0))?
            .ok_or(doors::Error::Null)?;
        self.0.emit(
            "submit",
            vec![
                json!("core.game.node.scenery.SceneryBuilder$2"),
                json!(ticks),
            ],
        );
        self.0.queue.push(Pending::Restore(constructed, 0, ticks));
        Ok(true)
    }
    fn is_player(&mut self, _: doors::Entity) -> bool {
        true
    }
    no_door! {
        config(_id: i32) -> Option<doors::Door>;
        entity_location(_e: doors::Entity) -> Location;
        lock(_e: doors::Entity, _ticks: i32) -> ();
        audio(_e: doors::Entity, _id: i32, _delay: Option<i32>) -> ();
        message(_e: doors::Entity, _text: &str) -> ();
        logout_listener(_e: doors::Entity, _l: Option<Location>) -> ();
        reset_path(_e: doors::Entity) -> ();
        add_path(_e: doors::Entity, _x: i32, _y: i32) -> ();
        path_move_near(_e: doors::Entity, _l: Location) -> bool;
        diary(_e: doors::Entity, _d: doors::Diary, _level: i32, _task: i32) -> ();
        submit(_p: doors::DoorPulse) -> ();
    }
}

impl Chapel for Model {
    fn is_ironman(&mut self, player: &String) -> Result<bool> {
        Ok(self.players[player].ironman != "NONE")
    }
    fn object_id_at(&mut self, at: [i32; 3]) -> Result<Option<i32>> {
        let [x, y, z] = at;
        Ok(world!(self)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(dynamic_error)?
            .map(|o| o.read().id))
    }
    fn scenery_options(&mut self, id: i32) -> Result<Option<Vec<Option<String>>>> {
        // SceneryDefinition.forId(id).getOptions().
        let definition = self.scene.definitions.for_id(id);
        let options = definition.read().options.clone();
        Ok(options.map(|o| o.read().clone()))
    }
    fn rotation(&mut self, object: &doors::Handle) -> Result<i32> {
        Ok(object.read().rotation)
    }
    fn facing(&mut self, player: &String) -> Result<Location> {
        // Direction.get(value): 0 north, 1 east, 2 south, 3 west.
        let p = &self.players[player];
        let [x, y, z] = p.location.as_ref().ok_or(Error::Null)?.coordinates();
        let (dx, dy) = match p.direction {
            0 => (0, 1),
            1 => (1, 0),
            2 => (0, -1),
            3 => (-1, 0),
            _ => return Err(Error::Null),
        };
        Ok(Location::new(x + dx, y + dy, z))
    }
    fn play_audio(&mut self, player: &String, id: i32) -> Result<()> {
        self.emit(
            "playAudio",
            vec![json!(player), json!(id), json!(0), json!(1), Value::Null],
        );
        Ok(())
    }
    fn positioned_graphics(&mut self, player: &String, id: i32, at: &Location) -> Result<()> {
        let [x, y, z] = at.coordinates();
        self.emit(
            "positionedGraphics",
            vec![json!(player), json!(id), json!([x, y, z])],
        );
        Ok(())
    }
    fn send_dialogue(&mut self, player: &String, lines: &[&str]) -> Result<()> {
        self.emit("dialogue", vec![json!(player), json!(lines)]);
        Ok(())
    }
    fn replace_for(&mut self, object: &doors::Handle, id: i32, ticks: i32) -> Result<()> {
        use rs09_server::world::scenery::{self, ReplaceMode};
        let location = object.read().location.clone();
        let mut world = world!(self);
        let construct = scenery::Context::construct(&mut world, id, location.clone(), 10, 0)
            .map_err(dynamic_error)?;
        scenery::replace(
            &mut world,
            Some(object),
            Some(&construct),
            ReplaceMode::Temporary {
                clip: true,
                ticks: -1,
            },
        )
        .map_err(dynamic_error)?;
        let constructed = world
            .object(location, id, -1)
            .map_err(dynamic_error)?
            .ok_or(Error::Null)?;
        if ticks >= 0 {
            self.emit(
                "submit",
                vec![
                    json!("core.game.node.scenery.SceneryBuilder$2"),
                    json!(ticks),
                ],
            );
            self.queue.push(Pending::Restore(constructed, 0, ticks));
        }
        Ok(())
    }
    fn random_between(&mut self, min: i32, max: i32) -> Result<i32> {
        let v = self.random_between.unwrap_or(min);
        self.emit("randomBetween", vec![json!(min), json!(max), json!(v)]);
        Ok(v)
    }
    fn add_item(&mut self, player: &String, id: i32) -> Result<bool> {
        Ok(self.player(player).add(id, 1))
    }
    fn add_xp(&mut self, _: &String, skill: i32, xp: f64) -> Result<()> {
        // String.valueOf(double) of a whole or half number.
        self.emit(
            "experience",
            vec![json!(skill), json!(format!("{xp:.1}")), json!(false)],
        );
        Ok(())
    }
    fn run_offering(&mut self, player: &String, pulse: Offering) -> Result<()> {
        self.emit(
            "runPulse",
            vec![
                json!(player),
                json!("content.global.skill.construction.decoration.chapel.BoneOfferPlugin$1"),
                json!(1),
            ],
        );
        self.queue.push(Pending::Offering(player.clone(), pulse));
        Ok(())
    }
}

impl Model {
    /// Support.workshopTick: the scripts, the forceMoves, the timers.
    fn workshop_tick(&mut self) -> Result<()> {
        let count = self.scripts.len();
        for _ in 0..count {
            let (name, script, stage, wait) = self.scripts.remove(0);
            if wait > 0 {
                self.scripts.push((name, script, stage, wait - 1));
                continue;
            }
            match workshop::script(self, &name, &script, stage)? {
                workshop::Next::Stop => {}
                workshop::Next::Delay(ticks) => {
                    self.scripts
                        .push((name, script, stage + 1, (ticks - 1).max(0)))
                }
            }
        }
        while !self.moves.is_empty() {
            let (name, dest, arrival) = self.moves.remove(0);
            self.place(&name, Some(dest));
            workshop::arrived(self, &name, arrival)?;
        }
        let names: Vec<String> = self.timers.iter().cloned().collect();
        for name in names {
            if !self.timers.contains(&name) {
                continue;
            }
            if !workshop::seated_tick(self, &name)? && self.timers.remove(&name) {
                workshop::removed(self, &name)?;
            }
        }
        Ok(())
    }
    fn answer_i32(&self, key: &str) -> Option<i32> {
        self.answers[key].as_i64().map(|v| v as i32)
    }
}

impl Workshop for Model {
    fn int_attribute(&mut self, player: &String, key: &str) -> Result<Option<i32>> {
        Ok(self.players[player]
            .attributes
            .get(key)
            .and_then(Value::as_i64)
            .map(|v| v as i32))
    }
    fn set_int_attribute(&mut self, player: &String, key: &str, value: i32) -> Result<()> {
        self.set_attribute(player, key, json!(value));
        Ok(())
    }
    fn set_bool_attribute(&mut self, player: &String, key: &str, value: bool) -> Result<()> {
        self.set_attribute(player, key, json!(value));
        Ok(())
    }
    fn selection(&mut self, player: &String) -> Result<Option<usize>> {
        let name = self.players[player]
            .attributes
            .get(workshop::ATTRIBUTE_WORKBENCH_SELECTION)
            .and_then(|v| v["buildHotspot"].as_str().map(str::to_owned));
        Ok(name.and_then(|n| {
            construction::tables::HOTSPOTS
                .iter()
                .position(|h| h.name == n)
        }))
    }
    fn set_selection(&mut self, player: &String, hotspot: usize) -> Result<()> {
        let name = construction::tables::HOTSPOTS[hotspot].name;
        let key = workshop::ATTRIBUTE_WORKBENCH_SELECTION;
        self.emit(
            "setAttribute",
            vec![
                json!(player),
                json!(key),
                json!(format!("{{buildHotspot={name}}}")),
            ],
        );
        self.player(player)
            .attributes
            .insert(key.into(), json!({ "buildHotspot": name }));
        Ok(())
    }
    fn remove_attribute(&mut self, player: &String, key: &str) -> Result<()> {
        self.emit("removeAttribute", vec![json!(player), json!(key)]);
        self.player(player).attributes.remove(key);
        Ok(())
    }
    fn scenery_id_at(&mut self, location: &Location) -> Result<Option<i32>> {
        Ok(world!(self)
            .object(location.clone(), -1, -1)
            .map_err(dynamic_error)?
            .map(|o| o.read().id))
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(self.answer_i32(&format!("duration{id}")).unwrap_or(1))
    }
    fn reward_xp(&mut self, _: &String, skill: i32, xp: f64) -> Result<()> {
        self.emit(
            "experience",
            vec![json!(skill), json!(format!("{xp:.1}")), json!(false)],
        );
        Ok(())
    }
    fn amount(&mut self, player: &String, id: i32) -> Result<i32> {
        Ok(self.players[player]
            .inventory
            .iter()
            .flatten()
            .filter(|(i, _)| *i == id)
            .map(|(_, a)| a)
            .sum())
    }
    fn queue(&mut self, player: &String, script: Script) -> Result<()> {
        let strength = match script {
            Script::OpenWorkbench => "WEAK",
            _ => "SOFT",
        };
        let delay = script.delay();
        self.emit(
            "queueScript",
            vec![json!(player), json!(delay), json!(strength), json!(false)],
        );
        if self.workshop || self.kitchen || self.halls {
            self.scripts
                .push((player.clone(), script, 0, (delay - 1).max(0)));
        }
        Ok(())
    }
    fn force_move(
        &mut self,
        player: &String,
        start: &Location,
        dest: &Location,
        direction: i32,
        anim: i32,
        arrival: Arrival,
    ) -> Result<()> {
        self.emit(
            "forceMove",
            vec![
                json!(player),
                coords(Some(start)),
                coords(Some(dest)),
                json!(0),
                json!(30),
                json!(construction::direction_name(direction)),
                json!(anim),
            ],
        );
        self.moves.push((player.clone(), dest.clone(), arrival));
        Ok(())
    }
    fn register_seated(&mut self, player: &String) -> Result<()> {
        self.emit(
            "registerTimer",
            vec![json!(player), json!(visit::STAY_SEATED)],
        );
        self.timers.insert(player.clone());
        Ok(())
    }
    fn remove_seated(&mut self, player: &String) -> Result<bool> {
        self.emit("removeTimerOf", vec![json!(player), json!("StaySeated")]);
        Ok(self.timers.remove(player))
    }
    fn reset_animator(&mut self, player: &String) -> Result<()> {
        self.emit("resetAnimator", vec![json!(player)]);
        Ok(())
    }
    fn hostile_near(&mut self, player: &String) -> Result<bool> {
        let at = self.players[player].location.clone();
        self.emit("findLocalNPCs", vec![coords(at.as_ref()), json!(5)]);
        Ok(self.answers["hostile"] == json!(true))
    }
    fn current_animation(&mut self, _: &String) -> Result<Option<i32>> {
        Ok(self.answer_i32("animation"))
    }
    fn animation_finished(&mut self, _: &String) -> Result<bool> {
        Ok(self.answers["animationFinished"] != json!(false))
    }
    fn visualize(
        &mut self,
        player: &String,
        anim: i32,
        id: i32,
        height: i32,
        delay: i32,
    ) -> Result<()> {
        self.emit(
            "visualize",
            vec![
                json!(player),
                json!(anim),
                json!(id),
                json!(height),
                json!(delay),
            ],
        );
        Ok(())
    }
    fn global_audio(&mut self, location: &Location, id: i32) -> Result<()> {
        self.emit(
            "globalAudio",
            vec![
                coords(Some(location)),
                json!(id),
                json!(0),
                json!(1),
                json!(8),
            ],
        );
        Ok(())
    }
}

impl Seats for Model {
    fn force_movement(
        &mut self,
        player: &String,
        start: Location,
        destination: Location,
        animation: i32,
        direction: rs09_server::world::force_movement::Direction,
    ) -> Result<()> {
        self.emit(
            "forceMovement",
            vec![
                json!(player),
                coords(Some(&start)),
                coords(Some(&destination)),
                json!(seats::WALK_ANIMATION),
                json!(animation),
                json!(direction.name()),
                json!(seats::WALKING_SPEED),
                json!(seats::WALKING_SPEED),
            ],
        );
        Ok(())
    }
    fn lock_interactions(&mut self, player: &String, ticks: i32) -> Result<()> {
        self.emit("lockInteractions", vec![json!(player), json!(ticks)]);
        Ok(())
    }
    fn unlock_interaction(&mut self, player: &String) -> Result<()> {
        self.emit("unlockInteraction", vec![json!(player)]);
        Ok(())
    }
    fn run_seat_pulse(&mut self, player: &String, pulse: SeatPulse) -> Result<()> {
        self.emit(
            "runPulse",
            vec![json!(player), json!(seats::SEAT_PULSE_CLASS), json!(2)],
        );
        self.queue.push(Pending::Seat(player.clone(), pulse, 0));
        Ok(())
    }
    fn submit_fire_pulse(&mut self, player: &String, fireplace: &doors::Handle) -> Result<()> {
        self.emit("submit", vec![json!(seats::FIRE_PULSE_CLASS), json!(2)]);
        self.queue
            .push(Pending::Fire(player.clone(), fireplace.clone(), 0));
        Ok(())
    }
    fn replace_lit(&mut self, fireplace: &doors::Handle, ticks: i32) -> Result<()> {
        use rs09_server::world::scenery::{self, ReplaceMode};
        let (location, id, rotation) = {
            let o = fireplace.read();
            (o.location.clone(), o.id, o.rotation)
        };
        let mut world = world!(self);
        // new Scenery(id, location): type 10, rotation 0.
        let remove = scenery::Context::construct(&mut world, id, location.clone(), 10, 0)
            .map_err(dynamic_error)?;
        let construct =
            scenery::Context::construct(&mut world, id + 1, location.clone(), 10, rotation)
                .map_err(dynamic_error)?;
        let done = scenery::replace(
            &mut world,
            Some(&remove),
            Some(&construct),
            ReplaceMode::Temporary {
                clip: true,
                ticks: -1,
            },
        )
        .map_err(dynamic_error)?;
        if !done {
            return Ok(());
        }
        let constructed = world
            .object(location, id + 1, 10)
            .map_err(dynamic_error)?
            .ok_or(Error::Null)?;
        self.emit(
            "submit",
            vec![
                json!("core.game.node.scenery.SceneryBuilder$2"),
                json!(ticks),
            ],
        );
        self.queue.push(Pending::Restore(constructed, 0, ticks));
        Ok(())
    }
}

impl Bedroom for Model {
    fn minute(&mut self) -> Result<i32> {
        Ok(self.minute)
    }
    fn item_message(&mut self, player: &String, item: i32, text: &str) -> Result<()> {
        self.emit(
            "itemMessage",
            vec![json!(player), json!(item), json!([text])],
        );
        Ok(())
    }
    fn appearance_male(&mut self, player: &String) -> Result<bool> {
        Ok(self.players[player].male)
    }
}

impl Storage for Model {
    fn with_storage<R>(
        &mut self,
        player: &String,
        f: impl FnOnce(&mut poh_storage::State) -> R,
    ) -> Result<R> {
        Ok(f(&mut self.player(player).poh))
    }
    fn long_attribute(&mut self, player: &String, key: &str) -> Result<i64> {
        Ok(self.players[player]
            .attributes
            .get(key)
            .and_then(|v| v.get("long"))
            .and_then(Value::as_i64)
            .unwrap_or(0))
    }
    fn set_long_attribute(&mut self, player: &String, key: &str, value: i64) -> Result<()> {
        self.set_attribute(player, key, json!({ "long": value }));
        Ok(())
    }
    fn quest_complete(&mut self, player: &String, quest: &str) -> Result<bool> {
        let done = match self.answers.get(format!("quest{quest}")) {
            Some(v) => v == &json!(true),
            None => self.desert_treasure,
        };
        self.emit(
            "questComplete",
            vec![json!(player), json!(quest), json!(done)],
        );
        Ok(done)
    }
    fn component_visibility(
        &mut self,
        player: &String,
        iface: i32,
        child: i32,
        hide: bool,
    ) -> Result<()> {
        self.emit(
            "interfaceConfig",
            vec![json!(player), json!(iface), json!(child), json!(hide)],
        );
        Ok(())
    }
    fn storable_name(&mut self, id: i32) -> Result<String> {
        Ok(format!("item {id}"))
    }
    fn server_name(&mut self) -> Result<String> {
        Ok("2009Scape".into())
    }
    fn set_open_storage(
        &mut self,
        player: &String,
        family: storage::Family,
        box_index: usize,
    ) -> Result<()> {
        self.set_attribute(player, storage::TYPE_ATTR, json!(family.name()));
        self.set_attribute(
            player,
            storage::BOX_ATTR,
            json!({ "class": storage::BOX_CLASS }),
        );
        self.player(player).storage_box = Some(box_index);
        Ok(())
    }
    fn open_type(&mut self, player: &String) -> Result<Option<String>> {
        Ok(self.players[player]
            .attributes
            .get(storage::TYPE_ATTR)
            .and_then(Value::as_str)
            .map(str::to_owned))
    }
    fn open_box(&mut self, player: &String) -> Result<Option<usize>> {
        Ok(self.players[player].storage_box)
    }
    fn add_chest_action(&mut self, player: &String, box_index: usize) -> Result<()> {
        self.emit("addAction", vec![json!(player)]);
        self.actions
            .push((player.clone(), Action::Chest(box_index)));
        Ok(())
    }
}

impl Benches for Model {
    fn open_bench_dialogue(&mut self, player: &String, dialogue: Opened) -> Result<()> {
        // Support.openDialogueId: the plugin of the key's newInstance and
        // open (a refused open leaves no dialogue).
        let (key, args) = match &dialogue {
            Opened::Tools(id) => {
                // ContentAPI openDialogue: the interpreter's close first.
                self.file_close();
                ((1 << 16) | java_hash(benches::TOOLS_DIALOGUE), json!([id]))
            }
            Opened::Clockbench(object) => (
                (1 << 16) | java_hash(benches::CLOCKBENCH_DIALOGUE),
                json!([Self::scenery_value(object)]),
            ),
            Opened::Repair(r) => (
                benches::REPAIR_DIALOGUE,
                json!([{ "item": [r.item, 1] }, r.cost, { "item": [r.product, 1] }]),
            ),
        };
        self.emit("openDialogueId", vec![json!(player), json!(key), args]);
        let opened = match dialogue {
            Opened::Tools(id) => {
                let mut state = Tools::default();
                let open = benches::tools_open(self, player, &mut state, id);
                self.dialogue = Some((player.clone(), Dialogue::Tools(state)));
                open
            }
            Opened::Clockbench(object) => {
                let id = object.read().id;
                let mut state = Clockbench::default();
                let open = benches::clockbench_open(self, player, &mut state, id);
                self.dialogue = Some((player.clone(), Dialogue::Clockbench(state)));
                open
            }
            Opened::Repair(r) => {
                let open = benches::repair_open(self, player, &r);
                if let Ok(stage) = open {
                    self.dialogue = Some((player.clone(), Dialogue::Repair(r, stage)));
                }
                open.map(|_| true)
            }
        };
        opened.map(|_| ())
    }
    fn end_plugin(&mut self, player: &String) -> Result<()> {
        // DialoguePlugin.end(): recorded, then the open dialogue closed.
        self.emit("dialogueEnd", vec![json!(player)]);
        self.ended = true;
        self.dialogue = None;
        Ok(())
    }
    fn add_easel_action(&mut self, player: &String) -> Result<()> {
        self.emit("addAction", vec![json!(player)]);
        self.actions.push((player.clone(), Action::Easel));
        Ok(())
    }
}

impl Guide for Model {
    fn dev_beta(&mut self) -> Result<bool> {
        Ok(self.answers["devMode"] == json!(true) && self.answers["beta"] == json!(true))
    }
    fn add_resource(&mut self, _: &String, _: i32, _: i32) -> Result<()> {
        Err(Error::Service(
            "no case reads the guide on a dev-mode beta world".into(),
        ))
    }
}

impl Town for Model {
    fn set_portal(&mut self, player: &String, id: i32) -> Result<()> {
        self.set_attribute(player, "con:portal", json!(id));
        Ok(())
    }
    fn portal(&mut self, player: &String) -> Result<i32> {
        Ok(self.players[player]
            .attributes
            .get("con:portal")
            .and_then(Value::as_i64)
            .map_or(-1, |v| v as i32))
    }
    fn open_portal_dialogue(&mut self, player: &String) -> Result<()> {
        // Support.openDialogue: PortalDialogue's newInstance and open.
        self.emit(
            "openDialogue",
            vec![json!(player), json!(town::PORTAL_DIALOGUE), json!([])],
        );
        self.emit(
            "options",
            vec![
                json!(player),
                json!("Select an Option"),
                json!(town::OPTIONS),
            ],
        );
        self.dialogue = Some((player.clone(), Dialogue::Town(1)));
        Ok(())
    }
    fn end_portal_dialogue(&mut self, player: &String) -> Result<()> {
        self.emit("dialogueEnd", vec![json!(player)]);
        Ok(())
    }
    fn is_ironman(&mut self, player: &String) -> Result<bool> {
        Ok(self.players[player].ironman != "NONE")
    }
    fn open_friend_input(&mut self, player: &String, prompt: &str) -> Result<()> {
        self.emit("input", vec![json!(player), json!(false), json!(prompt)]);
        self.input = Some(player.clone());
        Ok(())
    }
    fn active_player(&mut self, name: &str) -> Result<Option<String>> {
        let key = name.to_lowercase().replace(' ', "_");
        Ok(self.players.contains_key(&key).then_some(key))
    }
    fn username(&mut self, player: &String) -> Result<String> {
        Ok(player.clone())
    }
    fn set_owner_name(&mut self, friend: &String, name: &str) -> Result<()> {
        self.set_attribute(friend, "poh_owner", json!(name));
        Ok(())
    }
}

impl Kitchen for Model {
    fn scenery_name(&mut self, id: i32) -> Result<String> {
        let definition = self.scene.definitions.for_id(id);
        let name = definition.read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn open_container(&mut self, player: &String, id: i32) -> Result<()> {
        // openDialogue: the interpreter closed, then open(file).
        self.file_close();
        self.emit(
            "openFile",
            vec![json!(player), json!(kitchen::dialogue_class(id))],
        );
        self.file = Some(OpenFile {
            player: player.clone(),
            body: Body::Container,
            id,
            stage: 0,
            topics: vec![],
        });
        self.file_handle(0)
    }
}

/// The open AbstractContainer over the model.
struct Shelf<'a>(&'a mut Model);

impl ContainerFile for Shelf<'_> {
    type P = String;
    fn free_slots(&mut self, player: &String) -> Result<i32> {
        Servants::free_slots(self.0, player)
    }
    fn add_item(&mut self, player: &String, id: i32) -> Result<bool> {
        Chapel::add_item(self.0, player, id)
    }
    fn send_dialogue(&mut self, player: &String, text: &str) -> Result<()> {
        let units: Vec<u16> = text.encode_utf16().collect();
        let lines: Vec<String> = rs09_server::world::plain_dialogue::split_lines(&units, 54)
            .map_err(|e| Error::Service(format!("{e:?}")))?
            .into_iter()
            .map(|l| String::from_utf16_lossy(&l))
            .collect();
        self.0.emit("dialogue", vec![json!(player), json!(lines)]);
        Ok(())
    }
    fn stage(&mut self) -> Result<i32> {
        Ok(self.0.file.as_ref().ok_or(Error::Null)?.stage)
    }
    fn set_stage(&mut self, stage: i32) -> Result<()> {
        self.0.file.as_mut().ok_or(Error::Null)?.stage = stage;
        Ok(())
    }
    fn show_topics(&mut self, topics: &[(&str, i32)]) -> Result<()> {
        let file = self.0.file.as_mut().ok_or(Error::Null)?;
        let player = file.player.clone();
        file.topics
            .extend(topics.iter().map(|(t, s)| (t.to_string(), *s)));
        let texts: Vec<&str> = topics.iter().map(|(t, _)| *t).collect();
        // AbstractContainer's pages always hold two topics or more.
        self.0.emit(
            "options",
            vec![json!(player), json!("Select an Option"), json!(texts)],
        );
        Ok(())
    }
    fn end(&mut self) -> Result<()> {
        self.0.file_close();
        Ok(())
    }
}

impl Model {
    /// The adapter interpreter's close(): the file dropped, the topics cleared.
    fn file_close(&mut self) {
        if let Some(file) = self.file.take() {
            self.emit("fileClose", vec![json!(file.player)]);
        }
    }
    /// The adapter interpreter's handle(0, button) of the open file.
    fn file_handle(&mut self, button: i32) -> Result<()> {
        let Some(file) = self.file.as_mut() else {
            return Ok(());
        };
        let player = file.player.clone();
        if file.stage == construction::END_DIALOGUE {
            self.emit("closeChatbox", vec![json!(player)]);
            self.file_close();
            return Ok(());
        }
        if !file.topics.is_empty() && button >= 2 {
            let topic = file
                .topics
                .get((button - 2) as usize)
                .cloned()
                .ok_or(Error::Index)?;
            file.stage = topic.1;
            file.topics.clear();
            return self.file_handle(button);
        }
        let id = file.id;
        match file.body.clone() {
            Body::Container => kitchen::container_handle(&mut Shelf(self), &player, id, button - 1),
            Body::Cockatrice(None) => halls::owner_handle(&mut Head(self), button - 1),
            Body::Cockatrice(Some(owner)) => halls::guest_handle(&mut Head(self), &owner),
            Body::Jewellery => {
                // The stand-in's handle: the options, then end() and
                // use(player, item, buttonID - 1, isEquipped).
                if file.stage == 0 {
                    file.stage = 1;
                    self.emit(
                        "options",
                        vec![
                            json!(player),
                            json!("Where would you like to teleport to?"),
                            json!([
                                "Edgeville",
                                "Karamja",
                                "Draynor Village",
                                "Al Kharid",
                                "Nowhere"
                            ]),
                        ],
                    );
                } else if file.stage == 1 {
                    self.file_close();
                    self.emit(
                        "jewelleryUse",
                        vec![
                            json!(player),
                            json!("AMULET_OF_GLORY"),
                            json!(halls::AMULET_OF_GLORY4),
                            json!(button - 2),
                            json!(false),
                        ],
                    );
                }
                Ok(())
            }
        }
    }
    /// ContentAPI openDialogue of a file: the interpreter closed, then
    /// open(file)'s first handle.
    fn open_file(&mut self, player: &String, class: &str, body: Body) -> Result<()> {
        // Each player has an interpreter: another player's file stays
        // theirs (the model holds one file, so it is set aside unclosed).
        if self.file.as_ref().is_some_and(|f| &f.player != player) {
            self.file = None;
        }
        self.file_close();
        self.emit("openFile", vec![json!(player), json!(class)]);
        self.file = Some(OpenFile {
            player: player.clone(),
            body,
            id: 0,
            stage: 0,
            topics: vec![],
        });
        self.file_handle(0)
    }
    /// ContentAPI splitLines(message) (54 a line).
    fn split(text: &str) -> Result<Vec<String>> {
        let units: Vec<u16> = text.encode_utf16().collect();
        Ok(rs09_server::world::plain_dialogue::split_lines(&units, 54)
            .map_err(|e| Error::Service(format!("{e:?}")))?
            .into_iter()
            .map(|l| String::from_utf16_lossy(&l))
            .collect())
    }
}

/// The open cockatrice dialogue over the model.
struct Head<'a>(&'a mut Model);

impl CockatriceFile for Head<'_> {
    fn stage(&mut self) -> Result<i32> {
        Ok(self.0.file.as_ref().ok_or(Error::Null)?.stage)
    }
    fn set_stage(&mut self, stage: i32) -> Result<()> {
        self.0.file.as_mut().ok_or(Error::Null)?.stage = stage;
        Ok(())
    }
    fn npcl(&mut self, expression: &str, message: &str) -> Result<()> {
        let player = self.0.file.as_ref().ok_or(Error::Null)?.player.clone();
        let lines = Model::split(message)?;
        self.0.emit(
            "npcDialogue",
            vec![
                json!(player),
                json!(halls::COCKATRICE),
                json!(expression),
                json!(lines),
            ],
        );
        Ok(())
    }
    fn playerl(&mut self, expression: &str, message: &str) -> Result<()> {
        let player = self.0.file.as_ref().ok_or(Error::Null)?.player.clone();
        let lines = Model::split(message)?;
        self.0.emit(
            "dialogues",
            vec![
                json!(player),
                json!(player),
                json!(-1),
                json!(expression),
                json!(lines),
            ],
        );
        Ok(())
    }
    fn options(&mut self, options: &[&str]) -> Result<()> {
        let player = self.0.file.as_ref().ok_or(Error::Null)?.player.clone();
        self.0.emit(
            "options",
            vec![json!(player), json!("Select an Option"), json!(options)],
        );
        Ok(())
    }
}

impl Halls for Model {
    fn zone_teleport(&mut self, player: &String, kind: i32, item: i32) -> Result<bool> {
        let ok = self.answers["teleport"] != json!(false);
        self.emit(
            "zoneTeleport",
            vec![json!(player), json!(kind), json!(item), json!(ok)],
        );
        Ok(ok)
    }
    fn rub_glory(&mut self, player: &String) -> Result<()> {
        self.emit(
            "jewelleryFile",
            vec![
                json!("AMULET_OF_GLORY"),
                json!(halls::AMULET_OF_GLORY4),
                json!(false),
                json!(false),
            ],
        );
        self.open_file(
            player,
            "content.global.handlers.item.EnchantedJewelleryListener$EnchantedJewelleryDialogueFile",
            Body::Jewellery,
        )
    }
    fn open_cockatrice(&mut self, player: &String, owner: Option<String>) -> Result<()> {
        let class = match owner {
            None => halls::OWNER_DIALOGUE_CLASS,
            Some(_) => halls::GUEST_DIALOGUE_CLASS,
        };
        self.open_file(player, class, Body::Cockatrice(owner))
    }
    fn owner_username(&mut self, house: &House) -> Result<Option<String>> {
        // Repository.players: the case's players in name order.
        Ok(self
            .players
            .keys()
            .find(|name| self.houses.get(*name).is_some_and(|h| h.same(house)))
            .cloned())
    }
}
