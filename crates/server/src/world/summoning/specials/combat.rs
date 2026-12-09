//! Eight more familiar classes whose specials reach an entity or the owner:
//! `RavenousLocustNPC` (a food item taken from a player target),
//! `SpiritScorpionNPC` (a charge spent by `adjustPlayerBattle` on a ranged
//! hit), `GiantChinchompaNPC` (its blast pulse and the `onAttack` chance to
//! cast it), `ForgeRegentNPC` (a player's weapon or shield unequipped) and
//! the four classes `VoidFamiliarNPC` defines (`callToArms`, the shifter's
//! `adjustPlayerBattle`, the spinner's `handleFamiliarTick`). Their
//! `configureFamiliar` plugins (the forge regent's log lighting, the void
//! torcher's "strike") are not ported (docs/summoning.md).
use super::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

/// `Skills.HITPOINTS`.
pub const HITPOINTS: i32 = 3;
/// `EquipmentContainer.SLOT_WEAPON` and `SLOT_SHIELD`.
pub const SLOT_WEAPON: i32 = 3;
pub const SLOT_SHIELD: i32 = 5;
/// `Location.create(2659, 2658, 0)`, where `callToArms` and the shifter
/// send the owner (the Void Knights' Outpost).
pub const OUTPOST: Loc = [2659, 2658, 0];
/// `VoidFamiliarNPC.ITEMS`: the ravager's forage (clay, iron ore, coal,
/// gold ore, mithril ore).
const VOID_ITEMS: [(i32, i32); 5] = [(434, 1), (440, 1), (453, 1), (444, 1), (447, 1)];

/// The four classes of `VoidFamiliarNPC`, in its `newInstance` order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Void {
    Ravager,
    Shifter,
    Spinner,
    Torcher,
}

/// The `int counter` of a pulse that runs again (shared by its clones).
#[derive(Clone, Debug, Default)]
pub struct Counter(Arc<AtomicI32>);
impl Counter {
    /// `++counter`.
    pub fn increment(&self) -> i32 {
        self.0.fetch_add(1, Ordering::SeqCst).wrapping_add(1)
    }
    /// The value (a flag kept in a counter reads 0 or 1).
    pub fn get(&self) -> i32 {
        self.0.load(Ordering::SeqCst)
    }
    pub fn set(&self, value: i32) {
        self.0.store(value, Ordering::SeqCst);
    }
}
impl PartialEq for Counter {
    fn eq(&self, other: &Self) -> bool {
        self.0.load(Ordering::SeqCst) == other.0.load(Ordering::SeqCst)
    }
}

/// The part of a `BattleState` that `adjustPlayerBattle` reads.
#[derive(Clone, Debug, PartialEq)]
pub struct Battle<N> {
    /// `getStyle()`.
    pub style: Option<Style>,
    /// `getWeapon()`: its id and name.
    pub weapon: Option<(i32, String)>,
    /// `getVictim()`.
    pub victim: Option<N>,
}

pub(super) fn name(class: Class) -> &'static str {
    match class {
        Class::RavenousLocust => "content.global.skill.summoning.familiar.RavenousLocustNPC",
        Class::SpiritScorpion => "content.global.skill.summoning.familiar.SpiritScorpionNPC",
        Class::GiantChinchompa => "content.global.skill.summoning.familiar.GiantChinchompaNPC",
        Class::ForgeRegent => "content.global.skill.summoning.familiar.ForgeRegentNPC",
        Class::Void(Void::Ravager) => {
            "content.global.skill.summoning.familiar.VoidFamiliarNPC$VoidRavagerNPC"
        }
        Class::Void(Void::Shifter) => {
            "content.global.skill.summoning.familiar.VoidFamiliarNPC$VoidShifterNPC"
        }
        Class::Void(Void::Spinner) => {
            "content.global.skill.summoning.familiar.VoidFamiliarNPC$VoidSpinnerNPC"
        }
        Class::Void(Void::Torcher) => {
            "content.global.skill.summoning.familiar.VoidFamiliarNPC$VoidTorcherNPC"
        }
        other => unreachable!("{other:?} is not named here"),
    }
}

pub(super) fn construction(class: Class) -> Construction {
    let plain = |ticks, pouch_id, special_cost, attack_style, ids: [i32; 2]| Construction {
        ticks,
        pouch_id,
        special_cost,
        attack_style,
        burden: None,
        boosts: Vec::new(),
        ids: ids.to_vec(),
        poison_immune: false,
        style: Style::Magic,
        forager: None,
        prototype: ids[0],
    };
    match class {
        Class::RavenousLocust => plain(2400, 12820, 12, STYLE_ACCURATE, [7372, 7373]),
        Class::SpiritScorpion => plain(1700, 12055, 6, STYLE_CONTROLLED, [6837, 6838]),
        Class::GiantChinchompa => plain(3100, 12800, 3, STYLE_RANGE_ACCURATE, [7353, 7354]),
        Class::ForgeRegent => Construction {
            boosts: vec![(other::FIREMAKING, 4.0)],
            ..plain(4500, 12782, 6, STYLE_RANGE_ACCURATE, [7335, 7336])
        },
        Class::Void(Void::Ravager) => Construction {
            burden: Some(30),
            forager: Some(VOID_ITEMS.to_vec()),
            boosts: vec![(other::MINING, 1.0)],
            ..plain(2700, 12818, 3, STYLE_AGGRESSIVE, [7370, 7371])
        },
        Class::Void(Void::Shifter) => plain(9400, 12814, 3, STYLE_ACCURATE, [7367, 7368]),
        Class::Void(Void::Spinner) => plain(2700, 12780, 3, STYLE_DEFENSIVE, [7333, 7334]),
        Class::Void(Void::Torcher) => plain(9400, 12798, 3, other::STYLE_CAST, [7351, 7352]),
        other => unreachable!("{other:?} is not constructed here"),
    }
}

pub(super) fn special_move<H: Host>(
    h: &mut H,
    class: Class,
    node: Option<&H::Node>,
) -> Result<bool> {
    match class {
        Class::RavenousLocust => locust(h, node),
        Class::SpiritScorpion => {
            if h.is_charged()? {
                return Ok(false);
            }
            h.charge()?;
            let owner = h.owner()?;
            h.graphics(
                &owner,
                Gfx {
                    id: 1355,
                    height: 180,
                },
                2,
            )?;
            let me = h.this()?;
            h.visualize(
                &me,
                Anim::mid(6261),
                Gfx {
                    id: 1354,
                    height: 95,
                },
            )?;
            h.projectile(
                &me,
                Some(&owner),
                Projectile {
                    kind: ProjectileKind::Create,
                    id: 1355,
                    start_height: 95,
                    end_height: 50,
                    delay: 50,
                    angle: 5,
                    speed: Some(10),
                },
            )?;
            Ok(false)
        }
        Class::GiantChinchompa => chinchompa(h),
        Class::ForgeRegent => forge_regent(h, node),
        Class::Void(_) => {
            // callToArms(this, special).
            let owner = h.owner()?;
            h.lock_indefinitely(&owner)?;
            h.submit(
                1,
                SpecialPulse::CallToArms {
                    owner,
                    counter: Counter::default(),
                },
            )?;
            Ok(true)
        }
        other => unreachable!("{other:?}'s special is not here"),
    }
}

/// `RavenousLocustNPC.specialMove`: the first item of a player target's
/// inventory is removed when it is a consumable; any other first item
/// throws (`getConsumableById(id)` is null).
fn locust<H: Host>(h: &mut H, node: Option<&H::Node>) -> Result<bool> {
    let target = entity(h, node)?;
    if !h.can_combat_special(target.as_ref())? {
        return Ok(false);
    }
    let me = h.this()?;
    let anim = h.attack_animation(&me)?.ok_or(Error::Null)?;
    h.animate(&me, anim)?;
    h.graphics(&me, Gfx::of(1346), 0)?;
    let target = target.ok_or(Error::Null)?;
    h.graphics(&target, Gfx::of(1347), 0)?;
    if h.kind(&target) == NodeKind::Player
        && let Some(item) = h.inventory(&target)?.into_iter().flatten().next()
    {
        if !h.consumable(item.id)? {
            return Err(Error::Null);
        }
        h.inventory_remove(&target, item)?;
    }
    Ok(true)
}

/// `GiantChinchompaNPC.specialMove`.
fn chinchompa<H: Host>(h: &mut H) -> Result<bool> {
    if !h.is_owner_attackable()? {
        return Ok(false);
    }
    let owner = h.owner()?;
    let at = h.location(&owner)?.ok_or(Error::Null)?;
    let mut entities = h.local_entities(at, 6)?;
    if let Some(i) = entities.iter().position(|e| *e == owner) {
        entities.remove(i);
    }
    let me = h.this()?;
    if let Some(i) = entities.iter().position(|e| *e == me) {
        entities.remove(i);
    }
    h.send_chat(&me, "Squeak!")?;
    h.animate(&me, Anim::mid(7758))?;
    h.graphics(&me, Gfx::of(1364), 0)?;
    h.submit(
        3,
        SpecialPulse::Chinchompa {
            familiar: me,
            entities,
        },
    )?;
    Ok(true)
}

/// The chinchompa's `Pulse(3, owner, this)`.
pub(super) fn chinchompa_pulse<H: Host>(
    h: &mut H,
    familiar: &H::Node,
    entities: &[H::Node],
) -> Result<bool> {
    for e in entities {
        if h.can_combat_special_quiet(Some(e))? {
            let hit = h.random(13)?;
            h.manual_hit(e, familiar, hit)?;
        }
    }
    h.dismiss()?;
    Ok(true)
}

/// `ForgeRegentNPC.specialMove`: the draw repeats while it picks an empty
/// slot.
fn forge_regent<H: Host>(h: &mut H, node: Option<&H::Node>) -> Result<bool> {
    let target = entity(h, node)?;
    let player = match target {
        Some(t) if h.kind(&t) == NodeKind::Player => t,
        _ => {
            let owner = h.owner()?;
            h.message(&owner, "You can't use this special on an npc.")?;
            return Ok(false);
        }
    };
    if !h.can_combat_special(Some(&player))? {
        return Ok(false);
    }
    if h.free_slots(&player)? < 1 {
        let owner = h.owner()?;
        h.message(&owner, "The target doesn't have enough inventory space.")?;
        return Ok(false);
    }
    let weapon = h.equipment(&player, SLOT_WEAPON)?;
    let shield = h.equipment(&player, SLOT_SHIELD)?;
    if weapon.is_none() && shield.is_none() {
        let owner = h.owner()?;
        h.message(&owner, "The target doesn't have a weapon or shield.")?;
        return Ok(false);
    }
    let mut remove = None;
    while remove.is_none() {
        remove = if h.random(2)? == 1 { weapon } else { shield };
    }
    let remove = remove.ok_or(Error::Null)?;
    let me = h.this()?;
    h.graphics(&me, Gfx::of(1394), 0)?;
    h.graphics(&player, Gfx::of(1393), 0)?;
    if h.equipment_remove(&player, remove)? {
        h.inventory_add(&player, remove)?;
    }
    Ok(true)
}

/// `callToArms`'s pulse: the teleport animation at the first run, the
/// teleport at the third.
pub(super) fn call_to_arms_pulse<H: Host>(
    h: &mut H,
    owner: &H::Node,
    counter: &Counter,
) -> Result<bool> {
    match counter.increment() {
        1 => h.visualize(owner, Anim::mid(8136), Gfx::of(1503))?,
        3 => {
            h.unlock(owner)?;
            h.set_teleport_location(owner, OUTPOST)?;
            h.visualize(owner, Anim::mid(8137), Gfx::of(1502))?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}

/// `handleFamiliarTick()`: the void spinner heals itself 1 every 25 ticks.
pub(super) fn familiar_tick<H: Host>(h: &mut H, class: Class) -> Result<()> {
    if class == Class::Void(Void::Spinner) && h.field("healDelay")? < h.ticks()? {
        let me = h.this()?;
        h.heal(&me, 1)?;
        let ticks = h.ticks()?;
        h.set_field("healDelay", ticks.wrapping_add(25))?;
    }
    Ok(())
}

/// `adjustPlayerBattle(state)`.
pub(super) fn adjust_player_battle<H: Host>(
    h: &mut H,
    class: Class,
    battle: &Battle<H::Node>,
) -> Result<()> {
    match class {
        Class::SpiritScorpion if battle.style == Some(Style::Range) => {
            // isCharged() is read before the weapon (a null weapon throws
            // only when charged).
            if h.is_charged()? {
                let (id, name) = battle.weapon.clone().ok_or(Error::Null)?;
                if h.item_name(id.wrapping_add(6))?.starts_with(&name) {
                    h.set_charged(false)?;
                    let owner = h.owner()?;
                    let victim = battle.victim.clone().ok_or(Error::Null)?;
                    h.apply_poison(&victim, &owner, 1)?;
                }
            }
        }
        Class::Void(Void::Shifter) => {
            let owner = h.owner()?;
            let percentage = (f64::from(h.static_level(&owner, HITPOINTS)?) * 0.10) as i32;
            if h.lifepoints(&owner)? < percentage {
                h.set_teleport_location(&owner, OUTPOST)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// `onAttack(entity)`: the chinchompa casts its special at a draw of 10 of
/// `random(20)`.
pub(super) fn on_attack<H: Host>(h: &mut H, class: Class) -> Result<()> {
    if class == Class::GiantChinchompa && h.random(20)? == 10 {
        h.execute_special_move(None)?;
    }
    Ok(())
}
