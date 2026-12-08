//! `MysteriousRuinListener`: a talisman used on the ruins, "enter" with a
//! tiara or a talisman staff worn, and the equipment's altar varbits.
use super::{
    Altar, Host, RUINS, Result, Ruins, STAFFS, TALISMANS, TIARAS, staff_for_item,
    talisman_for_item, tiara_for_item,
};

pub const LISTENER_CLASS: &str = "content.global.skill.runecrafting.MysteriousRuinListener";
/// `ALTAR_VARP`.
pub const ALTAR_VARP: i32 = 491;
/// `Animations.HUMAN_BURYING_BONES_827`.
pub const ANIMATION: i32 = 827;
pub const NOTHING_INTERESTING: &str = "Nothing interesting happens.";
/// `Items.OMNI_TIARA_13655`, `Items.OMNI_TALISMAN_STAFF_13642`.
pub const OMNI_EQUIP: [i32; 2] = [13655, 13642];
/// `VarrockAchivementDiary.EasyTasks.ENTER_EARTH_ALTAR`.
pub const ENTER_EARTH_ALTAR: i32 = 13;

/// A registration of `defineListeners`, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum Registration {
    /// `onUseWith(SCENERY, used, *with)`.
    UseWith { used: Vec<i32>, with: Vec<i32> },
    /// `on(ids, SCENERY, "enter")`.
    On { ids: Vec<i32>, option: &'static str },
    /// `onEquip(ids)`.
    Equip(Vec<i32>),
    /// `onUnequip(ids)`.
    Unequip(Vec<i32>),
}

/// `allowedUsed`: every talisman.
pub fn allowed_used() -> Vec<i32> {
    TALISMANS.iter().map(|t| t.item).collect()
}
/// `allowedWith`: every ruin's ids (the varbit first).
pub fn allowed_with() -> Vec<i32> {
    RUINS.iter().flat_map(|r| r.object_ids).collect()
}
/// `rcItems` (`tiaras + staffs`).
pub fn rc_items() -> Vec<i32> {
    TIARAS
        .iter()
        .map(|t| t.item)
        .chain(STAFFS.iter().map(|s| s.item))
        .collect()
}

pub fn registrations() -> Vec<Registration> {
    vec![
        Registration::UseWith {
            used: allowed_used(),
            with: allowed_with(),
        },
        Registration::On {
            ids: allowed_with(),
            option: "enter",
        },
        Registration::Equip(rc_items()),
        Registration::Unequip(rc_items()),
    ]
}

/// A script the runecrafting listeners queue (`queueScript`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Script {
    /// `submitTeleportScript`'s lambda.
    Teleport(&'static Ruins),
    /// The equip and unequip lambdas' `updateVarbits`.
    UpdateVarbits,
    /// TalismanEnchantingListener's `enchantTalisman` lambda.
    Enchant { altar: &'static Altar, tiara: bool },
    /// AbyssPlugin's `handleObstacle` lambda.
    Obstacle(super::abyss::Obstacle),
}
impl Script {
    /// The script's body at `stage`.
    pub fn run<H: Host + ?Sized>(&self, h: &mut H, stage: i32) -> Result<bool> {
        match self {
            Self::Enchant { altar, tiara } => super::enchant::script(h, altar, *tiara, stage),
            Self::Obstacle(o) => super::abyss::obstacle_step(h, *o, stage),
            Self::Teleport(ruin) => {
                h.teleport(ruin.end)?;
                if ruin.name == "EARTH" {
                    h.finish_task("VARROCK", 0, ENTER_EARTH_ALTAR)?;
                }
                Ok(true)
            }
            Self::UpdateVarbits => {
                update_varbits(h)?;
                h.stop_executing()
            }
        }
    }
}

/// `checkReq(player, altar)`.
pub fn check_req<H: Host + ?Sized>(h: &mut H, altar: &Altar) -> Result<bool> {
    if !h.quest_complete(super::RUNE_MYSTERIES)? {
        h.message("You need to finish the Rune Mysteries Quest in order to do this.")?;
        return Ok(false);
    }
    match altar.name {
        "ASTRAL" => {
            if !h.has_requirement(super::LUNAR_DIPLOMACY)? {
                return Ok(false);
            }
        }
        "DEATH" => {
            if !h.has_requirement(super::MOURNINGS_END_PART_II)? {
                return Ok(false);
            }
        }
        "BLOOD" => {
            if !h.has_requirement(super::LEGACY_OF_SEERGAZE)? {
                return Ok(false);
            }
        }
        "LAW" => {
            if !h.can_enter_entrana()? {
                h.message(
                    "The power of Saradomin prevents you from taking armour or weaponry to Entrana.",
                )?;
                return Ok(false);
            }
        }
        "COSMIC" => {
            if !h.quest_complete(super::LOST_CITY)? {
                h.message("You need to have completed the Lost City quest in order to do that.")?;
                return Ok(false);
            }
        }
        _ => return Ok(true),
    }
    Ok(true)
}

/// The talisman used on the ruins (`handleTalisman`).
pub fn handle_talisman<H: Host + ?Sized>(h: &mut H, used: i32, with: i32) -> Result<bool> {
    let Some(ruin) = super::ruins_for_object(with) else {
        return Ok(false);
    };
    let Some(altar) = ruin.altar() else {
        return Ok(false);
    };
    if !check_req(h, altar)? {
        return Ok(true);
    }
    let talisman = talisman_for_item(used).map(|t| t.name);
    let own = ruin.talisman().map(|t| t.name);
    if talisman != Some("OMNI") && talisman != own && talisman != Some("ELEMENTAL") {
        h.message(NOTHING_INTERESTING)?;
        return Ok(false);
    }
    if talisman == Some("ELEMENTAL") && !matches!(own, Some("AIR" | "WATER" | "FIRE" | "EARTH")) {
        h.message(NOTHING_INTERESTING)?;
        return Ok(false);
    }
    // teleportToRuinTalisman.
    h.lock(4)?;
    h.animate_api(ANIMATION, false)?;
    let name = h.item_name(used)?;
    h.message(&format!(
        "You hold the {name} towards the mysterious ruins."
    ))?;
    submit_teleport(h, ruin, 3)?;
    Ok(true)
}

/// "enter" (`handleTiaraOrStaff`).
pub fn handle_tiara_or_staff<H: Host + ?Sized>(h: &mut H, object: i32) -> Result<bool> {
    let Some(ruin) = super::ruins_for_object(object) else {
        return Ok(false);
    };
    let Some(altar) = ruin.altar() else {
        return Ok(false);
    };
    if !check_req(h, altar)? {
        return Ok(true);
    }
    let tiara = h
        .item_from_equipment("HEAD")?
        .and_then(tiara_for_item)
        .map(|t| t.name);
    let staff = h
        .item_from_equipment("WEAPON")?
        .and_then(staff_for_item)
        .map(|s| s.name);
    let own_tiara = ruin.tiara().map(|t| t.name);
    let own_staff = ruin.staff().map(|s| s.name);
    let valid_tiara = tiara.is_some() && (tiara == own_tiara || tiara == Some("OMNI"));
    let valid_staff = staff.is_some() && (staff == own_staff || staff == Some("OMNI"));
    if !valid_tiara && !valid_staff {
        h.message(NOTHING_INTERESTING)?;
        return Ok(false);
    }
    submit_teleport(h, ruin, 0)?;
    Ok(true)
}

/// `submitTeleportScript(player, ruin, delay)`.
fn submit_teleport<H: Host + ?Sized>(h: &mut H, ruin: &'static Ruins, delay: i32) -> Result<()> {
    h.message("You feel a powerful force take hold of you.")?;
    h.queue_script(delay, "WEAK", Script::Teleport(ruin))
}

/// The equip and unequip lambdas: `queueScript(player, 1, SOFT)`.
pub fn equip_changed<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    h.queue_script(1, "SOFT", Script::UpdateVarbits)?;
    Ok(true)
}

/// `updateVarbits(player)`.
pub fn update_varbits<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    let tiara = h.item_from_equipment("HEAD")?;
    let staff = h.item_from_equipment("WEAPON")?;
    let active: Vec<i32> = tiara.into_iter().chain(staff).collect();
    h.set_varp(ALTAR_VARP, 0, true)?;
    let equipment = rc_items();
    for item in active.into_iter().filter(|i| equipment.contains(i)) {
        if OMNI_EQUIP.contains(&item) {
            h.set_varp(ALTAR_VARP, 6143, true)?;
            break;
        }
        let ruin = tiara_for_item(item)
            .and_then(|t| super::talisman_named(t.name))
            .and_then(|t| t.ruin())
            .or_else(|| {
                staff_for_item(item)
                    .and_then(|s| super::talisman_named(s.name))
                    .and_then(|t| t.ruin())
            });
        if let Some(ruin) = ruin {
            h.set_varbit(ruin.object_ids[0], 1, true)?;
        }
    }
    Ok(())
}
