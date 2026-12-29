//! Draynor Manor's option handlers for Ernest the Chicken:
//!
//! - `DraynorManorPlugin` (content/region/misthalin/draynor/handlers/DraynorManorPlugin.java):
//!   the front doors (134, 135: in from the south, "The doors slam shut
//!   behind you."; they will not open from inside), the library's secret
//!   bookcases (155, 156) and their lever (160), the locked door (131: the
//!   key), the ladder down to the basement (133) and up (11498), the compost
//!   heap (152: the key, with a spade), the fountain (153: its dialogue) and
//!   the shortcut's wall (37703).
//! - `ErnestTheChickenPlugin` (content/region/misthalin/draynor/quest/ernest/ErnestTheChickenPlugin.java):
//!   the basement's six levers A to F (their "pull" and "inspect", the
//!   player's `LeverCacheExtension`, varps 33 and 668, the saved
//!   `draynorLever` array) and its doors (11450: walked through, open for two
//!   ticks), with `LeverZone` (region 12440: the levers read on entering,
//!   saved on leaving).
//!
//! Checked against fixtures/manor-fountain-dialogue
//! (oracle/manor-fountain-dialogue), which compiles both with
//! ManorFountainDialogue and FishfoodPlugin; docs/ernest-the-chicken.md has
//! the scope. The definition puts and the front doors are
//! PriestInPerilOptionPlugin's services, the locked door's autowalk Wydin's,
//! `player.lock` Rune Mysteries', the ground drop Pikkupstix's; the rest is
//! this module's [`Host`].
use crate::world::{
    content::{
        self, Actor, Anim, Container, SceneryRef,
        lumbridge::{rune_mysteries::Host as Rm, tutors::Host as Tutors},
        misthalin::priest_in_peril_option_plugin::Host as Options,
        portsarim::wydin_dialogue::Host as Wydin,
        taverley::pikkupstix_dialogue::Host as Ground,
    },
    dialogue::{self as d, Entity, Error, FacialExpression as F, NodeHandle, Result, text},
    dialogue_dsl as dsl,
};

/// DraynorManorPlugin's class name and simple name.
pub const CLASS: &str = "content.region.misthalin.draynor.handlers.DraynorManorPlugin";
pub const SIMPLE_NAME: &str = "DraynorManorPlugin";
/// ErnestTheChickenPlugin's.
pub const LEVER_CLASS: &str =
    "content.region.misthalin.draynor.quest.ernest.ErnestTheChickenPlugin";
pub const LEVER_SIMPLE_NAME: &str = "ErnestTheChickenPlugin";
/// `LeverZone`'s name and region.
pub const LEVER_ZONE: &str = "Draynor lever zone";
pub const LEVER_REGION: i32 = 12440;

/// `newInstance`'s puts, in order.
pub const PUTS: [(i32, &str); 11] = [
    (156, "option:search"),
    (155, "option:search"),
    (160, "option:pull"),
    (131, "option:open"),
    (133, "option:climb-down"),
    (134, "option:open"),
    (135, "option:open"),
    (152, "option:search"),
    (153, "option:search"),
    (11498, "option:climb-up"),
    (37703, "option:squeeze-through"),
];
/// `LEVER_ANIMATION`, `DIG_ANIM`, `SEARCH_ANIM` and the climbs'.
pub const LEVER_ANIMATION: i32 = 834;
pub const DIG_ANIM: i32 = 830;
pub const SEARCH_ANIM: i32 = 881;
pub const CLIMB_UP_ANIM: i32 = 828;
pub const CLIMB_DOWN_ANIM: i32 = 827;
pub const SQUEEZE_ANIM: i32 = 1426;
/// `BASEMENT`, and 11498's destination.
pub const BASEMENT: [i32; 3] = [3117, 9753, 0];
pub const UPSTAIRS: [i32; 3] = [3108, 3366, 1];
/// `SPADE`, `KEY`.
pub const SPADE: i32 = 952;
pub const KEY: i32 = 275;
/// ManorFountainDialogue's id.
pub const FOUNTAIN_DIALOGUE: i32 = 3954922;
/// The basement's doors and the levers' ids (`Lever`: A to F, two ids each).
pub const LEVER_DOOR: i32 = 11450;
pub const LEVERS: [[i32; 2]; 6] = [
    [11451, 11452],
    [11453, 11454],
    [11455, 11456],
    [11457, 11458],
    [11459, 11460],
    [11461, 11462],
];
/// `UP_ANIMATION`, `DOWN_ANIMATION`.
pub const UP_ANIMATION: i32 = 2139;
pub const DOWN_ANIMATION: i32 = 2140;
/// `LEVER_CONFIG`, `DOOR_CONFIG`.
pub const LEVER_CONFIG: i32 = 33;
pub const DOOR_CONFIG: i32 = 668;

/// A `Lever` constant by its ordinal (A = 0).
const A: usize = 0;
const B: usize = 1;
const C: usize = 2;
const D: usize = 3;
const E: usize = 4;
const LF: usize = 5;

/// `Lever.forObject(id)`.
pub fn lever_for(id: i32) -> Option<usize> {
    LEVERS.iter().position(|ids| ids.contains(&id))
}

/// A new scenery `SceneryBuilder.replace` puts in the old one's place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Replacement {
    pub id: i32,
    /// `transform(id, rotation)`'s rotation; `None`: `transform(id)` (the
    /// old one's).
    pub rotation: Option<i32>,
    pub at: [i32; 3],
    /// `setCharge(charge)`, when set.
    pub charge: Option<i32>,
}

/// One of the anonymous pulses the two handlers submit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManorPulse {
    /// handleBookCase's `Pulse(1, player)` of the lever (160): its counter.
    BookcaseLever {
        object: SceneryRef,
        destination: [i32; 3],
        counter: i32,
    },
    /// handleBookCase's `Pulse(1, player)` of a bookcase: its count.
    Bookcase { destination: [i32; 3], count: i32 },
    /// LeverCacheExtension.pull's `Pulse(1)`.
    Pull { lever: usize, up: bool },
    /// LeverCacheExtension.walk's `Pulse(1, player, object)`.
    Walk { object: SceneryRef },
}

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// `ClimbActionHandler.climb(player, new Animation(anim), Location(to))`.
    fn dm_climb(&mut self, player: &NodeHandle, anim: i32, to: [i32; 3]) -> Result<()>;
    /// `AgilityHandler.walk(player, course, start, end, animation, 0, null)`.
    fn dm_agility_walk(
        &mut self,
        player: &NodeHandle,
        course: i32,
        start: [i32; 3],
        end: [i32; 3],
        animation: Option<i32>,
    ) -> Result<()>;
    /// `player.getLocation()`'s coordinates.
    fn dm_player_location(&mut self, player: &NodeHandle) -> Result<[i32; 3]>;
    /// `RegionManager.getObject(Location(at))`.
    fn dm_region_object(&mut self, at: [i32; 3]) -> Result<Option<SceneryRef>>;
    /// `SceneryBuilder.replace(object, replacement, ticks)`.
    fn dm_replace(&mut self, object: &SceneryRef, with: Replacement, ticks: i32) -> Result<()>;
    /// `SceneryBuilder.remove(object)` (a null object answers false).
    fn dm_remove(&mut self, object: Option<&SceneryRef>) -> Result<()>;
    /// `SceneryBuilder.add(new Scenery(id, Location(at)))`.
    fn dm_add(&mut self, id: i32, at: [i32; 3]) -> Result<()>;
    /// `Pathfinder.find(player, Location(to)).walk(player)`.
    fn dm_path_walk(&mut self, player: &NodeHandle, to: [i32; 3]) -> Result<()>;
    /// `player.faceLocation(Location(at))`.
    fn dm_face_location(&mut self, player: &NodeHandle, at: [i32; 3]) -> Result<()>;
    /// `DoorActionHandler.getSecondDoor(object, player)`.
    fn dm_second_door(
        &mut self,
        object: &SceneryRef,
        player: &NodeHandle,
    ) -> Result<Option<SceneryRef>>;
    /// `GameWorld.getPulser().submit(pulse)`: [`pulse`] each tick from the
    /// next until it answers true (one with a player stops when it leaves).
    fn dm_submit_pulse(&mut self, player: &NodeHandle, pulse: ManorPulse) -> Result<()>;
    /// `player.getImpactHandler().manualHit(player, hit, NORMAL)`.
    fn dm_manual_hit(&mut self, player: &NodeHandle, hit: i32) -> Result<()>;
    /// `player.getExtension(LeverCacheExtension.class)`: its levers, or none.
    fn dm_lever_extension(&mut self, player: &NodeHandle) -> Result<Option<[bool; 6]>>;
    /// `player.addExtension(LeverCacheExtension.class, extension)`.
    fn dm_add_lever_extension(&mut self, player: &NodeHandle, levers: [bool; 6]) -> Result<()>;
    /// The extension's `levers` read (a field: nothing called; all false
    /// when the player has none).
    fn dm_levers(&mut self, player: &NodeHandle) -> Result<[bool; 6]>;
    /// The extension's `levers` written (a field: nothing called).
    fn dm_store_levers(&mut self, player: &NodeHandle, levers: [bool; 6]) -> Result<()>;
    /// `player.getSavedData().getQuestData().getDraynorLevers()`.
    fn dm_saved_levers(&mut self, player: &NodeHandle) -> Result<[bool; 6]>;
    /// The saved array written (in place: nothing called).
    fn dm_store_saved_levers(&mut self, player: &NodeHandle, levers: [bool; 6]) -> Result<()>;
    /// `ZoneBuilder.configure(new LeverZone())`: the zone registered over
    /// region 12440.
    fn dm_configure_lever_zone(&mut self) -> Result<()>;
}

fn message<H: content::Host>(host: &mut H, player: &NodeHandle, line: &str) -> Result<()> {
    let dispatch = d::Host::dispatch(host, player)?;
    dsl::Host::dispatch_message(host, dispatch, text(line))
}
fn holds<H: content::Host>(host: &mut H, player: &NodeHandle, id: i32) -> Result<bool> {
    let item = Tutors::constant_item(host, id, 1)?;
    content::Services::container_contains_item(host, player, Container::Inventory, &item)
}

/// DraynorManorPlugin's `newInstance(arg)`.
pub fn new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    for (id, key) in PUTS {
        Options::put_scenery_option_handler(host, id, key, CLASS)?;
    }
    Ok(())
}

/// DraynorManorPlugin's `getDestination(node, n)` of a scenery.
pub fn destination(id: i32) -> Option<[i32; 3]> {
    match id {
        155 => Some([3098, 3359, 0]),
        156 => Some([3098, 3358, 0]),
        160 => Some([3096, 3357, 0]),
        _ => None,
    }
}

/// DraynorManorPlugin's `handle(player, node, option)` on a scenery.
pub fn handle_scenery<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    scenery: &SceneryRef,
    _: &str,
) -> Result<bool> {
    match scenery.id {
        11498 => Host::dm_climb(host, player, CLIMB_UP_ANIM, UPSTAIRS)?,
        160 | 156 | 155 => bookcase(host, player, scenery)?,
        133 => Host::dm_climb(host, player, CLIMB_DOWN_ANIM, BASEMENT)?,
        134 | 135 => {
            if Host::dm_player_location(host, player)?[1] >= 3354 {
                message(host, player, "The doors won't open.")?;
                return Ok(true);
            }
            message(host, player, "The doors slam shut behind you.")?;
            Options::pip_handle_door(host, player, scenery)?;
            return Ok(true);
        }
        131 => {
            if !holds(host, player, KEY)? {
                message(host, player, "The door is locked.")?;
            } else {
                Wydin::wydin_autowalk_door(host, player, scenery)?;
            }
        }
        152 => {
            if !holds(host, player, SPADE)? {
                let interpreter = d::Host::interpreter(host, player)?.ok_or(Error::Null)?;
                let lines =
                    content::java_plugin::lines(&["I'm not looking through that with my hands!"]);
                let entity = Entity::Player(player.clone());
                interpreter.send_dialogues_for(
                    host,
                    Some(&entity),
                    F::or_unset(Some(F::Furious)),
                    &lines,
                )?;
                return Ok(true);
            }
            Rm::lock_player(host, player, 3)?;
            content::Services::animate(host, Actor::Player(player), Anim::new(DIG_ANIM))?;
            message(host, player, "You dig throug the compost...")?;
            if !holds(host, player, KEY)? {
                message(host, player, "... and find a small key.")?;
                let key = Tutors::constant_item(host, KEY, 1)?;
                if !content::Services::container_add(host, player, Container::Inventory, &key)? {
                    Ground::ground_create_player(host, player, &key)?;
                }
            } else {
                message(host, player, "... but you find nothing of interest.")?;
            }
        }
        153 => {
            Rm::lock_player(host, player, 3)?;
            content::Services::animate(host, Actor::Player(player), Anim::new(SEARCH_ANIM))?;
            let interpreter = d::Host::interpreter(host, player)?.ok_or(Error::Null)?;
            interpreter.open(host, FOUNTAIN_DIALOGUE, &[])?;
        }
        37703 => {
            let at = Host::dm_player_location(host, player)?;
            let dx = if Host::dm_player_location(host, player)?[0] <= 3085 {
                1
            } else {
                0
            };
            let [x, y, z] = scenery.at;
            Host::dm_agility_walk(host, player, 0, at, [x + dx, y, z], Some(SQUEEZE_ANIM))?;
        }
        _ => {}
    }
    Ok(true)
}

/// `handleBookCase(player, object)`.
fn bookcase<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    object: &SceneryRef,
) -> Result<()> {
    if Host::dm_region_object(host, [3097, 3359, 0])?.is_none()
        || Host::dm_region_object(host, [3097, 3358, 0])?.is_none()
    {
        return Ok(());
    }
    let at = Host::dm_player_location(host, player)?;
    let destination = if at[0] > 3096 {
        if Host::dm_player_location(host, player)?[1] >= 3359 {
            [3096, 3359, 0]
        } else {
            [3096, 3358, 0]
        }
    } else {
        if object.id != 160 {
            return Ok(());
        }
        if Host::dm_player_location(host, player)?[1] >= 3359 {
            [3098, 3359, 0]
        } else {
            [3098, 3358, 0]
        }
    };
    let pulse = if object.id == 160 {
        ManorPulse::BookcaseLever {
            object: *object,
            destination,
            counter: 0,
        }
    } else {
        ManorPulse::Bookcase {
            destination,
            count: 0,
        }
    };
    Host::dm_submit_pulse(host, player, pulse)
}

/// The secret door's two bookcases swapped out (opened) or back (closed).
fn bookcases<H: content::Host>(host: &mut H, open: bool) -> Result<()> {
    let (gone, put) = if open {
        (
            [[3097, 3359, 0], [3097, 3358, 0]],
            [(156, [3097, 3357, 0]), (157, [3097, 3360, 0])],
        )
    } else {
        (
            [[3097, 3360, 0], [3097, 3357, 0]],
            [(155, [3097, 3359, 0]), (156, [3097, 3358, 0])],
        )
    };
    for at in gone {
        let object = Host::dm_region_object(host, at)?;
        Host::dm_remove(host, object.as_ref())?;
    }
    for (id, at) in put {
        Host::dm_add(host, id, at)?;
    }
    Ok(())
}

/// `pulse()` of a [`ManorPulse`] (its counter advanced in place): true when
/// done.
pub fn pulse<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    pulse: &mut ManorPulse,
) -> Result<bool> {
    match pulse {
        ManorPulse::BookcaseLever {
            object,
            destination,
            counter,
        } => {
            let at = *counter;
            *counter += 1;
            match at {
                1 => {
                    message(host, player, "The lever opens the secret door!")?;
                    content::Services::animate(
                        host,
                        Actor::Player(player),
                        Anim::new(LEVER_ANIMATION),
                    )?;
                }
                2 => {
                    let with = Replacement {
                        id: 161,
                        rotation: None,
                        at: object.at,
                        charge: None,
                    };
                    Host::dm_replace(host, object, with, 6)?;
                }
                3 => Host::dm_path_walk(host, player, [3096, 3358, 0])?,
                4 => Host::dm_face_location(host, player, *destination)?,
                5 => bookcases(host, true)?,
                6 => {
                    let from = Host::dm_player_location(host, player)?;
                    Host::dm_agility_walk(host, player, -1, from, *destination, None)?;
                }
                8 => bookcases(host, false)?,
                _ => {}
            }
            // The original's pulse never answers true: it runs on.
            Ok(false)
        }
        ManorPulse::Bookcase { destination, count } => {
            match *count {
                0 => {
                    message(host, player, "You've found a secret door!")?;
                    bookcases(host, true)?;
                }
                1 => {
                    let from = Host::dm_player_location(host, player)?;
                    Host::dm_agility_walk(host, player, -1, from, *destination, None)?;
                }
                3 => bookcases(host, false)?,
                _ => {}
            }
            *count += 1;
            Ok(*count == 4)
        }
        ManorPulse::Pull { lever, up } => {
            update_configs(host, player)?;
            let name = ["A", "B", "C", "D", "E", "F"][*lever];
            let way = if *up { "down" } else { "up" };
            message(host, player, &format!("You pull lever {name} {way}."))?;
            message(host, player, "You hear a clunk.")?;
            Ok(true)
        }
        ManorPulse::Walk { object } => {
            // getWalkData() three times: the point, the rotations, the
            // destination.
            let (p, _, _) = walk_data(host, player)?;
            let (_, rotation, _) = walk_data(host, player)?;
            let (_, _, destination) = walk_data(host, player)?;
            let [dx, dy] = p;
            let opened = Replacement {
                id: object.id,
                rotation: Some(rotation[0]),
                at: [object.at[0] + dx, object.at[1] + dy, object.at[2]],
                charge: Some(88),
            };
            let second = Host::dm_second_door(host, object, player)?;
            Host::dm_replace(host, object, opened, 2)?;
            if let Some(second) = second {
                let opened = Replacement {
                    id: second.id,
                    rotation: Some(rotation[1]),
                    at: [second.at[0] + dx, second.at[1] + dy, second.at[2]],
                    charge: Some(88),
                };
                Host::dm_replace(host, &second, opened, 2)?;
            }
            let from = Host::dm_player_location(host, player)?;
            Host::dm_agility_walk(host, player, 0, from, destination, None)?;
            Ok(true)
        }
    }
}

// ErnestTheChickenPlugin.

/// ErnestTheChickenPlugin's `newInstance(arg)`: 11450's "open", each
/// lever's "pull" and "inspect", then the zone configured.
pub fn lever_new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    Options::put_scenery_option_handler(host, LEVER_DOOR, "option:open", LEVER_CLASS)?;
    for ids in LEVERS {
        for id in ids {
            Options::put_scenery_option_handler(host, id, "option:pull", LEVER_CLASS)?;
            Options::put_scenery_option_handler(host, id, "option:inspect", LEVER_CLASS)?;
        }
    }
    Host::dm_configure_lever_zone(host)
}

/// `LeverCacheExtension.extend(player)`: the player's levers (a new
/// extension's are all false).
fn extend<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<[bool; 6]> {
    if let Some(levers) = Host::dm_lever_extension(host, player)? {
        return Ok(levers);
    }
    let levers = [false; 6];
    Host::dm_add_lever_extension(host, player, levers)?;
    Ok(levers)
}

/// ErnestTheChickenPlugin's `handle(player, node, option)` on a scenery.
pub fn lever_handle_scenery<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    scenery: &SceneryRef,
    option: &str,
) -> Result<bool> {
    let mut levers = extend(host, player)?;
    let lever = lever_for(scenery.id);
    match option {
        "pull" => {
            // pull(lever, object): a null lever fails on its ordinal.
            let lever = lever.ok_or(Error::Null)?;
            let up = levers[lever];
            levers[lever] = !up;
            Host::dm_store_levers(host, player, levers)?;
            let anim = if !up { UP_ANIMATION } else { DOWN_ANIMATION };
            content::Services::animate(host, Actor::Player(player), Anim::new(anim))?;
            Host::dm_submit_pulse(host, player, ManorPulse::Pull { lever, up })?;
        }
        "inspect" => {
            let lever = lever.ok_or(Error::Null)?;
            let state = if levers[lever] { "up" } else { "down" };
            message(host, player, &format!("The lever is {state}."))?;
        }
        "open" => {
            Rm::lock_player(host, player, 4)?;
            Host::dm_submit_pulse(host, player, ManorPulse::Walk { object: *scenery })?;
        }
        _ => {}
    }
    Ok(true)
}

/// `updateConfigs()`: varps 33 and 668 from the levers, then `save()`.
pub fn update_configs<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<()> {
    let levers = extend_quiet(host, player)?;
    content::Services::set_varp(host, player, LEVER_CONFIG, lever_config(&levers), false)?;
    content::Services::set_varp(host, player, DOOR_CONFIG, door_config(&levers), false)?;
    save(host, player)
}

/// The extension a pulse or the zone holds (the original's captured
/// `this`): the player's.
fn extend_quiet<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<[bool; 6]> {
    Host::dm_levers(host, player)
}

/// `save()`: each down lever written down in the saved array.
pub fn save<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<()> {
    let levers = extend_quiet(host, player)?;
    for (index, &up) in levers.iter().enumerate() {
        if !up {
            let mut saved = Host::dm_saved_levers(host, player)?;
            saved[index] = false;
            Host::dm_store_saved_levers(host, player, saved)?;
        }
    }
    Ok(())
}

/// `read()`: the levers from the saved array, then `updateConfigs()`.
pub fn read<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<()> {
    let mut levers = extend_quiet(host, player)?;
    for (i, lever) in levers.iter_mut().enumerate() {
        *lever = Host::dm_saved_levers(host, player)?[i];
    }
    Host::dm_store_levers(host, player, levers)?;
    update_configs(host, player)
}

/// LeverZone's `enter(entity)` for a player: the extension, then `read()`.
pub fn zone_enter<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<bool> {
    extend(host, player)?;
    read(host, player)?;
    Ok(true)
}

/// LeverZone's `leave(entity, logout)` for a player: the extension, then
/// `save()`.
pub fn zone_leave<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<bool> {
    extend(host, player)?;
    save(host, player)?;
    Ok(true)
}

/// `calculateLeverConfig()`.
pub fn lever_config(levers: &[bool; 6]) -> i32 {
    let mut value = 0;
    for (i, &up) in levers.iter().enumerate() {
        if !up {
            // Math.pow(2, i + 1) added to an int.
            value += 1 << (i + 1);
        }
    }
    value
}

/// `calculateDoorConfig()`, branch for branch.
pub fn door_config(levers: &[bool; 6]) -> i32 {
    let up = |l: usize| levers[l];
    let down_count = levers.iter().filter(|&&u| !u).count();
    let mut value: i32 = 0;
    for (i, &is_up) in levers.iter().enumerate() {
        let lever = i;
        if down_count == 0 || down_count == 1 && !up(B) && lever == B && levers[0] {
            value = 0;
            break;
        }
        if down_count == 1 && !up(A) {
            return 4;
        }
        if down_count == 1 && !up(D) {
            return 328;
        }
        if down_count == 2 && !up(D) && !up(E) {
            return 290;
        }
        if down_count == 2 && !up(D) && !up(LF) {
            return 64;
        }
        if down_count == 3 && !up(LF) && !up(D) && !up(C) && up(A) {
            return 306;
        }
        if down_count == 3 && !up(E) && !up(D) && !up(C) && up(LF) {
            return 64;
        }
        if down_count == 5 && !up(LF) && !up(D) && !up(C) && !up(A) && !up(B) {
            return 304;
        }
        if !up(LF) && !up(D) && !up(C) && up(E) && lever == A {
            return 306;
        }
        if !up(LF) && !up(D) && !up(C) && up(E) && up(A) && !up(B) {
            return 304;
        }
        if !up(LF) && !up(D) && !up(C) && up(E) && !up(A) && !up(B) {
            return 304;
        }
        if down_count == 4 && !up(D) && !up(C) && !up(A) && !up(B) {
            return 264;
        }
        if down_count == 3 && !up(D) && !up(LF) && !up(E) {
            return 3;
        }
        if down_count == 2 && !up(E) && !up(LF) && up(D) {
            return 1;
        }
        if down_count == 4 && !up(D) && !up(LF) && !up(E) && !up(C) {
            return 19;
        }
        if down_count == 3 && !up(E) && !up(D) && !up(C) {
            return 306;
        }
        if down_count == 3 && up(E) && !up(D) && !up(C) && !up(LF) {
            return 306;
        }
        if down_count == 2 && !up(B) && !up(D) {
            return 64;
        }
        if down_count == 2 && !up(A) && !up(D) {
            return 328;
        }
        if lever == A && is_up && !up(B) {
            value -= 132;
            continue;
        } else if lever == B && is_up && !up(A) {
            value -= 64;
            continue;
        }
        if !is_up {
            match lever {
                A => value += 4,
                B => value += 128,
                D => value += 264,
                C => value -= 132,
                LF => value -= 38,
                E => value -= 287,
                _ => {}
            }
        }
    }
    value
}

/// `getWalkData()`: the doors' offset, rotations and destination by the
/// player's tile.
fn walk_data<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
) -> Result<([i32; 2], [i32; 2], [i32; 3])> {
    let x = Host::dm_player_location(host, player)?[0];
    let y = Host::dm_player_location(host, player)?[1];
    const W: [i32; 2] = [-1, 0];
    const N: [i32; 2] = [0, 1];
    let data = match (x, y) {
        (3108, 9757) => Some((W, [2, 0], [3108, 9759, 0])),
        (3108, 9759) => Some((W, [2, 0], [3108, 9757, 0])),
        (3106, 9760) => Some((N, [3, 0], [3104, 9760, 0])),
        (3104, 9760) => Some((N, [3, 0], [3106, 9760, 0])),
        (3104, 9765) => Some((N, [3, 0], [3106, 9765, 0])),
        (3106, 9765) => Some((N, [3, 0], [3104, 9765, 0])),
        (3102, 9764) => Some((W, [2, 0], [3102, 9762, 0])),
        (3102, 9762) => Some((W, [2, 0], [3102, 9764, 0])),
        (3102, 9759) => Some((W, [2, 0], [3102, 9757, 0])),
        (3102, 9757) => Some((W, [2, 0], [3102, 9759, 0])),
        (3101, 9760) => Some((N, [3, 0], [3099, 9760, 0])),
        (3099, 9760) => Some((N, [3, 0], [3101, 9760, 0])),
        (3101, 9765) => Some((N, [3, 0], [3099, 9765, 0])),
        (3099, 9765) => Some((N, [3, 0], [3101, 9765, 0])),
        (3097, 9762) => Some((W, [2, 0], [3097, 9764, 0])),
        (3097, 9764) => Some((W, [2, 0], [3097, 9762, 0])),
        (3101, 9755) => Some((N, [3, 0], [3099, 9755, 0])),
        (3099, 9755) => Some((N, [3, 0], [3101, 9755, 0])),
        _ => None,
    };
    match data {
        Some(d) => Ok(d),
        // `new Object[] { new Point(0, 0), new int[] { 0, 0 }, player.getLocation() }`.
        None => Ok(([0, 0], [0, 0], Host::dm_player_location(host, player)?)),
    }
}

/// ErnestTheChickenPlugin's `getDestination(node, n)` of a scenery at `at`
/// for a player at `from`.
pub fn lever_destination(at: [i32; 3], from: [i32; 3]) -> Option<[i32; 3]> {
    let (x, y) = (from[0], from[1]);
    let pick = |cond: bool, a: [i32; 3], b: [i32; 3]| Some(if cond { a } else { b });
    match at {
        [3108, 9758, 0] => pick(y <= 9757, [3108, 9757, 0], [3108, 9759, 0]),
        [3105, 9760, 0] => pick(x >= 3105, [3106, 9760, 0], [3104, 9760, 0]),
        [3105, 9765, 0] => pick(x >= 3106, [3106, 9765, 0], [3104, 9765, 0]),
        [3102, 9763, 0] => pick(y >= 9764, [3102, 9764, 0], [3102, 9762, 0]),
        [3102, 9758, 0] => pick(y >= 9759, [3102, 9759, 0], [3102, 9757, 0]),
        [3100, 9760, 0] => pick(x >= 3100, [3101, 9760, 0], [3099, 9760, 0]),
        [3100, 9765, 0] => pick(x >= 3100, [3101, 9765, 0], [3099, 9765, 0]),
        [3097, 9763, 0] => pick(y <= 9763, [3097, 9762, 0], [3097, 9764, 0]),
        [3100, 9755, 0] => pick(x >= 3100, [3101, 9755, 0], [3099, 9755, 0]),
        _ => None,
    }
}

/// `handle(player, node, option)` of an NPC: neither plugin puts an NPC
/// handler (the `(Scenery) node` cast fails).
pub fn handle_npc<H: content::Host>(
    _: &mut H,
    _: &NodeHandle,
    _: &H::Npc,
    _: &str,
) -> Result<bool> {
    Err(Error::Cast)
}
