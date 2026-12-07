//! StileShortcut and the grapple shortcuts (`shortcuts/grapple`): the
//! agility InteractionListeners, ported from the pinned
//! `content/global/skill/agility/shortcuts/StileShortcut.kt` and
//! `shortcuts/grapple/*.kt` (AbstractGrappleShortcut, AbstractOneWayGrapple,
//! AbstractTwoWayGrapple, AlKharidGrapple, CatherbyGrappleShortcut,
//! FaladorGrapple, KaramjaGrapple, WallGrappleInterface, WaterOrbGrapple,
//! YanilleGrapple) with `core/api/utils/Vector.kt`'s `betweenLocs` and
//! `toDirection`. Checked by the agility corpus (`fixtures/agility`).
//!
//! Each class is one listener object ([`Instance`]): the two-way grapples
//! keep the side the last click chose (`direction`, `startLoc`, `endLoc`,
//! `grappleScenery`) on the object, shared by every player, and the wall
//! grapples' WallGrappleInterfaceImpl keeps its `tab`; both are kept.
//! Every call outside these classes is a [`Host`] method.
use crate::world::agility::{Result, Scenery};
use crate::world::agility_shortcuts::{FALADOR, SEERS_VILLAGE, ShortcutHost, direction_of, step};
use crate::world::force_movement::{Direction, Location};

/// `DiaryType.KARAMJA`.
pub const KARAMJA: usize = 0;
/// `Skills.STRENGTH`, `Skills.RANGE`, `Skills.AGILITY`.
pub const STRENGTH: i32 = 2;
pub const RANGE: i32 = 4;
pub const AGILITY: i32 = 16;
/// `Items.MITH_GRAPPLE_9419`.
pub const MITH_GRAPPLE: i32 = 9419;
/// AbstractGrappleShortcut's `VALID_CROSSBOWS`.
pub const VALID_CROSSBOWS: [i32; 4] = [9181, 9183, 9185, 8880];
/// StileShortcut's `ids`.
pub const STILE_IDS: [i32; 12] = [
    993, 3730, 7527, 12982, 19222, 22302, 29460, 33842, 34776, 39508, 39509, 39510,
];
/// StileShortcut's `FALCONRY_STILE`.
pub const FALCONRY_STILE: i32 = 19222;

/// The listener classes, as the class scan names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Stile,
    AlKharid,
    Catherby,
    FaladorNorth,
    FaladorSouth,
    Karamja,
    WaterOrb,
    Yanille,
}

impl Class {
    pub const ALL: [Self; 8] = [
        Self::Stile,
        Self::AlKharid,
        Self::Catherby,
        Self::FaladorNorth,
        Self::FaladorSouth,
        Self::Karamja,
        Self::WaterOrb,
        Self::Yanille,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Stile => "content.global.skill.agility.shortcuts.StileShortcut",
            Self::AlKharid => "content.global.skill.agility.shortcuts.grapple.AlKharidGrapple",
            Self::Catherby => {
                "content.global.skill.agility.shortcuts.grapple.CatherbyGrappleShortcut"
            }
            Self::FaladorNorth => {
                "content.global.skill.agility.shortcuts.grapple.FaladorGrappleNorth"
            }
            Self::FaladorSouth => {
                "content.global.skill.agility.shortcuts.grapple.FaladorGrappleSouth"
            }
            Self::Karamja => "content.global.skill.agility.shortcuts.grapple.KaramjaGrapple",
            Self::WaterOrb => "content.global.skill.agility.shortcuts.grapple.WaterOrbGrapple",
            Self::Yanille => "content.global.skill.agility.shortcuts.grapple.YanilleGrapple",
        }
    }
    pub fn by_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }
    /// `REQUIREMENTS` in its HashMap's iteration order (a table of eight:
    /// Agility's 16 in bucket 0, then Strength, then Ranged).
    fn requirements(self) -> [(i32, i32); 3] {
        let (agility, range, strength) = match self {
            Self::Stile => (0, 0, 0),
            Self::AlKharid => (8, 37, 19),
            Self::Catherby => (32, 35, 35),
            Self::FaladorNorth | Self::FaladorSouth | Self::Yanille => (11, 19, 37),
            Self::Karamja => (53, 42, 21),
            Self::WaterOrb => (36, 39, 22),
        };
        [(AGILITY, agility), (STRENGTH, strength), (RANGE, range)]
    }
    /// `grappleStartLocation` and `grappleEndLocation`.
    fn locations(self) -> (Location, Location) {
        match self {
            Self::Stile => ([0, 0, 0], [0, 0, 0]),
            Self::AlKharid => ([3246, 3179, 0], [3259, 3179, 0]),
            Self::Catherby => ([2866, 3429, 0], [2869, 3430, 0]),
            Self::FaladorNorth => ([3033, 3390, 0], [3033, 3389, 1]),
            Self::FaladorSouth => ([3032, 3388, 0], [3032, 3389, 1]),
            Self::Karamja => ([2874, 3127, 0], [2874, 3142, 0]),
            Self::WaterOrb => ([2841, 3427, 0], [2841, 3433, 0]),
            Self::Yanille => ([2556, 3072, 0], [2556, 3073, 1]),
        }
    }
    /// `animation` (its id) and `animationDuration`.
    fn animation(self) -> (i32, i32) {
        match self {
            Self::AlKharid | Self::Karamja | Self::WaterOrb => (4230, 9),
            Self::Catherby | Self::Yanille => (4455, 9),
            Self::FaladorNorth | Self::FaladorSouth => (4455, 14),
            Self::Stile => (0, 0),
        }
    }
    /// The handlers `defineListeners` registers: the id, the option and
    /// the handler.
    pub fn handlers(self) -> &'static [(i32, &'static str, Handler)] {
        match self {
            Self::Stile => &[],
            Self::AlKharid => &[(17068, "grapple", Handler::Grapple)],
            Self::Catherby => &[(17042, "grapple", Handler::Grapple)],
            Self::FaladorNorth => &[
                (17049, "grapple", Handler::Grapple),
                (17051, "jump", Handler::Jump),
            ],
            Self::FaladorSouth => &[
                (17050, "grapple", Handler::Grapple),
                (17052, "jump", Handler::Jump),
            ],
            Self::Karamja => &[(17074, "grapple", Handler::Grapple)],
            Self::WaterOrb => &[(17062, "grapple", Handler::Grapple)],
            Self::Yanille => &[
                (17047, "grapple", Handler::Grapple),
                (17048, "jump", Handler::Jump),
            ],
        }
    }
}

/// A handler a listener registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handler {
    /// StileShortcut's "climb-over".
    Stile,
    /// StileShortcut's destination override.
    StileDest,
    /// A grapple's "grapple".
    Grapple,
    /// A wall grapple's "jump".
    Jump,
}

impl Handler {
    /// The Kotlin lambda's class suffix.
    pub fn lambda(self, class: Class) -> &'static str {
        match (self, class) {
            (Self::StileDest, _) | (Self::Jump, _) => "$defineListeners$2",
            _ => "$defineListeners$1",
        }
    }
}

/// How a registration was made: `on(id, ...)`, `on(ids, ...)` or
/// `setDest(type, ids, ...)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listen {
    On,
    OnIds,
    DestIds,
}
impl Listen {
    pub fn name(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::OnIds => "on_ids",
            Self::DestIds => "dest_ids",
        }
    }
}

/// A queued script's lambda and what it captured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    /// StileShortcut's: the object's id, `endLoc` and `direction`.
    Stile {
        id: i32,
        end: Location,
        direction: Direction,
    },
    /// AbstractGrappleShortcut.grapple's: the class's `animation(stage)`.
    Grapple(Class),
    /// WallGrappleInterfaceImpl.jump's: the destination.
    Jump(Location),
}
impl Script {
    /// The Kotlin lambda's class.
    pub fn lambda(self) -> &'static str {
        match self {
            Self::Stile { .. } => {
                "content.global.skill.agility.shortcuts.StileShortcut$defineListeners$1$1"
            }
            Self::Grapple(_) => {
                "content.global.skill.agility.shortcuts.grapple.AbstractGrappleShortcut$grapple$1"
            }
            Self::Jump(_) => {
                "content.global.skill.agility.shortcuts.grapple.WallGrappleInterfaceImpl$jump$1"
            }
        }
    }
}

/// One listener object's fields.
#[derive(Clone, Debug, PartialEq)]
pub struct Instance {
    pub class: Class,
    /// AbstractTwoWayGrapple's `direction`, `startLoc` and `endLoc`.
    pub direction: Option<Direction>,
    pub start: Option<Location>,
    pub end: Option<Location>,
    /// `grappleScenery` (`getScenery` answers, `None` a null).
    pub scenery: Vec<Option<Scenery>>,
    /// WallGrappleInterfaceImpl's `tab`.
    pub tab: Option<i32>,
}

/// `QueueStrength.SOFT` is the only strength these classes queue with.
pub trait Host: ShortcutHost {
    /// InteractionListener `on`/`setDest`: one registration.
    fn listen(
        &mut self,
        kind: Listen,
        class: Class,
        ids: &[i32],
        options: &[&str],
        handler: Handler,
    ) -> Result<()>;
    /// InteractionListener `flagInstant()`.
    fn flag_instant(&mut self, class: Class) -> Result<()>;
    /// `walkingQueue.addPath(x, y)`: the queue's own `runDisabled`.
    fn add_path_own(&mut self, x: i32, y: i32) -> Result<()>;
    /// ContentAPI `animationCycles(id)`.
    fn animation_cycles(&mut self, id: i32) -> Result<i32>;
    /// ContentAPI `forceMove(player, start, dest, startArrive, destArrive,
    /// dir, anim)` with no callback.
    #[allow(clippy::too_many_arguments)]
    fn force_move(
        &mut self,
        start: Location,
        dest: Location,
        start_arrive: i32,
        dest_arrive: i32,
        dir: Option<Direction>,
        anim: i32,
    ) -> Result<()>;
    /// ContentAPI `queueScript(player, delay, QueueStrength.SOFT) { ... }`.
    fn queue_listener_script(&mut self, delay: i32, script: Script) -> Result<()>;
    /// `ActivityManager.start(player, name, login)`.
    fn activity_start(&mut self, name: &str, login: bool) -> Result<bool>;
    /// `ActivityManager.getActivity(name).leave(player, logout)`.
    fn activity_leave(&mut self, name: &str, logout: bool) -> Result<bool>;
    /// ContentAPI `inEquipment(player, id, amount)`.
    fn in_equipment(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `anyInEquipment(player, ids...)`.
    fn any_in_equipment(&mut self, ids: &[i32]) -> Result<bool>;
    /// ContentAPI `hasLevelDyn(player, skill, level)`.
    fn has_level_dyn(&mut self, skill: i32, level: i32) -> Result<bool>;
    /// ContentAPI `inBorders(player, swX, swY, neX, neY)`.
    fn in_borders(&mut self, sw_x: i32, sw_y: i32, ne_x: i32, ne_y: i32) -> Result<bool>;
    /// ContentAPI `forceWalk(player, dest, type)`.
    fn api_force_walk(&mut self, dest: Location, kind: &str) -> Result<()>;
    /// ContentAPI `sendDialogue(player, message)`.
    fn api_dialogue(&mut self, message: &str) -> Result<()>;
    /// ContentAPI `sendDialogueLines(player, lines...)`.
    fn dialogue_lines(&mut self, lines: &[String]) -> Result<()>;
    /// ContentAPI `replaceScenery(toReplace, with, forTicks)`.
    fn replace_scenery(&mut self, scenery: Scenery, with: i32, ticks: i32) -> Result<()>;
    /// ContentAPI `face(player, location)` (duration -1: `faceLocation`).
    fn api_face(&mut self, at: Location, duration: i32) -> Result<()>;
    /// ContentAPI `visualize(player, Animation(id), Graphics(gfx, height))`.
    fn visualize(&mut self, animation: i32, graphics: i32, height: i32) -> Result<()>;
    /// ContentAPI `getScenery(location)`.
    fn get_scenery(&mut self, at: Location) -> Result<Option<Scenery>>;
    /// `interfaceManager.getSingleTab()`: its component id.
    fn single_tab(&mut self) -> Result<Option<i32>>;
    /// `interfaceManager.openOverlay(Component(id))`.
    fn open_overlay(&mut self, id: i32) -> Result<()>;
    /// `PacketRepository.send(MinimapState, MinimapStateContext(player, state))`.
    fn minimap_state(&mut self, state: i32) -> Result<()>;
    /// `interfaceManager.removeTabs(tabs...)`.
    fn remove_tabs(&mut self, tabs: &[i32]) -> Result<()>;
    /// `interfaceManager.restoreTabs()`.
    fn restore_tabs(&mut self) -> Result<()>;
    /// `interfaceManager.openTab(component)`.
    fn open_tab(&mut self, id: i32) -> Result<()>;
    /// ContentAPI `closeOverlay(player)`.
    fn close_overlay(&mut self) -> Result<()>;
    /// ContentAPI `closeInterface(player)`.
    fn close_interface(&mut self) -> Result<()>;
    /// `println(text)`.
    fn print(&mut self, text: &str) -> Result<()>;
}

/// The class's construction (its property initializers): the instance.
pub fn construct<H: Host + ?Sized>(h: &mut H, class: Class) -> Result<Instance> {
    let scenery = match class {
        Class::Catherby => vec![h.get_scenery([2869, 3429, 0])?],
        Class::WaterOrb => vec![
            h.get_scenery([2841, 3426, 0])?,
            h.get_scenery([2841, 3434, 0])?,
        ],
        _ => Vec::new(),
    };
    Ok(Instance {
        class,
        direction: None,
        start: None,
        end: None,
        scenery,
        tab: None,
    })
}

/// `defineListeners()`.
pub fn define_listeners<H: Host + ?Sized>(h: &mut H, class: Class) -> Result<()> {
    if class == Class::Stile {
        h.listen(
            Listen::OnIds,
            class,
            &STILE_IDS,
            &["climb-over"],
            Handler::Stile,
        )?;
        return h.listen(
            Listen::DestIds,
            class,
            &STILE_IDS,
            &["climb-over"],
            Handler::StileDest,
        );
    }
    if class != Class::Yanille {
        h.flag_instant(class)?;
    }
    for &(id, option, handler) in class.handlers() {
        h.listen(Listen::On, class, &[id], &[option], handler)?;
    }
    Ok(())
}

/// `Location.transform(direction, steps)`.
fn transform_dir(l: Location, d: Direction, steps: i32) -> Location {
    let (x, y) = step(d);
    [l[0] + x * steps, l[1] + y * steps, l[2]]
}

/// `Vector.betweenLocs(from, to).toDirection()`.
pub fn vector_direction(from: Location, to: Location) -> Direction {
    let (x, y) = (f64::from(to[0] - from[0]), f64::from(to[1] - from[1]));
    let magnitude = (x.powf(2.0) + y.powf(2.0)).sqrt();
    let (nx, ny) = (x / magnitude, y / magnitude);
    if nx >= 0.85 {
        return Direction::East;
    } else if nx <= -0.85 {
        return Direction::West;
    }
    if ny > 0.0 {
        if ny >= 0.85 {
            return Direction::North;
        }
        if nx > 0.0 {
            Direction::NorthEast
        } else {
            Direction::NorthWest
        }
    } else {
        if ny <= -0.85 {
            return Direction::South;
        }
        if nx > 0.0 {
            Direction::SouthEast
        } else {
            Direction::SouthWest
        }
    }
}

/// StileShortcut's destination override: `getInteractLocation(e.location,
/// n.location, getOrientation(n.direction))`.
pub fn stile_destination<H: Host + ?Sized>(
    h: &mut H,
    scenery: Scenery,
    rotation: i32,
) -> Result<Location> {
    let p = h.player_location()?;
    let s = scenery.location;
    let horizontal = matches!(direction_of(rotation)?, Direction::East | Direction::West);
    Ok(if horizontal {
        if p[0] <= s[0] {
            [s[0] - 1, s[1], s[2]]
        } else {
            [s[0] + 2, s[1], s[2]]
        }
    } else if p[1] <= s[1] {
        [s[0], s[1] - 1, s[2]]
    } else {
        [s[0], s[1] + 2, s[2]]
    })
}

/// A handler on its scenery: `true` as the lambdas answer.
pub fn handle<H: Host + ?Sized>(
    h: &mut H,
    instance: &mut Instance,
    handler: Handler,
    scenery: Scenery,
) -> Result<bool> {
    match handler {
        Handler::Stile => stile(h, scenery),
        Handler::StileDest => Err(crate::world::agility::Error::Binding(
            "a destination override run as a handler".into(),
        )),
        Handler::Grapple => grapple_option(h, instance),
        Handler::Jump => {
            let destination = match instance.class {
                Class::Yanille => {
                    set_start_end_side(h, instance, 0)?;
                    instance.start.ok_or(crate::world::agility::Error::Null)?
                }
                class => class.locations().0,
            };
            jump(h, destination)
        }
    }
}

fn stile<H: Host + ?Sized>(h: &mut H, scenery: Scenery) -> Result<bool> {
    let at = h.player_location()?;
    let direction = vector_direction(at, scenery.location);
    let start = transform_dir(h.player_location()?, direction, 1);
    let end = transform_dir(h.player_location()?, direction, 2);
    h.close_all_interfaces()?;
    h.walking_reset()?;
    h.add_path_own(start[0], start[1])?;
    let cycles = h.animation_cycles(839)?;
    h.force_move(start, end, 0, cycles, Some(direction), 839)?;
    h.queue_listener_script(
        5,
        Script::Stile {
            id: scenery.id,
            end,
            direction,
        },
    )?;
    Ok(true)
}

/// A queued script's body at `stage`.
pub fn script<H: Host + ?Sized>(
    h: &mut H,
    instance: Option<&mut Instance>,
    script: Script,
    stage: i32,
) -> Result<bool> {
    match script {
        Script::Stile { id, end, direction } => {
            let to = transform_dir(end, direction, 1);
            h.walking_reset()?;
            h.add_path_own(to[0], to[1])?;
            if id == FALCONRY_STILE {
                if end[1] == 3619 {
                    h.activity_start("falconry", false)?;
                } else {
                    h.activity_leave("falconry", false)?;
                }
            }
            h.stop_executing()
        }
        Script::Grapple(_) => {
            let instance = instance.ok_or_else(|| {
                crate::world::agility::Error::Binding(
                    "a grapple script without its listener".into(),
                )
            })?;
            if animation(h, instance, stage)? {
                h.stop_executing()
            } else {
                h.delay_script(1)
            }
        }
        Script::Jump(destination) => {
            match stage {
                1 => h.player_animate(7268)?,
                2 => {
                    h.teleport(destination)?;
                    return h.stop_executing();
                }
                _ => {}
            }
            h.delay_script(1)
        }
    }
}

/// The grapple's "grapple" lambda.
fn grapple_option<H: Host + ?Sized>(h: &mut H, instance: &mut Instance) -> Result<bool> {
    let class = instance.class;
    let (start, range) = match class {
        Class::AlKharid => {
            set_start_end_side(h, instance, 5)?;
            (instance.start.ok_or(crate::world::agility::Error::Null)?, 2)
        }
        Class::Karamja => {
            set_start_end_side(h, instance, 5)?;
            (instance.start.ok_or(crate::world::agility::Error::Null)?, 1)
        }
        Class::Yanille => {
            set_start_end_side(h, instance, 0)?;
            (instance.start.ok_or(crate::world::agility::Error::Null)?, 4)
        }
        Class::Catherby | Class::WaterOrb => (class.locations().0, 1),
        _ => (class.locations().0, 4),
    };
    if !can_grapple(h, class, start, range)? {
        return Ok(true);
    }
    // grapple(player, message): `message` is always null.
    h.close_all_interfaces()?;
    h.lock_for(class.animation().1)?;
    h.queue_listener_script(1, Script::Grapple(class))?;
    Ok(true)
}

/// `isPlayerInRangeToGrapple(player, startLoc, range)`.
fn in_range<H: Host + ?Sized>(h: &mut H, class: Class, s: Location, range: i32) -> Result<bool> {
    match class {
        Class::FaladorNorth => h.in_borders(s[0] - range, s[1], s[0] + range, s[1] + 2),
        Class::FaladorSouth | Class::Yanille => {
            h.in_borders(s[0] - range, s[1], s[0] + range, s[1] - 2)
        }
        _ => h.in_borders(s[0] - range, s[1] - range, s[0] + range, s[1] + range),
    }
}

/// AbstractGrappleShortcut.canGrapple.
fn can_grapple<H: Host + ?Sized>(
    h: &mut H,
    class: Class,
    start: Location,
    range: i32,
) -> Result<bool> {
    if in_range(h, class, start, range)? {
        h.api_force_walk(start, "smart")?;
    } else {
        h.api_message("Nothing interesting happens.")?;
        return Ok(false);
    }
    if !(h.in_equipment(MITH_GRAPPLE, 1)? && h.any_in_equipment(&VALID_CROSSBOWS)?) {
        h.api_dialogue("You need a Mithril crossbow and a Mithril grapple in order to do this.")?;
        return Ok(false);
    }
    let requirements = class.requirements();
    for (skill, level) in requirements {
        if !h.has_level_dyn(skill, level)? {
            let need = |skill: i32| {
                requirements
                    .iter()
                    .find(|r| r.0 == skill)
                    .map_or(0, |r| r.1)
            };
            let lines = [
                format!(
                    "You need at least {} Agility, {} Ranged,",
                    need(AGILITY),
                    need(RANGE)
                ),
                format!("and {} Strength to use this shortcut.", need(STRENGTH)),
            ];
            h.dialogue_lines(&lines)?;
            return Ok(false);
        }
    }
    Ok(true)
}

/// The two-way grapples' `setStartEndSide(player, margin)`.
fn set_start_end_side<H: Host + ?Sized>(
    h: &mut H,
    instance: &mut Instance,
    margin: i32,
) -> Result<()> {
    let (start, end) = instance.class.locations();
    match instance.class {
        Class::AlKharid => {
            let (direction, from, to) = if h.player_location()?[0] < start[0] + margin {
                (Direction::East, start, end)
            } else {
                (Direction::West, end, start)
            };
            instance.direction = Some(direction);
            instance.start = Some(from);
            instance.end = Some(to);
            let lumbridge = h.get_scenery([3244, 3179, 0])?;
            let al_kharid = h.get_scenery([3260, 3178, 0])?;
            let raft = h.get_scenery([3252, 3179, 0])?;
            instance.scenery = if direction == Direction::East {
                vec![lumbridge, al_kharid, raft]
            } else {
                vec![al_kharid, lumbridge, raft]
            };
        }
        Class::Karamja => {
            let (direction, from, to) = if h.player_location()?[1] > end[1] - margin {
                (Direction::South, end, start)
            } else {
                (Direction::North, start, end)
            };
            instance.direction = Some(direction);
            instance.start = Some(from);
            instance.end = Some(to);
            let island = h.get_scenery([2873, 3134, 0])?;
            // Both branches name the same two trees.
            let north = h.get_scenery([2874, 3144, 0])?;
            let south = h.get_scenery([2873, 3125, 0])?;
            instance.scenery = vec![north, south, island];
        }
        Class::Yanille => {
            if h.player_location()?[1] > 3073 {
                instance.start = Some([2556, 3075, 0]);
                instance.end = Some([2556, 3074, 1]);
            } else {
                instance.start = Some([2556, 3072, 0]);
                instance.end = Some([2556, 3073, 1]);
            }
        }
        _ => {}
    }
    Ok(())
}

/// The class's `animation(stage, player)`: `true` once the player is across.
fn animation<H: Host + ?Sized>(h: &mut H, instance: &mut Instance, stage: i32) -> Result<bool> {
    let class = instance.class;
    let (anim, duration) = class.animation();
    let null = || crate::world::agility::Error::Null;
    match class {
        Class::FaladorNorth | Class::FaladorSouth | Class::Yanille => {
            let end = if class == Class::Yanille {
                instance.end
            } else {
                Some(class.locations().1)
            };
            match stage {
                1 => {
                    h.face_location(end.ok_or_else(null)?)?;
                    h.visualize(anim, 760, 100)?;
                }
                8 => fade_to_black(h, instance)?,
                13 => {
                    h.teleport(end.ok_or_else(null)?)?;
                }
                14 => {
                    show_game(h, instance)?;
                    h.unlock(h.player())?;
                    update_diary(h, class)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        _ => {
            let end = match class {
                Class::AlKharid | Class::Karamja => instance.end,
                _ => Some(class.locations().1),
            };
            if stage == 1 {
                h.api_face(end.ok_or_else(null)?, -1)?;
                h.player_animate(anim)?;
            } else if stage == 5 {
                for target in instance.scenery.clone() {
                    let target = target.ok_or_else(null)?;
                    if class == Class::AlKharid && target.id == 17068 {
                        // The raft.
                        continue;
                    }
                    h.replace_scenery(target, target.id + 1, 10)?;
                }
            } else if stage == 5 + duration {
                h.teleport(end.ok_or_else(null)?)?;
            } else if stage == 5 + duration + 1 {
                h.unlock(h.player())?;
                update_diary(h, class)?;
                return Ok(true);
            }
            Ok(false)
        }
    }
}

/// `updateDiary(player)`.
fn update_diary<H: Host + ?Sized>(h: &mut H, class: Class) -> Result<bool> {
    match class {
        Class::FaladorNorth | Class::FaladorSouth => h.diary_finish(FALADOR, 1, 2)?,
        Class::Karamja => h.diary_finish(KARAMJA, 2, 6)?,
        Class::WaterOrb => h.diary_finish(SEERS_VILLAGE, 2, 10)?,
        _ => return Ok(false),
    }
    Ok(true)
}

/// WallGrappleInterfaceImpl.jump.
fn jump<H: Host + ?Sized>(h: &mut H, destination: Location) -> Result<bool> {
    h.close_all_interfaces()?;
    h.api_force_walk(destination, "smart")?;
    h.api_face(destination, -1)?;
    h.queue_listener_script(1, Script::Jump(destination))?;
    Ok(true)
}

/// WallGrappleInterfaceImpl.fadeToBlack.
fn fade_to_black<H: Host + ?Sized>(h: &mut H, instance: &mut Instance) -> Result<()> {
    instance.tab = h.single_tab()?;
    h.open_overlay(115)?;
    h.minimap_state(2)?;
    h.remove_tabs(&[0, 1, 2, 3, 4, 5, 6, 11, 12])?;
    if instance.tab.is_none() {
        h.print("Panic")?;
    }
    Ok(())
}

/// WallGrappleInterfaceImpl.showGame.
fn show_game<H: Host + ?Sized>(h: &mut H, instance: &mut Instance) -> Result<()> {
    h.restore_tabs()?;
    if let Some(tab) = instance.tab {
        h.open_tab(tab)?;
    }
    h.minimap_state(0)?;
    h.close_overlay()?;
    h.close_interface()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zero_vector_points_south_west_as_its_nan_comparisons_give() {
        assert_eq!(vector_direction([1, 1, 0], [1, 1, 0]), Direction::SouthWest);
        assert_eq!(vector_direction([1, 1, 0], [3, 1, 0]), Direction::East);
        assert_eq!(vector_direction([1, 1, 0], [2, 2, 0]), Direction::NorthEast);
        assert_eq!(vector_direction([1, 1, 0], [1, 0, 0]), Direction::South);
    }

    #[test]
    fn the_requirements_iterate_in_their_hash_map_order() {
        assert_eq!(
            Class::Karamja.requirements(),
            [(AGILITY, 53), (STRENGTH, 21), (RANGE, 42)]
        );
    }
}
