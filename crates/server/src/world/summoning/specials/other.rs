//! The familiar classes ported after the first eighteen: their
//! constructors, `specialMove` bodies, `visualizeSpecialMove`, `getText`,
//! `isAllowed` and `isCharged` overrides, and the pulses they submit.
//!
//! - beasts of burden: `AbyssalLurkerNPC`, `AbyssalParasiteNPC`,
//!   `BullAntNPC`, `SpiritTerrorbirdNPC`, `WarTortoiseNPC`,
//!   `SpiritKalphiteNPC` (its special is `return false` in the original);
//! - specials that answer false: `KaramthulhuOverlordNPC`, `LavaTitanNPC`,
//!   `PrayingMantisNPC`, `SpiritDagannothNPC`, `SwampTitanNPC`,
//!   `TalonBeastNPC`, `GiantEntNPC`;
//! - the owner's boosts: `ObsidianGolemNPC`, `WolpertingerNPC` and the
//!   three `ElementalTitanNPC` classes (`FireTitanNPC`, `IceTitanNPC`,
//!   `MossTitanNPC`);
//! - combat specials: `BarkerToadNPC`, `GeyserTitanNPC`,
//!   `HoneyBadgerNPC`, `VampireBatNPC`, `SpiritMosquitoNPC`,
//!   `DesertWyrmNPC`, `StrangerPlantNPC` and the seven classes of
//!   `CockatriceFamiliarNPC` (`petrifyingGaze` and its pulse).
use super::*;

/// `Skills` ids used here.
pub const RANGE: i32 = 4;
pub const PRAYER: i32 = 5;
pub const FIREMAKING: i32 = 11;
pub const MINING: i32 = 14;
pub const AGILITY: i32 = 16;
pub const SUMMONING: i32 = 23;

/// `WeaponInterface.STYLE_CAST`.
pub const STYLE_CAST: i32 = 8;

/// `CockatriceFamiliarNPC.COCKATRICE_EGG`.
const COCKATRICE_EGG: (i32, i32) = (12109, 1);

/// The constructor of a class of this module, from the shapes `construction`
/// builds (`plain`: a `Familiar`; `forager`: a `Forager`).
pub(super) fn construction(class: Class) -> Construction {
    fn plain(
        ticks: i32,
        pouch_id: i32,
        special_cost: i32,
        attack_style: i32,
        ids: &[i32],
    ) -> Construction {
        Construction {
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
        }
    }
    fn forager(
        ticks: i32,
        pouch_id: i32,
        special_cost: i32,
        attack_style: i32,
        ids: &[i32],
        items: &[(i32, i32)],
    ) -> Construction {
        Construction {
            burden: Some(30),
            forager: Some(items.to_vec()),
            ..plain(ticks, pouch_id, special_cost, attack_style, ids)
        }
    }
    let burden = |ticks, pouch, cost, size, style, ids: &[i32]| Construction {
        burden: Some(size),
        ..plain(ticks, pouch, cost, style, ids)
    };
    let boosted = |c: Construction, boosts: &[(i32, f64)]| Construction {
        boosts: boosts.to_vec(),
        ..c
    };
    match class {
        Class::AbyssalLurker => burden(4100, 12037, 3, 7, STYLE_CAST, &[6820, 6821]),
        // BurdenBeast(owner, id, ticks, pouch, cost, size): STYLE_DEFENSIVE.
        Class::AbyssalParasite => burden(3000, 12035, 1, 7, STYLE_DEFENSIVE, &[6818, 6819]),
        Class::BarkerToad => plain(800, 12123, 6, STYLE_AGGRESSIVE, &[6889, 6890]),
        Class::BullAnt => burden(3000, 12087, 12, 9, STYLE_CONTROLLED, &[6867, 6868]),
        Class::SpiritTerrorbird => burden(3600, 12007, 8, 12, STYLE_CONTROLLED, &[6794, 6795]),
        Class::WarTortoise => burden(4300, 12031, 20, 18, STYLE_DEFENSIVE, &[6815, 6816]),
        Class::SpiritKalphite => burden(2200, 12063, 6, 6, STYLE_DEFENSIVE, &[6994, 6995]),
        Class::KaramthulhuOverlord => plain(4400, 12023, 3, STYLE_RANGE_ACCURATE, &[6809, 6810]),
        Class::LavaTitan => boosted(
            plain(6100, 12788, 4, STYLE_AGGRESSIVE, &[7341, 7342]),
            &[(MINING, 10.0), (FIREMAKING, 10.0)],
        ),
        Class::PrayingMantis => plain(6900, 12011, 6, STYLE_ACCURATE, &[6798, 6799]),
        Class::SpiritDagannoth => plain(5700, 12017, 6, STYLE_CONTROLLED, &[6804, 6805]),
        Class::SwampTitan => plain(5600, 12776, 6, STYLE_ACCURATE, &[7329, 7330]),
        Class::TalonBeast => plain(4900, 12794, 6, STYLE_AGGRESSIVE, &[7347, 7348]),
        Class::GiantEnt => forager(
            4900,
            12013,
            6,
            STYLE_CONTROLLED,
            &[6800, 6801],
            &[(1521, 1)],
        ),
        Class::ObsidianGolem => boosted(
            plain(5500, 12792, 12, STYLE_AGGRESSIVE, &[7345, 7346]),
            &[(MINING, 7.0)],
        ),
        Class::Wolpertinger => boosted(
            plain(6200, 12089, 1, STYLE_CAST, &[6869, 6870]),
            &[(HUNTER, 5.0)],
        ),
        Class::ElementalTitan(Element::Fire) => plain(6200, 12802, 20, STYLE_CAST, &[7355, 7356]),
        Class::ElementalTitan(Element::Ice) => {
            plain(6400, 12806, 20, STYLE_ACCURATE, &[7359, 7360])
        }
        Class::ElementalTitan(Element::Moss) => {
            plain(5800, 12804, 20, STYLE_AGGRESSIVE, &[7357, 7358])
        }
        Class::GeyserTitan => plain(6900, 12786, 6, STYLE_RANGE_ACCURATE, &[7339, 7340]),
        Class::HoneyBadger => plain(2500, 12065, 4, STYLE_AGGRESSIVE, &[6845, 6846]),
        Class::VampireBat => plain(3300, 12053, 4, STYLE_CONTROLLED, &[6835, 6836]),
        Class::SpiritMosquito => Construction {
            poison_immune: true,
            ..plain(1200, 12778, 3, STYLE_ACCURATE, &[7331, 7332])
        },
        Class::DesertWyrm => boosted(
            forager(1900, 12049, 6, STYLE_AGGRESSIVE, &[6831, 6832], &[]),
            &[(MINING, 1.0)],
        ),
        // Forager(owner, id, ticks, pouch, cost, items...): STYLE_DEFENSIVE.
        Class::StrangerPlant => {
            forager(4900, 12045, 6, STYLE_DEFENSIVE, &[6827, 6828], &[(464, 1)])
        }
        Class::Cockatrice(gaze) => {
            let (pouch, ids) = match gaze {
                Gaze::Cockatrice => (12095, [6875, 6876]),
                Gaze::Guthatrice => (12097, [6877, 6878]),
                Gaze::Zamatrice => (12101, [6881, 6882]),
                Gaze::Pengatrice => (12103, [6883, 6884]),
                Gaze::Coraxatrice => (12105, [6885, 6886]),
                Gaze::Vulatrice => (12107, [6887, 6888]),
                Gaze::Saratrice => (12099, [6879, 6880]),
            };
            forager(3600, pouch, 3, STYLE_CAST, &ids, &[COCKATRICE_EGG])
        }
        other => unreachable!("{other:?} is constructed by specials"),
    }
}

/// The skill a cockatrice's `petrifyingGaze` drains.
pub fn gaze_skill(gaze: Gaze) -> i32 {
    match gaze {
        Gaze::Cockatrice => DEFENCE,
        Gaze::Guthatrice => ATTACK,
        Gaze::Zamatrice => STRENGTH,
        Gaze::Pengatrice => MAGIC,
        Gaze::Coraxatrice => SUMMONING,
        Gaze::Vulatrice => RANGE,
        Gaze::Saratrice => PRAYER,
    }
}

/// The class's `getText()` (`Familiar`'s "" unless overridden).
pub fn text(class: Class) -> &'static str {
    match class {
        Class::SpiritKalphite => "Hsssss!",
        Class::ObsidianGolem => "Onwards, to Glory!",
        Class::HoneyBadger => "Raaaar!",
        Class::PackYak => "Baroo!",
        _ => "",
    }
}

/// The owner graphics of a class's `visualizeSpecialMove()` override that
/// only visualizes the owner with animation 7660.
pub fn owner_special_graphics(class: Class) -> Option<i32> {
    match class {
        Class::AbyssalLurker | Class::BullAnt => Some(1296),
        Class::SpiritTerrorbird => Some(1295),
        Class::WarTortoise => Some(1310),
        Class::Wolpertinger | Class::ElementalTitan(Element::Ice) => Some(1306),
        Class::HoneyBadger => Some(1399),
        Class::UnicornStallion => Some(1298),
        _ => None,
    }
}

/// The class's `isAllowed(owner, item)` override before `super.isAllowed`:
/// false (after the message) refuses, true goes on to `BurdenBeast`'s.
pub fn allowed<H: Host>(h: &mut H, class: Class, item: Item) -> Result<bool> {
    if matches!(class, Class::AbyssalLurker | Class::AbyssalParasite)
        && item.id != 1436
        && item.id != 7936
    {
        let owner = h.owner()?;
        h.message(&owner, "Your familiar can only hold unnoted essence.")?;
        return Ok(false);
    }
    Ok(true)
}

/// The class's `isCharged()` (`HoneyBadgerNPC` overrides `Familiar`'s).
pub fn is_charged<H: Host>(h: &mut H, class: Class) -> Result<bool> {
    if class == Class::HoneyBadger {
        if h.charged()? {
            let owner = h.owner()?;
            h.message(&owner, "Your honey badger is already enraged!")?;
            return Ok(true);
        }
        return Ok(false);
    }
    h.is_charged()
}

/// The class's `specialMove(special)`.
pub(super) fn special_move<H: Host>(
    h: &mut H,
    class: Class,
    node: Option<&H::Node>,
) -> Result<bool> {
    match class {
        Class::SpiritKalphite
        | Class::KaramthulhuOverlord
        | Class::LavaTitan
        | Class::PrayingMantis
        | Class::SpiritDagannoth
        | Class::SwampTitan
        | Class::TalonBeast
        | Class::GiantEnt => Ok(false),
        Class::AbyssalLurker => {
            let me = h.this()?;
            h.visualize(&me, Anim::mid(7682), Gfx::of(0))?;
            let owner = h.owner()?;
            h.update_level_by(&owner, AGILITY, 4)?;
            h.update_level_by(&owner, THIEVING, 4)?;
            Ok(true)
        }
        Class::AbyssalParasite => {
            let target = entity(h, node)?;
            if !h.can_combat_special(target.as_ref())? {
                return Ok(false);
            }
            let me = h.this()?;
            h.face_temporary(&me, target.as_ref(), None, 2)?;
            h.send_familiar_hit(target.as_ref(), 7, None)?;
            h.visualize(&me, Anim::mid(7672), Gfx::of(1422))?;
            h.projectile(&me, target.as_ref(), magic(1423, 40, 36, 51, 10))?;
            let t = target.ok_or(Error::Null)?;
            let amount = h.random_range(1, 3)?;
            h.decrement_prayer_points(&t, f64::from(amount))?;
            Ok(true)
        }
        Class::BarkerToad => {
            let target = entity(h, node)?;
            if !h.can_combat_special(target.as_ref())? {
                return Ok(false);
            }
            let me = h.this()?;
            let anim = h.attack_animation(&me)?.ok_or(Error::Null)?;
            h.animate(&me, anim)?;
            h.graphics(&me, Gfx::of(1403), 0)?;
            h.send_familiar_hit(target.as_ref(), 8, Some(Gfx::of(1404)))?;
            Ok(true)
        }
        Class::BullAnt => {
            let owner = h.owner()?;
            if h.run_energy(&owner)? >= 100.0 {
                h.message(&owner, "You already have full run energy.")?;
                return Ok(false);
            }
            let amount = h.static_level(&owner, AGILITY)? / 2;
            let me = h.this()?;
            h.visualize(&me, Anim::mid(7896), Gfx::of(1382))?;
            h.update_run_energy(&owner, f64::from(amount.wrapping_neg()))?;
            Ok(true)
        }
        Class::SpiritTerrorbird => {
            let me = h.this()?;
            h.visualize(&me, Anim::mid(1009), Gfx::of(1521))?;
            let owner = h.owner()?;
            h.update_level_by(&owner, AGILITY, 2)?;
            let level = h.static_level(&owner, AGILITY)?;
            h.update_run_energy(&owner, -f64::from(level) / 2.0)?;
            Ok(true)
        }
        Class::WarTortoise => {
            let owner = h.owner()?;
            let level = h.static_level(&owner, DEFENCE)?;
            h.update_level(&owner, DEFENCE, 9, level.wrapping_add(9))?;
            let me = h.this()?;
            h.visualize(&me, Anim::mid(8288), Gfx::of(1414))?;
            Ok(true)
        }
        Class::ObsidianGolem => {
            let me = h.this()?;
            h.graphics(&me, Gfx::of(1465), 0)?;
            let owner = h.owner()?;
            h.update_level_by(&owner, STRENGTH, 9)?;
            Ok(true)
        }
        Class::Wolpertinger => {
            let owner = h.owner()?;
            let level = h.static_level(&owner, MAGIC)?;
            h.update_level(&owner, MAGIC, 7, level.wrapping_add(7))?;
            let me = h.this()?;
            h.visualize(&me, Anim::mid(8267), Gfx::of(1464))?;
            Ok(true)
        }
        Class::ElementalTitan(_) => elemental_titan(h),
        Class::GeyserTitan => {
            let target = entity(h, node)?;
            if !h.can_combat_special(target.as_ref())? {
                return Ok(false);
            }
            let me = h.this()?;
            h.visualize(
                &me,
                Anim::mid(7883),
                Gfx {
                    id: 1375,
                    height: 315,
                },
            )?;
            let t = target.clone().ok_or(Error::Null)?;
            let mut def_bonus: i32 = 0;
            for i in 5..11 {
                // target.getProperties().getBonuses()[i], read each time.
                let bonuses = h.bonuses(&t)?;
                let b = *bonuses
                    .get(i)
                    .ok_or_else(|| Error::Binding("ArrayIndexOutOfBoundsException".into()))?;
                def_bonus = def_bonus.wrapping_add(b);
            }
            let mut max_hit = def_bonus / 40;
            if max_hit <= 1 {
                max_hit = h.random_range(0, 3)?;
            }
            if max_hit > 30 {
                max_hit = h.random_range(20, 30)?;
            }
            h.projectile(
                &me,
                target.as_ref(),
                Projectile {
                    kind: ProjectileKind::Ranged,
                    ..magic(1376, 300, 30, 0, 45)
                },
            )?;
            h.send_familiar_hit(target.as_ref(), max_hit, Some(Gfx::of(1377)))?;
            Ok(true)
        }
        Class::HoneyBadger => {
            if is_charged(h, class)? {
                return Ok(false);
            }
            h.charge()?;
            let me = h.this()?;
            h.visualize(
                &me,
                Anim {
                    id: 7928,
                    priority: Priority::High,
                },
                Gfx::of(1397),
            )?;
            Ok(true)
        }
        Class::VampireBat => {
            let target = entity(h, node)?;
            if !h.can_combat_special(target.as_ref())? {
                return Ok(false);
            }
            if h.random(10)? < 4 {
                let owner = h.owner()?;
                h.heal(&owner, 2)?;
            }
            let me = h.this()?;
            h.visualize(&me, Anim::mid(8275), Gfx::of(1323))?;
            let t = target.ok_or(Error::Null)?;
            let hit = h.random(12)?;
            h.manual_hit(&t, &me, hit)?;
            Ok(true)
        }
        Class::SpiritMosquito => {
            let target = entity(h, node)?;
            if !h.can_attack(target.as_ref())? {
                return Ok(false);
            }
            let me = h.this()?;
            h.visualize(&me, Anim::mid(8032), Gfx::of(1442))?;
            h.combat_attack(&me, target.as_ref())?;
            Ok(true)
        }
        Class::DesertWyrm => {
            let target = entity(h, node)?;
            if !h.can_combat_special(target.as_ref())? {
                return Ok(false);
            }
            let me = h.this()?;
            h.face_temporary(&me, target.as_ref(), None, 2)?;
            h.visualize(&me, Anim::mid(7795), Gfx::of(1410))?;
            h.projectile(&me, target.as_ref(), magic(1411, 40, 36, 51, 10))?;
            h.send_familiar_hit(target.as_ref(), 5, None)?;
            Ok(true)
        }
        Class::StrangerPlant => {
            let target = entity(h, node)?;
            if !h.can_combat_special(target.as_ref())? {
                return Ok(false);
            }
            if h.random(2)? == 1 {
                let t = target.clone().ok_or(Error::Null)?;
                let owner = h.owner()?;
                h.apply_poison(&t, &owner, 20)?;
            }
            let me = h.this()?;
            h.animate(&me, Anim::mid(8211))?;
            h.projectile(
                &me,
                target.as_ref(),
                Projectile {
                    kind: ProjectileKind::Ranged,
                    ..magic(1508, 50, 40, 1, 45)
                },
            )?;
            let t = target.clone().ok_or(Error::Null)?;
            h.graphics(&t, Gfx::of(1511), 0)?;
            h.send_familiar_hit(target.as_ref(), 2, None)?;
            Ok(false)
        }
        Class::Cockatrice(gaze) => {
            let target = entity(h, node)?;
            if !h.can_combat_special(target.as_ref())? {
                return Ok(false);
            }
            let me = h.this()?;
            h.face_temporary(&me, target.as_ref(), None, 2)?;
            h.visualize(&me, Anim::mid(7762), Gfx::of(1467))?;
            h.submit(
                1,
                SpecialPulse::Gaze {
                    familiar: me,
                    target,
                    skill: gaze_skill(gaze),
                },
            )?;
            Ok(true)
        }
        other => unreachable!("{other:?}'s special is specials'"),
    }
}

/// `ElementalTitanNPC.specialMove`: Defence raised by an eighth, then up to
/// 8 lifepoints past the maximum.
fn elemental_titan<H: Host>(h: &mut H) -> Result<bool> {
    let owner = h.owner()?;
    let current = h.level(&owner, DEFENCE)?;
    let maximum = h.static_level(&owner, DEFENCE)?;
    h.update_level(
        &owner,
        DEFENCE,
        ((1.0 + 0.125) * f64::from(current)) as i32,
        ((1.0 + 0.125) * f64::from(maximum)) as i32,
    )?;
    let current_hp = h.lifepoints(&owner)?;
    let max_hp = h.maximum_lifepoints(&owner)?.wrapping_add(8);
    let heal = max_hp.wrapping_sub(current_hp).min(8);
    if heal > 0 {
        h.heal_no_restrictions(&owner, heal)?;
        return Ok(true);
    }
    h.message(&owner, "You are already at maximum hitpoints!")?;
    Ok(false)
}

/// `petrifyingGaze`'s `Pulse(1, owner, familiar, target)`.
pub(super) fn gaze_pulse<H: Host>(
    h: &mut H,
    familiar: &H::Node,
    target: Option<&H::Node>,
    skill: i32,
) -> Result<bool> {
    let target = target.ok_or(Error::Null)?;
    if skill == PRAYER {
        h.decrement_prayer_points(target, 3.0)?;
    } else {
        h.update_level(target, skill, -3, 0)?;
    }
    h.projectile(familiar, Some(target), magic(1468, 40, 36, 71, 10))?;
    h.send_familiar_hit(Some(target), 10, Some(Gfx::of(1469)))?;
    Ok(true)
}
