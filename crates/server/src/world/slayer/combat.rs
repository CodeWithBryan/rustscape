//! The slayer package's combat members: `SlayerEquipmentFlags` (the
//! protective equipment and the black mask/slayer helmet bonus) and the
//! bodies of the slayer NPC classes the live world binds:
//!
//! | original | here |
//! |---|---|
//! | `SlayerEquipmentFlags.updateFlags`, `has*`, `getDamAccBonus`, `isSlayerEq` | [`update_flags`], [`has_flag`], [`dam_acc_bonus`], [`is_slayer_equipment`] |
//! | `BansheeNPC`: the swing handler's `impact` (before the melee body), `onImpact` (after `NPC.onImpact`) | [`banshee_impact`], [`banshee_on_impact`] |
//! | `GargoyleNPC.checkImpact` (after `NPC.checkImpact`) and `RockHammerHandler.handle` | [`gargoyle_check_impact`], [`rock_hammer`] |
//! | `KuraskNPC.checkImpact` | [`kurask_check_impact`] |
//! | `TurothBehavior.beforeDamageReceived` | [`turoth_before_damage`] |
//! | `RockSlug`: `beforeDamageReceived`, `tick`, `handleSaltUsage` | [`rockslug_before_damage`], [`rockslug_tick`], [`salt`] |
//! | `DesertLizardPlugin`: `DezertLizardNPC.checkImpact`, `IcecoolerPlugin.handle` | [`lizard_check_impact`], [`ice_cooler`] |
//! | `AberrantSpectreNPC`: the handler's `impact` (before the magic body), `checkImpact` | [`aberrant_impact`], [`aberrant_check_impact`] |
//! | `MirrorShieldHandler` (`BasiliskNPC`, `CockatriceNPC`): `impact` (before the melee body), `checkImpact` | [`mirror_impact`], [`mirror_check_impact`] |
//! | `BugSwarmNPC.checkImpact` | [`bug_swarm_check_impact`] |
//! | `CaveHorrorNPC`: the handler's `impact` (before the melee body) | [`cave_horror_impact`] |
//! | `DustDevilNPC`: the handler's `impact` (before the melee body), `checkImpact` | [`dust_devil_impact`], [`dust_devil_check_impact`] |
//! | `BuglanternPlugin`: `LightLanternPlugin.handle`, the extinguish handler | [`lantern_light`], [`lantern_extinguish`] |
//!
//! Every call the original makes outside these bodies is a [`Host`] method
//! with no default, called in the original's order. The super calls
//! (`NPC.checkImpact`, `NPC.onImpact`, the melee `impact`) are the caller's:
//! each function here is the body that follows (or, for the banshee's
//! `impact`, precedes) it. Differential corpus: `fixtures/slayer`.
use super::Result;

/// `Items.SLAYER_HELMET_13263`.
pub const SLAYER_HELMET: i32 = 13263;
/// `Items.NOSE_PEG_4168`.
pub const NOSE_PEG: i32 = 4168;
/// `Items.EARMUFFS_4166`.
pub const EARMUFFS: i32 = 4166;
/// `Items.FACE_MASK_4164`.
pub const FACE_MASK: i32 = 4164;
/// `Items.SPINY_HELMET_4551`.
pub const SPINY_HELMET: i32 = 4551;
/// `Items.WITCHWOOD_ICON_8923`.
pub const WITCHWOOD_ICON: i32 = 8923;
/// `Items.MIRROR_SHIELD_4156`.
pub const MIRROR_SHIELD: i32 = 4156;
/// `Items.SLAYER_CAPET_9787`, `Items.SLAYER_CAPE_9786`.
pub const SLAYER_CAPES: [i32; 2] = [9787, 9786];
/// `Items.BLACK_MASK_10_8901..Items.BLACK_MASK_8921`.
pub const BLACK_MASKS: std::ops::RangeInclusive<i32> = 8901..=8921;
/// `Items.ROCK_HAMMER_4162`.
pub const ROCK_HAMMER: i32 = 4162;
/// `Items.BAG_OF_SALT_4161`.
pub const BAG_OF_SALT: i32 = 4161;
/// `IcecoolerPlugin.ICE_COOLER`.
pub const ICE_COOLER: i32 = 6696;
/// `BansheeNPC.getIds()`.
pub const BANSHEE: i32 = 1612;
/// `KuraskNPC.getIds()`.
pub const KURASKS: [i32; 3] = [1608, 1609, 4229];
/// `DesertLizardPlugin.IDS`.
pub const DESERT_LIZARDS: [i32; 6] = [2803, 2804, 2805, 2806, 2807, 2808];
/// `BansheeNPC.SKILLS`: attack, strength, defence, range, magic, prayer, agility.
pub const BANSHEE_SKILLS: [i32; 7] = [0, 2, 1, 4, 6, 5, 16];
/// `Skills.SLAYER`.
pub const SLAYER: i32 = 18;
/// `Skills.FIREMAKING`, `Skills.PRAYER`.
pub const FIREMAKING: i32 = 11;
pub const PRAYER: i32 = 5;
/// `AberrantSpectreNPC.SKILLS` (`BansheeNPC`'s seven).
pub const ABERRANT_SKILLS: [i32; 7] = BANSHEE_SKILLS;
/// `MirrorShieldHandler.SKILLS`: attack, strength, defence, range.
pub const MIRROR_SKILLS: [i32; 4] = [0, 2, 1, 4];
/// `DustDevilNPC.SKILLS`: attack, strength, range, magic.
pub const DUST_DEVIL_SKILLS: [i32; 4] = [0, 2, 4, 6];
/// `BasiliskNPC.getIds()`, `CockatriceNPC.getIds()`.
pub const BASILISKS: [i32; 2] = [1616, 1617];
pub const COCKATRICES: [i32; 2] = [1620, 1621];
/// `BugSwarmNPC.getIds()`.
pub const BUG_SWARM: i32 = 3153;
/// `CaveHorrorNPC.getIds()`.
pub const CAVE_HORRORS: [i32; 5] = [4354, 4355, 4353, 4356, 4357];
/// `BuglanternPlugin.UNLIT_LANTERN`, `LIT_LANTERN` and the tinderbox its
/// `LightLanternPlugin` allows.
pub const UNLIT_LANTERN: i32 = 7051;
pub const LIT_LANTERN: i32 = 7053;
pub const TINDERBOX: i32 = 590;
/// AbyssalDemonNPC's teleport graphic.
pub const ABYSSAL_TELEPORT_GRAPHIC: i32 = 409;

/// `EquipmentSlot.HEAD`, `NECK` and `SHIELD` ordinals.
pub const HEAD: i32 = 0;
pub const NECK: i32 = 2;
pub const SHIELD: i32 = 5;

/// The equipment flag bits `has*` read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protection {
    NosePeg = 0,
    Earmuffs = 1,
    FaceMask = 2,
    BlackMask = 3,
    SpinyHelmet = 4,
    WitchwoodIcon = 7,
    MirrorShield = 8,
}

/// The battle state's members these bodies read and write.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hits {
    pub estimated: i32,
    pub secondary: i32,
    /// `state.weapon?.id`, `state.ammunition?.itemId`, `state.spell?.spellId`.
    pub weapon: Option<i32>,
    pub ammunition: Option<i32>,
    pub spell: Option<i32>,
}

impl Hits {
    /// `BattleState.neutralizeHits()`.
    pub fn neutralize(&mut self) {
        if self.estimated > 0 {
            self.estimated = 0;
        }
        if self.secondary > 0 {
            self.secondary = 0;
        }
    }
}

/// Everything the bodies reach outside themselves.
pub trait Host {
    type Node: Clone;
    /// `instanceof Player`.
    fn is_player(&self, node: &Self::Node) -> bool;
    /// `SlayerManager.getInstance(player).flags.equipmentFlags`.
    fn equipment_flags(&mut self, player: &Self::Node) -> Result<i32>;
    /// `SlayerManager.getInstance(player).flags.equipmentFlags = flags`.
    fn set_equipment_flags(&mut self, player: &Self::Node, flags: i32) -> Result<()>;
    /// `SkillcapePerks.isActive(TRICKS_OF_THE_TRADE, player)`.
    fn tott_active(&mut self, player: &Self::Node) -> Result<bool>;
    /// `getAttribute(node, key, default)` of a boolean.
    fn attribute(&mut self, node: &Self::Node, key: &str, default: bool) -> Result<bool>;
    /// `setAttribute(node, key, value)`.
    fn set_attribute(&mut self, node: &Self::Node, key: &str, value: bool) -> Result<()>;
    /// `removeAttribute(node, key)`.
    fn remove_attribute(&mut self, node: &Self::Node, key: &str) -> Result<()>;
    /// `getItemFromEquipment(player, slot)?.id`.
    fn equipment(&mut self, player: &Self::Node, slot: i32) -> Result<Option<i32>>;
    /// `player.spellBookManager.spellBook`.
    fn spell_book(&mut self, player: &Self::Node) -> Result<i32>;
    /// `RandomFunction.random(bound)`.
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `GameWorld.getTicks()`.
    fn ticks(&mut self) -> Result<i32>;
    /// `properties.combatPulse.nextAttack`.
    fn next_attack(&mut self, entity: &Self::Node) -> Result<i32>;
    /// `properties.combatPulse.setNextAttack(ticks)`.
    fn set_next_attack(&mut self, entity: &Self::Node, ticks: i32) -> Result<()>;
    /// `properties.combatPulse.stop()`.
    fn stop_combat(&mut self, entity: &Self::Node) -> Result<()>;
    /// `walkingQueue.reset()`.
    fn reset_walking(&mut self, entity: &Self::Node) -> Result<()>;
    /// `locks.lockMovement(ticks)`.
    fn lock_movement(&mut self, entity: &Self::Node, ticks: i32) -> Result<()>;
    /// `animate(Animation(id, Priority.HIGH))`.
    fn animate_high(&mut self, entity: &Self::Node, id: i32) -> Result<()>;
    /// `skills.getStaticLevel(skill)`.
    fn static_level(&mut self, entity: &Self::Node, skill: i32) -> Result<i32>;
    /// `skills.getLevel(skill)`.
    fn level(&mut self, entity: &Self::Node, skill: i32) -> Result<i32>;
    /// `skills.updateLevel(skill, amount, maximum)`.
    fn update_level(
        &mut self,
        entity: &Self::Node,
        skill: i32,
        amount: i32,
        maximum: i32,
    ) -> Result<()>;
    /// `skills.getLifepoints()`.
    fn lifepoints(&mut self, entity: &Self::Node) -> Result<i32>;
    /// `skills.setLifepoints(value)`.
    fn set_lifepoints(&mut self, entity: &Self::Node, value: i32) -> Result<()>;
    /// `skills.heal(amount)`.
    fn heal(&mut self, entity: &Self::Node, amount: i32) -> Result<()>;
    /// `forceWalk(npc, npc.properties.spawnLocation, "smart")`.
    fn walk_to_spawn(&mut self, npc: &Self::Node) -> Result<()>;
    /// ContentAPI `removeItem(player, id)` (the inventory).
    fn remove_item(&mut self, player: &Self::Node, id: i32) -> Result<bool>;
    /// `player.getInventory().remove(new Item(id))`.
    fn inventory_remove(&mut self, player: &Self::Node, id: i32) -> Result<bool>;
    /// `sendMessage(player, text)` / `getPacketDispatch().sendMessage(text)`.
    fn send_message(&mut self, player: &Self::Node, text: &str) -> Result<()>;
    /// `victim.impactHandler.manualHit(source, amount, HitsplatType.NORMAL)`.
    fn manual_hit(&mut self, source: &Self::Node, victim: &Self::Node, amount: i32) -> Result<()>;
    /// `player.getEquipment().containsItem(new Item(id))`.
    fn equipment_contains(&mut self, player: &Self::Node, id: i32) -> Result<bool>;
    /// `skills.decrementPrayerPoints(amount)`.
    fn decrement_prayer_points(&mut self, player: &Self::Node, amount: f64) -> Result<()>;
    /// `player.getInventory().replace(new Item(id), slot)`.
    fn inventory_replace(&mut self, player: &Self::Node, id: i32, slot: i32) -> Result<()>;
    /// `player.getInventory().add(new Item(id))`.
    fn inventory_add(&mut self, player: &Self::Node, id: i32) -> Result<bool>;
    /// `entity.getLocation()`.
    fn location(&mut self, entity: &Self::Node) -> Result<[i32; 3]>;
    /// `getPathableRandomLocalCoordinate(target, radius, center, 3)`.
    fn pathable_random(
        &mut self,
        target: &Self::Node,
        radius: i32,
        center: [i32; 3],
    ) -> Result<[i32; 3]>;
    /// `entity.graphics(Graphics.create(id))`.
    fn graphics(&mut self, entity: &Self::Node, id: i32) -> Result<()>;
    /// `entity.teleport(location, ticks)`: a pulse of `ticks` that sets the
    /// teleport location.
    fn teleport_after(&mut self, entity: &Self::Node, at: [i32; 3], ticks: i32) -> Result<()>;
}

/// `SlayerEquipmentFlags.isSlayerEq(item)`.
pub fn is_slayer_equipment(id: i32) -> bool {
    [NOSE_PEG, EARMUFFS, FACE_MASK].contains(&id)
        || BLACK_MASKS.contains(&id)
        || [SPINY_HELMET, SLAYER_CAPES[0], SLAYER_CAPES[1]].contains(&id)
        || [SLAYER_HELMET, WITCHWOOD_ICON, MIRROR_SHIELD].contains(&id)
}

/// `SlayerEquipmentFlags.hasItem(player, id)`: the head slot's id.
/// What `updateFlags` reads and writes: a part of [`Host`] that an
/// equipment container listener can answer by itself.
pub trait Flags {
    type Node: Clone;
    fn set_equipment_flags(&mut self, player: &Self::Node, flags: i32) -> Result<()>;
    fn tott_active(&mut self, player: &Self::Node) -> Result<bool>;
    fn attribute(&mut self, node: &Self::Node, key: &str, default: bool) -> Result<bool>;
    fn equipment(&mut self, player: &Self::Node, slot: i32) -> Result<Option<i32>>;
}
impl<H: Host + ?Sized> Flags for H {
    type Node = H::Node;
    fn set_equipment_flags(&mut self, player: &Self::Node, flags: i32) -> Result<()> {
        Host::set_equipment_flags(self, player, flags)
    }
    fn tott_active(&mut self, player: &Self::Node) -> Result<bool> {
        Host::tott_active(self, player)
    }
    fn attribute(&mut self, node: &Self::Node, key: &str, default: bool) -> Result<bool> {
        Host::attribute(self, node, key, default)
    }
    fn equipment(&mut self, player: &Self::Node, slot: i32) -> Result<Option<i32>> {
        Host::equipment(self, player, slot)
    }
}

fn head_is<H: Flags + ?Sized>(h: &mut H, player: &H::Node, id: i32) -> Result<bool> {
    Ok(h.equipment(player, HEAD)?.unwrap_or(0) == id)
}

/// `SlayerEquipmentFlags.updateFlags(player)`.
pub fn update_flags<H: Flags + ?Sized>(h: &mut H, player: &H::Node) -> Result<()> {
    let mut flags = 0;
    if h.tott_active(player)? && h.attribute(player, "cape_perks:tott:helmet-stored", false)? {
        flags = 0x3F;
    } else if head_is(h, player, SLAYER_HELMET)? {
        flags = 0x1F;
    } else if head_is(h, player, NOSE_PEG)? {
        flags = 1;
    } else if head_is(h, player, EARMUFFS)? {
        flags |= 1 << 1;
    } else if head_is(h, player, FACE_MASK)? {
        flags |= 1 << 2;
    } else if BLACK_MASKS.contains(&h.equipment(player, HEAD)?.unwrap_or(0)) {
        flags |= 1 << 3;
    } else if head_is(h, player, SPINY_HELMET)? {
        flags |= 1 << 4;
    }
    if h.equipment(player, NECK)?.unwrap_or(0) == WITCHWOOD_ICON {
        flags |= 1 << 7;
    }
    if h.equipment(player, SHIELD)?.unwrap_or(0) == MIRROR_SHIELD {
        flags |= 1 << 8;
    }
    h.set_equipment_flags(player, flags)
}

/// `SlayerEquipmentFlags.hasNosePeg` ... `hasMirrorShield`.
pub fn has_flag<H: Host + ?Sized>(h: &mut H, player: &H::Node, which: Protection) -> Result<bool> {
    Ok((h.equipment_flags(player)? >> which as i32) & 1 == 1)
}

/// `SlayerEquipmentFlags.getDamAccBonus(player)`.
pub fn dam_acc_bonus<H: Host + ?Sized>(h: &mut H, player: &H::Node) -> Result<f64> {
    let is_cape = h.equipment_flags(player)? == 0x3F;
    let has_mask = has_flag(h, player, Protection::BlackMask)?;
    Ok(if has_mask {
        1.1667
    } else if is_cape {
        1.075
    } else {
        1.0
    })
}

/// `SlayerUtils.hasBroadWeaponEquipped(player, state)`.
pub fn has_broad_weapon<H: Host + ?Sized>(
    h: &mut H,
    player: &H::Node,
    hits: &Hits,
) -> Result<bool> {
    use super::manager::{BROAD_ARROW, BROAD_TIPPED_BOLTS, LEAF_BLADED_SPEAR, LEAF_BLADED_SWORD};
    Ok(hits.weapon == Some(LEAF_BLADED_SPEAR)
        || hits.weapon == Some(LEAF_BLADED_SWORD)
        || hits
            .ammunition
            .is_some_and(|id| id == BROAD_ARROW || id == BROAD_TIPPED_BOLTS)
        || (hits.spell == Some(31) && h.spell_book(player)? == super::manager::MODERN_BOOK))
}

/// `BansheeNPC.COMBAT_HANDLER.impact(entity, victim, state)` up to
/// `super.impact`: the scream of a banshee on a player without earmuffs.
pub fn banshee_impact<H: Host + ?Sized>(
    h: &mut H,
    victim: Option<&H::Node>,
    hits: &mut Hits,
) -> Result<()> {
    let Some(player) = victim.filter(|v| h.is_player(v)) else {
        return Ok(());
    };
    if has_flag(h, player, Protection::Earmuffs)? {
        return Ok(());
    }
    if h.random(10)? < 4 && h.next_attack(player)? <= h.ticks()? {
        h.reset_walking(player)?;
        h.lock_movement(player, 3)?;
        h.set_next_attack(player, 3)?;
        h.animate_high(player, 1572)?;
    }
    for skill in BANSHEE_SKILLS {
        let drain = (h.static_level(player, skill)? as f64 * 0.5) as i32;
        h.update_level(player, skill, -drain, 0)?;
    }
    hits.estimated = 8;
    Ok(())
}

/// `BansheeNPC.onImpact(entity, state)` after `super.onImpact`.
pub fn banshee_on_impact<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::Node,
    attacker: Option<&H::Node>,
    hits: &mut Hits,
) -> Result<()> {
    if let Some(player) = attacker.filter(|a| h.is_player(a))
        && !has_flag(h, player, Protection::Earmuffs)?
    {
        hits.neutralize();
    }
    if hits.estimated > 0 || hits.secondary > 0 {
        h.heal(npc, 1)?;
    }
    Ok(())
}

/// `GargoyleNPC.checkImpact(state)` after `super.checkImpact`: no hit
/// takes the last lifepoint.
pub fn gargoyle_check_impact<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::Node,
    hits: &mut Hits,
) -> Result<()> {
    let lp = h.lifepoints(npc)?;
    if hits.estimated > -1 && lp.wrapping_sub(hits.estimated) < 1 {
        hits.estimated = 0;
        if lp > 1 {
            hits.estimated = lp - 1;
        }
    }
    if hits.secondary > -1 && lp.wrapping_sub(hits.secondary) < 1 {
        hits.secondary = 0;
        if lp > 1 {
            hits.secondary = lp - 1;
        }
    }
    let total = hits.estimated.wrapping_add(hits.secondary);
    if lp.wrapping_sub(total) < 1 {
        hits.estimated = 0;
        hits.secondary = 0;
    }
    Ok(())
}

/// `GargoyleNPC.RockHammerHandler.handle(event)`.
pub fn rock_hammer<H: Host + ?Sized>(h: &mut H, player: &H::Node, npc: &H::Node) -> Result<bool> {
    if h.lifepoints(npc)? > 10 {
        h.send_message(
            player,
            "The gargoyle isn't weak enough to be harmed by the hammer.",
        )?;
    } else {
        h.send_message(player, "The gargoyle cracks apart.")?;
        let lp = h.lifepoints(npc)?;
        h.manual_hit(player, npc, lp)?;
    }
    Ok(true)
}

/// `KuraskNPC.checkImpact(state)` after `super.checkImpact`.
pub fn kurask_check_impact<H: Host + ?Sized>(
    h: &mut H,
    attacker: Option<&H::Node>,
    hits: &mut Hits,
) -> Result<()> {
    let mut effective = false;
    if let Some(player) = attacker.filter(|a| h.is_player(a)) {
        effective = has_broad_weapon(h, player, hits)?;
    }
    if !effective {
        hits.estimated = 0;
        if hits.secondary > 0 {
            hits.secondary = 0;
        }
    }
    Ok(())
}

/// `TurothBehavior.beforeDamageReceived(self, attacker, state)`.
pub fn turoth_before_damage<H: Host + ?Sized>(
    h: &mut H,
    attacker: &H::Node,
    hits: &mut Hits,
) -> Result<()> {
    if h.is_player(attacker) && !has_broad_weapon(h, attacker, hits)? {
        hits.neutralize();
    }
    Ok(())
}

/// `RockSlug.beforeDamageReceived(self, attacker, state)`: a rockslug
/// keeps its last lifepoint and runs.
pub fn rockslug_before_damage<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::Node,
    hits: &mut Hits,
) -> Result<()> {
    let lifepoints = h.lifepoints(npc)?;
    if hits.estimated.wrapping_add(hits.secondary.max(0)) > lifepoints.wrapping_sub(1) {
        hits.estimated = lifepoints.wrapping_sub(1);
        hits.secondary = -1;
        h.set_attribute(npc, "shouldRun", true)?;
    }
    Ok(())
}

/// `RockSlug.tick(self)`.
pub fn rockslug_tick<H: Host + ?Sized>(h: &mut H, npc: &H::Node) -> Result<bool> {
    if h.attribute(npc, "shouldRun", false)? {
        h.stop_combat(npc)?;
        h.walk_to_spawn(npc)?;
        h.remove_attribute(npc, "shouldRun")?;
    }
    Ok(true)
}

/// `RockSlug.handleSaltUsage(player, used, with)`; `npc` is `None` when
/// `with` is not an NPC.
pub fn salt<H: Host + ?Sized>(
    h: &mut H,
    player: &H::Node,
    used: i32,
    npc: Option<&H::Node>,
) -> Result<bool> {
    let Some(npc) = npc else {
        return Ok(false);
    };
    if !h.remove_item(player, used)? {
        return Ok(false);
    }
    if h.lifepoints(npc)? >= 5 {
        h.send_message(
            player,
            "Your bag of salt is ineffective. The Rockslug is not weak enough.",
        )?;
    } else {
        h.send_message(player, "The Rockslug shrivels up and dies.")?;
        let lp = h.lifepoints(npc)?;
        h.manual_hit(player, npc, lp)?;
    }
    Ok(true)
}

/// `DezertLizardNPC.checkImpact(state)` after `super.checkImpact`.
pub fn lizard_check_impact<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::Node,
    hits: &mut Hits,
) -> Result<()> {
    let mut lifepoints = h.lifepoints(npc)?;
    if hits.estimated > -1 {
        lifepoints = lifepoints.wrapping_sub(hits.estimated);
        if lifepoints < 1 {
            hits.estimated = lifepoints.wrapping_sub(1);
        }
        if hits.estimated < 0 {
            hits.estimated = 0;
            h.set_lifepoints(npc, 2)?;
        }
    }
    if hits.secondary > -1 {
        lifepoints = lifepoints.wrapping_sub(hits.secondary);
        if lifepoints < 1 {
            hits.secondary = lifepoints.wrapping_sub(1);
        }
        if hits.secondary < 0 {
            hits.secondary = 0;
        }
    }
    Ok(())
}

/// `DesertLizardPlugin.IcecoolerPlugin.handle(event)`.
pub fn ice_cooler<H: Host + ?Sized>(h: &mut H, player: &H::Node, npc: &H::Node) -> Result<bool> {
    if h.level(player, SLAYER)? < 22 {
        h.send_message(player, "You need a Slayer level of at least 22 to do this.")?;
        return Ok(true);
    }
    if h.lifepoints(npc)? > 2 {
        h.send_message(
            player,
            "The lizard isn't weak enough to be affected by the icy water.",
        )?;
        return Ok(true);
    }
    if h.inventory_remove(player, ICE_COOLER)? {
        let lp = h.lifepoints(npc)?;
        h.manual_hit(player, npc, lp)?;
        h.send_message(
            player,
            "The lizard shudders and collapses from the freezing water.",
        )?;
    }
    Ok(true)
}

/// `AberrantSpectreNPC.COMBAT_HANDLER.impact(entity, victim, state)` up to
/// `super.impact`: the stench drains a player without a nose peg.
pub fn aberrant_impact<H: Host + ?Sized>(h: &mut H, victim: Option<&H::Node>) -> Result<()> {
    let Some(player) = victim.filter(|v| h.is_player(v)) else {
        return Ok(());
    };
    if !has_flag(h, player, Protection::NosePeg)? {
        for skill in ABERRANT_SKILLS {
            let drain = (h.static_level(player, skill)? as f64 * 0.5) as i32;
            h.update_level(player, skill, -drain, 0)?;
        }
    }
    Ok(())
}

/// `checkImpact(state)` after `super.checkImpact` of the classes that
/// neutralise a player's hits without a protection: AberrantSpectreNPC
/// (the nose peg) and DustDevilNPC (the face mask).
fn neutralize_without<H: Host + ?Sized>(
    h: &mut H,
    attacker: Option<&H::Node>,
    hits: &mut Hits,
    which: Protection,
) -> Result<()> {
    if let Some(player) = attacker.filter(|a| h.is_player(a))
        && !has_flag(h, player, which)?
    {
        hits.neutralize();
    }
    Ok(())
}

/// `AberrantSpectreNPC.checkImpact(state)` after `super.checkImpact`.
pub fn aberrant_check_impact<H: Host + ?Sized>(
    h: &mut H,
    attacker: Option<&H::Node>,
    hits: &mut Hits,
) -> Result<()> {
    neutralize_without(h, attacker, hits, Protection::NosePeg)
}

/// `MirrorShieldHandler.impact(entity, victim, state)` up to `super.impact`:
/// the gaze hits a player without a mirror shield for 11 and drains.
pub fn mirror_impact<H: Host + ?Sized>(
    h: &mut H,
    victim: Option<&H::Node>,
    hits: &mut Hits,
) -> Result<()> {
    let Some(player) = victim.filter(|v| h.is_player(v)) else {
        return Ok(());
    };
    if !has_flag(h, player, Protection::MirrorShield)? {
        hits.estimated = 11;
        for skill in MIRROR_SKILLS {
            let drain = (h.static_level(player, skill)? as f64 * 0.25) as i32;
            let maximum = h.static_level(player, skill)?.wrapping_sub(drain);
            h.update_level(player, skill, -drain, maximum)?;
        }
    }
    Ok(())
}

/// `MirrorShieldHandler.checkImpact(state)` (BasiliskNPC's and
/// CockatriceNPC's `checkImpact` after `super.checkImpact`).
pub fn mirror_check_impact<H: Host + ?Sized>(
    h: &mut H,
    attacker: Option<&H::Node>,
    hits: &mut Hits,
) -> Result<()> {
    if let Some(player) = attacker.filter(|a| h.is_player(a))
        && !has_flag(h, player, Protection::MirrorShield)?
    {
        hits.estimated = 0;
        if hits.secondary > 0 {
            hits.secondary = 0;
        }
    }
    Ok(())
}

/// `BugSwarmNPC.checkImpact(state)` after `super.checkImpact`: only a
/// player wearing a lit bug lantern hurts the swarm.
pub fn bug_swarm_check_impact<H: Host + ?Sized>(
    h: &mut H,
    attacker: Option<&H::Node>,
    hits: &mut Hits,
) -> Result<()> {
    if let Some(player) = attacker.filter(|a| h.is_player(a))
        && !h.equipment_contains(player, LIT_LANTERN)?
    {
        if hits.estimated > -1 {
            hits.estimated = 0;
        }
        if hits.secondary > -1 {
            hits.secondary = 0;
        }
    }
    Ok(())
}

/// `CaveHorrorNPC.COMBAT_HANDLER.impact(entity, victim, state)` up to
/// `super.impact`: without a witchwood icon, half the time a tenth of the
/// player's lifepoints.
pub fn cave_horror_impact<H: Host + ?Sized>(
    h: &mut H,
    victim: Option<&H::Node>,
    hits: &mut Hits,
) -> Result<()> {
    let Some(player) = victim.filter(|v| h.is_player(v)) else {
        return Ok(());
    };
    if !has_flag(h, player, Protection::WitchwoodIcon)? && h.random(10)? < 5 {
        hits.estimated = h.lifepoints(player)? / 10;
    }
    Ok(())
}

/// `DustDevilNPC.COMBAT_HANDLER.impact(entity, victim, state)` up to
/// `super.impact`: without a face mask the dust drains four skills to 0,
/// half the prayer points and hits for 14.
pub fn dust_devil_impact<H: Host + ?Sized>(
    h: &mut H,
    victim: Option<&H::Node>,
    hits: &mut Hits,
) -> Result<()> {
    let Some(player) = victim.filter(|v| h.is_player(v)) else {
        return Ok(());
    };
    if !has_flag(h, player, Protection::FaceMask)? {
        for skill in DUST_DEVIL_SKILLS {
            let level = h.static_level(player, skill)?;
            h.update_level(player, skill, level.wrapping_neg(), 0)?;
        }
        let prayer = h.static_level(player, PRAYER)? as f64 / 2.0;
        h.decrement_prayer_points(player, prayer)?;
        hits.estimated = 14;
    }
    Ok(())
}

/// `DustDevilNPC.checkImpact(state)` after `super.checkImpact`.
pub fn dust_devil_check_impact<H: Host + ?Sized>(
    h: &mut H,
    attacker: Option<&H::Node>,
    hits: &mut Hits,
) -> Result<()> {
    neutralize_without(h, attacker, hits, Protection::FaceMask)
}

/// `BuglanternPlugin.LightLanternPlugin.handle(event)`: `slot` is the used
/// item's (`event.getUsedItem().getSlot()`).
pub fn lantern_light<H: Host + ?Sized>(h: &mut H, player: &H::Node, slot: i32) -> Result<bool> {
    if h.level(player, FIREMAKING)? < 33 {
        h.send_message(
            player,
            "You need a Firemaking level of at least 33 in order to do this.",
        )?;
        return Ok(true);
    }
    h.inventory_replace(player, LIT_LANTERN, slot)?;
    Ok(true)
}

/// The lit lantern's "extinguish" handler (`BuglanternPlugin$1.handle`).
pub fn lantern_extinguish<H: Host + ?Sized>(h: &mut H, player: &H::Node) -> Result<bool> {
    if h.inventory_remove(player, LIT_LANTERN)? {
        h.inventory_add(player, UNLIT_LANTERN)?;
    }
    Ok(true)
}

/// `AbyssalDemonNPC.SWING_HANDLER.swing(entity, victim, state)` up to
/// `super.swing`: against a player, `random(8) <= 2` teleports one of the
/// two (the demon when `random(100) <= 50`, next to the player; else the
/// player next to the demon) to a pathable tile within 1 of the other, with
/// graphic 409, after a pulse of 1 tick.
pub fn abyssal_swing<H: Host + ?Sized>(
    h: &mut H,
    entity: &H::Node,
    victim: Option<&H::Node>,
) -> Result<()> {
    let Some(player) = victim.filter(|v| h.is_player(v)) else {
        return Ok(());
    };
    if h.random(8)? > 2 {
        return Ok(());
    }
    let npc = h.random(100)? <= 50;
    let (source, teleported) = if npc {
        (player, entity)
    } else {
        (entity, player)
    };
    let center = h.location(source)?;
    let at = h.pathable_random(teleported, 1, center)?;
    h.graphics(teleported, ABYSSAL_TELEPORT_GRAPHIC)?;
    h.teleport_after(teleported, at, 1)
}
