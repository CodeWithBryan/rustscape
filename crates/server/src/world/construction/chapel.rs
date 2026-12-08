//! The chapel's content (`decoration/chapel`): BoneOfferPlugin (bones on the
//! altars, with the burners' bonus), BurnerListener (lighting the burners)
//! and ShieldBlessingPlugin (the holy elixir and the spirit shield).
//!
//! Checked against fixtures/construction-house (the unchanged originals on
//! JDK 11, cases flagged `chapel`). Every call outside this library is a
//! required [`Chapel`] service.
use super::{
    Result,
    furnish::{Furnish, object_parts},
    visit,
};
use crate::world::doors::{Handle as Scenery, Location};

/// The altars BoneOfferPlugin and ShieldBlessingPlugin are handlers of
/// (the cloth to the gilded altar; the oak and teak altars have none).
pub const ALTARS: [i32; 5] = [13185, 13188, 13191, 13194, 13197];
/// BoneOfferPlugin's UseWithHandler items.
pub const OFFERED: [i32; 25] = [
    526, 528, 530, 532, 534, 536, 2530, 2859, 3123, 3125, 3127, 3179, 3180, 3181, 3182, 3183, 3185,
    3186, 3187, 4812, 4830, 4832, 4834, 6729, 6812,
];
/// BurnerListener's ids.
pub const BURNERS: [i32; 12] = [
    13202, 13203, 13204, 13205, 13206, 13207, 13208, 13209, 13210, 13211, 13212, 13213,
];
/// ShieldBlessingPlugin's items: HOLY_ELIXER and SPIRIT_SHIELD.
pub const HOLY_ELIXIR: i32 = 13754;
pub const SPIRIT_SHIELD: i32 = 13734;
/// Items.BLESSED_SPIRIT_SHIELD_13736.
pub const BLESSED_SPIRIT_SHIELD: i32 = 13736;
/// The offering animation (896) and graphics (624).
pub const OFFER_ANIMATION: i32 = 896;
pub const OFFER_GRAPHICS: i32 = 624;
/// Sounds.POH_OFFER_BONES_958.
pub const OFFER_SOUND: i32 = 958;
/// The burners' empty hotspot (BuildHotspot.BURNERS).
pub const BURNER_SPACE: i32 = 15271;
/// Items.TINDERBOX_590 and Items.CLEAN_MARRENTILL_251.
pub const TINDERBOX: i32 = 590;
pub const MARRENTILL: i32 = 251;
/// The lighting animation.
pub const LIGHT_ANIMATION: i32 = 3687;
/// Skills.PRAYER.
pub const PRAYER: i32 = 5;

/// The systems the chapel reaches outside this library.
pub trait Chapel: Furnish {
    /// `player.getIronmanManager().isIronman()`.
    fn is_ironman(&mut self, player: &Self::P) -> Result<bool>;
    /// The id of `RegionManager.getObject(x, y, z)`, if there is one.
    fn object_id_at(&mut self, at: [i32; 3]) -> Result<Option<i32>>;
    /// `SceneryDefinition.forId(id).getOptions()`.
    fn scenery_options(&mut self, id: i32) -> Result<Option<Vec<Option<String>>>>;
    /// `object.getRotation()`.
    fn rotation(&mut self, object: &Scenery) -> Result<i32>;
    /// `player.getLocation().transform(player.getDirection(), 1)`.
    fn facing(&mut self, player: &Self::P) -> Result<Location>;
    /// ContentAPI `playAudio(player, id)`.
    fn play_audio(&mut self, player: &Self::P, id: i32) -> Result<()>;
    /// `player.getPacketDispatch().sendPositionedGraphics(new Graphics(id), at)`.
    fn positioned_graphics(&mut self, player: &Self::P, id: i32, at: &Location) -> Result<()>;
    /// `player.getDialogueInterpreter().sendDialogue(lines)`.
    fn send_dialogue(&mut self, player: &Self::P, lines: &[&str]) -> Result<()>;
    /// `SceneryBuilder.replace(object, new Scenery(id, object.location), ticks)`:
    /// the new object is of type 10 and rotation 0.
    fn replace_for(&mut self, object: &Scenery, id: i32, ticks: i32) -> Result<()>;
    /// `RandomFunction.random(min, max)`.
    fn random_between(&mut self, min: i32, max: i32) -> Result<i32>;
    /// `player.getInventory().add(new Item(id))`.
    fn add_item(&mut self, player: &Self::P, id: i32) -> Result<bool>;
    /// `player.getSkills().addExperience(skill, xp)` (playerMod false).
    fn add_xp(&mut self, player: &Self::P, skill: i32, xp: f64) -> Result<()>;
    /// `submitIndividualPulse(player, new Pulse(1) {...})`: the offering.
    fn run_offering(&mut self, player: &Self::P, pulse: Offering) -> Result<()>;
}

/// `player.getHouseManager().isInHouse(player)`.
fn in_own_house<C: Chapel>(host: &mut C, player: &C::P) -> Result<bool> {
    let house = host.own_house(player)?;
    visit::is_in_house(host, &house, player)
}

/// BoneOfferPlugin.isLit: a burner there that is not the empty space, has
/// options and no "Light" action.
fn is_lit<C: Chapel>(host: &mut C, object: Option<i32>) -> Result<bool> {
    let Some(id) = object else { return Ok(false) };
    if id == BURNER_SPACE {
        return Ok(false);
    }
    let Some(options) = host.scenery_options(id)? else {
        return Ok(false);
    };
    // !SceneryDefinition.hasAction("Light") (equalsIgnoreCase).
    Ok(!options
        .iter()
        .flatten()
        .any(|o| o.eq_ignore_ascii_case("Light")))
}

/// BoneOfferPlugin.getBase.
fn base(altar: i32) -> f64 {
    match altar {
        13182 => 110.0,
        13185 => 125.0,
        13188 => 150.0,
        13191 => 175.0,
        13194 => 200.0,
        13197 => 250.0,
        _ => 150.0,
    }
}

/// BoneOfferPlugin.getMessage.
fn message(left: bool, right: bool) -> &'static str {
    if left && right {
        "The gods are very pleased with your offering."
    } else if left || right {
        "The gods are pleased with your offering."
    } else {
        "The gods accept your offering."
    }
}

/// BoneOfferPlugin.handle: `used` on `altar`.
pub fn offer<C: Chapel>(host: &mut C, player: &C::P, used: i32, altar: &Scenery) -> Result<bool> {
    let (altar_id, at) = object_parts(altar);
    let [x, y, z] = at.coordinates();
    let (left, right) = if host.rotation(altar)? % 2 == 0 {
        (
            host.object_id_at([x + 3, y, z])?,
            host.object_id_at([x - 2, y, z])?,
        )
    } else {
        (
            host.object_id_at([x, y + 3, z])?,
            host.object_id_at([x, y - 2, z])?,
        )
    };
    let Some(experience) = crate::world::bone_burying::experience(used) else {
        return Ok(true);
    };
    // worship(player, altar, left, right, b).
    if host.is_ironman(player)? && !in_own_house(host, player)? {
        host.message(player, "You cannot do this on someone else's altar.")?;
        return Ok(true);
    }
    let start = host.location(player)?.ok_or(super::Error::Null)?;
    let graphics = host.facing(player)?;
    // The left and right objects are kept as they were found, so their lit
    // state is the same at every offering.
    let (left, right) = (is_lit(host, left)?, is_lit(host, right)?);
    let mut total = base(altar_id);
    if left {
        total += 50.0;
    }
    if right {
        total += 50.0;
    }
    host.run_offering(
        player,
        Offering {
            start,
            graphics,
            bone: used,
            experience: experience * (total / 100.0),
            message: message(left, right),
            counter: 0,
        },
    )?;
    Ok(true)
}

/// BoneOfferPlugin's 1-tick individual pulse.
#[derive(Clone, Debug)]
pub struct Offering {
    pub start: Location,
    pub graphics: Location,
    pub bone: i32,
    pub experience: f64,
    pub message: &'static str,
    pub counter: i32,
}

impl Offering {
    /// `pulse()`: every fifth tick (and the first) one bone is offered;
    /// done once the player moves or has no more of the bones.
    pub fn pulse<C: Chapel>(&mut self, host: &mut C, player: &C::P) -> Result<bool> {
        self.counter += 1;
        if (self.counter == 1 || self.counter % 5 == 0) && host.remove(player, self.bone, 1)? {
            host.animate(player, OFFER_ANIMATION)?;
            host.play_audio(player, OFFER_SOUND)?;
            host.positioned_graphics(player, OFFER_GRAPHICS, &self.graphics)?;
            host.message(player, self.message)?;
            host.add_xp(player, PRAYER, self.experience)?;
        }
        // Location.equals: the coordinates.
        let here = host.location(player)?.map(|l| l.coordinates());
        Ok(here != Some(self.start.coordinates()) || !host.contains(player, self.bone, 1)?)
    }
}

/// BurnerListener's `on(IDs, SCENERY, "light")`.
pub fn light<C: Chapel>(host: &mut C, player: &C::P, burner: &Scenery) -> Result<bool> {
    // checkRestriction(): an ironman is told so.
    if host.is_ironman(player)? {
        host.message(player, "You can't do that as an Ironman.")?;
        if !in_own_house(host, player)? {
            return Ok(true);
        }
    }
    if !host.contains(player, TINDERBOX, 1)? || !host.contains(player, MARRENTILL, 1)? {
        host.send_dialogue(
            player,
            &[
                "You'll need a tinderbox and a clean marrentill herb in order to",
                "light the burner.",
            ],
        )?;
        return Ok(true);
    }
    if host.remove(player, MARRENTILL, 1)? {
        host.lock(player, 1)?;
        host.animate(player, LIGHT_ANIMATION)?;
        host.message(player, "You burn some marrentill in the incense burner.")?;
        let (id, _) = object_parts(burner);
        let ticks = host.random_between(100, 175)?;
        host.replace_for(burner, id + 1, ticks)?;
    }
    Ok(true)
}

/// ShieldBlessingPlugin.handle.
pub fn bless<C: Chapel>(host: &mut C, player: &C::P) -> Result<bool> {
    if host.is_ironman(player)? && !in_own_house(host, player)? {
        host.message(player, "You cannot do this on someone else's altar.")?;
        return Ok(true);
    }
    if host.level(player, PRAYER)? < 85 {
        host.message(player, "You need 85 prayer to do this.")?;
        return Ok(true);
    }
    host.animate(player, OFFER_ANIMATION)?;
    host.play_audio(player, OFFER_SOUND)?;
    if host.remove(player, HOLY_ELIXIR, 1)? && host.remove(player, SPIRIT_SHIELD, 1)? {
        host.add_item(player, BLESSED_SPIRIT_SHIELD)?;
    }
    Ok(true)
}
