//! The workshop's workbench and flatpacks: WorkbenchListeners ("work-at" and
//! "upgrade" on the five workbenches, the category buttons of interface 397,
//! the onClose of 397 and 396, `produceFlatpack`, `getBenchLevel`),
//! ConstructionInterface's flatpack branch of the build button
//! (`furnish::build_button`), FlatpackListener (a flatpack used on a hotspot)
//! and StaySeated for the two workshop stools (`seat`, `unseat`, the
//! timer's `run` and `onRemoval`).
//!
//! StaySeated's bench and chair branches are TODOs in the original (they
//! return after the lock); only the stools sit. Checked by
//! fixtures/construction-house (cases flagged `workshop`).
use super::{
    CONSTRUCTION, Error, Result,
    furnish::{self, Furnish, Spot},
    tables,
    visit::{SEATED, STANDING_UP},
};
use crate::world::doors::{Handle as Scenery, Location};

/// The five workbenches (wooden, oak, steel framed, with vice, with lathe).
pub const WORKBENCHES: [i32; 5] = [13704, 13705, 13706, 13707, 13708];
/// POH_WORKBENCH_397.
pub const WORKBENCH_INTERFACE: i32 = 397;
/// WorkbenchListeners' attributes.
pub const ATTRIBUTE_WORKBENCH_ID: &str = "con:workbench:id";
pub const ATTRIBUTE_WORKBENCH_SELECTION: &str = "con:workbench:hotspot";
/// StaySeated's private ATTRIBUTE_DIRECTION.
pub const ATTRIBUTE_DIRECTION: &str = "con:stay-seated:direction";
/// The two stools.
pub const STOOL: i32 = 13719;
pub const OAK_STOOL: i32 = 13720;
/// HUMAN_CRAFT_POH_STOOL_4109, HUMAN_CRAFT_POH_OAK_STOOL_4110.
pub const CRAFT_ANIMATION: i32 = 4109;
pub const CRAFT_OAK_ANIMATION: i32 = 4110;
/// HUMAN_SEATED_POH_STOOL_4107, HUMAN_SEATED_POH_OAK_STOOL_4108.
pub const SEATED_ANIMATION: i32 = 4107;
pub const SEATED_OAK_ANIMATION: i32 = 4108;
/// StaySeated.HUMAN_STANDING_IDLE.
pub const STANDING_IDLE: i32 = 808;
/// BuildingUtils.BUILD_MID_ANIM.
pub const BUILD_MID_ANIM: i32 = 3676;
/// Items the upgrade and the flatpack building check.
pub const OAK_PLANK: i32 = 8778;
pub const STEEL_BAR: i32 = 2353;
pub const HAMMER: i32 = 2347;
pub const SAW: i32 = 8794;

/// WorkbenchListeners.decoCategories: buttons 111 to 126.
pub const CATEGORIES: [&str; 16] = [
    "CHAIRS_1",
    "BOOKCASE",
    "BARRELS",
    "KITCHEN_TABLE",
    "DINING_TABLE",
    "DINING_BENCH_1",
    "BED",
    "DRESSER",
    "DRAWERS",
    "CLOCK",
    "CAPE_RACK",
    "MAGIC_WARDROBE",
    "ARMOUR_CASE",
    "TREASURE_CHEST",
    "COSTUME_BOX",
    "TOY_BOX",
];

/// A StaySeated `Sittable`: the object sat on and its three animations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sittable {
    pub object: i32,
    pub sitting: i32,
    pub seated: i32,
    pub standing: i32,
}

/// StaySeated.sittables (both STOOL type).
pub const SITTABLES: [Sittable; 2] = [
    Sittable {
        object: STOOL,
        sitting: 4103,
        seated: SEATED_ANIMATION,
        standing: 4105,
    },
    Sittable {
        object: OAK_STOOL,
        sitting: 4103,
        seated: SEATED_OAK_ANIMATION,
        standing: 4105,
    },
];

/// `Direction.value` of S, SW, W, NW, N, NE, E, SE (StaySeated.dirKey).
const DIR_KEY: [i32; 8] = [2, 6, 3, 7, 0, 4, 1, 5];

/// What a forceMove's callback does at its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrival {
    /// `seat`'s: the seated animation, the attribute and the timer.
    Seated { seated: i32 },
    /// `unseat`'s: the timer removed.
    Stood,
}

/// A script WorkbenchListeners or StaySeated queues.
#[derive(Clone)]
pub enum Script {
    /// "work-at"'s `queueScript(player, 0)`: the workbench interface.
    OpenWorkbench,
    /// "upgrade"'s SOFT script: the decoration and the clicked workbench.
    Upgrade { object: Scenery, decoration: usize },
    /// `unseat`'s SOFT script: the standing forceMove.
    Stand { direction: i32, standing: i32 },
    /// StoveInteraction's SOFT script of `secondsToTicks(10)`: the stove
    /// the kettle was put on and its index in `valid_stoves`.
    Kettle { stove: Scenery, index: usize },
    /// MountedGlory's SOFT script: the teleport of TELEPORTS' index.
    Glory { index: usize },
}

impl Script {
    /// The `queueScript` delay: StoveInteraction's `secondsToTicks(10)`,
    /// the workshop's 0.
    pub fn delay(&self) -> i32 {
        match self {
            Script::Kettle { .. } => super::kitchen::BOIL_TICKS,
            _ => 0,
        }
    }
}

/// What a script's stage returns: `stopExecuting` or `delayScript(ticks)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Stop,
    Delay(i32),
}

/// The player and world services of the workshop beyond furnishing's.
pub trait Workshop: Furnish {
    /// `getAttribute(player, key, null)` of an integer attribute.
    fn int_attribute(&mut self, player: &Self::P, key: &str) -> Result<Option<i32>>;
    fn set_int_attribute(&mut self, player: &Self::P, key: &str, value: i32) -> Result<()>;
    fn set_bool_attribute(&mut self, player: &Self::P, key: &str, value: bool) -> Result<()>;
    /// `getAttribute(player, ATTRIBUTE_WORKBENCH_SELECTION, null)`: the
    /// BuildHotspot (an index of `HOTSPOTS`).
    fn selection(&mut self, player: &Self::P) -> Result<Option<usize>>;
    fn set_selection(&mut self, player: &Self::P, hotspot: usize) -> Result<()>;
    fn remove_attribute(&mut self, player: &Self::P, key: &str) -> Result<()>;
    /// `getScenery(location)?.id`.
    fn scenery_id_at(&mut self, location: &Location) -> Result<Option<i32>>;
    /// `getAnimation(id).duration`.
    fn animation_duration(&mut self, id: i32) -> Result<i32>;
    /// `rewardXP(player, skill, amount)` (`addExperience(skill, amount)`).
    fn reward_xp(&mut self, player: &Self::P, skill: i32, xp: f64) -> Result<()>;
    /// `amountInInventory(player, id)`.
    fn amount(&mut self, player: &Self::P, id: i32) -> Result<i32>;
    /// `queueScript(player, 0, strength)` (SOFT unless `OpenWorkbench`).
    fn queue(&mut self, player: &Self::P, script: Script) -> Result<()>;
    /// `forceMove(player, start, dest, 0, ticksToCycles(1), direction,
    /// anim) { arrival }`.
    fn force_move(
        &mut self,
        player: &Self::P,
        start: &Location,
        dest: &Location,
        direction: i32,
        anim: i32,
        arrival: Arrival,
    ) -> Result<()>;
    /// `registerTimer(player, StaySeated())`.
    fn register_seated(&mut self, player: &Self::P) -> Result<()>;
    /// `removeTimer<StaySeated>(player)`: true when one was registered
    /// (its `onRemoval` then runs, [`removed`]).
    fn remove_seated(&mut self, player: &Self::P) -> Result<bool>;
    /// `resetAnimator(player)`.
    fn reset_animator(&mut self, player: &Self::P) -> Result<()>;
    /// `findLocalNPCs(player.location, 5)` holds one whose combat pulse's
    /// victim is the player.
    fn hostile_near(&mut self, player: &Self::P) -> Result<bool>;
    /// `player.animator.animation?.id`.
    fn current_animation(&mut self, player: &Self::P) -> Result<Option<i32>>;
    /// `animationFinished(player)`.
    fn animation_finished(&mut self, player: &Self::P) -> Result<bool>;
    /// `visualize(player, Animation(anim), Graphics(id, height, delay))`.
    fn visualize(
        &mut self,
        player: &Self::P,
        anim: i32,
        id: i32,
        height: i32,
        delay: i32,
    ) -> Result<()>;
    /// `playGlobalAudio(location, id)` (delay 0, one loop, radius 8).
    fn global_audio(&mut self, location: &Location, id: i32) -> Result<()>;
}

/// `BuildHotspot.valueOf(name)`.
fn hotspot_named(name: &str) -> Result<usize> {
    tables::HOTSPOTS
        .iter()
        .position(|h| h.name == name)
        .ok_or(Error::IllegalArgument)
}

/// `Decoration.forObjectId(id)`.
pub fn decoration_for_object(id: i32) -> Option<usize> {
    tables::DECORATIONS.iter().position(|d| d.object_id == id)
}

/// `Decoration.forFlatpackItemId(id)`.
pub fn decoration_for_flatpack(id: i32) -> Option<usize> {
    tables::DECORATIONS
        .iter()
        .position(|d| d.flatpack_item_id == id)
}

/// FlatpackListener.flatpacks: every decoration's flatpack item.
pub fn flatpacks() -> Vec<i32> {
    tables::DECORATIONS
        .iter()
        .map(|d| d.flatpack_item_id)
        .filter(|&id| id != -1)
        .collect()
}

/// FlatpackListener.hotspots: every BuildHotspot's object.
pub fn hotspot_objects() -> Vec<i32> {
    tables::HOTSPOTS.iter().map(|h| h.object_id).collect()
}

/// `WorkbenchListeners.getBenchLevel(id)`: `(indexOf + 1) * 20`.
pub fn bench_level(id: i32) -> i32 {
    let index = WORKBENCHES
        .iter()
        .position(|&w| w == id)
        .map_or(-1, |i| i as i32);
    (index + 1) * 20
}

fn object_parts(object: &Scenery) -> (i32, Location, i32, i32) {
    let o = object.read();
    (o.id, o.location.clone(), o.rotation, o.shape)
}

/// StaySeated.getSittingObj.
fn sitting_object(id: i32) -> i32 {
    match id {
        13709..=13712 | 13704..=13705 => STOOL,
        13706..=13708 => OAK_STOOL,
        _ => id,
    }
}

fn sittable(id: Option<i32>) -> Option<Sittable> {
    let id = id?;
    SITTABLES.iter().copied().find(|s| s.object == id)
}

/// StaySeated.getOrientation.
fn orientation(rotation: i32, shape: i32) -> i32 {
    if !(10..=11).contains(&shape) {
        return 0;
    }
    DIR_KEY[(2 * rotation.rem_euclid(4) + (shape - 10)) as usize]
}

/// StaySeated.rotate: the direction `steps` eighths clockwise.
fn rotate(value: i32, steps: i32) -> i32 {
    let at = DIR_KEY
        .iter()
        .position(|&d| d == value)
        .map_or(-1, |i| i as i32);
    DIR_KEY[(at + steps).rem_euclid(8) as usize]
}

/// `Direction.get(value)`'s step.
fn step(value: i32) -> (i32, i32) {
    match value {
        0 => (0, 1),
        1 => (1, 0),
        2 => (0, -1),
        3 => (-1, 0),
        4 => (1, 1),
        5 => (1, -1),
        6 => (-1, -1),
        _ => (-1, 1),
    }
}

/// `location.transform(direction, 1)`.
fn moved(l: &Location, direction: i32) -> Location {
    let [x, y, z] = l.coordinates();
    let (dx, dy) = step(direction);
    Location::new(x.wrapping_add(dx), y.wrapping_add(dy), z)
}

fn player_location<W: Workshop>(host: &mut W, player: &W::P) -> Result<Location> {
    host.location(player)?.ok_or(Error::Null)
}

/// `StaySeated.seat(player, node)`.
pub fn seat<W: Workshop>(host: &mut W, player: &W::P, node: &Scenery) -> Result<()> {
    let (id, _, rotation, shape) = object_parts(node);
    let direction = orientation(rotation, shape);
    let Some(current) = sittable(Some(sitting_object(id))) else {
        return Ok(());
    };
    host.set_int_attribute(player, ATTRIBUTE_DIRECTION, direction)?;
    host.lock(player, 1)?;
    // Every sittable is a stool: the bench and chair branches are TODOs.
    let moving = rotate(direction, 2);
    let facing = rotate(direction, 4);
    let start = player_location(host, player)?;
    let dest = moved(&start, moving);
    host.force_move(
        player,
        &start,
        &dest,
        facing,
        current.sitting,
        Arrival::Seated {
            seated: current.seated,
        },
    )
}

/// The end of a seating or standing forceMove (its callback).
pub fn arrived<W: Workshop>(host: &mut W, player: &W::P, arrival: Arrival) -> Result<()> {
    match arrival {
        Arrival::Seated { seated } => {
            host.animate(player, seated)?;
            host.set_bool_attribute(player, SEATED, true)?;
            host.register_seated(player)
        }
        Arrival::Stood => remove_timer(host, player),
    }
}

/// `removeTimer<StaySeated>(player)` with the timer's `onRemoval`.
pub fn remove_timer<W: Workshop>(host: &mut W, player: &W::P) -> Result<()> {
    if host.remove_seated(player)? {
        removed(host, player)?;
    }
    Ok(())
}

/// StaySeated.onRemoval.
pub fn removed<W: Workshop>(host: &mut W, player: &W::P) -> Result<()> {
    for key in [ATTRIBUTE_DIRECTION, SEATED, STANDING_UP] {
        host.remove_attribute(player, key)?;
    }
    Ok(())
}

/// `StaySeated.unseat(player, forced)`.
pub fn unseat<W: Workshop>(host: &mut W, player: &W::P, forced: bool) -> Result<()> {
    let location = player_location(host, player)?;
    let sitting = host.scenery_id_at(&location)?;
    let direction = host
        .int_attribute(player, ATTRIBUTE_DIRECTION)?
        .unwrap_or(0);
    let current = sittable(sitting);
    let Some(current) = current.filter(|_| !forced) else {
        remove_timer(host, player)?;
        return host.reset_animator(player);
    };
    host.set_bool_attribute(player, STANDING_UP, true)?;
    host.lock(player, 1)?;
    let stand = rotate(direction, 6);
    host.animate(player, current.seated)?;
    host.queue(
        player,
        Script::Stand {
            direction: stand,
            standing: current.standing,
        },
    )
}

/// StaySeated.run: false ends the timer.
pub fn seated_tick<W: Workshop>(host: &mut W, player: &W::P) -> Result<bool> {
    if host.attribute(player, STANDING_UP)? {
        return Ok(true);
    }
    let location = player_location(host, player)?;
    let Some(current) = sittable(host.scenery_id_at(&location)?) else {
        return Ok(false);
    };
    if host.hostile_near(player)? {
        unseat(host, player, false)?;
        return Ok(false);
    }
    let animation = host.current_animation(player)?;
    if let Some(id) = animation
        && id != current.seated
        && id != STANDING_IDLE
        && !host.animation_finished(player)?
    {
        return Ok(true);
    }
    host.animate(player, current.seated)?;
    Ok(true)
}

/// WorkbenchListeners' "work-at".
pub fn work_at<W: Workshop>(host: &mut W, player: &W::P, node: &Scenery) -> Result<bool> {
    let id = node.read().id;
    host.set_int_attribute(player, ATTRIBUTE_WORKBENCH_ID, id)?;
    if host.attribute(player, SEATED)? {
        let location = player_location(host, player)?;
        let animation = if host.scenery_id_at(&location)? == Some(OAK_STOOL) {
            SEATED_OAK_ANIMATION
        } else {
            SEATED_ANIMATION
        };
        host.animate(player, animation)?;
        host.open_component(player, WORKBENCH_INTERFACE)?;
        return Ok(true);
    }
    seat(host, player, node)?;
    host.queue(player, Script::OpenWorkbench)?;
    Ok(true)
}

/// WorkbenchListeners' "upgrade".
pub fn upgrade<W: Workshop>(host: &mut W, player: &W::P, node: &Scenery) -> Result<bool> {
    let id = node.read().id;
    let result = decoration_for_object(id.wrapping_add(1));
    if !host.own_house(player)?.manager.read().building_mode {
        host.message(player, "You have to be in building mode to do this.")?;
        return Ok(true);
    }
    let result = result.ok_or(Error::Null)?;
    let level = tables::DECORATIONS[result].level;
    if host.level(player, CONSTRUCTION)? < level {
        host.message(
            player,
            &format!("You need a Construction level of {level} to upgrade this."),
        )?;
        return Ok(true);
    }
    if !host.contains(player, OAK_PLANK, 2)? || !host.contains(player, STEEL_BAR, 1)? {
        host.message(
            player,
            "You need two oak planks and a steel bar to upgrade this.",
        )?;
        return Ok(true);
    }
    if !host.contains(player, HAMMER, 1)? || !host.contains(player, SAW, 1)? {
        host.message(player, "You need a hammer and a saw to upgrade this.")?;
        return Ok(true);
    }
    if remove_if_enough(host, player, &[(OAK_PLANK, 2), (STEEL_BAR, 1)])? {
        host.queue(
            player,
            Script::Upgrade {
                object: node.clone(),
                decoration: result,
            },
        )?;
    }
    Ok(true)
}

/// `removeItemsIfPlayerHasEnough(player, items...)`: each held at least
/// once, then each removed in turn (false at the first that fails).
pub fn remove_if_enough<W: Workshop>(
    host: &mut W,
    player: &W::P,
    items: &[(i32, i32)],
) -> Result<bool> {
    for &(id, _) in items {
        if host.amount(player, id)? < 1 {
            return Ok(false);
        }
    }
    for &(id, amount) in items {
        if !host.remove(player, id, amount)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// One stage of a queued script.
pub fn script<W: Workshop>(
    host: &mut W,
    player: &W::P,
    script: &Script,
    stage: i32,
) -> Result<Next> {
    match script {
        Script::OpenWorkbench => {
            host.open_component(player, WORKBENCH_INTERFACE)?;
            Ok(Next::Stop)
        }
        Script::Upgrade { object, decoration } => match stage {
            0 => {
                let duration = host.animation_duration(BUILD_MID_ANIM)?;
                host.lock(player, duration)?;
                // `Hotspot(BuildHotspot.WORKBENCH, 3, 4, 4, 4)`: a hotspot of
                // no room (the linked hotspots of the room are set).
                let workbench = hotspot_named("WORKBENCH")?;
                furnish::build_detached(host, player, workbench, *decoration, object)?;
                Ok(Next::Delay(duration))
            }
            1 => {
                let id = tables::DECORATIONS[*decoration].object_id;
                replace_scenery(host, object, id)?;
                Ok(Next::Stop)
            }
            _ => Ok(Next::Stop),
        },
        Script::Stand {
            direction,
            standing,
        } => {
            let start = player_location(host, player)?;
            let dest = moved(&start, *direction);
            host.force_move(player, &start, &dest, *direction, *standing, Arrival::Stood)?;
            Ok(Next::Stop)
        }
        Script::Kettle { stove, index } => {
            super::kitchen::kettle_boils(host, player, stove, *index)
        }
        Script::Glory { index } => super::halls::glory_script(host, player, *index, stage),
    }
}

/// `replaceScenery(object, id, -1)`: SceneryBuilder.replace with the
/// object's rotation, shape and location, then the object inactive.
pub(super) fn replace_scenery<W: Workshop>(host: &mut W, object: &Scenery, id: i32) -> Result<()> {
    let (_, location, rotation, shape) = object_parts(object);
    host.with_world(|world, _| {
        super::build::replace(world, object, id, rotation, shape, location)
    })?;
    object.write().active = false;
    Ok(())
}

/// WorkbenchListeners' on(397): a category button.
pub fn category_button<W: Workshop>(host: &mut W, player: &W::P, button: i32) -> Result<bool> {
    let index = button.wrapping_sub(111);
    if !(0..CATEGORIES.len() as i32).contains(&index) {
        return Ok(false);
    }
    let hotspot = hotspot_named(CATEGORIES[index as usize])?;
    host.set_selection(player, hotspot)?;
    host.set_bool_attribute(player, furnish::ATTRIBUTE_FLATPACK_MODE, true)?;
    furnish::open_build_interface(host, player, hotspot)?;
    Ok(true)
}

fn clear<W: Workshop>(host: &mut W, player: &W::P) -> Result<()> {
    for key in [
        furnish::ATTRIBUTE_FLATPACK_MODE,
        ATTRIBUTE_WORKBENCH_SELECTION,
        ATTRIBUTE_WORKBENCH_ID,
    ] {
        host.remove_attribute(player, key)?;
    }
    Ok(())
}

/// WorkbenchListeners' onClose(397).
pub fn workbench_closed<W: Workshop>(host: &mut W, player: &W::P) -> Result<bool> {
    if !host.flatpack_mode(player)? {
        clear(host, player)?;
    }
    Ok(true)
}

/// WorkbenchListeners' onClose(396).
pub fn build_closed<W: Workshop>(host: &mut W, player: &W::P) -> Result<bool> {
    clear(host, player)?;
    Ok(true)
}

/// `WorkbenchListeners.produceFlatpack(player, deco)`.
pub fn produce_flatpack<W: Workshop>(host: &mut W, player: &W::P, decoration: usize) -> Result<()> {
    let d = &tables::DECORATIONS[decoration];
    let reward = d.flatpack_item_id;
    let location = player_location(host, player)?;
    let animation = if host.scenery_id_at(&location)? == Some(OAK_STOOL) {
        CRAFT_OAK_ANIMATION
    } else {
        CRAFT_ANIMATION
    };
    if reward == -1 {
        return Ok(());
    }
    if remove_if_enough(host, player, d.items)? || host.is_admin(player)? {
        host.close_interface(player)?;
        let duration = host.animation_duration(animation)?;
        host.lock(player, duration)?;
        host.animate(player, animation)?;
        host.reward_xp(player, CONSTRUCTION, f64::from(d.experience))?;
        host.add_or_drop(player, reward, 1)?;
    }
    Ok(())
}

/// FlatpackListener's onUseWith: a flatpack used on a hotspot.
pub fn use_flatpack<W: Workshop>(
    host: &mut W,
    player: &W::P,
    used: i32,
    with: &Scenery,
) -> Result<bool> {
    let house = host.own_house(player)?;
    let spot: Option<Spot> = furnish::spot_of(&house.manager.read(), &house.regions(), with)?;
    let spot = spot.ok_or(Error::Null)?;
    let build = house.manager.read().hotspot(spot)?;
    let decoration = decoration_for_flatpack(used);
    if !tables::HOTSPOTS[build].decorations.contains(&decoration) {
        host.message(player, "You can't build that here.")?;
        return Ok(false);
    }
    if !host.contains(player, HAMMER, 1)? || !host.contains(player, SAW, 1)? {
        host.message(player, "You need a hammer and a saw to build this.")?;
        return Ok(false);
    }
    if host.remove(player, used, 1)? {
        let decoration = decoration.ok_or(Error::Null)?;
        furnish::build_decoration(host, player, spot, decoration, with, true, true)?;
        return Ok(true);
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bench_levels_and_tables() {
        assert_eq!(bench_level(13704), 20);
        assert_eq!(bench_level(13708), 100);
        assert_eq!(bench_level(1), 0);
        assert_eq!(flatpacks().len(), 82);
        for name in CATEGORIES {
            assert!(hotspot_named(name).is_ok(), "{name}");
        }
        assert_eq!(decoration_for_object(13705), Some(107));
    }

    #[test]
    fn seat_directions() {
        // A stool's table facing: rotation 0, shape 10 is SOUTH; the player
        // moves WEST (two eighths on) and faces NORTH.
        assert_eq!(orientation(0, 10), 2);
        assert_eq!(rotate(2, 2), 3);
        assert_eq!(rotate(2, 4), 0);
        assert_eq!(rotate(2, 6), 1);
        assert_eq!(orientation(1, 22), 0);
        assert_eq!(sitting_object(13707), OAK_STOOL);
        assert_eq!(sitting_object(13710), STOOL);
    }
}
