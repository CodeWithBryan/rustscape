//! The option handlers four classes' `configureFamiliar()` define
//! (`DesertWyrmNPC`'s "burrow", `UnicornStallionNPC`'s "cure",
//! `SmokeDevilNPC`'s "flames" and `VoidTorcherNPC`'s "strike", the last two
//! doing nothing past their owner check) and the use-with handlers two
//! classes' `configureFamiliar()` add:
//! `GiantEntNPC`'s (pure essence on the giant ent, NPC 6800 only: an earth
//! or nature rune) and `BunyipNPC`'s (a raw fish on the bunyip, NPC 6813
//! only: water runes). Both are `UseWithHandler.addHandler(id, NPC_TYPE,
//! handler)` with the anonymous handler's own `newInstance` never called,
//! so the second form (6801, 6814) has none. Neither reads whose familiar
//! it is. And `ForgeRegentNPC`'s and `PyreLordNPC`'s firemake handlers
//! (`ForgeRegentFiremake`, `PyreLordFiremake`: a log on the familiar is
//! lit under it), defined through `ClassScanner.definePlugin` on both of
//! the class's NPC ids, as is `CompostMoundNPC`'s `CompostBucketPlugin`
//! (an empty bucket on the compost mound, `scenery::compost_bucket`).
use super::items::FIREMAKING;
use super::items::ItemNode;
use super::other::SUMMONING;
use super::*;
use crate::world::gathering::nodes::MiningNode;

/// `UseWithHandler.NPC_TYPE`.
pub const NPC_TYPE: i32 = 1;
/// The giant ent's pure essence.
pub const PURE_ESSENCE: i32 = 7936;
/// `BunyipNPC.FISH`: the handler's item ids, in order.
pub const BUNYIP_FISH: [i32; 27] = [
    317, 327, 3150, 345, 321, 353, 335, 341, 349, 3379, 331, 5004, 359, 10138, 5001, 377, 363, 371,
    2148, 7944, 3142, 383, 395, 389, 401, 405, 407,
];

/// `ForgeRegentFiremake`'s and `PyreLordFiremake`'s item ids, in order.
pub const FIREMAKE_LOGS: [i32; 17] = [
    1511, 2862, 1521, 1519, 6333, 10810, 1517, 6332, 12581, 1515, 1513, 13567, 10329, 10328, 7406,
    7405, 7404,
];
/// `FIREMAKE_ANIMATION` of both classes.
pub const FIREMAKE_ANIMATION: i32 = 8085;
/// The ashes `FireMakingPulse.getAsh` leaves.
pub const ASHES: i32 = 592;
/// Seers' Village (`DiaryType.SEERS_VILLAGE.ordinal()`).
pub const SEERS_VILLAGE: i32 = 5;

/// The use-with handler a class's `configureFamiliar()` adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UseHandler {
    /// The handler's class name.
    pub name: &'static str,
    /// Whether it goes through `ClassScanner.definePlugin` (its
    /// `newInstance` adds it to the keys) or `UseWithHandler.addHandler`.
    pub defined: bool,
    /// The `(npc id, type)` keys it is added to.
    pub keys: &'static [(i32, i32)],
    /// Its item ids.
    pub items: &'static [i32],
}

/// The use-with handler the class's `configureFamiliar()` adds, if it adds
/// one. The firemake handlers' `newInstance` loops over `getIds()`, which
/// in the inner class is the familiar class's own (`UseWithHandler` has
/// none): the two NPC ids.
pub fn use_handler(class: Class) -> Option<UseHandler> {
    match class {
        Class::GiantEnt => Some(UseHandler {
            name: "content.global.skill.summoning.familiar.GiantEntNPC$1",
            defined: false,
            keys: &[(6800, NPC_TYPE)],
            items: &[PURE_ESSENCE],
        }),
        Class::Bunyip => Some(UseHandler {
            name: "content.global.skill.summoning.familiar.BunyipNPC$1",
            defined: false,
            keys: &[(6813, NPC_TYPE)],
            items: &BUNYIP_FISH,
        }),
        Class::ForgeRegent => Some(UseHandler {
            name: "content.global.skill.summoning.familiar.ForgeRegentNPC$ForgeRegentFiremake",
            defined: true,
            keys: &[(7335, NPC_TYPE), (7336, NPC_TYPE)],
            items: &FIREMAKE_LOGS,
        }),
        Class::PyreLord => Some(UseHandler {
            name: "content.global.skill.summoning.familiar.PyreLordNPC$PyreLordFiremake",
            defined: true,
            keys: &[(7377, NPC_TYPE), (7378, NPC_TYPE)],
            items: &FIREMAKE_LOGS,
        }),
        // CompostMoundNPC.CompostBucketPlugin: its newInstance adds it to
        // 6871 and 6872.
        Class::CompostMound => Some(UseHandler {
            name: "content.global.skill.summoning.familiar.CompostMoundNPC$CompostBucketPlugin",
            defined: true,
            keys: &[(6871, NPC_TYPE), (6872, NPC_TYPE)],
            items: &[super::scenery::BUCKET],
        }),
        _ => None,
    }
}

/// The handler's `handle(event)`: `player` used the item `used` on the
/// familiar (`this`), whoever owns it.
pub fn use_with<H: Host>(
    h: &mut H,
    class: Class,
    player: &H::Node,
    used: ItemNode,
) -> Result<bool> {
    let player = player.clone();
    let item = Item::new(used.id, used.amount);
    match class {
        Class::GiantEnt => {
            h.lock(&player, 1)?;
            let rune = if h.random(9)? < 4 { 557 } else { 561 };
            if h.inventory_remove(&player, item)? {
                h.inventory_add(&player, Item::one(rune))?;
                let name = h.item_name(rune)?.to_lowercase();
                h.message(
                    &player,
                    &format!("The giant ent transmutes the pure essence into a {name}."),
                )?;
            }
            Ok(true)
        }
        Class::Bunyip => {
            // Fish.forItem(item): a null fish throws at getItem().
            if crate::world::gathering::fishing::Fish::for_item(used.id).is_none() {
                return Err(Error::Null);
            }
            // Consumables.getConsumableById(id + 2).getConsumable(): a
            // missing entry throws, a null consumable answers true.
            let cooked = used.id.wrapping_add(2);
            if !h.cooked_consumable(cooked)? {
                return Ok(true);
            }
            h.lock(&player, 1)?;
            let value = h.health_effect(&player, cooked)?;
            let amount = h.random_range(1, value)?;
            if h.inventory_remove(&player, item)? {
                h.animate(&player, Anim::mid(2779))?;
                let me = h.this()?;
                h.projectile(
                    &player,
                    Some(&me),
                    Projectile {
                        kind: ProjectileKind::Create,
                        id: 1435,
                        start_height: 40,
                        end_height: 36,
                        delay: 41,
                        angle: 5,
                        speed: None,
                    },
                )?;
                h.inventory_add(&player, Item::new(555, amount))?;
                h.message(
                    &player,
                    "The bunyip transmutes the fish into some water runes.",
                )?;
            }
            Ok(true)
        }
        Class::ForgeRegent | Class::PyreLord => firemake(h, &player, used),
        Class::CompostMound => super::scenery::compost_bucket(h, &player, used.slot),
        other => unreachable!("{other:?} adds no use-with handler"),
    }
}

/// `ForgeRegentFiremake.handle` / `PyreLordFiremake.handle` (the same
/// body): the log is dropped under the familiar and lit after the
/// animation's duration.
fn firemake<H: Host>(h: &mut H, player: &H::Node, used: ItemNode) -> Result<bool> {
    // Log.forId(id): every id the handler allows is a log.
    let log = crate::world::firemaking::log_for_id(used.id);
    let me = h.this()?;
    let ticks = h.animation_ticks(FIREMAKE_ANIMATION)?;
    if !h.is_owner(player)? {
        return Ok(true);
    }
    let at = h.location(&me)?.ok_or(Error::Null)?;
    if h.object_at(at)? || h.in_zone(&me, "bank")? {
        h.message(player, "You can't light a fire here.")?;
        return Ok(false);
    }
    h.lock(&me, ticks)?;
    h.animate(&me, Anim::mid(FIREMAKE_ANIMATION))?;
    if h.inventory_remove(player, Item::new(used.id, used.amount))? {
        let ground = h.ground_item_kept(Item::new(used.id, used.amount), at, player)?;
        h.submit(
            ticks,
            SpecialPulse::Firemake {
                player: player.clone(),
                familiar: me,
                ground,
                log: log.map(|l| l.log_id),
            },
        )?;
    }
    Ok(true)
}

/// The firemake pulse's `pulse()`.
pub(super) fn firemake_pulse<H: Host>(
    h: &mut H,
    player: &H::Node,
    familiar: &H::Node,
    ground: usize,
    log: Option<i32>,
) -> Result<bool> {
    if !h.ground_active(ground)? {
        return Ok(true);
    }
    let log = log
        .and_then(crate::world::firemaking::log_for_id)
        .ok_or(Error::Null)?;
    let at = h.location(familiar)?.ok_or(Error::Null)?;
    h.move_step(familiar)?;
    h.ground_destroy(ground)?;
    h.add_experience(player, FIREMAKING, log.xp + 10.0)?;
    // object.getFaceLocation(familiar.getLocation()) of the 1x1 fire on the
    // familiar's own tile (the step is only queued).
    let now = h.location(familiar)?.ok_or(Error::Null)?;
    let face = [at[0] + -(now[0] - at[0]), at[1] + -(now[1] - at[1]), now[2]];
    h.face_location(familiar, face)?;
    h.add_fire(player, log.fire_id, at, log.life)?;
    let [x, y, _] = h.location(player)?.ok_or(Error::Null)?;
    if ((x >> 6) << 8 | (y >> 6)) == 10806 {
        h.finish_diary(player, SEERS_VILLAGE, 1, 9)?;
    }
    Ok(true)
}

/// Where `configureFamiliar()` puts its option handler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKey {
    /// `ClassScanner.definePlugin(handler)` whose `newInstance` puts the
    /// handler under `"option:" + option` into these NPC definitions.
    Definitions(&'static [i32]),
    /// `NPCDefinition.setOptionHandler(option, handler)` (every NPC; the
    /// handler's `newInstance` is never called).
    Global,
}

/// The option handler a class's `configureFamiliar()` defines: the
/// anonymous class's name, the option and where it goes.
pub fn option_handler(class: Class) -> Option<(&'static str, &'static str, OptionKey)> {
    match class {
        Class::DesertWyrm => Some((
            "content.global.skill.summoning.familiar.DesertWyrmNPC$1",
            "burrow",
            OptionKey::Definitions(&[6831, 6832]),
        )),
        Class::UnicornStallion => Some((
            "content.global.skill.summoning.familiar.UnicornStallionNPC$1",
            "cure",
            OptionKey::Definitions(&[6822, 6823]),
        )),
        Class::SmokeDevil => Some((
            "content.global.skill.summoning.familiar.SmokeDevilNPC$1",
            "flames",
            OptionKey::Global,
        )),
        Class::Void(Void::Torcher) => Some((
            "content.global.skill.summoning.familiar.VoidFamiliarNPC$VoidTorcherNPC$1",
            "strike",
            OptionKey::Definitions(&[7351, 7352]),
        )),
        _ => None,
    }
}

/// `Sounds.HEALING_AURA_4372`.
pub const HEALING_AURA: i32 = 4372;

/// The option handler's `handle(player, familiar, option)`: `player`
/// clicked the option on the familiar (`this`).
pub fn option<H: Host>(h: &mut H, class: Class, player: &H::Node) -> Result<bool> {
    let me = h.this()?;
    match class {
        Class::DesertWyrm => {
            let rock = closest_rock(h, player)?;
            if !h.is_owner(player)? {
                return Ok(true);
            }
            if h.movement_locked(&me)? {
                return Ok(true);
            }
            let Some(resource) = rock.and_then(MiningNode::for_id) else {
                h.message(
                    player,
                    "There are no rocks around here for the desert wyrm to mine from!",
                )?;
                return Ok(true);
            };
            h.lock(player, 9)?;
            h.lock(&me, 8)?;
            h.visualize(&me, Anim::mid(7800), Gfx::of(1412))?;
            h.submit(
                1,
                SpecialPulse::Burrow {
                    player: player.clone(),
                    familiar: me,
                    reward: resource.reward,
                    counter: Counter::default(),
                },
            )?;
            Ok(true)
        }
        Class::UnicornStallion => {
            if !h.is_owner(player)? {
                return Ok(true);
            }
            // The owner's Magic level, read as the summoning points.
            if h.level(player, MAGIC)? < 2 {
                h.message(player, "You don't have enough summoning points left")?;
                return Ok(true);
            }
            if !h.is_poisoned(player)? {
                h.message(player, "You are not poisoned.")?;
                return Ok(true);
            }
            h.play_audio(player, HEALING_AURA)?;
            h.visualize(&me, Anim::mid(8267), Gfx::of(1356))?;
            h.cure_poison(player)?;
            h.update_level(player, SUMMONING, -2, 0)?;
            Ok(true)
        }
        Class::SmokeDevil | Class::Void(Void::Torcher) => {
            // `// TODO:` past the owner check.
            h.is_owner(player)?;
            Ok(true)
        }
        other => unreachable!("{other:?} defines no option handler"),
    }
}

/// The burrow handler's `getClosestRock(player)`: the "Rocks" on the four
/// cardinal lines up to 6 tiles out (the player's own tile read four
/// times), and of those the first with the highest `MiningNode` ordinal
/// below `SILVER_ORE_0` and above 0. The id of the object.
fn closest_rock<H: Host>(h: &mut H, player: &H::Node) -> Result<Option<i32>> {
    // Direction.get(0..4): NORTH, EAST, SOUTH, WEST.
    const STEPS: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
    let at = h.location(player)?.ok_or(Error::Null)?;
    let mut rocks = Vec::new();
    for k in 0..7 {
        for (dx, dy) in STEPS {
            // Location.transform(x, y, 0): the plane is `(z + 0) % 4`.
            let loc = [at[0] + dx * k, at[1] + dy * k, at[2] % 4];
            if let Some((id, name)) = h.scenery_at(loc)?
                && name == "Rocks"
            {
                rocks.push(id);
            }
        }
    }
    let silver = MiningNode::by_name("SILVER_ORE_0")
        .ok_or(Error::Null)?
        .ordinal;
    let mut ordinal = 0;
    let mut chosen = None;
    for id in rocks {
        if let Some(resource) = MiningNode::for_id(id)
            && silver > resource.ordinal
            && resource.ordinal > ordinal
        {
            ordinal = resource.ordinal;
            chosen = Some(id);
        }
    }
    Ok(chosen)
}

/// The burrow pulse's `pulse()`.
pub(super) fn burrow_pulse<H: Host>(
    h: &mut H,
    player: &H::Node,
    familiar: &H::Node,
    reward: i32,
    counter: &Counter,
) -> Result<bool> {
    match counter.increment() {
        4 => h.set_invisible(familiar, true)?,
        8 => {
            h.call()?;
            let at = h.location(familiar)?.ok_or(Error::Null)?;
            h.ground_item(Item::one(reward), at, player)?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}
