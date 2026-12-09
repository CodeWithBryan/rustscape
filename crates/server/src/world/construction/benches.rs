//! The workshop's other benches: ToolsPlugin ("search" on the five tool
//! stores: ToolDialogue, "con:tools"), ClockmakersBenchPlugin ("craft" on
//! the four clockmaker's benches: ClockmakerBenchDialogue,
//! "con:clockbench"), ArmourStand (a repairable item used on the armour
//! stand: RepairDialogue, 58824213) and EaselListener ("use" and
//! "make-helmet" on the three easels, a DialogueAction of the products; a
//! bolt of cloth used on the banner easel).
//!
//! Checked by fixtures/construction-house (cases flagged `benches`).
use super::{
    CONSTRUCTION, Error, Result, chapel::Chapel, house::NULL_CREST, storage::Storage, workshop,
};
use crate::world::{doors::Handle as Scenery, equipment_registers::barrows};

pub const TOOLS_CLASS: &str = "content.global.skill.construction.decoration.workshop.ToolsPlugin";
pub const CLOCKMAKER_CLASS: &str =
    "content.global.skill.construction.decoration.workshop.ClockmakersBenchPlugin";
pub const ARMOUR_STAND_CLASS: &str =
    "content.global.skill.construction.decoration.workshop.ArmourStand";
pub const REPAIR_DIALOGUE_CLASS: &str =
    "content.global.skill.construction.decoration.workshop.ArmourStand$RepairDialogue";
pub const EASEL_CLASS: &str = "content.global.skill.construction.decoration.workshop.EaselListener";

/// The dialogue keys: `getDialogueKey("con:tools")`, `("con:clockbench")`
/// and RepairDialogue's id.
pub const TOOLS_DIALOGUE: &str = "con:tools";
pub const CLOCKBENCH_DIALOGUE: &str = "con:clockbench";
pub const REPAIR_DIALOGUE: i32 = 58824213;

/// The tool stores (13699 to 13703), the clockmaker's benches (13709 to
/// 13712, CRAFTING_TABLE_1 to 4), the armour stand and the easels.
pub const TOOL_STORES: [i32; 5] = [13699, 13700, 13701, 13702, 13703];
pub const CLOCKMAKER_BENCHES: [i32; 4] = [13709, 13710, 13711, 13712];
pub const ARMOUR_STAND: i32 = 13715;
pub const EASELS: [i32; 3] = [13716, 13717, 13718];
/// Scenery.BANNER_MAKING_STAND_13718 and Items.BOLT_OF_CLOTH_8790.
pub const BANNER_EASEL: i32 = 13718;
pub const BOLT_OF_CLOTH: i32 = 8790;

const CRAFTING: i32 = 12;
const SMITHING: i32 = 13;
const COINS: i32 = 995;
/// SirReniteeDialogueFile.ATTRIBUTE_CREST.
pub const ATTRIBUTE_CREST: &str = "/save:sir-renitee-assigned-crest";
/// Animations.HUMAN_CRAFT_POH_CREST_3654.
pub const CREST_ANIMATION: i32 = 3654;

/// ToolsPlugin's and ClockmakersBenchPlugin's definition handlers:
/// (object, option).
pub fn option_registrations() -> Vec<(i32, &'static str, &'static str)> {
    let mut out: Vec<_> = TOOL_STORES
        .iter()
        .map(|&id| (id, "search", TOOLS_CLASS))
        .collect();
    out.extend(
        CLOCKMAKER_BENCHES
            .iter()
            .map(|&id| (id, "craft", CLOCKMAKER_CLASS)),
    );
    out
}

/// EaselListener's `on(easels, SCENERY, "use", "make-helmet")`.
pub fn easel_registrations() -> Vec<(i32, &'static str)> {
    EASELS
        .iter()
        .flat_map(|&id| [(id, "use"), (id, "make-helmet")])
        .collect()
}

/// RepairItem: (broken item, product, cost), in declaration order.
pub const REPAIR_ITEMS: [(i32, i32, i32); 14] = [
    (494, 1351, 0),
    (468, 1265, 0),
    (496, 1349, 0),
    (470, 1267, 0),
    (498, 1353, 0),
    (472, 1269, 14),
    (500, 1361, 10),
    (502, 1355, 18),
    (474, 1273, 43),
    (504, 1357, 43),
    (476, 1271, 107),
    (506, 1359, 427),
    (478, 1275, 1100),
    (6741, 6739, 1800),
];

/// ArmourStand's UseWithHandler items: RepairItem's then every Barrows
/// piece that is not fully repaired.
pub fn repairable_items() -> Vec<i32> {
    let mut out: Vec<i32> = REPAIR_ITEMS.iter().map(|r| r.0).collect();
    out.extend(barrows::all_repairable_ids());
    out
}

/// A dialogue the benches open.
#[derive(Clone)]
pub enum Opened {
    /// `openDialogue(player, getDialogueKey("con:tools"), node.id)`.
    Tools(i32),
    /// `interpreter.open(getDialogueKey("con:clockbench"), object)`.
    Clockbench(Scenery),
    /// `interpreter.open(58824213, item, cost, product)`.
    Repair(Repair),
}

/// RepairDialogue's arguments: the used item, the cost, the product.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Repair {
    pub item: i32,
    pub cost: i32,
    pub product: i32,
}

/// The benches' services beyond the costume room's (which reach the
/// workshop's, the chapel's and the rooms' ones).
pub trait Benches: Storage {
    /// The dialogue's open, `false` when its plugin refused it.
    fn open_bench_dialogue(&mut self, player: &Self::P, dialogue: Opened) -> Result<()>;
    /// `DialoguePlugin.end()`.
    fn end_plugin(&mut self, player: &Self::P) -> Result<()>;
    /// `addDialogueAction(player)` of EaselListener's products.
    fn add_easel_action(&mut self, player: &Self::P) -> Result<()>;
}

/// `player.houseManager.crest`'s ordinal.
fn crest<H: Benches>(host: &mut H, player: &H::P) -> Result<usize> {
    Ok(host.own_house(player)?.manager.read().crest)
}

/// ContentAPI `sendDialogue(player, message)`: `splitLines`, then the
/// interpreter's `sendDialogue`.
fn api_dialogue<H: Benches>(host: &mut H, player: &H::P, text: &str) -> Result<()> {
    let lines = crate::world::content_api::ui::split_lines(text, 54)
        .map_err(|e| Error::Service(format!("{e:?}")))?;
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    Chapel::send_dialogue(host, player, &lines)
}

// ------------------------------------------------------------------ ToolsPlugin

/// ToolsPlugin.handle.
pub fn tools_handle<H: Benches>(host: &mut H, player: &H::P, id: i32) -> Result<bool> {
    host.open_bench_dialogue(player, Opened::Tools(id))?;
    Ok(true)
}

/// ToolDialogue's state: the store and the stage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tools {
    pub id: Option<i32>,
    pub stage: i32,
}

const TITLE: &str = "Select a Tool";

/// ToolDialogue.open.
pub fn tools_open<H: Benches>(
    host: &mut H,
    player: &H::P,
    state: &mut Tools,
    id: i32,
) -> Result<bool> {
    state.id = Some(id);
    let options: &[&str] = match id {
        13699 => &["Saw", "Chisel", "Hammer", "Shears"],
        13700 => &["Bucket", "Knife", "Spade", "Tinderbox"],
        13701 => &["Brown apron", "Glassblowing pipe", "Needle"],
        13702 => &[
            "Amulet mould",
            "Necklace mould",
            "Ring mould",
            "Holy mould",
            "More Options",
        ],
        13703 => &["Rake", "Spade", "Trowel", "Seed dibber", "Watering can"],
        _ => return Ok(true),
    };
    host.send_options(player, TITLE, options)?;
    if id == 13702 {
        state.stage = 1;
    }
    Ok(true)
}

/// ToolDialogue.addItemMsg.
fn add_item_msg<H: Benches>(host: &mut H, player: &H::P, state: &mut Tools, id: i32) -> Result<()> {
    if !Chapel::add_item(host, player, id)? {
        api_dialogue(host, player, "You have no space in your inventory.")?;
        state.stage = 3;
        Ok(())
    } else {
        host.end_plugin(player)
    }
}

/// ToolDialogue.handle.
pub fn tools_handle_button<H: Benches>(
    host: &mut H,
    player: &H::P,
    state: &mut Tools,
    button: i32,
) -> Result<bool> {
    if state.stage == 3 {
        host.end_plugin(player)?;
        return Ok(true);
    }
    let item = match (state.id.ok_or(Error::Null)?, state.stage, button) {
        (13699, _, 1) => 8794,
        (13699, _, 2) => 1755,
        (13699, _, 3) => 2347,
        (13699, _, 4) => 1735,
        (13700, _, 1) => 1925,
        (13700, _, 2) => 946,
        (13700, _, 3) => 952,
        (13700, _, 4) => 590,
        (13701, _, 1) => 1757,
        (13701, _, 2) => 1785,
        (13701, _, 3) => 1733,
        (13702, 1, 1) => 1595,
        (13702, 1, 2) => 1597,
        (13702, 1, 3) => 1592,
        (13702, 1, 4) => 1599,
        (13702, 1, 5) => {
            host.send_options(player, TITLE, &["Bracelet mould", "Tiara mould"])?;
            state.stage = 2;
            return Ok(true);
        }
        (13702, 2, 1) => 11065,
        (13702, 2, 2) => 5523,
        (13703, _, 1) => 5341,
        (13703, _, 2) => 952,
        (13703, _, 3) => 676,
        (13703, _, 4) => 5343,
        (13703, _, 5) => 5331,
        _ => return Ok(true),
    };
    add_item_msg(host, player, state, item)?;
    Ok(true)
}

// ------------------------------------------------------------------ ClockmakersBenchPlugin

/// ClockmakersBenchPlugin.Craftable: (item, crafting level, materials).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Craftable {
    ToyHorsey,
    Clockwork,
    ToySoldier,
    ToyDoll,
    ToyMouse,
    ToyCat,
    Watch,
    Sextant,
}

/// BuildingUtils.PLANK and the clockwork and steel bar.
const PLANK: i32 = 960;
const CLOCKWORK: i32 = 8792;
const STEEL_BAR: i32 = 2353;

impl Craftable {
    pub fn item(self) -> i32 {
        match self {
            Self::ToyHorsey => 2520,
            Self::Clockwork => CLOCKWORK,
            Self::ToySoldier => 7759,
            Self::ToyDoll => 7763,
            Self::ToyMouse => 7767,
            Self::ToyCat => 7771,
            Self::Watch => 2575,
            Self::Sextant => 2574,
        }
    }
    pub fn level(self) -> i32 {
        match self {
            Self::ToyHorsey => 10,
            Self::Clockwork => 8,
            Self::ToySoldier => 13,
            Self::ToyDoll => 18,
            Self::ToyMouse => 33,
            Self::ToyCat => 85,
            Self::Watch => 28,
            Self::Sextant => 23,
        }
    }
    pub fn materials(self) -> &'static [i32] {
        match self {
            Self::ToyHorsey => &[PLANK],
            Self::Clockwork | Self::Sextant => &[STEEL_BAR],
            Self::ToySoldier | Self::ToyDoll | Self::ToyMouse | Self::ToyCat => &[PLANK, CLOCKWORK],
            Self::Watch => &[CLOCKWORK, STEEL_BAR],
        }
    }
}

/// ClockmakersBenchPlugin.handle.
pub fn clockbench_handle<H: Benches>(
    host: &mut H,
    player: &H::P,
    object: &Scenery,
) -> Result<bool> {
    host.open_bench_dialogue(player, Opened::Clockbench(object.clone()))?;
    Ok(true)
}

/// ClockmakerBenchDialogue's state: the table (1 to 4, `None` for an
/// object of no CRAFTING_TABLE decoration) and the stage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clockbench {
    pub table: Option<i32>,
    pub stage: i32,
}

/// `Decoration.forObjectId(id)` as a crafting table's tier.
fn crafting_table(id: i32) -> Option<i32> {
    let decoration = workshop::decoration_for_object(id)?;
    let name = super::tables::DECORATIONS[decoration].name;
    name.strip_prefix("CRAFTING_TABLE_")?.parse().ok()
}

const OPTION_TITLE: &str = "Select an Option";

/// ClockmakerBenchDialogue.open.
pub fn clockbench_open<H: Benches>(
    host: &mut H,
    player: &H::P,
    state: &mut Clockbench,
    id: i32,
) -> Result<bool> {
    state.table = crafting_table(id);
    let options: &[&str] = match state.table {
        Some(1) => &["Toy Horsey", "Nevermind"],
        Some(2) => &["Toy Horsey", "Clockwork Mechanism"],
        Some(3) => &["Toy Horsey", "Clockwork Mechanism", "Clockwork Devices"],
        Some(4) => &[
            "Toy Horsey",
            "Clockwork Mechanism",
            "Clockwork Devices",
            "Watch",
            "Sextant",
        ],
        _ => &[],
    };
    if !options.is_empty() {
        host.send_options(player, OPTION_TITLE, options)?;
    }
    state.stage = 1;
    Ok(true)
}

/// ClockmakerBenchDialogue.handle.
pub fn clockbench_handle_button<H: Benches>(
    host: &mut H,
    player: &H::P,
    state: &mut Clockbench,
    button: i32,
) -> Result<bool> {
    match state.stage {
        1 => match button {
            1 | 2 => {
                if state.table == Some(1) && button == 2 {
                    host.end_plugin(player)?;
                    return Ok(true);
                }
                let c = if button == 1 {
                    Craftable::ToyHorsey
                } else {
                    Craftable::Clockwork
                };
                craft(host, player, c)?;
                state.stage = 3;
            }
            3 => {
                match state.table {
                    Some(3) => host.send_options(
                        player,
                        OPTION_TITLE,
                        &["Clockwork Soldier", "Clockwork Doll"],
                    )?,
                    Some(4) => host.send_options(
                        player,
                        OPTION_TITLE,
                        &[
                            "Clockwork Soldier",
                            "Clockwork Doll",
                            "Clockwork Mouse",
                            "Clockwork Cat",
                        ],
                    )?,
                    _ => {}
                }
                state.stage = 2;
            }
            4 | 5 => {
                let c = if button == 4 {
                    Craftable::Watch
                } else {
                    Craftable::Sextant
                };
                craft(host, player, c)?;
                state.stage = 3;
            }
            _ => {}
        },
        2 => {
            let c = match button {
                1 => Some(Craftable::ToySoldier),
                2 => Some(Craftable::ToyDoll),
                3 => Some(Craftable::ToyMouse),
                4 => Some(Craftable::ToyCat),
                _ => None,
            };
            if let Some(c) = c {
                craft(host, player, c)?;
            }
            state.stage = 3;
        }
        3 => host.end_plugin(player)?,
        _ => {}
    }
    Ok(true)
}

/// ClockmakerBenchDialogue.craftItem.
fn craft<H: Benches>(host: &mut H, player: &H::P, c: Craftable) -> Result<()> {
    if host.level(player, CRAFTING)? < c.level() {
        let text = format!("You need level {} crafting to make that.", c.level());
        return Chapel::send_dialogue(host, player, &[&text]);
    }
    for &m in c.materials() {
        if !host.contains(player, m, 1)? {
            let name = host.item_name(m)?;
            let text = format!("You need a {name} to make that!");
            return Chapel::send_dialogue(host, player, &[&text]);
        }
    }
    for &m in c.materials() {
        host.remove(player, m, 1)?;
    }
    host.add_xp(player, CRAFTING, 15.0)?;
    Chapel::add_item(host, player, c.item())?;
    host.animate(player, workshop::BUILD_MID_ANIM)?;
    let name = host.item_name(c.item())?;
    Chapel::send_dialogue(host, player, &[&format!("You made a {name}!")])
}

// ------------------------------------------------------------------ ArmourStand

/// ArmourStand.handle: the used item's id and charge.
pub fn armour_stand<H: Benches>(
    host: &mut H,
    player: &H::P,
    item: i32,
    charge: i32,
) -> Result<bool> {
    let (base, product) =
        if let Some(&(_, product, cost)) = REPAIR_ITEMS.iter().find(|r| r.0 == item) {
            (cost, product)
        } else if let Some(piece) = barrows::definition(item) {
            if barrows::is_fully_repaired(item) {
                host.message(player, "That item can't be repaired.")?;
                return Ok(true);
            }
            (barrows::repair_cost(item, charge), piece.repaired_id())
        } else {
            host.message(player, "That item can't be repaired.")?;
            return Ok(true);
        };
    let level = host.level(player, SMITHING)?;
    let discount = (100.0 - f64::from(level) / 2.0) / 100.0;
    let cost = (discount * f64::from(base)).ceil() as i32;
    host.open_bench_dialogue(
        player,
        Opened::Repair(Repair {
            item,
            cost,
            product,
        }),
    )?;
    Ok(true)
}

/// RepairDialogue.open.
pub fn repair_open<H: Benches>(host: &mut H, player: &H::P, repair: &Repair) -> Result<i32> {
    let name = host.storable_name(repair.item)?.to_lowercase();
    let first = format!("Would you like to repair your {name}");
    let second = format!("for {} gp?", repair.cost);
    Chapel::send_dialogue(host, player, &[&first, &second])?;
    Ok(0)
}

/// RepairDialogue.handle: the next stage.
pub fn repair_handle<H: Benches>(
    host: &mut H,
    player: &H::P,
    repair: &Repair,
    stage: i32,
    button: i32,
) -> Result<i32> {
    match stage {
        0 => {
            host.send_options(player, OPTION_TITLE, &["Yes, please", "No, thanks"])?;
            Ok(1)
        }
        1 => {
            match button {
                1 => {
                    exchange(host, player, repair)?;
                    host.end_plugin(player)?;
                }
                2 => host.end_plugin(player)?,
                _ => {}
            }
            Ok(stage)
        }
        _ => Ok(stage),
    }
}

/// RepairDialogue.exchangeItems.
fn exchange<H: Benches>(host: &mut H, player: &H::P, repair: &Repair) -> Result<()> {
    if host.contains(player, COINS, repair.cost)? && host.contains(player, repair.item, 1)? {
        if host.remove_all_of(player, &[(repair.item, 1), (COINS, repair.cost)])?
            && Chapel::add_item(host, player, repair.product)?
        {
            let cost = if repair.cost > 0 {
                format!("{}gp", repair.cost)
            } else {
                "free".into()
            };
            let name = host.storable_name(repair.product)?.to_lowercase();
            return host.message(player, &format!("You repair your {name} for {cost}."));
        }
        host.message(player, "Report this to an administrator!")
    } else {
        host.message(player, "You can't afford that.")
    }
}

// ------------------------------------------------------------------ EaselListener

/// HeraldicProduct: (primary, secondary, base product, crafting level,
/// crafting xp); the construction level is 16 for every one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heraldic {
    SteelHelm,
    RuneHelm,
    SteelShield,
    RuneShield,
    Banner,
}

const HERALDIC_CONSTRUCTION: i32 = 16;

impl Heraldic {
    fn primary(self) -> i32 {
        match self {
            Self::SteelHelm => 1157,
            Self::RuneHelm => 1163,
            Self::SteelShield => 1193,
            Self::RuneShield => 1201,
            Self::Banner => BOLT_OF_CLOTH,
        }
    }
    fn secondary(self) -> Option<i32> {
        (self == Self::Banner).then_some(960)
    }
    fn base_product(self) -> i32 {
        match self {
            Self::SteelHelm => 8682,
            Self::RuneHelm => 8464,
            Self::SteelShield => 8746,
            Self::RuneShield => 8714,
            Self::Banner => 8650,
        }
    }
    fn crafting(self) -> (i32, f64) {
        match self {
            Self::SteelHelm | Self::RuneHelm => (38, 37.0),
            Self::SteelShield | Self::RuneShield => (43, 40.0),
            Self::Banner => (48, 42.5),
        }
    }
    /// `productForCrest(crest)`.
    pub fn product(self, crest: usize) -> i32 {
        self.base_product() + crest as i32 * 2
    }
    /// EaselListener's buttonsToProducts.
    pub fn for_button(button: i32) -> Option<Self> {
        Some(match button {
            2 => Self::SteelHelm,
            3 => Self::RuneHelm,
            4 => Self::SteelShield,
            5 => Self::RuneShield,
            6 => Self::Banner,
            _ => return None,
        })
    }
}

/// EaselListener's `on(easels, SCENERY, "use", "make-helmet")`.
pub fn easel<H: Benches>(host: &mut H, player: &H::P, id: i32) -> Result<bool> {
    let options: &[&str] = match id {
        13716 => &["Plumed steel helmet", "Plumed rune helmet"],
        13717 => &[
            "Plumed steel helmet",
            "Plumed rune helmet",
            "Steel heraldic shield",
            "Runite heraldic shield",
        ],
        13718 => &[
            "Plumed steel helmet",
            "Plumed rune helmet",
            "Steel heraldic shield",
            "Runite heraldic shield",
            "Heraldic banner",
        ],
        _ => return Ok(false),
    };
    host.send_options(player, "What do you want to make?", options)?;
    host.add_easel_action(player)?;
    Ok(true)
}

/// The easel's DialogueAction.
pub fn easel_action<H: Benches>(host: &mut H, player: &H::P, button: i32) -> Result<()> {
    let Some(product) = Heraldic::for_button(button) else {
        return Ok(());
    };
    if check_requirements(host, player, product)? {
        give_product(host, player, product)?;
    }
    Ok(())
}

/// EaselListener's `onUseWith(SCENERY, BOLT_OF_CLOTH, BANNER_MAKING_STAND)`.
pub fn banner<H: Benches>(host: &mut H, player: &H::P) -> Result<bool> {
    if check_requirements(host, player, Heraldic::Banner)? {
        give_product(host, player, Heraldic::Banner)?;
    }
    Ok(true)
}

/// EaselListener.checkRequirements.
fn check_requirements<H: Benches>(host: &mut H, player: &H::P, product: Heraldic) -> Result<bool> {
    if !host.attribute(player, ATTRIBUTE_CREST)? || crest(host, player)? == NULL_CREST {
        host.dialogue_lines(
            player,
            &[
                "You must speak to the chief herald of Falador before you can make",
                "heraldic items.",
            ],
        )?;
        return Ok(false);
    }
    let mut materials = vec![product.primary()];
    materials.extend(product.secondary());
    for m in materials {
        if !host.contains(player, m, 1)? {
            let name = host.storable_name(m)?.to_lowercase();
            api_dialogue(host, player, &format!("You need a {name} to make this."))?;
            return Ok(false);
        }
    }
    if host.level(player, CONSTRUCTION)? < HERALDIC_CONSTRUCTION {
        let text =
            format!("You need a Construction level of {HERALDIC_CONSTRUCTION} to make this.");
        api_dialogue(host, player, &text)?;
        return Ok(false);
    }
    let (level, _) = product.crafting();
    if host.level(player, CRAFTING)? < level {
        api_dialogue(
            host,
            player,
            &format!("You need a Crafting level of {level} to make this."),
        )?;
        return Ok(false);
    }
    Ok(true)
}

/// EaselListener.giveProduct.
fn give_product<H: Benches>(host: &mut H, player: &H::P, product: Heraldic) -> Result<()> {
    let crest = crest(host, player)?;
    if !host.remove(player, product.primary(), 1)? {
        return Ok(());
    }
    if let Some(secondary) = product.secondary()
        && !host.remove(player, secondary, 1)?
    {
        return Ok(());
    }
    host.add_or_drop(player, product.product(crest), 1)?;
    let (_, xp) = product.crafting();
    host.reward_xp(player, CRAFTING, xp)?;
    host.animate(player, CREST_ANIMATION)?;
    let message = match product {
        Heraldic::SteelHelm | Heraldic::RuneHelm => "You make a helmet in your colours.",
        Heraldic::SteelShield | Heraldic::RuneShield => "You make a shield with your symbol on.",
        Heraldic::Banner => "You make a banner with your symbol on.",
    };
    host.message(player, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crafting_tables_by_object() {
        assert_eq!(
            CLOCKMAKER_BENCHES.map(crafting_table),
            [Some(1), Some(2), Some(3), Some(4)]
        );
        assert_eq!(crafting_table(13699), None);
    }

    #[test]
    fn heraldic_products_by_crest() {
        assert_eq!(Heraldic::Banner.product(0), 8650);
        assert_eq!(Heraldic::SteelHelm.product(3), 8688);
        assert_eq!(Heraldic::for_button(1), None);
    }
}
