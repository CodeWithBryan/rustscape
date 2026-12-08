//! The werewolf agility course and the skullball course under Canifis,
//! ported from the pinned `content/region/morytania/werewolfagility/
//! AgilityCourse.kt` (an InteractionListener and MapArea: the trapdoor and
//! ladder, the stepping stones, hurdles, pipes, skull slopes and the
//! death-slide zip line, the zip line area's logout) and
//! `SkullballCourse.kt` (SkullballCourse, the goals' MapArea, and
//! SkullballBehavior, the ball NPC's behaviour, listener and region
//! MapArea). Checked by the agility corpus (`fixtures/agility`).
//!
//! The course's way in is gated on wearing a ring of charos (4202) or ring of
//! charos (a) (6465), as the source checks: equipment, not a quest stage.
//!
//! Every call outside these classes is a [`Host`] method; the entities are
//! pulse nodes ([`Node`]): the player is `h.player()`, an NPC any other node.
use crate::world::agility::{self as ag, Error, Result, Scenery};
use crate::world::agility_grapples::{self as gr, Listen};
use crate::world::force_movement::{self as fm, Direction, Location, Node};

/// `Skills.AGILITY`, `Skills.STRENGTH`.
pub const AGILITY: i32 = 16;
pub const STRENGTH: i32 = 2;
/// `Items.RING_OF_CHAROS_4202`, `Items.RING_OF_CHAROSA_6465`, `Items.STICK_4179`.
pub const RINGS: [i32; 2] = [4202, 6465];
pub const STICK: i32 = 4179;
/// `NPCs.WEREWOLF_1665`, `AGILITY_TRAINER_1663`, `AGILITY_BOSS_1661`,
/// `SKULLBALL_TRAINER_1662`, `SKULLBALL_1659`.
pub const WEREWOLF: i32 = 1665;
pub const AGILITY_TRAINER: i32 = 1663;
pub const AGILITY_BOSS: i32 = 1661;
pub const SKULLBALL_TRAINER: i32 = 1662;
pub const SKULLBALL: i32 = 1659;
/// The skeleton goal scenery.
pub const GOAL_SCENERY: i32 = 5146;
/// `skullballGoalIface`.
pub const GOAL_IFACE: i32 = 379;
/// The attribute keys.
pub const INSTANCE: &str = "skullball-instance";
pub const CURRENT_GOAL: &str = "skullball-currentgoal";
pub const START_TIME: &str = "skullball-starttime";
pub const TARGET: &str = "target";

pub const COURSE_CLASS: &str = "content.region.morytania.werewolfagility.AgilityCourse";
pub const SKULLBALL_COURSE_CLASS: &str = "content.region.morytania.werewolfagility.SkullballCourse";
pub const BEHAVIOR_CLASS: &str = "content.region.morytania.werewolfagility.SkullballBehavior";

/// `steppingStones`.
pub const STONES: [Location; 7] = [
    [3538, 9873, 0],
    [3538, 9875, 0],
    [3538, 9877, 0],
    [3540, 9877, 0],
    [3540, 9879, 0],
    [3540, 9881, 0],
    [3540, 9882, 0],
];
pub const START_TILE: Location = [3528, 9910, 0];
const MIDWAY: [Location; 3] = [[3528, 9890, 0], [3528, 9885, 0], [3528, 9880, 0]];
const FAIL_LEFT: [Location; 3] = [[3526, 9888, 0], [3526, 9883, 0], [3526, 9878, 0]];
const FAIL_RIGHT: [Location; 3] = [[3530, 9888, 0], [3530, 9883, 0], [3530, 9878, 0]];
pub const END_TILE: Location = [3528, 9873, 0];
/// The zip line's area (`defineAreaBorders`).
pub const ZIP_AREA: [i32; 4] = [3527, 9876, 3529, 9907];

const WEREWOLF_SAYS: [&str; 10] = [
    "Remember - a slow wolf is a hungry wolf!!",
    "Get on with it - you need your whiskers perking!!!!",
    "Claws first - think later.",
    "Imagine the smell of blood in your nostrils!!!",
    "I never really wanted to be an agility trainer...",
    "It'll be worth it when you hunt!!",
    "Let's see those powerful backlegs at work!!",
    "Let the bloodlust take you!!",
    "You're the slowest wolf I've ever had the misfortune to witness!!",
    "When you're done there's a human with your name on it!!",
];
const ZIPLINE_SAYS: [&str; 3] = [
    "Give my regards to the ground...",
    "Don't let the spikes or the blood put you off...",
    "Now for a true test of teeth...",
];
const SKULLBALL_SAYS: [&str; 9] = [
    "You have truly gifted paws!",
    "I've never seen anything like it!",
    "Claws first - think later.",
    "You need a few more skullball lessons.",
    "Keep it up!",
    "Don't give up the day job!",
    "Pathetic!",
    "What - a - goal !!!",
    "That was just plain lucky.",
];

/// `startingBall`.
pub const STARTING_BALL: [Location; 4] = [
    [3552, 9859, 0],
    [3554, 9860, 0],
    [3555, 9860, 0],
    [3557, 9859, 0],
];
/// `skullballGoals` (each a one-tile ZoneBorders): ten goals, then the
/// final goal tunnel.
pub const GOALS: [[i32; 2]; 11] = [
    [3555, 9870],
    [3556, 9883],
    [3558, 9891],
    [3557, 9900],
    [3558, 9906],
    [3563, 9911],
    [3575, 9905],
    [3574, 9888],
    [3575, 9878],
    [3568, 9864],
    [3563, 9866],
];
/// The skullball region (`getRegionBorders(14234)`).
pub const SKULLBALL_REGION: i32 = 14234;
const FINAL_GOAL: Location = [3563, 9866, 0];
const FINAL_GOAL_ENTRY: Location = [3563, 9865, 0];

/// The listener classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// The werewolf AgilityCourse.
    Course,
    /// SkullballBehavior.
    Skullball,
}
impl Class {
    pub fn name(self) -> &'static str {
        match self {
            Self::Course => COURSE_CLASS,
            Self::Skullball => BEHAVIOR_CLASS,
        }
    }
}

/// A handler a listener registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handler {
    Open,
    ClimbDown,
    Close,
    ClimbUp,
    JumpTo,
    Hurdle,
    Pipe,
    Slope,
    ZipLine,
    /// The stepping stones' destination override.
    StoneDest,
    Tap,
    Kick,
    Shoot,
    ShowGoal,
}
impl Handler {
    /// The Kotlin lambda's class.
    pub fn lambda(self) -> String {
        let (class, method, n) = match self {
            Self::Open => (COURSE_CLASS, "defineListeners", 1),
            Self::ClimbDown => (COURSE_CLASS, "defineListeners", 2),
            Self::Close => (COURSE_CLASS, "defineListeners", 3),
            Self::ClimbUp => (COURSE_CLASS, "defineListeners", 4),
            Self::JumpTo => (COURSE_CLASS, "defineListeners", 5),
            Self::Hurdle => (COURSE_CLASS, "defineListeners", 6),
            Self::Pipe => (COURSE_CLASS, "defineListeners", 7),
            Self::Slope => (COURSE_CLASS, "defineListeners", 8),
            Self::ZipLine => (COURSE_CLASS, "defineListeners", 9),
            Self::StoneDest => (COURSE_CLASS, "defineDestinationOverrides", 1),
            Self::Tap => (BEHAVIOR_CLASS, "defineListeners", 1),
            Self::Kick => (BEHAVIOR_CLASS, "defineListeners", 2),
            Self::Shoot => (BEHAVIOR_CLASS, "defineListeners", 3),
            Self::ShowGoal => (BEHAVIOR_CLASS, "defineListeners", 4),
        };
        format!("{class}${method}${n}")
    }
}

/// A queued script and what it captured.
#[derive(Clone, Debug, PartialEq)]
pub enum Script {
    /// The zip line held to the end.
    ZipSuccess,
    /// The zip line let go: `finalTile`, `fallTile`, `animTicks`, `rewardXP`.
    ZipFail {
        final_tile: Location,
        fall: Location,
        ticks: i32,
        xp: f64,
    },
    /// The skullball finish: `calcedTime` and `finalExp`.
    Finish { time: String, exp: i32 },
}
impl Script {
    pub fn lambda(&self) -> &'static str {
        match self {
            Self::ZipSuccess => {
                "content.region.morytania.werewolfagility.AgilityCourse$defineListeners$9$1"
            }
            Self::ZipFail { .. } => {
                "content.region.morytania.werewolfagility.AgilityCourse$defineListeners$9$2"
            }
            Self::Finish { .. } => {
                "content.region.morytania.werewolfagility.SkullballBehavior$tick$1"
            }
        }
    }
}

/// An attribute value of ContentAPI's store as these classes use it.
#[derive(Clone, Debug, PartialEq)]
pub enum Attr {
    /// An entity (the ball, its player).
    Node(Node),
    Int(i32),
    /// `System.currentTimeMillis()` (a Long).
    Millis(i64),
}

/// What a hint icon points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HintTarget {
    Entity(Node),
    Scenery(Scenery),
}

/// The calls these classes make outside themselves.
#[allow(clippy::too_many_arguments)]
pub trait Host: gr::Host {
    /// InteractionListener `on`/`setDest`: one registration.
    fn ww_listen(
        &mut self,
        kind: Listen,
        class: Class,
        ids: &[i32],
        options: &[&str],
        handler: Handler,
    ) -> Result<()>;
    /// ContentAPI `sendNPCDialogue(player, npc, msg, expr)` (hide false).
    fn npc_dialogue(&mut self, npc: i32, message: &str, expression: &str, hide: bool)
    -> Result<()>;
    /// ContentAPI `findLocalNPCs(location, distance)`.
    fn local_npcs(&mut self, at: Location, distance: i32) -> Result<Vec<Node>>;
    /// ContentAPI `findLocalNPCs(entity, ids)`.
    fn local_npcs_ids(&mut self, entity: Node, ids: &[i32]) -> Result<Vec<Node>>;
    /// ContentAPI `findLocalNPC(entity, id)`.
    fn local_npc(&mut self, entity: Node, id: i32) -> Result<Option<Node>>;
    /// `entity.getLocation()`.
    fn entity_location(&mut self, entity: Node) -> Result<Location>;
    /// `npc.getId()` (a field read).
    fn npc_id(&mut self, npc: Node) -> Result<i32>;
    /// ContentAPI `sendChat(entity, message, delay)`.
    fn api_chat(&mut self, entity: Node, message: &str, delay: i32) -> Result<()>;
    /// ContentAPI `face(entity, location)`.
    fn entity_face(&mut self, entity: Node, at: Location) -> Result<()>;
    /// ContentAPI `animate(entity, id)`: `Animation(id)`.
    fn entity_animate(&mut self, entity: Node, id: i32) -> Result<()>;
    /// ContentAPI `inInventory(player, id, amount)`.
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `removeItem(player, id)`.
    fn remove_item(&mut self, id: i32) -> Result<bool>;
    /// ContentAPI `rewardXP(player, skill, amount)`.
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()>;
    /// ContentAPI `getDynLevel(player, skill)`.
    fn dyn_level(&mut self, skill: i32) -> Result<i32>;
    /// `player.settings.weight`.
    fn weight(&mut self) -> Result<f64>;
    /// `RandomFunction.random(a, b)` (doubles: `RANDOM.nextDouble()`).
    fn random_double(&mut self, a: f64, b: f64) -> Result<f64>;
    /// Kotlin `Random.Default.nextInt(until)` (ThreadLocalRandom).
    fn kotlin_next_int(&mut self, until: i32) -> Result<i32>;
    /// Kotlin `Random.Default.nextInt(from, until)` (an IntRange's `random()`).
    fn kotlin_next_int_range(&mut self, from: i32, until: i32) -> Result<i32>;
    /// ContentAPI `produceGroundItem(player, id, amount, location)`.
    fn ground_item(&mut self, id: i32, amount: i32, at: Location) -> Result<()>;
    /// ContentAPI `spawnProjectile(source, dest, projectile, startHeight,
    /// endHeight, delay, speed, angle)` between locations.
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
    ) -> Result<()>;
    /// ContentAPI `queueScript(player, delay, SOFT) { ... }`.
    fn queue_ww_script(&mut self, delay: i32, script: Script) -> Result<()>;
    /// `new NPC(id)`.
    fn npc_new(&mut self, id: i32) -> Result<Node>;
    fn npc_respawn(&mut self, npc: Node, respawn: bool) -> Result<()>;
    fn npc_walks(&mut self, npc: Node, walks: bool) -> Result<()>;
    /// `npc.location = at` (`setLocation`).
    fn npc_set_location(&mut self, npc: Node, at: Location) -> Result<()>;
    fn npc_set_direction(&mut self, npc: Node, direction: Direction) -> Result<()>;
    fn npc_walk_radius(&mut self, npc: Node, radius: i32) -> Result<()>;
    fn npc_init(&mut self, npc: Node) -> Result<()>;
    /// `npc.lock(ticks)`.
    fn npc_lock(&mut self, npc: Node, ticks: i32) -> Result<()>;
    /// `npc.walkingQueue.reset()`.
    fn npc_walk_reset(&mut self, npc: Node) -> Result<()>;
    /// `npc.walkingQueue.addPath(x, y)`.
    fn npc_add_path(&mut self, npc: Node, x: i32, y: i32) -> Result<()>;
    /// `npc.clear()`.
    fn npc_clear(&mut self, npc: Node) -> Result<()>;
    /// ContentAPI `registerHintIcon(player, node)`.
    fn hint_icon(&mut self, target: HintTarget) -> Result<()>;
    /// ContentAPI `registerHintIcon(player, location, height)`.
    fn hint_icon_at(&mut self, at: Location, height: i32) -> Result<()>;
    /// ContentAPI `clearHintIcon(player)`.
    fn clear_hint_icon(&mut self) -> Result<()>;
    /// ContentAPI `getAttribute(entity, key, null)`: the stored value.
    fn api_attribute(&mut self, entity: Node, key: &str) -> Result<Option<Attr>>;
    /// ContentAPI `setAttribute(entity, key, value)`.
    fn api_set_attribute(&mut self, entity: Node, key: &str, value: Attr) -> Result<()>;
    /// ContentAPI `removeAttribute(entity, key)`.
    fn api_remove_attribute(&mut self, entity: Node, key: &str) -> Result<()>;
    /// ContentAPI `animateScenery(obj, id)`.
    fn animate_scenery(&mut self, scenery: Scenery, id: i32) -> Result<()>;
    /// ContentAPI `setInterfaceText(player, text, iface, child)`.
    fn interface_text(&mut self, text: &str, iface: i32, child: i32) -> Result<()>;
    /// ContentAPI `openInterface(player, id)`.
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// `player.isMale()`.
    fn is_male(&mut self) -> Result<bool>;
    /// `player.getUsername()` of an entity that is a player.
    fn username(&mut self, player: Node) -> Result<String>;
    /// `RegionManager.isTeleportPermitted(location)`.
    fn teleport_permitted(&mut self, at: Location) -> Result<bool>;
    /// `System.currentTimeMillis()`.
    fn now_millis(&mut self) -> Result<i64>;
    /// `Animation(id).getDuration()`: the definition's duration in ticks.
    fn animation_definition_duration(&mut self, id: i32) -> Result<i32>;
}

fn index<T: Copy>(a: &[T], i: i64) -> Result<T> {
    if i < 0 {
        return Err(Error::Index);
    }
    a.get(i as usize).copied().ok_or(Error::Index)
}

fn transform(l: Location, dx: i32, dy: i32) -> Location {
    // Location(x + dx, y + dy, (z + 0) % 4) through the constructor.
    [
        l[0].wrapping_add(dx),
        l[1].wrapping_add(dy),
        (l[2] % 4 + 4) % 4,
    ]
}

/// `transform(l: Location)`: `Location(x + l.x, y + l.y, (z + l.z) % 4)`.
fn transform_by(l: Location, d: Location) -> Location {
    let z = l[2].wrapping_add(d[2]) % 4;
    [
        l[0].wrapping_add(d[0]),
        l[1].wrapping_add(d[1]),
        (z % 4 + 4) % 4,
    ]
}

/// `Location.getDistance(first, second)`.
fn distance(a: Location, b: Location) -> f64 {
    let dx = a[0].wrapping_sub(b[0]);
    let dy = a[1].wrapping_sub(b[1]);
    (dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy)) as f64).sqrt()
}

/// Kotlin `Double.toInt()`.
fn to_int(v: f64) -> i32 {
    v as i32
}

/// `RandomFunction.getSkillSuccessChance(low, high, level)`.
pub fn skill_success_chance(low: f64, high: f64, level: i32) -> f64 {
    let value = ((low * ((99 - level) as f64 / 98.0)).floor()
        + (high * ((level - 1) as f64 / 98.0)).floor()
        + 1.0) as i32;
    (value as f64 / 256.0).clamp(0.0, 1.0) * 100.0
}

fn sorted_with<H: Host + ?Sized>(
    h: &mut H,
    npcs: Vec<Node>,
    mut distance_of: impl FnMut(&mut H, Node) -> Result<f64>,
) -> Result<Vec<Node>> {
    let mut a = npcs;
    crate::world::java_sort::sort(&mut a, |x, y| {
        let dx = distance_of(h, *x)?;
        let dy = distance_of(h, *y)?;
        Ok(to_int(dx - dy))
    })
    .map_err(|e| match e {
        crate::world::java_sort::SortError::Compare(e) => e,
        crate::world::java_sort::SortError::Contract => Error::Binding(
            "IllegalArgumentException: Comparison method violates its general contract!".into(),
        ),
    })?;
    Ok(a)
}

/// AgilityCourse's companion `nearestWerewolfSay(loc, chatText)`.
fn course_say<H: Host + ?Sized>(h: &mut H, at: Location, text: &str) -> Result<()> {
    let npcs = h.local_npcs(at, AGILITY_TRAINER)?;
    let sorted = sorted_with(h, npcs, |h, n| Ok(distance(h.entity_location(n)?, at)))?;
    if let Some(&npc) = sorted.first() {
        h.api_chat(npc, text, -1)?;
    }
    Ok(())
}

fn random_of<H: Host + ?Sized>(h: &mut H, all: &[&'static str]) -> Result<&'static str> {
    let i = h.kotlin_next_int(all.len() as i32)?;
    index(all, i as i64)
}

/// `defineListeners()` of a class.
pub fn define_listeners<H: Host + ?Sized>(h: &mut H, class: Class) -> Result<()> {
    use Handler::*;
    let list: &[(Listen, &[i32], &str, Handler)] = match class {
        Class::Course => &[
            (Listen::On, &[5131], "open", Open),
            (Listen::On, &[5132], "climb-down", ClimbDown),
            (Listen::On, &[5132], "close", Close),
            (Listen::On, &[5130], "climb-up", ClimbUp),
            (Listen::On, &[35996], "jump-to", JumpTo),
            (Listen::OnIds, &[5133, 5134, 5135], "jump", Hurdle),
            (Listen::OnIds, &[5152], "squeeze-through", Pipe),
            (Listen::OnIds, &[5136], "climb-up", Slope),
            (Listen::OnIds, &[5139, 5140, 5141], "teeth-grip", ZipLine),
        ],
        Class::Skullball => &[
            (Listen::On, &[SKULLBALL], "tap", Tap),
            (Listen::On, &[SKULLBALL], "kick", Kick),
            (Listen::On, &[SKULLBALL], "shoot", Shoot),
            (Listen::On, &[SKULLBALL], "show-goal", ShowGoal),
        ],
    };
    for (kind, ids, option, handler) in list {
        h.ww_listen(*kind, class, ids, &[option], *handler)?;
    }
    Ok(())
}

/// The course's `defineDestinationOverrides()`.
pub fn define_destination_overrides<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.ww_listen(
        Listen::DestIds,
        Class::Course,
        &[35996],
        &["jump-to"],
        Handler::StoneDest,
    )
}

/// The stepping stones' destination: the stone before the clicked one.
pub fn stone_destination(stone: Location) -> Result<Location> {
    let at = STONES
        .iter()
        .position(|s| *s == stone)
        .map_or(-1, |i| i as i64);
    index(&STONES, at - 1)
}

fn need_level<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    if !h.has_level_dyn(AGILITY, 60)? {
        h.api_dialogue("You need an Agility level of at least 60 to do this.")?;
        return Ok(false);
    }
    Ok(true)
}

/// `AgilityHandler.forceWalk(player, -1, start, end, anim, speed, xp, null, 0)
/// .endAnimation = end`.
fn walk_over<H: Host + ?Sized>(
    h: &mut H,
    start: Location,
    end: Location,
    anim: i32,
    speed: i32,
    xp: f64,
    end_animation: fm::AnimationHandle,
) -> Result<()> {
    let m = ag::force_walk_delayed(
        h,
        -1,
        Some(start),
        Some(end),
        Some(ag::animation(anim)),
        speed,
        xp,
        None,
        0,
    )?;
    m.fm.write().end_animation = Some(end_animation);
    Ok(())
}

/// A scenery handler (the course's), or an NPC handler (the skullball's)
/// with `node` the ball.
pub fn handle<H: Host + ?Sized>(
    h: &mut H,
    handler: Handler,
    scenery: Option<Scenery>,
    npc: Option<Node>,
) -> Result<bool> {
    use Handler::*;
    let player = h.player();
    let object = || scenery.ok_or(Error::Null);
    match handler {
        Open => {
            h.replace_scenery(object()?, 5132, -1)?;
            Ok(true)
        }
        Close => {
            h.replace_scenery(object()?, 5131, -1)?;
            Ok(true)
        }
        ClimbDown => {
            if !h.any_in_equipment(&RINGS)? {
                h.npc_dialogue(
                    WEREWOLF,
                    "You can't go down there, human. If it wasn't my duty to guard this trapdoor, I would be relieving you of the burden of your life right now.",
                    "WEREWOLF_NEUTRAL",
                    false,
                )?;
            } else {
                h.npc_dialogue(
                    WEREWOLF,
                    "Good luck down there, my friend. Remember, to the west is the main agility course, while to the east is a skullball course.",
                    "WEREWOLF_NEUTRAL",
                    false,
                )?;
                h.teleport([3549, 9865, 0])?;
            }
            Ok(true)
        }
        ClimbUp => {
            h.teleport([3543, 3463, 0])?;
            Ok(true)
        }
        JumpTo => {
            if !need_level(h)? {
                return Ok(false);
            }
            let at = object()?.location;
            let i = STONES
                .iter()
                .position(|s| *s == at)
                .map_or(-1, |i| i as i64);
            let from = index(&STONES, i - 1)?;
            let to = index(&STONES, i)?;
            let reset = h.shortcut_statics().reset.clone();
            walk_over(h, from, to, 741, 20, 10.0, reset)?;
            if i == 1
                && !h.in_inventory(STICK, 1)?
                && let Some(boss) = h.local_npc(player, AGILITY_BOSS)?
            {
                h.api_chat(boss, "FETCH!!!!!", -1)?;
                h.entity_face(boss, [3540, 9877, 0])?;
                h.entity_animate(boss, 6547)?;
                let x = h.kotlin_next_int_range(3542, 3545)?;
                let y = h.kotlin_next_int_range(9911, 9914)?;
                h.ground_item(STICK, 1, [x, y, 0])?;
                h.projectile_at([3540, 9873, 0], [3540, 9883, 0], 1158, 0, 0, 1, 60, 0)?;
            }
            Ok(true)
        }
        Hurdle => {
            if !need_level(h)? {
                return Ok(false);
            }
            if h.player_location()?[1] < object()?.location[1] {
                let start = h.player_location()?;
                let end = transform(h.player_location()?, 0, 2);
                let reset = h.shortcut_statics().reset.clone();
                walk_over(h, start, end, 1603, 10, 20.0, reset)?;
            } else {
                h.api_message("You've already jumped over the hurdle.")?;
            }
            Ok(true)
        }
        Pipe => {
            if !need_level(h)? {
                return Ok(false);
            }
            if h.player_location()?[1] < object()?.location[1] {
                let say = random_of(h, &WEREWOLF_SAYS)?;
                course_say(h, [3540, 9902, 0], say)?;
                let start = h.player_location()?;
                let end = transform(h.player_location()?, 0, 5);
                walk_over(h, start, end, 10580, 10, 15.0, ag::animation(10579))?;
            } else {
                h.api_message("You've already squeezed through the pipe.")?;
            }
            Ok(true)
        }
        Slope => {
            if !need_level(h)? {
                return Ok(false);
            }
            if h.player_location()?[0] > object()?.location[0] {
                let say = random_of(h, &WEREWOLF_SAYS)?;
                course_say(h, [3536, 9912, 0], say)?;
                let start = h.player_location()?;
                let end = transform(h.player_location()?, -2, 0);
                let reset = h.shortcut_statics().reset.clone();
                walk_over(h, start, end, 2049, 10, 25.0, reset)?;
            } else {
                h.api_message("You've already climbed the skull wall.")?;
            }
            Ok(true)
        }
        ZipLine => zip_line(h),
        StoneDest => Err(Error::Binding(
            "a destination override is not a handler".into(),
        )),
        Tap | Kick | Shoot => {
            let distance = match handler {
                Tap => 1,
                Kick => 4,
                _ => 9,
            };
            move_ball(h, npc.ok_or(Error::Null)?, distance)?;
            Ok(true)
        }
        ShowGoal => {
            show_goal(h, npc.ok_or(Error::Null)?)?;
            Ok(true)
        }
    }
}

fn zip_line<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    if !need_level(h)? {
        return Ok(false);
    }
    let mut success = 100.0f64;
    let never_fails =
        h.dyn_level(AGILITY)? >= 80 && h.dyn_level(STRENGTH)? >= 80 && h.weight()? <= 2.0;
    if !never_fails {
        let agility = skill_success_chance(0.0, 320.0, 60) / 100.0;
        let strength = skill_success_chance(0.0, 320.0, 60) / 100.0;
        let weight = (80.0 - h.weight()?).max(0.0) / 100.0;
        success *= agility;
        success *= strength;
        success *= weight;
    }
    let at = h.player_location()?;
    h.force_move(at, START_TILE, 0, 10, None, 819)?;
    h.entity_face(h.player(), [3528, 9915, 0])?;
    h.lock_for(6)?;
    if h.random_double(0.0, 100.0)? < success {
        let say = random_of(h, &ZIPLINE_SAYS)?;
        course_say(h, [3527, 9909, 0], say)?;
        h.queue_ww_script(2, Script::ZipSuccess)?;
    } else {
        let band = if success <= 20.0 {
            0
        } else if success <= 40.0 {
            1
        } else {
            2
        };
        let side = h.kotlin_next_int(2)?;
        let fall = if side == 0 {
            FAIL_LEFT[band]
        } else {
            FAIL_RIGHT[band]
        };
        let (ticks, xp) = [(4, 140.0), (5, 160.0), (6, 180.0)][band];
        let say = random_of(h, &ZIPLINE_SAYS)?;
        course_say(h, [3527, 9909, 0], say)?;
        h.queue_ww_script(
            2,
            Script::ZipFail {
                final_tile: MIDWAY[band],
                fall,
                ticks,
                xp,
            },
        )?;
    }
    Ok(true)
}

fn zip_ride<H: Host + ?Sized>(
    h: &mut H,
    dest: Location,
    end_animation: fm::AnimationHandle,
) -> Result<()> {
    let player = h.player();
    let m = fm::run(
        &mut ag::Fm(h),
        Some(player),
        Some(START_TILE),
        Some(dest),
        Some(ag::animation(1602)),
        Some(ag::animation(1602)),
        Some(Direction::South),
        fm::WALKING_SPEED,
        60,
        true,
    )?;
    m.write().end_animation = Some(end_animation);
    Ok(())
}

/// A queued script at `stage`.
pub fn script<H: Host + ?Sized>(h: &mut H, script: &Script, stage: i32) -> Result<bool> {
    let player = h.player();
    match (script, stage) {
        (Script::ZipSuccess | Script::ZipFail { .. }, 0) => {
            h.entity_face(player, [3528, 9915, 0])?;
            h.entity_animate(player, 1601)?;
            h.api_message("You bravely cling on to the death slide by your teeth ...")?;
            h.delay_script(2)
        }
        (Script::ZipSuccess, 1) => {
            h.api_chat(player, "WAAAAAARRRGGGHHH!!!!!!", -1)?;
            let reset = h.shortcut_statics().reset.clone();
            zip_ride(h, END_TILE, reset)?;
            h.delay_script(8)
        }
        (Script::ZipSuccess, 2) => {
            h.reward_xp(AGILITY, 200.0)?;
            h.api_message(".. and land safely on your feet.")?;
            h.teleport(END_TILE)?;
            h.stop_executing()
        }
        (
            Script::ZipFail {
                final_tile, ticks, ..
            },
            1,
        ) => {
            h.api_chat(player, "WAAAAAARRRGGGHHH!!!!!!", -1)?;
            zip_ride(h, *final_tile, ag::animation(767))?;
            h.delay_script(*ticks)
        }
        (Script::ZipFail { fall, xp, .. }, 2) => {
            h.reward_xp(AGILITY, *xp)?;
            h.api_message(".. only to fall from a great height!")?;
            h.teleport(*fall)?;
            h.delay_script(2)
        }
        (Script::ZipFail { fall, .. }, 3) => {
            h.teleport(*fall)?;
            let hit = h.kotlin_next_int_range(1, 31)?;
            h.manual_hit(hit)?;
            h.stop_executing()
        }
        (Script::Finish { .. }, 0) => {
            h.entity_animate(player, 1605)?;
            let ticks = h.animation_definition_duration(1605)?;
            h.delay_script(ticks)
        }
        (Script::Finish { time, exp }, 1) => {
            h.interface_text(time, GOAL_IFACE, 5)?;
            h.interface_text(&exp.to_string(), GOAL_IFACE, 6)?;
            h.reward_xp(AGILITY, *exp as f64)?;
            h.open_interface(GOAL_IFACE)?;
            h.stop_executing()
        }
        _ => h.stop_executing(),
    }
}

/// The course's `defineAreaBorders()`.
pub fn course_borders() -> Vec<[i32; 4]> {
    vec![ZIP_AREA]
}

/// The course's `areaLeave(entity, logout)`: a player logging out on the
/// death slide lands at its end.
pub fn course_area_leave<H: Host + ?Sized>(h: &mut H, entity: Node, logout: bool) -> Result<()> {
    if entity == h.player() && logout {
        h.teleport(END_TILE)?;
    }
    Ok(())
}

// ------------------------------------------------------------- skullball

fn goal_location(i: usize) -> Result<Location> {
    let g = index(&GOALS, i as i64)?;
    Ok([g[0], g[1], 0])
}

fn goal_index(attr: Option<Attr>) -> Result<i32> {
    match attr {
        None => Ok(0),
        Some(Attr::Int(v)) => Ok(v),
        Some(_) => Err(Error::Cast),
    }
}

fn node_attr(attr: Option<Attr>) -> Result<Option<Node>> {
    match attr {
        None => Ok(None),
        Some(Attr::Node(n)) => Ok(Some(n)),
        Some(_) => Err(Error::Cast),
    }
}

/// SkullballCourse's companion `startBall(player)`.
pub fn start_ball<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    let player = h.player();
    if node_attr(h.api_attribute(player, INSTANCE)?)?.is_some() {
        return Ok(());
    }
    let npc = h.npc_new(SKULLBALL)?;
    h.api_set_attribute(npc, TARGET, Attr::Node(player))?;
    h.api_set_attribute(player, INSTANCE, Attr::Node(npc))?;
    h.npc_respawn(npc, false)?;
    h.npc_walks(npc, false)?;
    let i = h.kotlin_next_int(STARTING_BALL.len() as i32)?;
    let at = index(&STARTING_BALL, i as i64)?;
    h.npc_set_location(npc, at)?;
    h.npc_set_direction(npc, Direction::North)?;
    h.npc_walk_radius(npc, 100)?;
    h.npc_init(npc)?;
    h.clear_hint_icon()?;
    h.hint_icon(HintTarget::Entity(npc))?;
    h.npc_lock(npc, 5)?;
    h.npc_walk_reset(npc)?;
    let to = transform_by(h.entity_location(npc)?, [0, 4, 0]);
    h.npc_add_path(npc, to[0], to[1])
}

/// SkullballCourse's companion `clearBall(player)`.
pub fn clear_ball<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    let player = h.player();
    if let Some(ball) = node_attr(h.api_attribute(player, INSTANCE)?)? {
        h.clear_hint_icon()?;
        h.api_remove_attribute(ball, TARGET)?;
        h.npc_clear(ball)?;
        h.api_remove_attribute(player, CURRENT_GOAL)?;
        h.api_remove_attribute(player, START_TIME)?;
        h.api_remove_attribute(player, INSTANCE)?;
    }
    Ok(())
}

/// SkullballCourse's companion `nearestWerewolfSay(entity, chatText)`.
fn skullball_say<H: Host + ?Sized>(h: &mut H, entity: Node, text: &str) -> Result<()> {
    let found = h.local_npcs_ids(entity, &[SKULLBALL_TRAINER])?;
    let mut trainers = Vec::new();
    for npc in found {
        if h.npc_id(npc)? == SKULLBALL_TRAINER {
            trainers.push(npc);
        }
    }
    let sorted = sorted_with(h, trainers, |h, n| {
        let a = h.entity_location(n)?;
        let b = h.entity_location(entity)?;
        Ok(distance(a, b))
    })?;
    if let Some(&npc) = sorted.first() {
        h.api_chat(npc, text, 0)?;
    }
    Ok(())
}

/// SkullballCourse's `defineAreaBorders()`: the ten goals (the last goal,
/// the tunnel, dropped).
pub fn skullball_borders() -> Vec<[i32; 4]> {
    GOALS[..10]
        .iter()
        .map(|g| [g[0], g[1], g[0], g[1]])
        .collect()
}

/// The hint at goal `i`: the tunnel's tile at height 5, else the goal's
/// scenery (`getScenery(...)!!`).
fn goal_hint<H: Host + ?Sized>(h: &mut H, i: i32) -> Result<()> {
    if i < GOALS.len() as i32 {
        if i == 10 {
            h.hint_icon_at(goal_location(10)?, 5)?;
        } else {
            let at = goal_location(i as usize)?;
            let scenery = h.get_scenery(at)?.ok_or(Error::Null)?;
            h.hint_icon(HintTarget::Scenery(scenery))?;
        }
    }
    Ok(())
}

/// SkullballCourse's `areaLeave(entity, logout)`: the ball leaving a goal
/// tile scores when the goal is the player's next.
pub fn skullball_area_leave<H: Host + ?Sized>(h: &mut H, entity: Node) -> Result<()> {
    let mut found = None;
    for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
        let at = transform(h.entity_location(entity)?, dx, dy);
        if let Some(s) = h.get_scenery(at)? {
            found = Some(s);
            break;
        }
    }
    let Some(scenery) = found else {
        return Ok(());
    };
    if scenery.id != GOAL_SCENERY {
        return Ok(());
    }
    h.animate_scenery(scenery, 1598)?;
    let Some(player) = node_attr(h.api_attribute(entity, TARGET)?)? else {
        return Ok(());
    };
    if scenery.location == goal_location(0)? && h.api_attribute(player, START_TIME)?.is_none() {
        let now = h.now_millis()?;
        h.api_set_attribute(player, START_TIME, Attr::Millis(now))?;
    }
    let current = goal_index(h.api_attribute(player, CURRENT_GOAL)?)?;
    if current < 0 {
        return Err(Error::Index);
    }
    if scenery.location == goal_location(current as usize)? {
        h.api_set_attribute(player, CURRENT_GOAL, Attr::Int(current.wrapping_add(1)))?;
        let next = goal_index(h.api_attribute(player, CURRENT_GOAL)?)?;
        h.clear_hint_icon()?;
        goal_hint(h, next)?;
        if next < GOALS.len() as i32 - 1 {
            let say = random_of(h, &SKULLBALL_SAYS)?;
            skullball_say(h, player, say)?;
        }
    }
    Ok(())
}

/// SkullballBehavior's `defineAreaBorders()`: the region.
pub fn behavior_borders() -> Vec<[i32; 4]> {
    let base_x = ((SKULLBALL_REGION >> 8) & 0xFF) << 6;
    let base_y = (SKULLBALL_REGION & 0xFF) << 6;
    vec![[base_x, base_y, base_x + 63, base_y + 63]]
}

/// SkullballBehavior's `areaLeave(entity, logout)`: a player leaving the
/// region loses the ball.
pub fn behavior_area_leave<H: Host + ?Sized>(h: &mut H, entity: Node) -> Result<()> {
    if entity == h.player() {
        clear_ball(h)?;
    }
    Ok(())
}

/// Whether the ball's target is this player (by username).
fn is_own_ball<H: Host + ?Sized>(h: &mut H, ball: Node) -> Result<bool> {
    let target = node_attr(h.api_attribute(ball, TARGET)?)?;
    let theirs = match target {
        Some(t) => Some(h.username(t)?),
        None => None,
    };
    let player = h.player();
    let mine = h.username(player)?;
    Ok(theirs.as_deref() == Some(mine.as_str()))
}

/// SkullballBehavior's companion `generatePath(npc, kickDirection, distance)`.
fn generate_path<H: Host + ?Sized>(
    h: &mut H,
    npc: Node,
    kick: Location,
    distance: i32,
) -> Result<()> {
    h.npc_walk_reset(npc)?;
    let mut direction = kick;
    let mut next = h.entity_location(npc)?;
    for _ in 1..=distance {
        next = transform_by(next, direction);
        let open = h.teleport_permitted(next)?
            || next == FINAL_GOAL_ENTRY
            || next == FINAL_GOAL
            || h.get_scenery(next)?.map(|s| s.id) == Some(GOAL_SCENERY);
        if !open {
            direction = [-direction[0], -direction[1], (direction[2] % 4 + 4) % 4];
            next = transform_by(next, direction);
            h.npc_add_path(npc, next[0], next[1])?;
            next = transform_by(next, direction);
            if next == FINAL_GOAL {
                break;
            }
        }
    }
    h.npc_add_path(npc, next[0], next[1])
}

/// SkullballBehavior's companion `moveBall(player, ballNpc, distance)`.
pub fn move_ball<H: Host + ?Sized>(h: &mut H, ball: Node, distance: i32) -> Result<()> {
    if is_own_ball(h, ball)? {
        let player = h.player();
        h.clear_hint_icon()?;
        h.hint_icon(HintTarget::Entity(ball))?;
        h.entity_animate(player, 1606)?;
        let from = h.entity_location(player)?;
        let to = h.entity_location(ball)?;
        // Location.getDelta: create(other - location) through the constructor.
        let delta = [
            to[0].wrapping_sub(from[0]),
            to[1].wrapping_sub(from[1]),
            (to[2].wrapping_sub(from[2]) % 4 + 4) % 4,
        ];
        generate_path(h, ball, delta, distance)
    } else {
        h.api_message("That is not your skullball.")
    }
}

/// SkullballBehavior's companion `showGoal(player, ballNpc)`.
pub fn show_goal<H: Host + ?Sized>(h: &mut H, ball: Node) -> Result<()> {
    if is_own_ball(h, ball)? {
        let player = h.player();
        let current = goal_index(h.api_attribute(player, CURRENT_GOAL)?)?;
        h.clear_hint_icon()?;
        goal_hint(h, current)
    } else {
        h.api_message("That is not your skullball.")
    }
}

fn started<H: Host + ?Sized>(h: &mut H) -> Result<(i64, i64)> {
    let now = h.now_millis()?;
    let player = h.player();
    let start = match h.api_attribute(player, START_TIME)? {
        None => now,
        Some(Attr::Millis(v)) => v,
        Some(_) => return Err(Error::Cast),
    };
    let end = h.now_millis()?;
    Ok((start, end))
}

/// SkullballBehavior's companion `calcTime(player)`.
pub fn calc_time<H: Host + ?Sized>(h: &mut H) -> Result<String> {
    let (start, end) = started(h)?;
    let secs = end.wrapping_sub(start) / 1000;
    Ok(format!("{}:{:02}", secs / 60, secs % 60))
}

/// SkullballBehavior's companion `calcExp(player)`.
pub fn calc_exp<H: Host + ?Sized>(h: &mut H) -> Result<i32> {
    let (start, end) = started(h)?;
    let over = ((end.wrapping_sub(start) / 1000).wrapping_sub(240) as i32).max(0);
    Ok((750 - over / 3).max(0))
}

/// The one SkullballBehavior every skullball NPC shares (its `clearTime`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Behavior {
    pub clear_time: i32,
}

/// SkullballBehavior's `onRemoval(self)`.
pub fn on_removal(b: &mut Behavior) {
    b.clear_time = 0;
}

/// SkullballBehavior's `tick(self)`.
pub fn tick<H: Host + ?Sized>(h: &mut H, b: &mut Behavior, ball: Node) -> Result<bool> {
    let old = b.clear_time;
    b.clear_time = old.wrapping_add(1);
    if old > 800 {
        b.clear_time = 0;
        if let Some(player) = node_attr(h.api_attribute(ball, TARGET)?)? {
            h.api_remove_attribute(player, INSTANCE)?;
            h.api_remove_attribute(player, CURRENT_GOAL)?;
            h.api_remove_attribute(player, START_TIME)?;
        }
        h.api_remove_attribute(ball, TARGET)?;
        h.npc_clear(ball)?;
    }
    if h.entity_location(ball)? != FINAL_GOAL {
        return Ok(true);
    }
    let Some(player) = node_attr(h.api_attribute(ball, TARGET)?)? else {
        return Ok(true);
    };
    if goal_index(h.api_attribute(player, CURRENT_GOAL)?)? != 10 {
        h.api_message("You did not score all the goals.")?;
        return Ok(true);
    }
    let first = if h.is_male()? { "He" } else { "She" };
    let second = if h.is_male()? { "He" } else { "She" };
    skullball_say(h, player, &format!("{first} shoots - {second} scores!!!!!"))?;
    let time = calc_time(h)?;
    let exp = calc_exp(h)?;
    h.api_remove_attribute(player, INSTANCE)?;
    h.api_remove_attribute(player, CURRENT_GOAL)?;
    h.api_remove_attribute(player, START_TIME)?;
    h.api_remove_attribute(ball, TARGET)?;
    h.npc_clear(ball)?;
    h.api_message("Well done - you've finished the skullball course!!!")?;
    let ticks = h.animation_definition_duration(1605)?;
    h.lock_for(ticks)?;
    h.queue_ww_script(0, Script::Finish { time, exp })?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_zip_line_chance_at_level_sixty() {
        assert_eq!(skill_success_chance(0.0, 320.0, 60), 75.390625);
    }

    #[test]
    fn the_region_borders() {
        assert_eq!(behavior_borders(), vec![[3520, 9856, 3583, 9919]]);
    }
}
