//! `PCRewardInterface` (component 267 and its `Reward` enum) and
//! `PCIslandOptionPlugin`'s "exchange" option.

/// A Java exception or a binding refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// NullPointerException.
    Null,
    /// ArrayIndexOutOfBoundsException.
    Index,
    /// The host could not answer.
    Binding(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// What the interface reads and writes, called in the original's order.
pub trait Host {
    type P: Clone;
    /// `getPacketDispatch().sendString(text, 267, child)`.
    fn string(&mut self, p: &Self::P, text: &str, iface: i32, child: i32) -> Result<()>;
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `getSavedData().getActivityData().getPestPoints()`.
    fn pest_points(&mut self, p: &Self::P) -> Result<i32>;
    fn decrease_pest_points(&mut self, p: &Self::P, amount: i32) -> Result<()>;
    fn remove_attribute(&mut self, p: &Self::P, key: &str) -> Result<()>;
    /// The "pc-reward" attribute.
    fn reward_attribute(&mut self, p: &Self::P) -> Result<Option<Reward>>;
    fn set_reward_attribute(&mut self, p: &Self::P, reward: Reward) -> Result<()>;
    fn int_attribute(&mut self, p: &Self::P, key: &str, default: i32) -> Result<i32>;
    fn set_int_attribute(&mut self, p: &Self::P, key: &str, value: i32) -> Result<()>;
    /// `getInterfaceManager().open(new Component(id))`.
    fn open_interface(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `getInterfaceManager().close()`.
    fn close_interface(&mut self, p: &Self::P) -> Result<()>;
    /// `getStatLevel(player, skill)` (core.api).
    fn stat_level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    fn static_level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    /// `getSkills().getLevel(skill)`.
    fn level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    fn add_experience(&mut self, p: &Self::P, skill: i32, xp: f64) -> Result<()>;
    fn free_slots(&mut self, p: &Self::P) -> Result<i32>;
    fn inventory_add(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `GroundItemManager.create(item, player)`.
    fn drop_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<()>;
    /// `ItemDefinition.forId(id).getNoteId()`.
    fn note_id(&mut self, id: i32) -> Result<i32>;
    /// `RandomFunction.random(a, b)`.
    fn random_between(&mut self, a: i32, b: i32) -> Result<i32>;
    /// `getDialogueInterpreter().sendDialogue(lines)`.
    fn plain_dialogue(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
}

pub const INTERFACE: i32 = 267;
pub const RED: &str = "<col=FF0000>";
pub const GREEN: &str = "<col=04B404>";
pub const WHITE: &str = "<col=FFFFFF>";
/// `SKILL_HEADER`, indexed by skill id.
pub const SKILL_HEADER: [i32; 7] = [10, 12, 11, 15, 13, 16, 14];
/// `SKILL_ARRAY`: attack, strength, defence, range, magic, hitpoints, prayer.
pub const SKILL_ARRAY: [i32; 7] = [0, 2, 1, 4, 6, 3, 5];
pub const SKILL_POINTS: [i32; 3] = [1, 10, 100];
pub const CHARM_POINTS: [i32; 3] = [2, 28, 56];
pub const CHARM_AMOUNTS: [i32; 3] = [1, 14, 28];
/// `Skills.SKILL_NAME`.
pub const SKILL_NAME: [&str; 24] = [
    "Attack",
    "Defence",
    "Strength",
    "Hitpoints",
    "Ranged",
    "Prayer",
    "Magic",
    "Cooking",
    "Woodcutting",
    "Fletching",
    "Fishing",
    "Firemaking",
    "Crafting",
    "Smithing",
    "Mining",
    "Herblore",
    "Agility",
    "Thieving",
    "Slayer",
    "Farming",
    "Runecrafting",
    "Hunter",
    "Construction",
    "Summoning",
];
/// `VOID_SKILLS`: hitpoints, attack, defence, strength, range, magic, prayer.
pub const VOID_SKILLS: [i32; 7] = [3, 0, 1, 2, 4, 6, 5];
/// The NPCs `PCIslandOptionPlugin` gives "exchange".
pub const EXCHANGE_NPCS: [i32; 4] = [3786, 3788, 3789, 5956];

const HERBLORE: i32 = 15;
const MINING: i32 = 14;
const FARMING: i32 = 19;

/// `PCRewardInterface.Reward`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reward {
    Attack,
    Strength,
    Defence,
    Range,
    Magic,
    Hitpoints,
    Prayer,
    HerbPack,
    MineralPack,
    SeedPack,
    VoidMace,
    VoidTop,
    VoidRobes,
    VoidGloves,
    VoidMageHelm,
    VoidRangerHelm,
    VoidMeleeHelm,
    VoidKnightSeal,
    SpinnerCharm,
    RavagerCharm,
    TorcherCharm,
    ShifterChar,
}

impl Reward {
    pub const VALUES: [Reward; 22] = [
        Reward::Attack,
        Reward::Strength,
        Reward::Defence,
        Reward::Range,
        Reward::Magic,
        Reward::Hitpoints,
        Reward::Prayer,
        Reward::HerbPack,
        Reward::MineralPack,
        Reward::SeedPack,
        Reward::VoidMace,
        Reward::VoidTop,
        Reward::VoidRobes,
        Reward::VoidGloves,
        Reward::VoidMageHelm,
        Reward::VoidRangerHelm,
        Reward::VoidMeleeHelm,
        Reward::VoidKnightSeal,
        Reward::SpinnerCharm,
        Reward::RavagerCharm,
        Reward::TorcherCharm,
        Reward::ShifterChar,
    ];

    /// The constant's name (`Enum.name()`).
    pub fn constant(self) -> &'static str {
        match self {
            Reward::Attack => "ATTACK",
            Reward::Strength => "STRENGTH",
            Reward::Defence => "DEFENCE",
            Reward::Range => "RANGE",
            Reward::Magic => "MAGIC",
            Reward::Hitpoints => "HITPOINTS",
            Reward::Prayer => "PRAYER",
            Reward::HerbPack => "HERB_PACK",
            Reward::MineralPack => "MINERAL_PACK",
            Reward::SeedPack => "SEED_PACK",
            Reward::VoidMace => "VOID_MACE",
            Reward::VoidTop => "VOID_TOP",
            Reward::VoidRobes => "VOID_ROBES",
            Reward::VoidGloves => "VOID_GLOVES",
            Reward::VoidMageHelm => "VOID_MAGE_HELM",
            Reward::VoidRangerHelm => "VOID_RANGER_HELM",
            Reward::VoidMeleeHelm => "VOID_MELEE_HELM",
            Reward::VoidKnightSeal => "VOID_KNIGHT_SEAL",
            Reward::SpinnerCharm => "SPINNER_CHARM",
            Reward::RavagerCharm => "RAVAGER_CHARM",
            Reward::TorcherCharm => "TORCHER_CHARM",
            Reward::ShifterChar => "SHIFTER_CHAR",
        }
    }

    pub fn for_constant(name: &str) -> Option<Reward> {
        Self::VALUES.into_iter().find(|r| r.constant() == name)
    }

    /// `childs`.
    pub fn childs(self) -> &'static [i32] {
        match self {
            Reward::Attack => &[10, 34, 49, 56],
            Reward::Strength => &[11, 35, 50, 57],
            Reward::Defence => &[12, 36, 51, 58],
            Reward::Range => &[13, 37, 52, 59],
            Reward::Magic => &[14, 38, 53, 60],
            Reward::Hitpoints => &[15, 39, 54, 61],
            Reward::Prayer => &[16, 40, 55, 62],
            Reward::HerbPack => &[32, 45],
            Reward::MineralPack => &[47, 46],
            Reward::SeedPack => &[33, 48],
            Reward::VoidMace => &[28, 41],
            Reward::VoidTop => &[29, 42],
            Reward::VoidRobes => &[30, 43],
            Reward::VoidGloves => &[31, 44],
            Reward::VoidMageHelm => &[63, 67],
            Reward::VoidRangerHelm => &[64, 68],
            Reward::VoidMeleeHelm => &[65, 69],
            Reward::VoidKnightSeal => &[66, 70],
            Reward::SpinnerCharm => &[71, 75, 76, 77],
            Reward::RavagerCharm => &[72, 81, 82, 83],
            Reward::TorcherCharm => &[74, 78, 79, 80],
            Reward::ShifterChar => &[73, 84, 85, 86],
        }
    }

    /// `skill` (0 for the item rewards, the field's default).
    pub fn skill(self) -> i32 {
        match self {
            Reward::Attack => 0,
            Reward::Strength => 2,
            Reward::Defence => 1,
            Reward::Range => 4,
            Reward::Magic => 6,
            Reward::Hitpoints => 3,
            Reward::Prayer => 5,
            _ => 0,
        }
    }

    /// `name` (null for the skill rewards).
    pub fn field_name(self) -> Option<&'static str> {
        Some(match self {
            Reward::HerbPack => "Herb Pack",
            Reward::MineralPack => "Mineral Pack",
            Reward::SeedPack => "Seed Pack",
            Reward::VoidMace => "Void Knight Mace",
            Reward::VoidTop => "Void Knight Top",
            Reward::VoidRobes => "Void Knight Robes",
            Reward::VoidGloves => "Void Knight Gloves",
            Reward::VoidMageHelm => "Void Knight Mage Helm",
            Reward::VoidRangerHelm => "Void Knight Ranger Helm",
            Reward::VoidMeleeHelm => "Void Knight Melee Helm",
            Reward::VoidKnightSeal => "Void Knight Seal",
            Reward::SpinnerCharm => "Spinner Charm",
            Reward::RavagerCharm => "Ravager Charm",
            Reward::TorcherCharm => "Torcher Charm",
            Reward::ShifterChar => "Shifter Charm",
            _ => return None,
        })
    }

    /// `getPoints()` (the field: 0 for skills and charms).
    pub fn points_field(self) -> i32 {
        match self {
            Reward::HerbPack => 30,
            Reward::MineralPack | Reward::SeedPack => 15,
            Reward::VoidMace | Reward::VoidTop | Reward::VoidRobes => 250,
            Reward::VoidGloves => 150,
            Reward::VoidMageHelm | Reward::VoidRangerHelm | Reward::VoidMeleeHelm => 200,
            Reward::VoidKnightSeal => 10,
            _ => 0,
        }
    }

    /// `reward`'s item ids (empty for the skill rewards).
    pub fn items(self) -> &'static [i32] {
        match self {
            // Herbs.X.getHerb(): the grimy herbs.
            Reward::HerbPack => &[205, 207, 3049, 209, 211, 213, 199, 201],
            Reward::MineralPack => &[453, 440],
            Reward::SeedPack => &[5320, 5322, 5100],
            Reward::VoidMace => &[8841],
            Reward::VoidTop => &[8839],
            Reward::VoidRobes => &[8840],
            Reward::VoidGloves => &[8842],
            Reward::VoidMageHelm => &[11663],
            Reward::VoidRangerHelm => &[11664],
            Reward::VoidMeleeHelm => &[11665],
            Reward::VoidKnightSeal => &[11666],
            Reward::SpinnerCharm => &[12166],
            Reward::RavagerCharm => &[12164],
            Reward::TorcherCharm => &[12167],
            Reward::ShifterChar => &[12165],
            _ => &[],
        }
    }

    pub fn charm(self) -> bool {
        matches!(
            self,
            Reward::SpinnerCharm
                | Reward::RavagerCharm
                | Reward::TorcherCharm
                | Reward::ShifterChar
        )
    }

    /// `isSkillReward()`.
    pub fn is_skill_reward(self) -> bool {
        self.childs().len() > 2 && !self.charm()
    }

    /// `getHeader()`.
    pub fn header(self) -> i32 {
        self.childs()[0]
    }

    /// `getName()`.
    pub fn name(self) -> Result<String> {
        if self.is_skill_reward() {
            return Ok(format!("{} xp", SKILL_NAME[self.skill() as usize]));
        }
        Ok(self.field_name().ok_or(Error::Null)?.to_string())
    }

    /// `getOptionString(option)`.
    pub fn option_string(self, option: i32) -> &'static str {
        if self.charm() {
            return match option {
                1 => "(2 Pts)",
                2 => "(28 Pts)",
                _ => "(56 Pts)",
            };
        }
        match option {
            1 => "(1 Pt)",
            2 => "(10 Pts)",
            _ => "(100 Pts)",
        }
    }

    /// `getOption(button)`.
    pub fn option(self, button: i32) -> i32 {
        self.childs()
            .iter()
            .position(|c| *c == button)
            .map_or(-1, |i| i as i32)
    }

    /// `getPoints(option)`.
    pub fn points(self, option: i32) -> Result<i32> {
        let index = || usize::try_from(option.wrapping_sub(1)).map_err(|_| Error::Index);
        if self.charm() {
            return CHARM_POINTS.get(index()?).copied().ok_or(Error::Index);
        }
        if self.is_skill_reward() {
            return SKILL_POINTS.get(index()?).copied().ok_or(Error::Index);
        }
        Ok(self.points_field())
    }

    /// `getChilds()[option]`.
    fn child(self, option: i32) -> Result<i32> {
        usize::try_from(option)
            .ok()
            .and_then(|i| self.childs().get(i).copied())
            .ok_or(Error::Index)
    }

    /// `forButton(button)`.
    pub fn for_button(button: i32) -> Option<Reward> {
        Self::VALUES
            .into_iter()
            .find(|r| r.childs().contains(&button))
    }
}

fn send_string<H: Host>(h: &mut H, p: &H::P, text: &str, child: i32) -> Result<()> {
    h.string(p, text, INTERFACE, child)
}

/// `handle(player, component, opcode, button, slot, itemId)`.
pub fn handle<H: Host>(h: &mut H, p: &H::P, button: i32) -> Result<bool> {
    if button == 96 {
        confirm(h, p)?;
        return Ok(true);
    }
    if (34..=86).contains(&button) {
        if h.pest_points(p)? == 0 {
            h.message(p, "You don't have enough points.")?;
            return Ok(true);
        }
        select(h, p, button)?;
    }
    Ok(true)
}

/// `open(player)`.
pub fn open<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    h.remove_attribute(p, "pc-reward")?;
    let points = h.pest_points(p)?;
    send_string(h, p, &format!("Points: {points}"), 105)?;
    clear(h, p)?;
    h.open_interface(p, INTERFACE)
}

fn send_skills<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    for skill in SKILL_ARRAY {
        let text = skill_condition(h, p, skill)?;
        send_string(h, p, &text, SKILL_HEADER[skill as usize])?;
    }
    Ok(())
}

/// `select(player, button)`.
pub fn select<H: Host>(h: &mut H, p: &H::P, button: i32) -> Result<()> {
    let reward = Reward::for_button(button).ok_or(Error::Null)?;
    let option = reward.option(button);
    if !check_requirements(h, p, reward, option)? {
        return Ok(());
    }
    cache_reward(h, p, reward, option)
}

/// `deselect(player, reward)`.
pub fn deselect<H: Host>(h: &mut H, p: &H::P, reward: Option<Reward>) -> Result<bool> {
    let Some(reward) = reward else {
        return Ok(false);
    };
    clear(h, p)?;
    let option = cached_option(h, p)?;
    reward_deselect(h, p, reward, option)?;
    Ok(true)
}

/// `cacheReward(player, reward, option)`.
pub fn cache_reward<H: Host>(h: &mut H, p: &H::P, reward: Reward, option: i32) -> Result<()> {
    let previous = h.reward_attribute(p)?;
    deselect(h, p, previous)?;
    reward_select(h, p, reward, option)?;
    send_string(h, p, "<col=F7DF22>Confirm:", 106)?;
    send_string(h, p, &reward.name()?, 104)?;
    h.set_reward_attribute(p, reward)?;
    h.set_int_attribute(p, "pc-reward:option", option)
}

/// `clear(player)`.
pub fn clear<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    send_skills(h, p)?;
    for reward in Reward::VALUES {
        if reward.is_skill_reward() {
            continue;
        }
        if reward.charm() {
            let text = if h.pest_points(p)? < 2 {
                format!("{RED}You need 2 points.")
            } else {
                format!("{GREEN}{}", reward.name()?)
            };
            send_string(h, p, &text, reward.header())?;
            continue;
        }
        let text = if h.pest_points(p)? < reward.points_field() {
            if h.pest_points(p)? < 1 {
                format!("{RED}You need at least 1 point.")
            } else {
                format!("{RED}You need {} points.", reward.points_field())
            }
        } else {
            format!("{GREEN}{}", reward.name()?)
        };
        send_string(h, p, &text, reward.header())?;
    }
    Ok(())
}

/// `calculateExperience(player, skillId, points)`.
pub fn calculate_experience<H: Host>(h: &mut H, p: &H::P, skill: i32, points: i32) -> Result<i32> {
    let level = h.stat_level(p, skill)?;
    let n = match skill {
        5 => 18,
        6 | 4 => 32,
        0..=3 => 35,
        _ => 0,
    };
    let xp_per_point = ((f64::from(level.wrapping_mul(level)) / 600.0) as i32).wrapping_mul(n);
    let bonus = if points >= 100 {
        1.1
    } else if points >= 10 {
        1.01
    } else {
        1.0
    };
    // points * xpPerPoint (int, wrapping) * bonus (double), cast back.
    Ok((f64::from(points.wrapping_mul(xp_per_point)) * bonus) as i32)
}

/// `getSkillCondition(player, skillId)`.
pub fn skill_condition<H: Host>(h: &mut H, p: &H::P, skill: i32) -> Result<String> {
    if h.static_level(p, skill)? < 25 {
        return Ok(format!("{RED}Must reach level 25 first."));
    }
    Ok(format!("{GREEN}{}", skill_xp(h, p, skill)?))
}

/// `getSkillXp(player, skillId)`.
pub fn skill_xp<H: Host>(h: &mut H, p: &H::P, skill: i32) -> Result<String> {
    let xp = calculate_experience(h, p, skill, 1)?;
    Ok(format!("{} - {xp} xp", SKILL_NAME[skill as usize]))
}

/// `getCachedOption(player)`.
pub fn cached_option<H: Host>(h: &mut H, p: &H::P) -> Result<i32> {
    h.int_attribute(p, "pc-reward:option", 0)
}

/// `confirm(player)`.
pub fn confirm<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    // hasReward(player), then getReward(player): two reads.
    if h.reward_attribute(p)?.is_none() {
        h.message(p, "Please choose a reward.")?;
        return Ok(());
    }
    let reward = h.reward_attribute(p)?.ok_or(Error::Null)?;
    if (reward.charm() || !reward.is_skill_reward()) && h.free_slots(p)? == 0 {
        h.message(p, "You don't have enough inventory space.")?;
        return Ok(());
    }
    let option = cached_option(h, p)?;
    let points = reward.points(option)?;
    h.close_interface(p)?;
    if h.pest_points(p)? >= points {
        h.decrease_pest_points(p, points)?;
        let message = if reward.is_skill_reward() {
            let experience = calculate_experience(h, p, reward.skill(), points)?;
            h.add_experience(p, reward.skill(), f64::from(experience))?;
            format!(
                "The Void Knight has granted you {experience} {}.",
                reward.name()?
            )
        } else {
            if !check_item_requirement(h, p, reward)? {
                return Ok(());
            }
            if !reward.charm() {
                if reward.items().len() > 1 {
                    for (id, amount) in construct_pack(h, reward)? {
                        if !h.inventory_add(p, id, amount)? {
                            h.drop_item(p, id, amount)?;
                        }
                    }
                } else {
                    let id = reward.items()[0];
                    if !h.inventory_add(p, id, 1)? {
                        h.drop_item(p, id, 1)?;
                    }
                }
            } else {
                let id = reward.items()[0];
                let index = usize::try_from(option.wrapping_sub(1)).map_err(|_| Error::Index)?;
                let amount = *CHARM_AMOUNTS.get(index).ok_or(Error::Index)?;
                for _ in 0..amount {
                    if !h.inventory_add(p, id, 1)? {
                        h.drop_item(p, id, 1)?;
                    }
                }
            }
            format!("The Void Knight has given you a {}.", reward.name()?)
        };
        let remaining = h.pest_points(p)?;
        h.plain_dialogue(
            p,
            &[
                &message,
                &format!("<col=571D07>Remaining Void Knight Commendation Points: {remaining}"),
            ],
        )?;
    }
    Ok(())
}

/// `checkRequirements(player, option)`.
pub fn check_requirements<H: Host>(
    h: &mut H,
    p: &H::P,
    reward: Reward,
    option: i32,
) -> Result<bool> {
    if h.pest_points(p)? < reward.points(option)? {
        h.message(p, "You don't have enough points.")?;
        return Ok(false);
    }
    if reward.is_skill_reward() {
        check_skill_requirement(h, p, reward)
    } else {
        check_item_requirement(h, p, reward)
    }
}

fn reward_select<H: Host>(h: &mut H, p: &H::P, reward: Reward, option: i32) -> Result<()> {
    if reward.is_skill_reward() {
        let xp = skill_xp(h, p, reward.skill())?;
        send_string(h, p, &format!("{WHITE}{xp}"), reward.header())?;
        let child = reward.child(option)?;
        send_string(
            h,
            p,
            &format!("{WHITE}{}", reward.option_string(option)),
            child,
        )
    } else {
        send_string(h, p, &format!("{WHITE}{}", reward.name()?), reward.header())?;
        if reward.charm() {
            let child = reward.child(option)?;
            send_string(
                h,
                p,
                &format!("{WHITE}{}", reward.option_string(option)),
                child,
            )?;
        }
        Ok(())
    }
}

fn reward_deselect<H: Host>(h: &mut H, p: &H::P, reward: Reward, option: i32) -> Result<()> {
    if reward.is_skill_reward() || reward.charm() {
        let child = reward.child(option)?;
        send_string(
            h,
            p,
            &format!("<col=784F1C>{}", reward.option_string(option)),
            child,
        )?;
    }
    Ok(())
}

/// `hasVoidSkills(player)`.
pub fn has_void_skills<H: Host>(h: &mut H, p: &H::P, reward: Reward) -> Result<bool> {
    for skill in VOID_SKILLS {
        if h.level(p, skill)? < if skill != 5 { 42 } else { 22 } {
            h.message(
                p,
                "You need level 42 in hitpoints, attack, defence, strength, ranged, magic, and",
            )?;
            let name = reward
                .field_name()
                .ok_or(Error::Null)?
                .to_lowercase()
                .replace('_', " ")
                .replace("void knight", "");
            h.message(
                p,
                &format!("22 prayer to purchase the {}.", java_trim(&name)),
            )?;
            return Ok(false);
        }
    }
    Ok(true)
}

/// `String.trim()`: strips code points up to U+0020.
fn java_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}

/// `checkSkillRequirement(player, option)`.
pub fn check_skill_requirement<H: Host>(h: &mut H, p: &H::P, reward: Reward) -> Result<bool> {
    if h.level(p, reward.skill())? < 25 {
        h.message(
            p,
            "The Void Knights will not offer training in skills which you have a level of",
        )?;
        h.message(p, "less than 25.")?;
        return Ok(false);
    }
    Ok(true)
}

/// `checkItemRequirement(player, option)` with the constants' overrides.
pub fn check_item_requirement<H: Host>(h: &mut H, p: &H::P, reward: Reward) -> Result<bool> {
    let (skill, text) = match reward {
        Reward::HerbPack => (
            HERBLORE,
            "You need level 25 herblore to purchase this pack.",
        ),
        Reward::MineralPack => (MINING, "You need level 25 mining to purchase this pack."),
        Reward::SeedPack => (FARMING, "You need level 25 farming to purchase this pack."),
        Reward::VoidMace
        | Reward::VoidTop
        | Reward::VoidRobes
        | Reward::VoidGloves
        | Reward::VoidMageHelm
        | Reward::VoidRangerHelm
        | Reward::VoidMeleeHelm => return has_void_skills(h, p, reward),
        _ => return Ok(true),
    };
    if h.level(p, skill)? < 25 {
        h.message(p, text)?;
        return Ok(false);
    }
    Ok(true)
}

/// `constructPack()`: (id, amount) pairs.
pub fn construct_pack<H: Host>(h: &mut H, reward: Reward) -> Result<Vec<(i32, i32)>> {
    let small = matches!(reward, Reward::SeedPack | Reward::HerbPack);
    let build = if small {
        h.random_between(13, 18)?
    } else {
        h.random_between(38, 43)?
    };
    let mut left = build;
    let mut pack = Vec::new();
    for &id in reward.items() {
        let mut amount = if small {
            h.random_between(1, 5)?
        } else {
            h.random_between(16, 25)?
        };
        if amount > left {
            amount = left;
        }
        if amount < 1 {
            continue;
        }
        let id = if reward != Reward::SeedPack {
            h.note_id(id)?
        } else {
            id
        };
        pack.push((id, amount));
        left = left.wrapping_sub(amount);
    }
    Ok(pack)
}

/// `PCIslandOptionPlugin.handle(player, node, option)`: "exchange" opens
/// the interface; every option answers true.
pub fn island_option<H: Host>(h: &mut H, p: &H::P, option: &str) -> Result<bool> {
    if option == "exchange" {
        open(h, p)?;
    }
    Ok(true)
}
