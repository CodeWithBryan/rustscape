//! The handlers that work on a patch: `UseWithPatchHandler` (an item used
//! on a patch), `PatchRaker`, `CropHarvester` ("harvest" and "pick") and
//! `InspectionHandler` ("inspect"), over [`Actions`].
//!
//! The original's pulses and queued scripts are values here: [`FarmPulse`]
//! (each `object : Pulse` and `runTask`'s pulse, with its `delay` field)
//! and [`Script`] (each `queueScript` lambda). The host submits or queues
//! them; [`FarmPulse::pulse`] and [`script`] are their bodies. A body
//! captures the `FarmingPatch` and looks its `Patch` up again
//! (`getPatchFor`), which is the object the original captured: the map
//! never drops a patch.
use super::{Crops, Error, FarmingPatch, Host, PatchType, Plantable, Result, data::CompostType};

pub const RAKE: i32 = 5341;
pub const SEED_DIBBER: i32 = 5343;
pub const SPADE: i32 = 952;
pub const SECATEURS: i32 = 5329;
pub const MAGIC_SECATEURS: i32 = 7409;
pub const TROWEL: i32 = 5325;
pub const PLANT_POT: i32 = 5350;
pub const FILLED_PLANT_POT: i32 = 5354;
pub const PLANT_CURE: i32 = 6036;
pub const VIAL: i32 = 229;
pub const WATERING_CAN: i32 = 5331;
pub const WATERING_CAN1: i32 = 5333;
pub const WATERING_CAN8: i32 = 5340;
pub const SUPERCOMPOST: i32 = 6034;
pub const COMPOST: i32 = 6032;
pub const BUCKET: i32 = 1925;
pub const WEEDS: i32 = 6055;
pub const WILLOW_BRANCH: i32 = 5933;

/// `Skills.FARMING`.
pub const FARMING: i32 = 19;

const RAKE_ANIM: i32 = 2273;
pub(crate) const SPADE_DIG_ANIM: i32 = 830;
const TROWEL_DIG_ANIM: i32 = 2272;
const POUR_BUCKET_ANIM: i32 = 2283;
const SEED_DIBBER_ANIM: i32 = 2291;
const WATERING_CAN_ANIM: i32 = 2293;
const PLANT_CURE_ANIM: i32 = 2288;
const SECATEURS_TREE_ANIM: i32 = 2277;
const MAGIC_SECATEURS_TREE_ANIM: i32 = 3340;

const FARMING_RAKING: i32 = 2442;
pub(crate) const DIGSPADE: i32 = 1470;
const FARMING_PLANTCURE: i32 = 2438;
const FARMING_WATERING: i32 = 2446;
const FARMING_COMPOST: i32 = 2427;
const FARMING_DIBBING: i32 = 2432;
const FARMING_PICK: i32 = 2437;

/// `DigUpPatchDialogue`'s key (`openDialogue(player, 67984003, patch)`).
pub const DIG_UP_DIALOGUE: i32 = 67984003;

/// Every class a patch item's use reaches.
pub const USE_CLASS: &str = "content.global.skill.farming.UseWithPatchHandler";
pub const HARVEST_CLASS: &str = "content.global.skill.farming.CropHarvester";
pub const HEALTH_CLASS: &str = "content.global.skill.farming.HealthChecker";
pub const PICK_CLASS: &str = "content.global.skill.farming.FruitAndBerryPicker";
pub const CHOP_CLASS: &str = "content.global.skill.farming.FruitTreeChopper";
/// The options `FruitAndBerryPicker.newInstance` sets.
pub const PICK_OPTIONS: [&str; 10] = [
    "pick-coconut",
    "pick-banana",
    "pick-apple",
    "pick-orange",
    "pick-pineapple",
    "pick-papaya",
    "pick-leaf",
    "pick-from",
    "pick-fruit",
    "pick-spine",
];
/// The options `FruitTreeChopper.newInstance` sets.
pub const CHOP_OPTIONS: [&str; 2] = ["chop-down", "chop down"];
/// `FruitTreeChopper.woodcuttingSounds`.
const WOODCUTTING_SOUNDS: [i32; 5] = [3038, 3039, 3040, 3041, 3042];
/// `FruitAndBerryPicker`'s `Animation(2281)`.
const PICK_ANIM: i32 = 2281;
/// `TimeUnit.MINUTES.toMillis(45)`.
const FORTY_FIVE_MINUTES: i64 = 45 * 60 * 1000;
pub const INSPECT_CLASS: &str = "content.global.skill.farming.InspectionHandler";
/// The options `CropHarvester.newInstance` sets.
pub const HARVEST_OPTIONS: [&str; 2] = ["harvest", "pick"];

/// The calls the handlers make outside the farming classes.
pub trait Actions: Host {
    /// `sendMessage`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// `sendDialogue`.
    fn dialogue(&mut self, text: &str) -> Result<()>;
    /// `animate(player, Animation(id))`.
    fn animate(&mut self, id: i32) -> Result<()>;
    /// `Animation(id).duration` (the animation definition's).
    fn animation_duration(&mut self, id: i32) -> Result<i32>;
    /// `resetAnimator`.
    fn reset_animator(&mut self) -> Result<()>;
    /// `playAudio(player, id)`.
    fn audio(&mut self, id: i32) -> Result<()>;
    /// `player.faceLocation(with.location)`.
    fn face_patch(&mut self) -> Result<()>;
    /// `addItem(player, id, amount)`.
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `addItemOrDrop(player, id, amount)`.
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()>;
    /// `removeItem(player, Item(id, amount))`.
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.remove(Item(id, amount), false)`.
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `inInventory(player, id, amount)` and `inventory.containsItem`.
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `amountInInventory(player, id)`.
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32>;
    /// `hasSpaceFor(player, Item(id, amount))`.
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `rewardXP(player, Skills.FARMING, xp)`.
    fn reward_xp(&mut self, xp: f64) -> Result<()>;
    /// `player.skills.getLevel(FARMING)` (`hasLevelDyn`, `getDynLevel`).
    fn level(&mut self) -> Result<i32>;
    /// `hasRequirement(player, Quests.MY_ARMS_BIG_ADVENTURE)`.
    fn my_arms_requirement(&mut self) -> Result<bool>;
    /// The item definition's name.
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// `SceneryDefinition.forId(id).varbitID`.
    fn object_varbit(&mut self, id: i32) -> Result<i32>;
    /// `achievementDiaryManager.hasCompletedTask(SEERS_VILLAGE, level, task)`.
    fn seers_task_done(&mut self, level: i32, task: i32) -> Result<bool>;
    /// `achievementDiaryManager.finishTask(player, diary, level, task)`
    /// (`diary` the DiaryType constant's name).
    fn finish_task(&mut self, diary: &str, level: i32, task: i32) -> Result<()>;
    /// `familiarManager.familiar is GiantEntNPC`.
    fn giant_ent(&mut self) -> Result<bool>;
    /// `familiarManager.familiar is WolpertingerNPC`.
    fn wolpertinger(&mut self) -> Result<bool>;
    /// `SkillingTool.getHatchet(player)`: the hatchet's animation id, if
    /// the player has one.
    fn hatchet_animation(&mut self) -> Result<Option<i32>>;
    /// `openDialogue(player, 67984003, patch)` (DigUpPatchDialogue).
    fn dig_up_dialogue(&mut self, patch: FarmingPatch) -> Result<()>;
    /// `queueScript(player, 0, QueueStrength.WEAK, script)`.
    fn queue(&mut self, script: Script) -> Result<()>;
    /// `submitIndividualPulse` and `runTask` (`pulseManager.run`).
    fn submit(&mut self, pulse: FarmPulse) -> Result<()>;
    /// `delayScript(player, ticks)`: false.
    fn delay_script(&mut self, ticks: i32) -> Result<bool>;
    /// `stopExecuting(player)`: true.
    fn stop_executing(&mut self) -> Result<bool>;
    /// `player.inventory.isFull`.
    fn inventory_full(&mut self) -> Result<bool>;
    /// `player.inventory.add(Item(id, amount))`.
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `getOrStartTimer<Compost>` started the player's Compost timer.
    fn start_compost(&mut self) -> Result<()>;
    /// `submitIndividualPulse` of a compost bin pulse.
    fn submit_bin(&mut self, pulse: super::compost::BinPulse) -> Result<()>;
}

/// `FarmingPatch.forObject(scenery)`.
pub fn for_object(h: &mut impl Actions, id: i32) -> Result<Option<FarmingPatch>> {
    let varbit = h.object_varbit(id)?;
    Ok(FarmingPatch::for_varbit(varbit))
}

/// `core.tools.prependArticle`. An empty noun indexes out of bounds.
pub fn prepend_article(noun: &str) -> Result<String> {
    let lower = noun.to_lowercase();
    let exception = match lower.as_str() {
        "unicorn" => Some("a"),
        "herb" | "hour" => Some("an"),
        _ => None,
    };
    if let Some(article) = exception {
        return Ok(format!("{article} {noun}"));
    }
    match noun.chars().next().ok_or(Error::Index)? {
        'a' | 'e' | 'i' | 'o' | 'u' => Ok(format!("an {noun}")),
        _ => Ok(format!("a {noun}")),
    }
}

/// `StringUtils.plusS`.
pub fn plus_s(word: &str) -> String {
    if word.ends_with('s') {
        word.to_string()
    } else if let Some(stem) = word.strip_suffix('y') {
        format!("{stem}ies")
    } else {
        format!("{word}s")
    }
}

/// `getPatchFor(player)`: the patch's index in the map (added if missing).
fn patch_for(crops: &mut Crops, fp: FarmingPatch) -> usize {
    crops.get_patch(fp, true).expect("an added patch")
}

fn is_trimmable(t: PatchType) -> bool {
    matches!(
        t,
        PatchType::TreePatch
            | PatchType::BushPatch
            | PatchType::FruitTreePatch
            | PatchType::SpiritTreePatch
            | PatchType::CalquatTreePatch
    )
}

fn is_tree(t: PatchType) -> bool {
    matches!(
        t,
        PatchType::TreePatch | PatchType::FruitTreePatch | PatchType::SpiritTreePatch
    )
}

fn is_watering_can(id: i32) -> bool {
    id == WATERING_CAN || (WATERING_CAN1..=WATERING_CAN8).contains(&id)
}

/// `UseWithPatchHandler.loadNodes()`: every plantable's item, then the
/// tools, in the original's order.
pub fn allowed_nodes() -> Vec<i32> {
    let mut out: Vec<i32> = (0..Plantable::COUNT)
        .map(|i| Plantable(i).row().item_id)
        .collect();
    out.extend([
        RAKE,
        SEED_DIBBER,
        SPADE,
        SECATEURS,
        MAGIC_SECATEURS,
        TROWEL,
        SUPERCOMPOST,
        COMPOST,
        PLANT_CURE,
        WATERING_CAN,
        WATERING_CAN1,
        5334,
        5335,
        5336,
        5337,
        5338,
        5339,
        WATERING_CAN8,
        PLANT_POT,
    ]);
    out
}

/// A queued script's lambda and what it captured.
#[derive(Clone, Debug, PartialEq)]
pub enum Script {
    /// The spade on a dead patch.
    Dig { patch: FarmingPatch },
    /// The plant cure (the used item).
    Cure {
        patch: FarmingPatch,
        item: (i32, i32),
    },
    /// A seed planted: the patch, the plantable, the seeds removed and the
    /// tool the planting required.
    Plant {
        patch: FarmingPatch,
        plantable: Plantable,
        item: (i32, i32),
        required: Option<i32>,
    },
    /// DigUpPatchDialogue's "Yes" (its `patch` field).
    DigUp { patch: Option<FarmingPatch> },
}

impl Script {
    /// The original's lambda, by the class it compiles to.
    pub fn lambda(&self) -> &'static str {
        match self {
            Self::Dig { .. } => "UseWithPatchHandler$defineListeners$1$1",
            Self::Cure { .. } => "UseWithPatchHandler$defineListeners$1$4",
            Self::Plant { .. } => "UseWithPatchHandler$defineListeners$1$7",
            Self::DigUp { .. } => "DigUpPatchDialogue$handle$1",
        }
    }
}

/// What a submitted pulse is.
#[derive(Clone, Debug, PartialEq)]
pub enum PulseKind {
    /// `PatchRaker.rake`'s pulse.
    Rake {
        patch: FarmingPatch,
        first_rake: bool,
    },
    /// The secateurs curing a trimmable patch.
    Secateurs { patch: FarmingPatch, used: i32 },
    /// The trowel filling plant pots.
    Trowel,
    /// A watering can (the used item).
    Water {
        patch: FarmingPatch,
        item: (i32, i32),
    },
    /// `runTask`'s pulse of compost on a patch (the used item).
    Compost {
        patch: FarmingPatch,
        item: (i32, i32),
        cycles: i32,
    },
    /// FruitAndBerryPicker's pulse.
    Pick {
        patch: FarmingPatch,
        plantable: Plantable,
    },
    /// FruitTreeChopper's pulse (the hatchet's animation).
    Chop {
        patch: FarmingPatch,
        plantable: Plantable,
        animation: i32,
    },
    /// `CropHarvester.harvestPulse`.
    Harvest {
        patch: FarmingPatch,
        plantable: Plantable,
        crop: i32,
        first_harvest: bool,
    },
}

/// A submitted pulse: its body and its `delay` field.
#[derive(Clone, Debug, PartialEq)]
pub struct FarmPulse {
    pub kind: PulseKind,
    pub delay: i32,
}

impl FarmPulse {
    /// The class the original's pulse compiles to.
    pub fn class(&self) -> &'static str {
        match self.kind {
            PulseKind::Rake { .. } => "content.global.skill.farming.PatchRaker$rake$1",
            PulseKind::Secateurs { .. } => {
                "content.global.skill.farming.UseWithPatchHandler$defineListeners$1$2"
            }
            PulseKind::Trowel => {
                "content.global.skill.farming.UseWithPatchHandler$defineListeners$1$3"
            }
            PulseKind::Water { .. } => {
                "content.global.skill.farming.UseWithPatchHandler$defineListeners$1$5"
            }
            PulseKind::Compost { .. } => "core.api.ContentAPIKt$runTask$1",
            PulseKind::Harvest { .. } => {
                "content.global.skill.farming.CropHarvester$Companion$harvestPulse$1"
            }
            PulseKind::Pick { .. } => "content.global.skill.farming.FruitAndBerryPicker$handle$1",
            PulseKind::Chop { .. } => "content.global.skill.farming.FruitTreeChopper$handle$1",
        }
    }

    /// `pulse()`: true when the pulse is done.
    pub fn pulse(&mut self, h: &mut impl Actions, crops: &mut Crops) -> Result<bool> {
        match &mut self.kind {
            PulseKind::Rake { patch, first_rake } => {
                let (fp, first) = (*patch, first_rake);
                let i = patch_for(crops, fp);
                let mut patch_stage = crops.patches[i].1.current_state(h)?;
                if *first || patch_stage < 2 {
                    h.animate(RAKE_ANIM)?;
                    h.audio(FARMING_RAKING)?;
                    *first = false;
                }
                if self.delay < 5 {
                    self.delay = 5;
                } else {
                    let i = patch_for(crops, fp);
                    let p = &mut crops.patches[i].1;
                    p.current_growth_stage = p.current_growth_stage.wrapping_add(1);
                    let i = patch_for(crops, fp);
                    patch_stage = patch_stage.wrapping_add(1);
                    crops.patches[i].1.set_current_state(h, patch_stage)?;
                    h.add_item(WEEDS, 1)?;
                    h.reward_xp(4.0)?;
                }
                if patch_stage >= 3 {
                    h.reset_animator()?;
                }
                Ok(patch_stage >= 3)
            }
            PulseKind::Secateurs { patch, used } => {
                h.animate(if *used == SECATEURS {
                    SECATEURS_TREE_ANIM
                } else {
                    MAGIC_SECATEURS_TREE_ANIM
                })?;
                let i = patch_for(crops, *patch);
                crops.patches[i].1.cure_disease(h)?;
                Ok(true)
            }
            PulseKind::Trowel => {
                if h.remove_item(PLANT_POT, 1)? {
                    h.animate(TROWEL_DIG_ANIM)?;
                    h.add_item(FILLED_PLANT_POT, 1)?;
                } else {
                    return Ok(true);
                }
                Ok(false)
            }
            PulseKind::Water { patch, item } => {
                let i = patch_for(crops, *patch);
                let p = &crops.patches[i].1;
                if p.is_weedy(h)? || p.is_empty_and_weeded(h)? {
                    h.message("You should grow something first.")?;
                    return Ok(true);
                }
                if p.is_watered || p.is_grown() || p.plantable == Some(Plantable::SCARECROW) {
                    h.message("This patch doesn't need watering.")?;
                    return Ok(true);
                }
                if p.is_diseased || p.is_dead {
                    h.message("Water isn't going to cure that!")?;
                    return Ok(true);
                }
                if item.0 == WATERING_CAN {
                    h.message("You need to fill the watering can first.")?;
                    return Ok(true);
                }
                h.animate(WATERING_CAN_ANIM)?;
                h.audio(FARMING_WATERING)?;
                if h.remove_item(item.0, item.1)? {
                    let next = if item.0 == WATERING_CAN1 {
                        WATERING_CAN
                    } else {
                        item.0.wrapping_sub(1)
                    };
                    h.add_item(next, 1)?;
                    crops.patches[i].1.water(h)?;
                }
                Ok(true)
            }
            PulseKind::Compost {
                patch,
                item,
                cycles,
            } => {
                compost_task(h, crops, *patch, *item)?;
                *cycles = cycles.wrapping_sub(1);
                Ok(*cycles <= 0)
            }
            PulseKind::Pick { patch, plantable } => {
                let (fp, plantable) = (*patch, *plantable);
                let item = plantable.row().harvest_item;
                let mut amount = 1;
                if !h.has_space_for(item, amount)? {
                    h.message("You have run out of inventory space.")?;
                    return Ok(true);
                }
                let ent = h.giant_ent()?;
                if ent {
                    amount = giant_ent_reward(h, fp, amount)?;
                }
                h.animate(PICK_ANIM)?;
                h.audio(FARMING_PICK)?;
                let i = patch_for(crops, fp);
                let t = crops.patches[i].1.patch.patch_type();
                let xp = plantable.row().harvest_xp;
                if !ent && h.wolpertinger()? && t == PatchType::BushPatch {
                    h.add_item_or_drop(item, amount.wrapping_mul(2))?;
                    h.reward_xp(xp * 2.0)?;
                } else {
                    h.add_item_or_drop(item, amount)?;
                    h.reward_xp(xp)?;
                }
                let p = &mut crops.patches[i].1;
                let state = p.current_state(h)?;
                p.set_current_state(h, state.wrapping_sub(1))?;
                if t == PatchType::CactusPatch {
                    h.message("You carefully pick a spine from the cactus.")?;
                } else {
                    let determiner = if t == PatchType::BushPatch {
                        "some"
                    } else {
                        "a"
                    };
                    let name = h.item_name(item)?.to_lowercase();
                    h.message(&format!("You pick {determiner} {name}."))?;
                }
                if plantable == Plantable::POISON_IVY_SEED
                    && fp == FarmingPatch::CHAMPIONS_GUILD_BUSH
                {
                    h.finish_task("VARROCK", 2, 0)?;
                }
                Ok(crops.patches[i].1.fruit_or_berry_count(h)? == 0)
            }
            PulseKind::Chop {
                patch,
                plantable,
                animation,
            } => {
                h.animate(*animation)?;
                let index = super::random(h, WOODCUTTING_SOUNDS.len() as i32)?;
                h.audio(WOODCUTTING_SOUNDS[index as usize])?;
                let i = patch_for(crops, *patch);
                let p = &mut crops.patches[i].1;
                let state = p.current_state(h)?;
                p.set_current_state(h, state.wrapping_add(19))?;
                let lower = plantable.row().display_name.to_lowercase();
                let name = lower.strip_suffix(" sapling").unwrap_or(&lower);
                h.message(&format!("You chop down the {name}."))?;
                Ok(true)
            }
            PulseKind::Harvest {
                patch,
                plantable,
                crop,
                first_harvest,
            } => {
                let (fp, plantable, crop) = (*patch, *plantable, *crop);
                let mut amount = 1;
                if !h.has_space_for(crop, amount)? {
                    h.message("You have run out of inventory space.")?;
                    return Ok(true);
                }
                if h.giant_ent()? {
                    amount = giant_ent_reward(h, fp, amount)?;
                }
                let t = fp.patch_type();
                let mut required = if t == PatchType::TreePatch {
                    SECATEURS
                } else {
                    SPADE
                };
                if required == SECATEURS && h.in_inventory(MAGIC_SECATEURS, 1)? {
                    required = MAGIC_SECATEURS;
                }
                let tree = t == PatchType::TreePatch;
                let anim = match required {
                    SPADE => match t {
                        PatchType::HerbPatch => 2282,
                        PatchType::FlowerPatch => 2292,
                        _ => 830,
                    },
                    SECATEURS => {
                        if tree {
                            2277
                        } else {
                            7227
                        }
                    }
                    _ => {
                        if tree {
                            3340
                        } else {
                            7228
                        }
                    }
                };
                let sound = if required == SPADE {
                    DIGSPADE
                } else {
                    FARMING_PICK
                };
                if !h.in_inventory(required, 1)? {
                    h.message("You lack the needed tool to harvest these crops.")?;
                    return Ok(true);
                }
                let messages = t != PatchType::FlowerPatch;
                let name = t.display_name();
                if messages && *first_harvest {
                    h.message(&format!("You begin to harvest the {name}."))?;
                    *first_harvest = false;
                }
                h.animate(anim)?;
                h.audio(sound)?;
                self.delay = 2;
                h.add_item_or_drop(crop, amount)?;
                h.reward_xp(plantable.row().harvest_xp)?;
                let i = patch_for(crops, fp);
                if matches!(
                    t,
                    PatchType::HerbPatch
                        | PatchType::CactusPatch
                        | PatchType::HopsPatch
                        | PatchType::Allotment
                ) {
                    let level = h.level()?;
                    let magic = h.in_inventory(MAGIC_SECATEURS, 1)?;
                    crops.patches[i].1.roll_lives_decrement(h, level, magic)?;
                } else {
                    let p = &mut crops.patches[i].1;
                    p.harvest_amt = p.harvest_amt.wrapping_sub(1);
                    if p.harvest_amt <= 0 && crop == plantable.row().harvest_item {
                        p.clear(h)?;
                    } else if t == PatchType::MushroomPatch {
                        let state = p.current_state(h)?;
                        p.set_current_state(h, state.wrapping_add(1))?;
                    }
                }
                let p = &crops.patches[i].1;
                let done = p.crop_lives <= 0 || p.harvest_amt <= 0;
                if messages && done {
                    h.message(&format!("The {name} is now empty."))?;
                }
                Ok(done)
            }
        }
    }
}

/// `GiantEntNPC.modifyFarmingReward(fPatch, reward)`: the reward's amount.
fn giant_ent_reward(h: &mut impl Actions, fp: FarmingPatch, amount: i32) -> Result<i32> {
    if matches!(
        fp.patch_type(),
        PatchType::FruitTreePatch
            | PatchType::BushPatch
            | PatchType::BelladonnaPatch
            | PatchType::CactusPatch
    ) && super::roll(h, 2)?
    {
        return Ok(amount.wrapping_mul(2));
    }
    Ok(amount)
}

/// `HealthChecker.handle(player, node, option)`.
pub fn check_health(h: &mut impl Actions, crops: &mut Crops, object: i32) -> Result<bool> {
    let Some(fp) = for_object(h, object)? else {
        return Ok(false);
    };
    let i = patch_for(crops, fp);
    let t = crops.patches[i].1.patch.patch_type();
    if !crops.patches[i].1.is_checkable() {
        h.message("This shouldn't be happening. Please report this.")?;
        return Ok(true);
    }
    if !crops.patches[i].1.is_check_health {
        return Ok(true);
    }
    let plantable = crops.patches[i].1.plantable;
    h.reward_xp(plantable.map_or(0.0, |p| p.row().check_health_xp))?;
    crops.patches[i].1.is_check_health = false;
    let tree = "You examine the tree for signs of disease and find that it is in perfect health.";
    let p = &mut crops.patches[i].1;
    let row = || plantable.map(|p| p.row()).ok_or(Error::Null);
    match t {
        PatchType::TreePatch => {
            let state = p.current_state(h)?;
            p.set_current_state(h, state.wrapping_add(1))?;
            h.message(tree)?;
        }
        PatchType::FruitTreePatch => {
            let state = p.current_state(h)?;
            p.set_current_state(h, state.wrapping_sub(14))?;
            if fp == FarmingPatch::BRIMHAVEN_FRUIT_TREE {
                h.finish_task("KARAMJA", 1, 12)?;
            }
            h.message(tree)?;
        }
        PatchType::SpiritTreePatch => {
            let state = p.current_state(h)?;
            p.set_current_state(h, state.wrapping_sub(24))?;
            h.message(tree)?;
        }
        PatchType::BushPatch => {
            let r = row()?;
            p.set_current_state(h, r.value.wrapping_add(r.stages).wrapping_add(4))?;
            h.message(
                "You examine the bush for signs of disease and find that it's in perfect health.",
            )?;
        }
        PatchType::CactusPatch => {
            let r = row()?;
            p.set_current_state(h, r.value.wrapping_add(r.stages).wrapping_add(3))?;
            h.message("You examine the cactus for signs of disease and find that it is in perfect health.")?;
        }
        PatchType::CalquatTreePatch => {
            let r = row()?;
            p.set_current_state(h, r.value.wrapping_add(r.stages).wrapping_add(6))?;
            h.message("You examine the calquat tree for signs of disease and find that it is in perfect health.")?;
        }
        _ => h.log(
            "HealthChecker",
            super::Level::Err,
            "Unreachable patch type from when(type) switch in HealthChecker.kt",
        )?,
    }
    if t == PatchType::FruitTreePatch {
        // `nextGrowth = TimeUnit.MINUTES.toMillis(45)`: 45 minutes after
        // the epoch, so the next cycle grows the tree.
        crops.patches[i].1.next_growth = FORTY_FIVE_MINUTES;
    }
    crops.update(h, i)?;
    Ok(true)
}

/// `FruitAndBerryPicker.handle(player, node, option)`.
pub fn pick(h: &mut impl Actions, crops: &mut Crops, object: i32) -> Result<bool> {
    let Some(fp) = for_object(h, object)? else {
        return Ok(false);
    };
    let i = patch_for(crops, fp);
    let Some(plantable) = crops.patches[i].1.plantable else {
        return Ok(false);
    };
    if crops.patches[i].1.fruit_or_berry_count(h)? <= 0 {
        h.message("This shouldn't be happening. Please report this.")?;
        return Ok(true);
    }
    if !h.has_space_for(plantable.row().harvest_item, 1)? {
        h.message("You don't have enough inventory space to do that.")?;
        return Ok(true);
    }
    let now = h.now()?;
    if now.wrapping_sub(crops.patches[i].1.next_growth) > FORTY_FIVE_MINUTES {
        let now = h.now()?;
        crops.patches[i].1.next_growth = now.wrapping_add(FORTY_FIVE_MINUTES);
    }
    let delay = h.animation_duration(PICK_ANIM)?;
    h.submit(FarmPulse {
        kind: PulseKind::Pick {
            patch: fp,
            plantable,
        },
        delay,
    })?;
    Ok(true)
}

/// `FruitTreeChopper.handle(player, node, option)`.
pub fn chop(h: &mut impl Actions, crops: &mut Crops, object: i32) -> Result<bool> {
    let Some(fp) = for_object(h, object)? else {
        return Ok(false);
    };
    let i = patch_for(crops, fp);
    let Some(plantable) = crops.patches[i].1.plantable else {
        return Ok(false);
    };
    if h.hatchet_animation()?.is_none() {
        h.message("You do not have an axe to use.")?;
        return Ok(true);
    }
    let animation = h.hatchet_animation()?.ok_or(Error::Null)?;
    let delay = h.animation_duration(animation)?;
    h.submit(FarmPulse {
        kind: PulseKind::Chop {
            patch: fp,
            plantable,
            animation,
        },
        delay,
    })?;
    Ok(true)
}

/// `runTask`'s body of compost on a patch.
fn compost_task(
    h: &mut impl Actions,
    crops: &mut Crops,
    fp: FarmingPatch,
    item: (i32, i32),
) -> Result<()> {
    if h.inventory_remove(item.0, item.1)? {
        let name = fp.patch_type().display_name();
        let item_name = h.item_name(item.0)?.to_lowercase();
        h.message(&format!("You treat the {name} with {item_name}."))?;
        let i = patch_for(crops, fp);
        let p = &mut crops.patches[i].1;
        p.compost = if item.0 == SUPERCOMPOST {
            CompostType::Supercompost
        } else {
            CompostType::Compost
        };
        let compost = p.compost;
        h.reward_xp(if compost == CompostType::Supercompost {
            26.0
        } else {
            18.5
        })?;
        let p = &mut crops.patches[i].1;
        if let Some(plantable) = p.plantable
            && plantable.row().applicable_patch != PatchType::FlowerPatch
        {
            let extra = match p.compost {
                CompostType::Compost => 1,
                CompostType::Supercompost => 2,
                CompostType::None => 0,
            };
            p.harvest_amt = p.harvest_amt.wrapping_add(extra);
        }
        let lives = if p.compost == CompostType::Supercompost {
            2
        } else {
            1
        };
        p.crop_lives = p.crop_lives.wrapping_add(lives);
        h.add_item(BUCKET, 1)?;
    }
    Ok(())
}

/// `PatchRaker.rake(player, patch)`.
pub fn rake(h: &mut impl Actions, crops: &mut Crops, fp: FarmingPatch) -> Result<()> {
    let i = patch_for(crops, fp);
    let name = fp.patch_type().display_name();
    if !crops.patches[i].1.is_weedy(h)? {
        return h.message(&format!("This {name} doesn't need weeding right now."));
    }
    h.submit(FarmPulse {
        kind: PulseKind::Rake {
            patch: fp,
            first_rake: true,
        },
        delay: 1,
    })
}

/// `CropHarvester.harvestPulse(player, node, crop)` for the patch of the
/// scenery `object`: `None` where the original returns null.
pub fn harvest_pulse(
    h: &mut impl Actions,
    crops: &mut Crops,
    object: i32,
    crop: i32,
) -> Result<Option<FarmPulse>> {
    let Some(fp) = for_object(h, object)? else {
        return Ok(None);
    };
    let i = patch_for(crops, fp);
    let Some(plantable) = crops.patches[i].1.plantable else {
        return Ok(None);
    };
    Ok(Some(FarmPulse {
        kind: PulseKind::Harvest {
            patch: fp,
            plantable,
            crop,
            first_harvest: true,
        },
        delay: 0,
    }))
}

/// `CropHarvester.handle(player, node, option)`.
pub fn harvest(h: &mut impl Actions, crops: &mut Crops, object: i32) -> Result<bool> {
    let Some(fp) = for_object(h, object)? else {
        return Ok(false);
    };
    let i = patch_for(crops, fp);
    let Some(plantable) = crops.patches[i].1.plantable else {
        return Ok(false);
    };
    let p = &crops.patches[i].1;
    if p.is_weedy(h)? || p.is_empty_and_weeded(h)? {
        h.message("Something seems to have gone wrong here. Report this.")?;
        return Ok(true);
    }
    let crop = plantable.row().harvest_item;
    if !h.has_space_for(crop, 1)? {
        h.message("You don't have enough inventory space to do that.")?;
        return Ok(true);
    }
    let Some(pulse) = harvest_pulse(h, crops, object, crop)? else {
        return Ok(false);
    };
    h.submit(pulse)?;
    Ok(true)
}

/// `InspectionHandler.handle(player, node, option)`.
pub fn inspect(h: &mut impl Actions, crops: &mut Crops, object: i32) -> Result<bool> {
    let Some(fp) = for_object(h, object)? else {
        h.message("This is an improperly handled inspect option. Report this please.")?;
        return Ok(true);
    };
    let i = patch_for(crops, fp);
    let name = fp.patch_type().display_name();
    let troll = fp == FarmingPatch::TROLL_STRONGHOLD_HERB;
    let status_type = if troll {
        "This is a very special herb patch.".to_string()
    } else {
        format!("This is {}.", prepend_article(&name)?)
    };
    let p = &crops.patches[i].1;
    let status_compost = match p.compost {
        CompostType::None => "The soil has not been treated.".to_string(),
        c => format!(
            "The soil has been treated with {}.",
            c.name().to_lowercase()
        ),
    };
    let status_stage = if p.plantable == Some(Plantable::SCARECROW) {
        ""
    } else if p.is_weedy(h)? {
        "The patch needs weeding."
    } else if p.is_empty_and_weeded(h)? {
        "The patch is empty and weeded."
    } else if p.is_diseased && !p.is_dead {
        "The patch is diseased and needs attending to before it dies."
    } else if p.is_dead {
        "The patch has become infected by disease and has died."
    } else if p.is_grown() {
        "The patch is fully grown."
    } else {
        "The patch has something growing in it."
    };
    let gardener = if troll {
        "My Arm will look after this patch for you."
    } else if p.protection_paid {
        "A nearby gardener is looking after this patch for you."
    } else {
        ""
    };
    h.message(format!("{status_type} {status_compost} {status_stage}").trim())?;
    if !gardener.is_empty() {
        h.message(gardener)?;
    }
    Ok(true)
}

/// `UseWithPatchHandler`'s `onUseWith` lambda: `used` is the item node
/// (id, amount) and `object` the patch scenery's id.
pub fn use_with(
    h: &mut impl Actions,
    crops: &mut Crops,
    used: (i32, i32),
    object: i32,
) -> Result<bool> {
    let Some(fp) = for_object(h, object)? else {
        return Ok(true);
    };
    let t = fp.patch_type();
    if fp == FarmingPatch::TROLL_STRONGHOLD_HERB && !h.my_arms_requirement()? {
        return Ok(true);
    }
    h.face_patch()?;
    let name = t.display_name();
    match used.0 {
        RAKE => rake(h, crops, fp)?,
        SEED_DIBBER => h.message("I should plant a seed, not the seed dibber.")?,
        SPADE => {
            let i = patch_for(crops, fp);
            if crops.patches[i].1.is_dead {
                h.message("You start digging the farming patch...")?;
                h.queue(Script::Dig { patch: fp })?;
            } else {
                h.dig_up_dialogue(fp)?;
            }
        }
        SECATEURS | MAGIC_SECATEURS => {
            let i = patch_for(crops, fp);
            if is_trimmable(t) {
                let p = &crops.patches[i].1;
                if p.is_diseased && !p.is_dead {
                    h.submit(FarmPulse {
                        kind: PulseKind::Secateurs {
                            patch: fp,
                            used: used.0,
                        },
                        delay: 1,
                    })?;
                } else if p.plantable == Some(Plantable::WILLOW_SAPLING) && p.harvest_amt > 0 {
                    let Some(pulse) = harvest_pulse(h, crops, object, WILLOW_BRANCH)? else {
                        return Ok(false);
                    };
                    h.submit(pulse)?;
                }
            }
        }
        TROWEL | PLANT_POT => {
            if !h.in_inventory(TROWEL, 1)? {
                h.message("You need a trowel to fill plant pots with dirt.")?;
                return Ok(true);
            }
            let i = patch_for(crops, fp);
            let p = &crops.patches[i].1;
            if !p.is_weedy(h)? && !p.is_empty_and_weeded(h)? {
                h.message("This patch has something growing in it.")?;
                return Ok(true);
            } else if p.current_growth_stage != 3 {
                h.message("I should clear this of weeds before trying to take some dirt.")?;
                return Ok(true);
            }
            if h.amount_in_inventory(PLANT_POT)? == 0 {
                h.message("You have no plant pots to fill.")?;
                return Ok(true);
            }
            let delay = h.animation_duration(TROWEL_DIG_ANIM)?;
            h.submit(FarmPulse {
                kind: PulseKind::Trowel,
                delay,
            })?;
        }
        PLANT_CURE => {
            let i = patch_for(crops, fp);
            let p = &crops.patches[i].1;
            if p.is_diseased && !p.is_dead && !is_trimmable(t) {
                h.message(&format!("You treat the {name} with the plant cure."))?;
                h.queue(Script::Cure {
                    patch: fp,
                    item: used,
                })?;
            } else {
                h.message("I have no reason to do this right now.")?;
            }
        }
        id if is_watering_can(id) => {
            let i = patch_for(crops, fp);
            let pt = crops.patches[i].1.patch.patch_type();
            if matches!(
                pt,
                PatchType::Allotment | PatchType::FlowerPatch | PatchType::HopsPatch
            ) {
                h.submit(FarmPulse {
                    kind: PulseKind::Water {
                        patch: fp,
                        item: used,
                    },
                    delay: 1,
                })?;
            } else {
                h.message("This patch doesn't need watering.")?;
            }
        }
        SUPERCOMPOST | COMPOST => {
            let i = patch_for(crops, fp);
            let p = &crops.patches[i].1;
            if !p.is_empty_and_weeded(h)? {
                h.message("This patch needs to be empty and weeded to do that.")?;
            } else if p.compost == CompostType::None {
                h.animate(POUR_BUCKET_ANIM)?;
                h.audio(FARMING_COMPOST)?;
                h.submit(FarmPulse {
                    kind: PulseKind::Compost {
                        patch: fp,
                        item: used,
                        cycles: 1,
                    },
                    delay: 0,
                })?;
            } else {
                let c = p.compost.name().to_lowercase();
                h.message(&format!("This {name} has already been treated with {c}."))?;
            }
        }
        id => {
            let Some(plantable) = Plantable::for_item_id(id) else {
                return Ok(false);
            };
            return plant(h, crops, fp, plantable);
        }
    }
    Ok(true)
}

/// The listener's `else` branch: a plantable used on the patch.
fn plant(
    h: &mut impl Actions,
    crops: &mut Crops,
    fp: FarmingPatch,
    plantable: Plantable,
) -> Result<bool> {
    let row = plantable.row();
    let t = fp.patch_type();
    if row.applicable_patch != t {
        let plural = plus_s(row.display_name);
        let patch_type = if row.applicable_patch == PatchType::Allotment {
            "a vegetable patch".to_string()
        } else {
            prepend_article(&row.applicable_patch.display_name())?
        };
        h.message(&format!("You can only plant {plural} in {patch_type}."))?;
        return Ok(true);
    }
    if h.level()? < row.required_level {
        h.message(&format!(
            "You need a Farming level of {} to plant this.",
            row.required_level
        ))?;
        return Ok(true);
    }
    let i = patch_for(crops, fp);
    let p = &crops.patches[i].1;
    let state = p.current_state(h)?;
    if state < 3 && p.is_weedy(h)? {
        h.message("This patch needs weeding first.")?;
        return Ok(true);
    } else if p.current_state(h)? > 3 {
        h.message("There is already something growing in this patch.")?;
        return Ok(true);
    }
    let amount = match t {
        PatchType::Allotment => 3,
        PatchType::HopsPatch => {
            if plantable == Plantable::JUTE_SEED {
                3
            } else {
                4
            }
        }
        _ => 1,
    };
    let item = (row.item_id, amount);
    if !h.in_inventory(item.0, item.1)? {
        let seeds = if amount == 1 { "seed" } else { "seeds" };
        let article = prepend_article(&t.display_name())?;
        h.message(&format!("You need {amount} {seeds} to plant {article}."))?;
        return Ok(true);
    }
    let required = match t {
        PatchType::TreePatch
        | PatchType::FruitTreePatch
        | PatchType::SpiritTreePatch
        | PatchType::CalquatTreePatch => Some(SPADE),
        PatchType::FlowerPatch if plantable == Plantable::SCARECROW => None,
        _ => Some(SEED_DIBBER),
    };
    if let Some(tool) = required
        && !h.in_inventory(tool, 1)?
    {
        let tool_name = h.item_name(tool)?.to_lowercase();
        h.dialogue(&format!(
            "You need {} to plant that.",
            prepend_article(&tool_name)?
        ))?;
        return Ok(true);
    }
    let spirit_tree = h.varbit(720)? > 3 || h.varbit(722)? > 3 || h.varbit(724)? > 3;
    if plantable == Plantable::SPIRIT_SAPLING && spirit_tree {
        h.dialogue("You already have a spirit tree. You can't plant another one.")?;
        return Ok(true);
    }
    h.queue(Script::Plant {
        patch: fp,
        plantable,
        item,
        required,
    })?;
    Ok(true)
}

/// A queued script's body at `stage`.
pub fn script(
    h: &mut impl Actions,
    crops: &mut Crops,
    script: &Script,
    stage: i32,
) -> Result<bool> {
    match script {
        Script::Dig { patch } => match stage {
            0 => {
                h.animate(SPADE_DIG_ANIM)?;
                h.audio(DIGSPADE)?;
                let d = h.animation_duration(SPADE_DIG_ANIM)?;
                h.delay_script(d.wrapping_add(2))
            }
            1 => {
                h.animate(SPADE_DIG_ANIM)?;
                h.audio(DIGSPADE)?;
                let d = h.animation_duration(SPADE_DIG_ANIM)?;
                h.delay_script(d.wrapping_add(1))
            }
            2 => {
                let i = patch_for(crops, *patch);
                crops.patches[i].1.clear(h)?;
                h.message("You have successfully cleared this patch for new crops.")?;
                h.stop_executing()
            }
            _ => h.stop_executing(),
        },
        Script::DigUp { patch } => super::dig::script(h, crops, *patch, stage),
        Script::Cure { patch, item } => match stage {
            0 => {
                h.animate(PLANT_CURE_ANIM)?;
                h.audio(FARMING_PLANTCURE)?;
                let d = h.animation_duration(PLANT_CURE_ANIM)?;
                h.delay_script(d / 2)
            }
            1 => {
                if h.remove_item(item.0, item.1)? {
                    h.add_item(VIAL, 1)?;
                    let i = patch_for(crops, *patch);
                    crops.patches[i].1.cure_disease(h)?;
                    h.message("It is restored to health.")?;
                }
                h.stop_executing()
            }
            _ => h.stop_executing(),
        },
        Script::Plant {
            patch,
            plantable,
            item,
            required,
        } => {
            let fp = *patch;
            let t = fp.patch_type();
            match stage {
                0 => {
                    let (anim, sound) = if *required == Some(SPADE) {
                        (SPADE_DIG_ANIM, DIGSPADE)
                    } else {
                        (SEED_DIBBER_ANIM, FARMING_DIBBING)
                    };
                    h.animate(anim)?;
                    h.audio(sound)?;
                    let extra = if matches!(
                        t,
                        PatchType::TreePatch
                            | PatchType::FruitTreePatch
                            | PatchType::SpiritTreePatch
                            | PatchType::CalquatTreePatch
                    ) || *plantable == Plantable::SCARECROW
                    {
                        3
                    } else {
                        0
                    };
                    let d = h.animation_duration(anim)?;
                    h.delay_script(d.wrapping_add(extra))
                }
                1 => {
                    if h.remove_item(item.0, item.1)? {
                        if *plantable == Plantable::JUTE_SEED
                            && fp == FarmingPatch::MCGRUBOR_HOPS
                            && !h.seers_task_done(0, 7)?
                        {
                            h.finish_task("SEERS_VILLAGE", 0, 7)?;
                        }
                        let i = patch_for(crops, fp);
                        crops.patches[i].1.plant(h, *plantable)?;
                        let row = plantable.row();
                        h.reward_xp(row.planting_xp)?;
                        crops.patches[i].1.set_new_harvest_amount();
                        let pt = crops.patches[i].1.patch.patch_type();
                        if is_tree(pt) {
                            h.add_item(PLANT_POT, 1)?;
                        }
                        let amount = if is_tree(pt) {
                            "the".to_string()
                        } else if item.1 == 1 {
                            "a".to_string()
                        } else {
                            item.1.to_string()
                        };
                        let item_name = if item.1 == 1 {
                            row.display_name.to_string()
                        } else {
                            plus_s(row.display_name)
                        };
                        let name = pt.display_name();
                        if *plantable == Plantable::SCARECROW {
                            h.message(&format!("You place the scarecrow in the {name}."))?;
                        } else {
                            h.message(&format!("You plant {amount} {item_name} in the {name}."))?;
                        }
                    }
                    h.stop_executing()
                }
                _ => h.stop_executing(),
            }
        }
    }
}
