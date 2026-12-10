//! Skillcapes: `core.game.global.Skillcape` (purchase from the skill
//! masters, trimming) and `content.global.skill.skillcapeperks`
//! (`Skillcape.forId`, `SkillcapePerks` with `isActive`, `forSkillcape`,
//! `activate`, `deactivate`, `operate` and the effects of the operate
//! option, `SkillcapeEquipmentPlugin`'s unequip listener and
//! `updateCapePerks`, `SkillcapeOperatePlugin`).
//!
//! Every outside call is one method of [`Host`], made in the original's
//! order, over one player; the replay of `fixtures/skillcapes` records them
//! as the original's recording world does. Not here: the two dialogue
//! plugins the operate effects open by id (`MagicCapeDialogue` 509871234,
//! `RCCapeDialogue` 509871233) and `SEED_ATTRACTION`'s seeds (a Kotlin
//! `Array.random()` draw), which [`operate`] refuses by name.

/// `Skillcape.COINS`: 99,000 coins.
pub const COINS: (i32, i32) = (995, 99000);

/// `Skillcape.SKILLCAPES`, by skill id.
pub const SKILLCAPES: [i32; 24] = [
    9747, 9753, 9750, 9768, 9756, 9759, 9762, 9801, 9807, 9783, 9798, 9804, 9780, 9795, 9792, 9774,
    9771, 9777, 9786, 9810, 9765, 9948, 9789, 12169,
];

/// `EquipmentContainer.SLOT_CAPE`.
pub const SLOT_CAPE: i32 = 1;

/// The Temple of Ikov's region and its dark basement's centre (the
/// firemaking cape's light).
const IKOV_REGION: i32 = 10648;
const IKOV_BASEMENT: [i32; 3] = [2639, 9738, 0];
const FIREMAKING_CAPES: [i32; 2] = [9804, 9805];

/// `content.data.skill.SkillcapePerks`' ids, in declaration order (the
/// equipment plugin's registration).
pub const DATA_CAPE_IDS: [&[i32]; 25] = [
    &[9747, 9748],
    &[9750, 9751],
    &[9753, 9754],
    &[9756, 9757],
    &[9759, 9760],
    &[9762, 9763],
    &[9765, 9766],
    &[9768, 9769],
    &[9771, 9772],
    &[9774, 9775],
    &[9777, 9778],
    &[9780, 9781],
    &[9783, 9784],
    &[9786, 9787],
    &[9789, 9790],
    &[9792, 9793],
    &[9795, 9796],
    &[9798, 9799],
    &[9801, 9802],
    &[9804, 9805],
    &[9807, 9808],
    &[9810, 9811],
    &[9948, 9949],
    &[12169, 12170],
    &[14831, 14833, 14835, 14839, 14840],
];

/// Every id the equipment and operate plugins register, in order.
pub fn cape_ids() -> Vec<i32> {
    DATA_CAPE_IDS
        .iter()
        .flat_map(|ids| ids.iter().copied())
        .collect()
}

/// A failure the original would throw, or a service the binding refuses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// `NullPointerException`.
    Null,
    /// `ArrayIndexOutOfBoundsException`.
    Index,
    /// A world service failed or is refused by name.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The containers `Skillcape.trim` walks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    Inventory,
    Equipment,
    Bank,
}
impl Holder {
    pub fn name(self) -> &'static str {
        match self {
            Self::Inventory => "inventory",
            Self::Equipment => "equipment",
            Self::Bank => "bank",
        }
    }
}

/// `content.global.skill.skillcapeperks.Skillcape`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cape {
    Attack,
    Strength,
    Defence,
    Ranging,
    Prayer,
    Magic,
    Runecrafting,
    Hitpoints,
    Agility,
    Herblore,
    Thieving,
    Crafting,
    Fletching,
    Slayer,
    Construction,
    Mining,
    Smithing,
    Fishing,
    Cooking,
    Firemaking,
    Woodcutting,
    Farming,
    Hunting,
    Summoning,
    None,
}
impl Cape {
    pub const ALL: [Self; 25] = [
        Self::Attack,
        Self::Strength,
        Self::Defence,
        Self::Ranging,
        Self::Prayer,
        Self::Magic,
        Self::Runecrafting,
        Self::Hitpoints,
        Self::Agility,
        Self::Herblore,
        Self::Thieving,
        Self::Crafting,
        Self::Fletching,
        Self::Slayer,
        Self::Construction,
        Self::Mining,
        Self::Smithing,
        Self::Fishing,
        Self::Cooking,
        Self::Firemaking,
        Self::Woodcutting,
        Self::Farming,
        Self::Hunting,
        Self::Summoning,
        Self::None,
    ];
    /// The constant's name.
    pub fn name(self) -> String {
        format!("{self:?}").to_uppercase()
    }
    /// `Skillcape.forId(id)`.
    pub fn for_id(id: i32) -> Self {
        match id {
            9747 | 9748 => Self::Attack,
            9750 | 9751 => Self::Strength,
            9753 | 9754 => Self::Defence,
            9756 | 9757 => Self::Ranging,
            9759 | 9760 => Self::Prayer,
            9762 | 9763 => Self::Magic,
            9765 | 9766 => Self::Runecrafting,
            9768 | 9769 => Self::Hitpoints,
            9771 | 9772 => Self::Agility,
            9774 | 9775 => Self::Herblore,
            9777 | 9778 => Self::Thieving,
            9780 | 9781 => Self::Crafting,
            9783 | 9784 => Self::Fletching,
            9786 | 9787 => Self::Slayer,
            9789 | 9790 => Self::Construction,
            9792 | 9793 => Self::Mining,
            9795 | 9796 => Self::Smithing,
            9798 | 9799 => Self::Fishing,
            9801 | 9802 => Self::Cooking,
            9804 | 9805 => Self::Firemaking,
            9807 | 9808 => Self::Woodcutting,
            9810 | 9811 => Self::Farming,
            9948 | 9949 => Self::Hunting,
            12169 | 12170 => Self::Summoning,
            _ => Self::None,
        }
    }
}

/// `SkillcapePerks`, in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perk {
    BarefistedSmithing,
    DivineFavor,
    ConstantGlow,
    PrecisionMiner,
    GreatAim,
    NestHunter,
    PrecisionStrikes,
    FineAttunement,
    GrandBullwark,
    AccurateMarksman,
    DamageSpong,
    MarathonRunner,
    LibrarianMagus,
    AbyssWarping,
    SeedAttraction,
    TricksOfTheTrade,
    HastyCooking,
    SmoothHands,
    PetMastery,
    Brewmaster,
    None,
}
impl Perk {
    pub const ALL: [Self; 21] = [
        Self::BarefistedSmithing,
        Self::DivineFavor,
        Self::ConstantGlow,
        Self::PrecisionMiner,
        Self::GreatAim,
        Self::NestHunter,
        Self::PrecisionStrikes,
        Self::FineAttunement,
        Self::GrandBullwark,
        Self::AccurateMarksman,
        Self::DamageSpong,
        Self::MarathonRunner,
        Self::LibrarianMagus,
        Self::AbyssWarping,
        Self::SeedAttraction,
        Self::TricksOfTheTrade,
        Self::HastyCooking,
        Self::SmoothHands,
        Self::PetMastery,
        Self::Brewmaster,
        Self::None,
    ];
    /// The constant's name.
    pub fn name(self) -> &'static str {
        match self {
            Self::BarefistedSmithing => "BAREFISTED_SMITHING",
            Self::DivineFavor => "DIVINE_FAVOR",
            Self::ConstantGlow => "CONSTANT_GLOW",
            Self::PrecisionMiner => "PRECISION_MINER",
            Self::GreatAim => "GREAT_AIM",
            Self::NestHunter => "NEST_HUNTER",
            Self::PrecisionStrikes => "PRECISION_STRIKES",
            Self::FineAttunement => "FINE_ATTUNEMENT",
            Self::GrandBullwark => "GRAND_BULLWARK",
            Self::AccurateMarksman => "ACCURATE_MARKSMAN",
            Self::DamageSpong => "DAMAGE_SPONG",
            Self::MarathonRunner => "MARATHON_RUNNER",
            Self::LibrarianMagus => "LIBRARIAN_MAGUS",
            Self::AbyssWarping => "ABYSS_WARPING",
            Self::SeedAttraction => "SEED_ATTRACTION",
            Self::TricksOfTheTrade => "TRICKS_OF_THE_TRADE",
            Self::HastyCooking => "HASTY_COOKING",
            Self::SmoothHands => "SMOOTH_HANDS",
            Self::PetMastery => "PET_MASTERY",
            Self::Brewmaster => "BREWMASTER",
            Self::None => "NONE",
        }
    }
    /// The perk's attribute (`attribute`).
    pub fn attribute(self) -> &'static str {
        match self {
            Self::BarefistedSmithing => "cape_perks:barefisted-smithing",
            Self::DivineFavor => "cape_perks:divine-favor",
            Self::ConstantGlow => "cape_perks:eternal-glow",
            Self::PrecisionMiner => "cape_perks:precision-miner",
            Self::GreatAim => "cape_perks:great-aim",
            Self::NestHunter => "cape_perks:nest-hunter",
            Self::PrecisionStrikes => "cape_perks:precision-strikes",
            Self::FineAttunement => "cape_perks:fine-attunement",
            Self::GrandBullwark => "cape_perks:grand-bullwark",
            Self::AccurateMarksman => "cape_perks:accurate-marksman",
            Self::DamageSpong => "cape_perks:damage-sponge",
            Self::MarathonRunner => "cape_perks:marathon-runner",
            Self::LibrarianMagus => "cape_perks:librarian-magus",
            Self::AbyssWarping => "cape_perks:abyss_warp",
            Self::SeedAttraction => "cape_perks:seed_attract",
            Self::TricksOfTheTrade => "cape_perks:tott",
            Self::HastyCooking => "cape_perks:hasty-cooking",
            Self::SmoothHands => "cape_perks:smooth-hands",
            Self::PetMastery => "cape_perks:pet-mastery",
            Self::Brewmaster => "cape_perks:brewmaster",
            Self::None => "cape_perks:none",
        }
    }
    /// `SkillcapePerks.forSkillcape(skillcape)`.
    pub fn for_skillcape(cape: Cape) -> Self {
        match cape {
            Cape::Attack => Self::PrecisionStrikes,
            Cape::Strength => Self::FineAttunement,
            Cape::Defence => Self::GrandBullwark,
            Cape::Ranging => Self::AccurateMarksman,
            Cape::Prayer => Self::DivineFavor,
            Cape::Magic => Self::LibrarianMagus,
            Cape::Runecrafting => Self::AbyssWarping,
            Cape::Hitpoints => Self::DamageSpong,
            Cape::Agility => Self::MarathonRunner,
            Cape::Herblore => Self::Brewmaster,
            Cape::Thieving => Self::SmoothHands,
            Cape::Slayer => Self::TricksOfTheTrade,
            Cape::Mining => Self::PrecisionMiner,
            Cape::Smithing => Self::BarefistedSmithing,
            Cape::Fishing => Self::GreatAim,
            Cape::Cooking => Self::HastyCooking,
            Cape::Firemaking => Self::ConstantGlow,
            Cape::Woodcutting => Self::NestHunter,
            Cape::Farming => Self::SeedAttraction,
            Cape::Summoning => Self::PetMastery,
            Cape::Crafting | Cape::Fletching | Cape::Construction | Cape::Hunting | Cape::None => {
                Self::None
            }
        }
    }
}

/// Everything the skillcape classes reach outside themselves, for one
/// player.
pub trait Host {
    // ---------------------------------------------------------- Skillcape
    /// `skills.getStaticLevel(skill)`.
    fn static_level(&mut self, skill: i32) -> Result<i32>;
    /// `skills.getMasteredSkills()`.
    fn mastered_skills(&mut self) -> Result<i32>;
    /// `inventory.freeSlots()`.
    fn free_slots(&mut self) -> Result<i32>;
    /// `dialogueInterpreter.sendDialogues(player, HALF_GUILTY, lines...)`.
    fn player_dialogue(&mut self, lines: &[&str]) -> Result<()>;
    /// `inventory.containsItem(Item(id, amount))`.
    fn contains_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.remove(Item(id, amount))`.
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.add(items...)`.
    fn inventory_add(&mut self, items: &[(i32, i32)]) -> Result<bool>;
    /// `container.toArray()`: each slot's id and amount.
    fn container_items(&mut self, holder: Holder) -> Result<Vec<Option<(i32, i32)>>>;
    /// `container.replace(Item(id, amount), slot)`.
    fn container_replace(&mut self, holder: Holder, id: i32, amount: i32, slot: i32) -> Result<()>;
    /// The POH storage's skillcape rack: `getItems()`.
    fn rack_items(&mut self) -> Result<Vec<i32>>;
    /// The rack's `withdraw(id)`.
    fn rack_withdraw(&mut self, id: i32) -> Result<()>;
    /// The rack's `addItem(id)`.
    fn rack_add(&mut self, id: i32) -> Result<()>;

    // ---------------------------------------------------------- perks
    /// `GameWorld.settings?.skillcape_perks` (None: no settings).
    fn perks_setting(&mut self) -> Result<Option<bool>>;
    /// `player.getAttribute(key, false)` (a Boolean attribute).
    fn attribute(&mut self, key: &str) -> Result<bool>;
    /// `player.setAttribute(key, true)` (the key carries `/save:`).
    fn set_attribute(&mut self, key: &str) -> Result<()>;
    /// `player.removeAttribute(key)`.
    fn remove_attribute(&mut self, key: &str) -> Result<()>;
    /// `player.debug(text)`.
    fn debug(&mut self, text: &str) -> Result<()>;
    /// `DarkZone.checkDarkArea(player)`.
    fn check_dark_area(&mut self) -> Result<()>;
    /// `player.location`.
    fn location(&mut self) -> Result<[i32; 3]>;
    /// ContentAPI `teleport(player, location)` (INSTANT: the teleport
    /// location).
    fn teleport(&mut self, location: [i32; 3]) -> Result<()>;
    /// ContentAPI `closeDialogue(player)`.
    fn close_dialogue(&mut self) -> Result<()>;
    /// `player.sendMessage(text)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, text)`.
    fn api_message(&mut self, text: &str) -> Result<()>;
    /// `player.name`.
    fn name(&mut self) -> Result<String>;
    /// `ServerStore.getArchive(archive).getInt(key, 0)`.
    fn store_int(&mut self, archive: &str, key: &str) -> Result<i32>;
    /// `ServerStore.getArchive(archive)[key] = value`.
    fn store_put_int(&mut self, archive: &str, key: &str, value: i32) -> Result<()>;
    /// `ServerStore.getArchive(archive).getBoolean(key)`.
    fn store_bool(&mut self, archive: &str, key: &str) -> Result<bool>;
    /// `dialogueInterpreter.sendDialogue(text)`.
    fn interpreter_dialogue(&mut self, text: &str) -> Result<()>;
    /// `dialogueInterpreter.open(id)`.
    fn open_dialogue(&mut self, id: i32) -> Result<bool>;
    /// ContentAPI `sendDialogue(player, text)`.
    fn api_dialogue(&mut self, text: &str) -> Result<()>;
    /// `EquipmentContainer.updateBonuses(player)`.
    fn update_bonuses(&mut self) -> Result<()>;
    /// `SlayerEquipmentFlags.updateFlags(player)`.
    fn update_slayer_flags(&mut self) -> Result<()>;
}

// ------------------------------------------------------------------ Skillcape

/// `Skillcape.isMaster(player, skill)`.
pub fn is_master<H: Host + ?Sized>(h: &mut H, skill: i32) -> Result<bool> {
    Ok(h.static_level(skill)? == 99)
}

/// `Skillcape.purchase(player, skill)`.
pub fn purchase<H: Host + ?Sized>(h: &mut H, skill: i32) -> Result<bool> {
    if !is_master(h, skill)? {
        return Ok(false);
    }
    if h.free_slots()? < 2 {
        h.player_dialogue(&["Sorry, I don't seem to have inventory space."])?;
        return Ok(false);
    }
    if !h.contains_item(COINS.0, COINS.1)? {
        h.player_dialogue(&[
            "Sorry, I don't seem to have enough coins with",
            "me at this time.",
        ])?;
        return Ok(false);
    }
    if h.inventory_remove(COINS.0, COINS.1)? {
        let items = items(h, skill)?;
        h.inventory_add(&items)
    } else {
        Ok(false)
    }
}

/// `Skillcape.getItems(player, skill)`: the cape (trimmed past one
/// mastered skill) and the hood.
pub fn items<H: Host + ?Sized>(h: &mut H, skill: i32) -> Result<[(i32, i32); 2]> {
    let base = cape_at(skill)?;
    let trimmed = if h.mastered_skills()? > 1 { 1 } else { 0 };
    Ok([(base + trimmed, 1), (base + 2, 1)])
}

fn cape_at(skill: i32) -> Result<i32> {
    usize::try_from(skill)
        .ok()
        .and_then(|i| SKILLCAPES.get(i).copied())
        .ok_or(Error::Index)
}

/// `Skillcape.getCapeIndex(item)`.
pub fn cape_index(id: i32) -> i32 {
    SKILLCAPES
        .iter()
        .position(|&c| c == id)
        .map_or(-1, |i| i as i32)
}

/// `Skillcape.trim(player)`: the inventory, equipment and bank's untrimmed
/// capes, then the POH cape rack's.
pub fn trim<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    for holder in [Holder::Inventory, Holder::Equipment, Holder::Bank] {
        let items = h.container_items(holder)?;
        for (slot, item) in items.into_iter().enumerate() {
            let Some((id, amount)) = item else {
                continue;
            };
            if id < 9700 {
                continue;
            }
            let skill = cape_index(id);
            if skill != -1 {
                h.container_replace(holder, cape_at(skill)? + 1, amount, slot as i32)?;
            }
        }
    }
    let rack = h.rack_items()?;
    let replace: Vec<i32> = rack
        .into_iter()
        .filter(|&id| cape_index(id) != -1)
        .collect();
    for old in replace {
        let skill = cape_index(old);
        h.rack_withdraw(old)?;
        h.rack_add(cape_at(skill)? + 1)?;
    }
    Ok(())
}

// ------------------------------------------------------------------ SkillcapePerks

/// `SkillcapePerks.isActive(perk, player)`.
pub fn is_active<H: Host + ?Sized>(h: &mut H, perk: Perk) -> Result<bool> {
    h.attribute(perk.attribute())
}

/// `perk.activate(player)`.
pub fn activate<H: Host + ?Sized>(h: &mut H, perk: Perk) -> Result<()> {
    if h.perks_setting()? != Some(true) {
        return Ok(());
    }
    if !is_active(h, perk)? {
        h.set_attribute(&format!("/save:{}", perk.attribute()))?;
    }
    h.debug(&format!("Activated {}", perk.name()))?;
    if perk == Perk::ConstantGlow {
        h.check_dark_area()?;
        // `player.location` is read once per use.
        let at = h.location()?;
        if region_id(at) == IKOV_REGION && within_distance(h.location()?, IKOV_BASEMENT, 8) {
            let at = h.location()?;
            let x = at[0];
            let at = h.location()?;
            let y = at[1].wrapping_add(23);
            let at = h.location()?;
            h.teleport([x, y, at[2]])?;
            h.close_dialogue()?;
        }
    }
    Ok(())
}

/// `perk.deactivate(player)`.
pub fn deactivate<H: Host + ?Sized>(h: &mut H, perk: Perk) -> Result<()> {
    h.remove_attribute(perk.attribute())?;
    if perk == Perk::ConstantGlow {
        h.check_dark_area()?;
    }
    Ok(())
}

/// `perk.operate(player)`: the message with perks off, otherwise the
/// perk's effect (if it has one).
pub fn operate<H: Host + ?Sized>(h: &mut H, perk: Perk) -> Result<()> {
    if h.perks_setting()? != Some(true) {
        return h.message("This item can not be operated.");
    }
    match perk {
        Perk::LibrarianMagus => {
            let archive = "daily-librarian-magus";
            let name = h.name()?;
            let used = h.store_int(archive, &name)?;
            if used >= 3 {
                h.interpreter_dialogue("Your cape is still on cooldown.")?;
            } else {
                h.open_dialogue(509871234)?;
                let name = h.name()?;
                h.store_put_int(archive, &name, used.wrapping_add(1))?;
            }
        }
        Perk::AbyssWarping => {
            let name = h.name()?;
            let used = h.store_int("daily-abyss-warp", &name)?;
            if used >= 3 {
                h.interpreter_dialogue("Your cape is still on cooldown.")?;
            } else {
                h.open_dialogue(509871233)?;
            }
        }
        Perk::SeedAttraction => {
            let name = h.name()?;
            if h.store_bool("daily-seed-attract", &name)? {
                h.interpreter_dialogue("Your cape is still on cooldown.")?;
            } else {
                return Err(Error::Binding(
                    "not ported: SEED_ATTRACTION's seeds (Plantable.values().random())".into(),
                ));
            }
        }
        Perk::TricksOfTheTrade => {
            if h.attribute("cape_perks:tott:helmet-stored")? {
                h.api_dialogue(
                    "Your cape's pockets are lined with all the utilities you need for slayer.",
                )?;
            } else {
                h.api_dialogue(
                    "Your cape is lined with empty pockets shaped like various utilities needed for slayer.",
                )?;
            }
        }
        _ => {}
    }
    Ok(())
}

// ------------------------------------------------------------------ the plugins

/// `SkillcapeOperatePlugin.handle(player, node, option)`.
pub fn operate_option<H: Host + ?Sized>(h: &mut H, id: i32) -> Result<bool> {
    let perk = Perk::for_skillcape(Cape::for_id(id));
    operate(h, perk)?;
    Ok(true)
}

/// `SkillcapeEquipmentPlugin`'s `onUnequip(capes)`: the Temple of Ikov's
/// firemaking cape refusal, otherwise the perk's deactivation.
pub fn unequip<H: Host + ?Sized>(h: &mut H, id: i32) -> Result<bool> {
    let cape = Cape::for_id(id);
    let at = h.location()?;
    if region_id(at) == IKOV_REGION
        && FIREMAKING_CAPES.contains(&id)
        && h.perks_setting()? == Some(true)
    {
        h.api_message("Unequipping that skillcape would leave you without a light source.")?;
        return Ok(false);
    }
    let perk = Perk::for_skillcape(cape);
    deactivate(h, perk)?;
    Ok(true)
}

/// `SkillcapeEquipmentPlugin.updateCapePerks(player, c, slot)`: `cape` is
/// `c.get(slot)`'s id when the slot is the cape's.
pub fn update_cape_perks<H: Host + ?Sized>(h: &mut H, slot: i32, cape: Option<i32>) -> Result<()> {
    if slot == SLOT_CAPE {
        for perk in Perk::ALL {
            if is_active(h, perk)? {
                deactivate(h, perk)?;
            }
        }
        if let Some(id) = cape {
            let perk = Perk::for_skillcape(Cape::for_id(id));
            if perk != Perk::None {
                activate(h, perk)?;
            }
        }
    }
    h.update_bonuses()?;
    h.update_slayer_flags()
}

/// `Location.regionId`.
fn region_id([x, y, _]: [i32; 3]) -> i32 {
    (x >> 6) << 8 | (y >> 6)
}

/// `Location.withinDistance(other, dist)`: the same plane and a Euclidean
/// distance of at most `dist`.
fn within_distance(a: [i32; 3], b: [i32; 3], dist: i32) -> bool {
    if a[2] != b[2] {
        return false;
    }
    let dx = f64::from(a[0] - b[0]);
    let dy = f64::from(a[1] - b[1]);
    (dx * dx + dy * dy).sqrt() <= f64::from(dist)
}
