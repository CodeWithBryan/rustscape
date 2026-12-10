//! The Ectofuntus: `content.region.morytania.phas.handlers.BoneGrinderListener`
//! (the hopper, the wheel and the bin, with its four pulses),
//! `EctoplasmFillPlugin` (a bucket on the slime) and PhasmatysZone's
//! `worship` (its `case 5282` of `interact`), with the `Bones` table's
//! bonemeal ids.
//!
//! The listener's lambdas are [`fill`], [`wind`], [`status`] and [`empty`];
//! its `onUseWith(SCENERY, LOADER, *boneIDs)` registers the loader as the
//! used item and the bones as the scenery (the original's argument order),
//! so a bone used on the loader finds no registration. The pulses are
//! [`GrinderPulse`]; the slime's are [`handle_fill`] and [`EctoplasmPulse`].
use super::{Host, Result};

/// The classes (`scan.contentInterfaces`, `scan.initializable` through
/// PhasmatysZone's `newInstance`, and the zone).
pub const CLASS: &str = "content.region.morytania.phas.handlers.BoneGrinderListener";
pub const FILL_CLASS: &str = "content.region.morytania.phas.handlers.EctoplasmFillPlugin";
pub const ZONE_CLASS: &str = "content.region.morytania.phas.handlers.PhasmatysZone";
/// `Scenery.LOADER_11162`, `BONE_GRINDER_11163`, `BIN_11164`.
pub const LOADER: i32 = 11162;
pub const GRINDER: i32 = 11163;
pub const BIN: i32 = 11164;
/// The Ectofuntus (PhasmatysZone's `case 5282`).
pub const ECTOFUNTUS: i32 = 5282;
pub const LOADED_BONE_KEY: &str = "/save:bonegrinder-bones";
pub const BONE_HOPPER_KEY: &str = "/save:bonegrinder-hopper";
pub const BONE_BIN_KEY: &str = "/save:bonegrinder-bin";
/// `FILL_ANIM`, `WIND_ANIM`, `SCOOP_ANIM`.
pub const FILL_ANIM: i32 = 1649;
pub const WIND_ANIM: i32 = 1648;
pub const SCOOP_ANIM: i32 = 1650;
/// `Sounds.FILL_GRINDER_1133`, `GRINDER_GRINDING_1131`, `GRINDER_EMPTY_1136`,
/// `FILL_ECTOPLASM_1132`, `PRAYER_BOOST_2671`.
pub const FILL_SOUND: i32 = 1133;
pub const WIND_SOUND: i32 = 1131;
pub const EMPTY_SOUND: i32 = 1136;
pub const ECTOPLASM_SOUND: i32 = 1132;
pub const WORSHIP_SOUND: i32 = 2671;
/// `Items.EMPTY_POT_1931`, the bucket 1925, the ectoplasm 4286, the two
/// marinated jogre bones.
pub const POT: i32 = 1931;
pub const BUCKET: i32 = 1925;
pub const ECTOPLASM: i32 = 4286;
pub const MARINATED: [i32; 2] = [3130, 3133];
/// EctoplasmFillPlugin's slime objects and its animation.
pub const SLIME: [i32; 5] = [5461, 17116, 17117, 17118, 17119];
pub const SLIME_ANIM: i32 = 4471;
/// PhasmatysZone's worship animation.
pub const WORSHIP_ANIM: i32 = 1651;
/// `Skills.PRAYER`.
pub const PRAYER: i32 = 5;

/// `Bones(itemId, experience, bonemealId)`, in declaration order.
pub const BONES: [(i32, f64, Option<i32>); 31] = [
    (526, 4.5, Some(4255)),
    (2530, 4.5, Some(4255)),
    (3187, 4.5, Some(4255)),
    (2859, 4.5, Some(4257)),
    (528, 4.5, Some(4258)),
    (3179, 16.0, Some(4256)),
    (3180, 18.0, Some(4270)),
    (3181, 18.0, Some(4855)),
    (3182, 18.0, Some(5615)),
    (3183, 5.0, Some(4260)),
    (3185, 5.0, Some(6728)),
    (3186, 5.0, Some(6810)),
    (530, 5.3, Some(4261)),
    (532, 15.0, Some(4262)),
    (3125, 15.0, Some(4263)),
    (4812, 22.5, Some(4264)),
    (3123, 25.0, Some(4265)),
    (534, 30.0, Some(4266)),
    (6812, 50.0, Some(4267)),
    (536, 72.0, Some(4268)),
    (4830, 84.0, Some(4852)),
    (4832, 96.0, Some(4853)),
    (6729, 125.0, Some(4271)),
    (4834, 140.0, Some(4854)),
    (3127, 16.0, Some(4259)),
    (3128, 17.0, None),
    (3129, 17.0, None),
    (3130, 18.0, None),
    (3131, 17.0, None),
    (3132, 17.0, None),
    (3133, 18.0, None),
];

/// `Bones.forBoneMeal(id)`: the first row with that bonemeal.
pub fn for_bone_meal(id: i32) -> Option<usize> {
    BONES.iter().position(|(_, _, meal)| *meal == Some(id))
}

/// The grinder's pulses. `Fill`, `Wind` and `Empty` are handleFill's,
/// handleWind's and handleEmpty's `object : Pulse()` (delay 1); `Auto` is
/// handleFill's pulse with the bones held, whose `delay` it sets itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GrinderPulse {
    Fill { stage: i32, bone: usize },
    Wind { stage: i32 },
    Empty { stage: i32, bone: usize },
    Auto { stage: i32, bone: usize, delay: i32 },
}

impl GrinderPulse {
    /// The pulse's `delay` (1 but for `Auto`'s own).
    pub fn delay(&self) -> i32 {
        match self {
            Self::Auto { delay, .. } => *delay,
            _ => 1,
        }
    }

    /// `pulse()`: true ends it.
    pub fn pulse(&mut self, h: &mut (impl Host + ?Sized)) -> Result<bool> {
        match self {
            Self::Fill { stage, bone } => {
                let at = *stage;
                *stage = stage.wrapping_add(1);
                let bone = *bone;
                if at == 0 {
                    let duration = h.animation_duration(FILL_ANIM)?;
                    h.lock(duration)?;
                    h.animate(FILL_ANIM, false)?;
                    h.play_audio(FILL_SOUND)?;
                } else if at == h.animation_duration(FILL_ANIM)? {
                    h.api_message("You fill the hopper with bones.")?;
                    h.remove_item(BONES[bone].0)?;
                    h.set_attribute(LOADED_BONE_KEY, bone as i32)?;
                    h.set_attribute_bool(BONE_HOPPER_KEY, true)?;
                    return Ok(true);
                }
                Ok(false)
            }
            Self::Wind { stage } => {
                let at = *stage;
                *stage = stage.wrapping_add(1);
                if at == 0 {
                    h.face([3659, 3526, 1])?;
                    let duration = h.animation_duration(WIND_ANIM)?;
                    h.lock(duration)?;
                    h.animate(WIND_ANIM, false)?;
                    h.api_message("You wind the handle.")?;
                    h.play_audio(WIND_SOUND)?;
                } else if at == h.animation_duration(WIND_ANIM)? {
                    h.api_message("The bonemeal falls into the bin.")?;
                    h.set_attribute_bool(BONE_HOPPER_KEY, false)?;
                    h.set_attribute_bool(BONE_BIN_KEY, true)?;
                    return Ok(true);
                }
                Ok(false)
            }
            Self::Empty { stage, bone } => {
                let at = *stage;
                *stage = stage.wrapping_add(1);
                if at == 0 {
                    h.face([3658, 3525, 1])?;
                    h.animate(SCOOP_ANIM, false)?;
                    h.play_audio(EMPTY_SOUND)?;
                } else if at == h.animation_duration(SCOOP_ANIM)? {
                    if h.remove_item(POT)? {
                        // `bone.bonemealId!!`.
                        let meal = BONES[*bone].2.ok_or(super::Error::Null)?;
                        h.add_item(meal, 1)?;
                    }
                    return Ok(true);
                }
                Ok(false)
            }
            Self::Auto { stage, bone, delay } => {
                let at = *stage;
                *stage = stage.wrapping_add(1);
                match at {
                    0 => {
                        h.submit_world_grinder(Self::Fill {
                            stage: 0,
                            bone: *bone,
                        })?;
                        *delay = h.animation_duration(FILL_ANIM)?.wrapping_add(1);
                    }
                    1 => {
                        h.stop_walk()?;
                        h.force_walk([3659, 3524, 0], "smart")?;
                        *delay = 2;
                    }
                    2 => {
                        wind(h)?;
                        *delay = h.animation_duration(WIND_ANIM)?.wrapping_add(1);
                    }
                    3 => {
                        h.stop_walk()?;
                        h.force_walk([3658, 3524, 0], "smart")?;
                        *delay = 2;
                    }
                    4 => {
                        if !h.in_inventory(POT, 1)? {
                            return empty(h);
                        }
                        empty(h)?;
                        *delay = h.animation_duration(SCOOP_ANIM)?.wrapping_add(1);
                    }
                    5 => {
                        h.stop_walk()?;
                        h.force_walk([3660, 3524, 0], "smart")?;
                        *delay = 4;
                    }
                    6 => {
                        h.face([3660, 3526, 0])?;
                        fill(h)?;
                        return Ok(true);
                    }
                    _ => {}
                }
                Ok(false)
            }
        }
    }
}

/// `getBone(player)`: the first row held.
pub fn get_bone(h: &mut (impl Host + ?Sized)) -> Result<Option<usize>> {
    for (at, (id, _, _)) in BONES.iter().enumerate() {
        if h.in_inventory(*id, 1)? {
            return Ok(Some(at));
        }
    }
    Ok(None)
}

/// `handleFill(player)`. Always true.
pub fn fill(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    let bone = get_bone(h)?;
    let Some(bone) = bone.filter(|&b| BONES[b].2.is_some()) else {
        if h.in_inventory(MARINATED[0], 1)? || h.in_inventory(MARINATED[1], 1)? {
            h.api_dialogue(
                "These bones could break the bone grinder. Perhaps I should find some different bones.",
            )?;
        } else {
            h.api_message("You have no bones to grind.")?;
        }
        return Ok(true);
    };
    if h.attribute_bool(BONE_HOPPER_KEY, false)? {
        h.api_message("You already have some bones in the hopper.")?;
        return Ok(true);
    }
    if h.attribute_bool(BONE_BIN_KEY, false)? {
        h.api_message("You already have some bonemeal that needs to be collected.")?;
        return Ok(true);
    }
    if h.in_inventory(BONES[bone].0, 1)? {
        h.run_grinder(
            GrinderPulse::Auto {
                stage: 0,
                bone,
                delay: 1,
            },
            false,
        )?;
    } else {
        h.run_grinder(GrinderPulse::Fill { stage: 0, bone }, true)?;
    }
    Ok(true)
}

/// `handleWind(player)`. Always true.
pub fn wind(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    if !h.attribute_bool(BONE_HOPPER_KEY, false)? {
        h.api_message("You have no bones loaded to grind.")?;
        return Ok(true);
    }
    if h.attribute_bool(BONE_BIN_KEY, false)? {
        h.api_message("You already have some bonemeal which you need to collect.")?;
        return Ok(true);
    }
    h.run_grinder(GrinderPulse::Wind { stage: 0 }, true)?;
    Ok(true)
}

/// `handleStatus(player)`. Always true.
pub fn status(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    let loaded = h.attribute_bool(BONE_HOPPER_KEY, false)?;
    let ready = h.attribute_bool(BONE_BIN_KEY, false)?;
    if loaded {
        h.api_message("There are bones waiting in the hopper.")?;
    }
    if ready {
        h.api_message("There is bonemeal waiting in the bin to be collected.")?;
    }
    if !loaded && !ready {
        h.api_message("There is nothing loaded into the machine.")?;
    }
    Ok(true)
}

/// `handleEmpty(player)`. Always true.
pub fn empty(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    let in_hopper = h.attribute_bool(BONE_HOPPER_KEY, false)?;
    let bone_type = h.attribute(LOADED_BONE_KEY, -1)?;
    let has_meal = h.attribute_bool(BONE_BIN_KEY, false)? && bone_type != -1;
    if !has_meal {
        if in_hopper {
            h.api_message("You need to wind the wheel to grind the bones.")?;
        } else if bone_type == -1 {
            h.api_message("You need to load some bones in the hopper first.")?;
        } else {
            h.api_message("You have no bonemeal to collect.")?;
        }
        return Ok(true);
    }
    if !h.in_inventory(POT, 1)? {
        h.api_message("You don't have any pots to take the bonemeal with.")?;
        return Ok(true);
    }
    // `Bones.values()[boneType]`.
    let bone = usize::try_from(bone_type)
        .ok()
        .filter(|&b| b < BONES.len())
        .ok_or(super::Error::Index)?;
    h.remove_attributes(&[BONE_HOPPER_KEY, BONE_BIN_KEY, LOADED_BONE_KEY])?;
    let duration = h.animation_duration(SCOOP_ANIM)?;
    h.lock(duration.wrapping_add(1))?;
    h.run_grinder(GrinderPulse::Empty { stage: 0, bone }, true)?;
    Ok(true)
}

/// EctoplasmFillPlugin's `handle(event)`: a bucket on the slime. Always
/// true.
pub fn handle_fill(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    h.player_animate(SLIME_ANIM)?;
    h.play_audio(ECTOPLASM_SOUND)?;
    h.message("You fill the bucket with ectoplasm.")?;
    h.run_ectoplasm(EctoplasmPulse)?;
    Ok(true)
}

/// EctoplasmFillPlugin's `Pulse(3, player)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EctoplasmPulse;

impl EctoplasmPulse {
    /// `pulse()`: true ends it.
    pub fn pulse(&self, h: &mut (impl Host + ?Sized)) -> Result<bool> {
        if h.remove(BUCKET, 1)? {
            h.add(ECTOPLASM, 1)?;
            if h.contains(BUCKET, 1)? {
                h.animate_delayed(SLIME_ANIM, 1)?;
                h.play_audio(ECTOPLASM_SOUND)?;
                return Ok(false);
            }
        }
        Ok(!h.contains(BUCKET, 1)?)
    }
}

/// PhasmatysZone's `worship(player)`.
pub fn worship(h: &mut (impl Host + ?Sized)) -> Result<()> {
    let mut bone = None;
    for id in h.inventory_ids()?.into_iter().flatten() {
        if let Some(b) = for_bone_meal(id) {
            bone = Some(b);
            break;
        }
    }
    if !h.contains(ECTOPLASM, 1)? && bone.is_none() {
        return h.send_dialogue(&[
            "You don't have any ectoplasm or crushed bones to put into the",
            "Ectofuntus.",
        ]);
    }
    let Some(bone) = bone else {
        return h.send_dialogue(&["You need a pot of crushed bones to put into the Ectofuntus."]);
    };
    if !h.contains(ECTOPLASM, 1)? {
        return h.send_dialogue(&["You need ectoplasm to put into the Ectofuntus."]);
    }
    let (_, experience, meal) = BONES[bone];
    let meal = meal.ok_or(super::Error::Null)?;
    if h.remove_items(&[(meal, 1), (ECTOPLASM, 1)])? {
        h.player_lock(1)?;
        h.player_animate(WORSHIP_ANIM)?;
        h.play_audio(WORSHIP_SOUND)?;
        h.add_items(&[(BUCKET, 1), (POT, 1)])?;
        h.add_experience(PRAYER, experience * 4.0, Some(true))?;
        h.send_message("You put some ectoplasm and bonemeal into the Ectofuntus, and worship it.")?;
        let charges = h.ecto_charges()?;
        h.set_ecto_charges(charges.wrapping_add(1))?;
    }
    Ok(())
}
