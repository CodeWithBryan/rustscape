//! The costume room's storage and the study's bookcase: StorageOptionPlugin
//! ("search" on a bookcase, cape rack, fancy dress box, toy box, treasure
//! chest, magic wardrobe or armour case; "open" and "close" on the boxes
//! that have them), StorageInterface (interface 467: the family's storables
//! a page of 29 at a time with "More..." and "Back...", a click taking the
//! stored set or putting the carried one in), Storable and StorableFamily,
//! and ContentAPI's `storeBookInHouse` for the game book the bookcases put
//! back.
//!
//! The containers are the save's `pohstorage` state
//! (`player::persisted::poh_storage`); the read books are the two long
//! attributes `/save:bookcase_bitfield_low` and `_high`.
//!
//! Checked by fixtures/construction-house (cases flagged `storage`).
use super::{Result, kitchen::Kitchen, servant::Servants, workshop};
use crate::player::persisted::poh_storage::State;
use crate::world::doors::Handle as Scenery;

pub const OPTION_CLASS: &str =
    "content.global.skill.construction.decoration.pohstorage.StorageOptionPlugin";
pub const INTERFACE_CLASS: &str =
    "content.global.skill.construction.decoration.pohstorage.StorageInterface";
pub const BOX_CLASS: &str =
    "content.global.skill.construction.decoration.pohstorage.StorageOptionPlugin$StorageBox";

/// StorageInterface.INTERFACE, COMPONENT, SIZE and PAGE_SIZE.
pub const INTERFACE: i32 = 467;
pub const COMPONENT: i32 = 164;
pub const SIZE: usize = 30;
pub const PAGE_SIZE: usize = SIZE - 1;
/// Items.MORE_10165 and BACK_10166.
pub const BUTTON_MORE: i32 = 10165;
pub const BUTTON_BACK: i32 = 10166;
/// Items.GAME_BOOK_7681.
pub const GAME_BOOK: i32 = 7681;
/// BookcaseBitfields' attributes.
pub const BOOKCASE_LOW_ATTR: &str = "/save:bookcase_bitfield_low";
pub const BOOKCASE_HIGH_ATTR: &str = "/save:bookcase_bitfield_high";
/// The attributes openStorageForType sets.
pub const TYPE_ATTR: &str = "con:storage:type";
pub const BOX_ATTR: &str = "con:storage:box";
/// Sounds.CHEST_OPEN_52, CHEST_CLOSE_51; Animations.HUMAN_OPEN_CHEST_536 and 538.
const CHEST_OPEN: i32 = 52;
const CHEST_CLOSE: i32 = 51;
const OPEN_ANIMATION: i32 = 536;
const CLOSE_ANIMATION: i32 = 538;
const CHEST_TITLE: &str = "What sort of Treasure Trail items do you want to see?";

/// StorableFamily, in declaration order (the index into the state's containers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    FancyDress,
    ArmourCase,
    MagicWardrobe,
    TreasureChestLow,
    TreasureChestMed,
    TreasureChestHigh,
    Bookcase,
    CapeRack,
    CapeRackSkill,
    ToyBox,
}
impl Family {
    pub const ALL: [Family; 10] = [
        Family::FancyDress,
        Family::ArmourCase,
        Family::MagicWardrobe,
        Family::TreasureChestLow,
        Family::TreasureChestMed,
        Family::TreasureChestHigh,
        Family::Bookcase,
        Family::CapeRack,
        Family::CapeRackSkill,
        Family::ToyBox,
    ];
    pub fn index(self) -> usize {
        self as usize
    }
    /// `name()`.
    pub fn name(self) -> &'static str {
        crate::player::persisted::poh_storage::FAMILIES[self.index()]
    }
    /// `StorableFamily.valueOf(name.uppercase())`.
    pub fn value_of(name: &str) -> Result<Family> {
        let upper = name.to_uppercase();
        Family::ALL
            .into_iter()
            .find(|f| f.name() == upper)
            .ok_or(super::Error::IllegalArgument)
    }
}

/// A Storable: the item shown, the items taken, the family stored in, the
/// set name (`getItemName(displayId)` when none is given), the book's bit
/// and the quest a book waits for.
#[derive(Debug)]
pub struct Storable {
    pub name: &'static str,
    pub display: i32,
    pub take: &'static [i32],
    pub family: Family,
    pub set_name: Name,
    pub bit: i32,
    pub quest: Option<&'static str>,
}

/// A Storable's set name.
#[derive(Debug)]
pub enum Name {
    Given(&'static str),
    /// `getItemName(displayId)`.
    Item,
    /// `"" + GameWorld.settings!!.name + " Account Security"`.
    Security,
}

/// A StorageBox: its objects, the family searched, whether it opens or
/// closes, and its capacity (None for Int.MAX_VALUE).
#[derive(Debug)]
pub struct StorageBox {
    pub name: &'static str,
    pub objects: &'static [i32],
    pub family: Option<Family>,
    pub openable: bool,
    pub closable: bool,
    pub capacity: Option<i32>,
}

const fn sb(
    name: &'static str,
    objects: &'static [i32],
    family: Option<Family>,
    openable: bool,
    closable: bool,
    capacity: Option<i32>,
) -> StorageBox {
    StorageBox {
        name,
        objects,
        family,
        openable,
        closable,
        capacity,
    }
}

/// StorageOptionPlugin.StorageBox, in declaration order.
pub const BOXES: &[StorageBox] = &[
    sb(
        "BOOKCASE",
        &[13597, 13598, 13599],
        Some(Family::Bookcase),
        false,
        false,
        None,
    ),
    sb(
        "CAPE_RACK",
        &[18766],
        Some(Family::CapeRack),
        false,
        false,
        None,
    ),
    sb(
        "CAPE_RACK_ONE",
        &[18767],
        Some(Family::CapeRackSkill),
        false,
        false,
        Some(1),
    ),
    sb(
        "CAPE_RACK_FIVE",
        &[18768],
        Some(Family::CapeRackSkill),
        false,
        false,
        Some(5),
    ),
    sb(
        "CAPE_RACK_TEN",
        &[18769],
        Some(Family::CapeRackSkill),
        false,
        false,
        Some(10),
    ),
    sb(
        "CAPE_RACK_ALL",
        &[18770, 18771],
        Some(Family::CapeRackSkill),
        false,
        false,
        None,
    ),
    sb(
        "FANCY_BOX_2",
        &[18773],
        Some(Family::FancyDress),
        false,
        true,
        Some(2),
    ),
    sb(
        "FANCY_BOX_4",
        &[18775],
        Some(Family::FancyDress),
        false,
        true,
        Some(4),
    ),
    sb(
        "FANCY_BOX_ALL",
        &[18777],
        Some(Family::FancyDress),
        false,
        true,
        None,
    ),
    sb(
        "FANCY_BOX_OPEN",
        &[18772, 18774, 18776],
        None,
        true,
        false,
        None,
    ),
    sb(
        "TOY_BOX_OPEN",
        &[18798, 18800, 18802],
        None,
        true,
        false,
        None,
    ),
    sb(
        "TOY_BOX_CLOSE",
        &[18799, 18801, 18803],
        Some(Family::ToyBox),
        false,
        true,
        None,
    ),
    sb(
        "TREASURE_LOW",
        &[18805],
        Some(Family::TreasureChestLow),
        false,
        false,
        None,
    ),
    sb(
        "TREASURE_MED",
        &[18807],
        Some(Family::TreasureChestMed),
        false,
        false,
        None,
    ),
    sb(
        "TREASURE_HIGH",
        &[18809],
        Some(Family::TreasureChestHigh),
        false,
        false,
        None,
    ),
    sb(
        "TREASURE_OPEN",
        &[18804, 18806, 18808],
        None,
        true,
        false,
        None,
    ),
    sb(
        "WARDROBE_1",
        &[18785],
        Some(Family::MagicWardrobe),
        false,
        true,
        Some(1),
    ),
    sb(
        "WARDROBE_2",
        &[18787],
        Some(Family::MagicWardrobe),
        false,
        true,
        Some(2),
    ),
    sb(
        "WARDROBE_3",
        &[18789],
        Some(Family::MagicWardrobe),
        false,
        true,
        Some(3),
    ),
    sb(
        "WARDROBE_4",
        &[18791],
        Some(Family::MagicWardrobe),
        false,
        true,
        Some(4),
    ),
    sb(
        "WARDROBE_5",
        &[18793],
        Some(Family::MagicWardrobe),
        false,
        true,
        Some(5),
    ),
    sb(
        "WARDROBE_6",
        &[18795],
        Some(Family::MagicWardrobe),
        false,
        true,
        Some(6),
    ),
    sb(
        "WARDROBE_ALL",
        &[18797],
        Some(Family::MagicWardrobe),
        false,
        false,
        None,
    ),
    sb(
        "WARDROBE_OPEN",
        &[18784, 18786, 18788, 18790, 18792, 18794, 18796],
        None,
        true,
        false,
        None,
    ),
    sb(
        "ARMOUR_2",
        &[18779],
        Some(Family::ArmourCase),
        false,
        true,
        Some(2),
    ),
    sb(
        "ARMOUR_4",
        &[18781],
        Some(Family::ArmourCase),
        false,
        true,
        Some(4),
    ),
    sb(
        "ARMOUR_ALL",
        &[18783],
        Some(Family::ArmourCase),
        false,
        false,
        None,
    ),
    sb(
        "ARMOUR_OPEN",
        &[18778, 18780, 18782],
        None,
        true,
        false,
        None,
    ),
];

/// `allBoxes.firstOrNull { obj.id in it.objectIds }`, as its index.
pub fn box_of(id: i32) -> Option<usize> {
    BOXES.iter().position(|b| b.objects.contains(&id))
}

/// newInstance: "option:search", "option:open" and "option:close" on each
/// box's objects, in the boxes' order: (object, option).
pub fn registrations() -> Vec<(i32, &'static str)> {
    let mut out = Vec::new();
    for b in BOXES {
        for &id in b.objects {
            if b.family.is_some() {
                out.push((id, "search"));
            }
            if b.openable {
                out.push((id, "open"));
            }
            if b.closable {
                out.push((id, "close"));
            }
        }
    }
    out
}

/// The services of the storage beyond the kitchen's and the servants'.
pub trait Storage: Kitchen + Servants {
    /// `player.getPOHStorageState()`, changed or read.
    fn with_storage<R>(&mut self, player: &Self::P, f: impl FnOnce(&mut State) -> R) -> Result<R>;
    /// `getAttribute(player, key, 0L) as? Long ?: 0L`.
    fn long_attribute(&mut self, player: &Self::P, key: &str) -> Result<i64>;
    /// `setAttribute(player, key, value)` of a Long.
    fn set_long_attribute(&mut self, player: &Self::P, key: &str, value: i64) -> Result<()>;
    /// `isQuestComplete(player, Quests.valueOf(quest))`.
    fn quest_complete(&mut self, player: &Self::P, quest: &str) -> Result<bool>;
    /// `setComponentVisibility(player, iface, child, hide)`.
    fn component_visibility(
        &mut self,
        player: &Self::P,
        iface: i32,
        child: i32,
        hide: bool,
    ) -> Result<()>;
    /// `getItemName(id)` (a Storable's default set name).
    fn storable_name(&mut self, id: i32) -> Result<String>;
    /// `GameWorld.settings!!.name`.
    fn server_name(&mut self) -> Result<String>;
    /// openStorageForType's attributes: the family's name and the box.
    fn set_open_storage(
        &mut self,
        player: &Self::P,
        family: Family,
        box_index: usize,
    ) -> Result<()>;
    /// `getAttribute(player, "con:storage:type", null) as? String`.
    fn open_type(&mut self, player: &Self::P) -> Result<Option<String>>;
    /// `getAttribute(player, "con:storage:box", null) as? StorageBox`.
    fn open_box(&mut self, player: &Self::P) -> Result<Option<usize>>;
    /// `addDialogueAction(player) { ... }` of a treasure chest's choice.
    fn add_chest_action(&mut self, player: &Self::P, box_index: usize) -> Result<()>;
}

/// The bookcase bits: (low, high).
type Bits = (i64, i64);

fn bits<H: Storage>(host: &mut H, player: &H::P) -> Result<Bits> {
    Ok((
        host.long_attribute(player, BOOKCASE_LOW_ATTR)?,
        host.long_attribute(player, BOOKCASE_HIGH_ATTR)?,
    ))
}

/// BookcaseBitfields.isBitSet: `1L shl index` (the shift taken mod 64).
pub fn is_bit_set(bits: Bits, index: i32) -> bool {
    if index < 64 {
        bits.0 & 1i64.wrapping_shl(index as u32) != 0
    } else {
        bits.1 & 1i64.wrapping_shl((index - 64) as u32) != 0
    }
}

/// BookcaseBitfields.setBit.
pub fn set_bit(bits: Bits, index: i32) -> Bits {
    if index < 64 {
        (bits.0 | 1i64.wrapping_shl(index as u32), bits.1)
    } else {
        (bits.0, bits.1 | 1i64.wrapping_shl((index - 64) as u32))
    }
}

/// StorageInterface.findStorableByDisplayId.
pub fn storable_by_display(id: i32) -> Option<&'static Storable> {
    STORABLES.iter().find(|s| s.display == id)
}

/// ContentAPI `storeBookInHouse(player, itemId)`.
pub fn store_book_in_house<H: Storage>(host: &mut H, player: &H::P, item: i32) -> Result<bool> {
    let Some(storable) = storable_by_display(item) else {
        return Ok(false);
    };
    if storable.bit == -1 {
        return Ok(true);
    }
    let read_bits = bits(host, player)?;
    let read = is_bit_set(read_bits, storable.bit);
    let updated = set_bit(read_bits, storable.bit);
    if item == GAME_BOOK || !read {
        if !read {
            host.set_long_attribute(player, BOOKCASE_LOW_ATTR, updated.0)?;
            host.set_long_attribute(player, BOOKCASE_HIGH_ATTR, updated.1)?;
        }
        host.with_storage(player, |s| {
            s.containers[Family::Bookcase.index()].add_item(item)
        })?;
    }
    Ok(true)
}

/// StorageOptionPlugin.handle.
pub fn handle<H: Storage>(
    host: &mut H,
    player: &H::P,
    object: &Scenery,
    option: &str,
) -> Result<bool> {
    let id = object.read().id;
    let Some(index) = box_of(id) else {
        return Ok(true);
    };
    let storage_box = &BOXES[index];
    match option {
        "search" => match id {
            18807 => {
                host.send_options(
                    player,
                    CHEST_TITLE,
                    &["Low-level rewards", "Medium-level rewards"],
                )?;
                host.add_chest_action(player, index)?;
            }
            18809 => {
                host.send_options(
                    player,
                    CHEST_TITLE,
                    &[
                        "Low-level rewards",
                        "Medium-level rewards",
                        "High-level rewards",
                    ],
                )?;
                host.add_chest_action(player, index)?;
            }
            13597..=13599 => {
                store_book_in_house(host, player, GAME_BOOK)?;
                if let Some(family) = storage_box.family {
                    open_storage(host, player, family, index)?;
                }
            }
            _ => {
                if let Some(family) = storage_box.family {
                    open_storage(host, player, family, index)?;
                }
            }
        },
        "open" if storage_box.openable => {
            host.play_audio(player, CHEST_OPEN)?;
            host.animate(player, OPEN_ANIMATION)?;
            workshop::replace_scenery(host, object, id.wrapping_add(1))?;
        }
        "close" if storage_box.closable => {
            host.play_audio(player, CHEST_CLOSE)?;
            host.animate(player, CLOSE_ANIMATION)?;
            workshop::replace_scenery(host, object, id.wrapping_sub(1))?;
        }
        _ => {}
    }
    Ok(true)
}

/// A treasure chest's `addDialogueAction`: the family of the button, if any.
pub fn chest_action<H: Storage>(
    host: &mut H,
    player: &H::P,
    box_index: usize,
    button: i32,
) -> Result<()> {
    let family = match (BOXES[box_index].objects[0], button) {
        (_, 2) => Some(Family::TreasureChestLow),
        (_, 3) => Some(Family::TreasureChestMed),
        (18809, 4) => Some(Family::TreasureChestHigh),
        _ => None,
    };
    if let Some(family) = family {
        open_storage(host, player, family, box_index)?;
    }
    Ok(())
}

/// StorageInterface.openStorageForType.
pub fn open_storage<H: Storage>(
    host: &mut H,
    player: &H::P,
    family: Family,
    box_index: usize,
) -> Result<()> {
    host.set_open_storage(player, family, box_index)?;
    host.open_component(player, INTERFACE)?;
    update(host, player, family)
}

/// getFamiliesToDisplay.
fn families(primary: Family) -> Vec<Family> {
    match primary {
        Family::CapeRackSkill => vec![Family::CapeRack, Family::CapeRackSkill],
        _ => vec![primary],
    }
}

/// getFilteredItems: a book shows once read and its quest is complete (the
/// quest asked of every book that has one).
fn filtered<H: Storage>(
    host: &mut H,
    player: &H::P,
    families: &[Family],
    family: Family,
) -> Result<Vec<&'static Storable>> {
    let all: Vec<&'static Storable> = STORABLES
        .iter()
        .filter(|s| families.contains(&s.family))
        .collect();
    if family != Family::Bookcase {
        return Ok(all);
    }
    let read_bits = bits(host, player)?;
    let mut out = Vec::new();
    for s in all {
        let read = s.bit == -1 || is_bit_set(read_bits, s.bit);
        let quest_met = match s.quest {
            None => true,
            Some(q) => host.quest_complete(player, q)?,
        };
        if read && quest_met {
            out.push(s);
        }
    }
    Ok(out)
}

/// A slot of the page.
#[derive(Clone, Copy, Debug)]
enum Slot {
    Empty,
    Item(&'static Storable),
    More,
    Back,
}

/// The page's thirty slots.
fn slots(all: &[&'static Storable], page: i32) -> [Slot; SIZE] {
    let mut slots = [Slot::Empty; SIZE];
    let start = (page.max(0) as usize).saturating_mul(PAGE_SIZE);
    let mut idx = 0;
    for s in all.iter().skip(start).take(PAGE_SIZE) {
        slots[idx] = Slot::Item(s);
        idx += 1;
    }
    let has_prev = page > 0;
    let has_next = all.len() as i64 > (i64::from(page) + 1) * PAGE_SIZE as i64;
    if has_next && idx < SIZE {
        slots[idx] = Slot::More;
        idx += 1;
    }
    if has_prev && idx < SIZE {
        slots[idx] = Slot::Back;
    }
    slots
}

fn page<H: Storage>(host: &mut H, player: &H::P, family: Family) -> Result<i32> {
    host.with_storage(player, |s| s.containers[family.index()].current_page)
}

/// StorageInterface's on(467).
pub fn button<H: Storage>(host: &mut H, player: &H::P, button: i32) -> Result<bool> {
    let Some(name) = host.open_type(player)? else {
        return Ok(true);
    };
    let family = Family::value_of(&name)?;
    interaction(host, player, button, family)?;
    Ok(true)
}

/// handleStorageInteraction.
fn interaction<H: Storage>(host: &mut H, player: &H::P, button: i32, family: Family) -> Result<()> {
    let shown = families(family);
    let all = filtered(host, player, &shown, family)?;
    let page = page(host, player, family)?;
    let slots = slots(&all, page);
    let last = 56 + (SIZE as i32 - 1) * 2;
    let index = if (56..=last).contains(&button) && (button - 56) % 2 == 0 {
        (button - 56) / 2
    } else if (165..=223).contains(&button) && (button - 165) % 2 == 0 {
        (button - 165) / 2
    } else {
        return Ok(());
    };
    match slots.get(index as usize).copied().unwrap_or(Slot::Empty) {
        Slot::More => {
            let total = all.len() as i32;
            host.with_storage(player, |s| {
                s.containers[family.index()].next_page(total, PAGE_SIZE as i32)
            })?;
            host.open_component(player, INTERFACE)?;
            update(host, player, family)?;
        }
        Slot::Back => {
            host.with_storage(player, |s| s.containers[family.index()].prev_page())?;
            host.open_component(player, INTERFACE)?;
            update(host, player, family)?;
        }
        Slot::Item(item) => transaction(host, player, item, family)?,
        Slot::Empty => {}
    }
    Ok(())
}

/// processItemTransaction.
fn transaction<H: Storage>(
    host: &mut H,
    player: &H::P,
    item: &'static Storable,
    family: Family,
) -> Result<()> {
    let stored = host.with_storage(player, |s| s.containers[item.family.index()].stored.clone())?;
    let Some(box_index) = host.open_box(player)? else {
        return Ok(());
    };
    let capacity = BOXES[box_index].capacity;
    let stored_take: Vec<i32> = item
        .take
        .iter()
        .copied()
        .filter(|id| stored.contains(id))
        .collect();
    if !stored_take.is_empty() {
        if host.free_slots(player)? < stored_take.len() as i32 {
            host.message(player, "You don't have enough inventory space.")?;
            return Ok(());
        }
        host.message(player, "You take the item from the box.")?;
        for id in stored_take {
            host.add_item(player, id)?;
            host.with_storage(player, |s| s.containers[item.family.index()].withdraw(id))?;
        }
    } else {
        if let Some(capacity) = capacity
            && item.family == family
        {
            let check =
                host.with_storage(player, |s| s.containers[family.index()].stored.clone())?;
            let count = STORABLES
                .iter()
                .filter(|s| s.family == family)
                .filter(|s| s.take.iter().any(|id| check.contains(id)))
                .count() as i32;
            if count >= capacity {
                host.message(
                    player,
                    if family == Family::CapeRackSkill {
                        "You cannot store any more skillcapes in this container."
                    } else {
                        "You cannot store any more items in this container."
                    },
                )?;
                return Ok(());
            }
        }
        let mut present = Vec::new();
        for &id in item.take {
            if super::furnish::Furnish::contains(host, player, id, 1)? {
                present.push(id);
            }
        }
        if present.is_empty() {
            host.message(player, "You don't have that item in your inventory.")?;
            return Ok(());
        }
        host.message(player, "You put the item into the box.")?;
        for id in present {
            super::furnish::Furnish::remove(host, player, id, 1)?;
            host.with_storage(player, |s| s.containers[item.family.index()].add_item(id))?;
        }
    }
    update(host, player, family)
}

/// The interface title of a family (`type.name.contains(...)`).
pub fn title(family: Family) -> &'static str {
    match family {
        Family::FancyDress => "Fancy dress box",
        Family::ToyBox => "Toy box",
        Family::MagicWardrobe => "Magic wardrobe",
        Family::ArmourCase => "Armour case",
        Family::Bookcase => "Bookcase",
        Family::CapeRack | Family::CapeRackSkill => "Cape rack",
        Family::TreasureChestLow => "Low-level Treasure Trail rewards",
        Family::TreasureChestMed => "Medium-level Treasure Trail rewards",
        Family::TreasureChestHigh => "High-level Treasure Trail rewards",
    }
}

/// updateStorageInterface.
fn update<H: Storage>(host: &mut H, player: &H::P, family: Family) -> Result<()> {
    let shown = families(family);
    let all = filtered(host, player, &shown, family)?;
    let mut stored = Vec::new();
    for f in &shown {
        stored.extend(host.with_storage(player, |s| s.containers[f.index()].stored.clone())?);
    }
    let page = page(host, player, family)?;
    let slots = slots(&all, page);
    host.send_string(player, INTERFACE, 225, title(family))?;
    let items: Vec<Option<i32>> = slots
        .iter()
        .filter_map(|s| match s {
            Slot::Item(s) => Some(Some(s.display)),
            Slot::More => Some(Some(BUTTON_MORE)),
            Slot::Back => Some(Some(BUTTON_BACK)),
            Slot::Empty => None,
        })
        .collect();
    host.send_items(player, INTERFACE, COMPONENT, SIZE as i32, &items)?;
    for (i, slot) in slots.iter().enumerate() {
        let i = i as i32;
        let name_component = 55 + i * 2;
        let icon = 165 + i * 2;
        let hidden_icon = 166 + i * 2;
        let (name, is_stored) = match slot {
            Slot::Item(s) => {
                let name = match s.set_name {
                    Name::Given(n) => n.to_owned(),
                    Name::Item => host.storable_name(s.display)?,
                    Name::Security => format!("{} Account Security", host.server_name()?),
                };
                (name, s.take.iter().any(|id| stored.contains(id)))
            }
            Slot::More => ("More...".to_owned(), true),
            Slot::Back => ("Back...".to_owned(), true),
            Slot::Empty => (String::new(), false),
        };
        host.send_string(player, INTERFACE, name_component, &name)?;
        host.component_visibility(player, INTERFACE, name_component, false)?;
        if matches!(slot, Slot::Item(_)) {
            host.component_visibility(player, INTERFACE, icon, !is_stored)?;
            host.component_visibility(player, INTERFACE, hidden_icon, is_stored)?;
        } else {
            host.component_visibility(player, INTERFACE, icon, true)?;
            host.component_visibility(player, INTERFACE, hidden_icon, true)?;
        }
    }
    Ok(())
}

/// Storable, generated from Storable.kt: (display, take ids, family, set name, bit index, quest).
#[rustfmt::skip]
pub const STORABLES: &[Storable] = {
    use Family::*;
    use Name::*;
    const fn st(
        name: &'static str,
        display: i32,
        take: &'static [i32],
        family: Family,
        set_name: Name,
        bit: i32,
        quest: Option<&'static str>,
    ) -> Storable {
        Storable { name, display, take, family, set_name, bit, quest }
    }
    &[
    st("AbyssalBook", 5520, &[5520], Bookcase, Given("Abyssal Research Notes"), 0, None),
    st("AncientBook", 7633, &[7633], Bookcase, Given("The Sleeping Seven"), 1, Some("IN_AID_OF_THE_MYREQUE")),
    st("AncientDiary", 3846, &[3846], Bookcase, Given("Ancient Diary"), 2, Some("HORROR_FROM_THE_DEEP")),
    st("ArenaBook", 6891, &[6891], Bookcase, Given("Magic Training Arena Lore Book"), 3, None),
    st("AstronomyBook", 600, &[600], Bookcase, Given("Astronomy Book"), 4, Some("OBSERVATORY_QUEST")),
    st("BatteredBook", 2886, &[2886], Bookcase, Given("Book of the Elemental Shield"), 5, Some("ELEMENTAL_WORKSHOP_I")),
    st("BatteredTome", 7634, &[7634], Bookcase, Given("Histories of Hallowland"), 6, Some("IN_AID_OF_THE_MYREQUE")),
    st("BeatenBook", 9717, &[9717], Bookcase, Given("Book of the Elemental Helm"), 7, Some("ELEMENTAL_WORKSHOP_II")),
    st("BigBookOfBangs", 3230, &[3230], Bookcase, Given("Big Book of Bangs"), 8, Some("REGICIDE")),
    st("BindingBook", 730, &[730], Bookcase, Given("Book of Binding"), 9, Some("LEGENDS_QUEST")),
    st("BirdBook", 10173, &[10173], Bookcase, Given("William Oddity's Guide to the Avian"), 10, Some("EAGLES_PEAK")),
    st("BookOnBaxtorian", 292, &[292], Bookcase, Given("Book on Baxtorian"), 11, Some("WATERFALL_QUEST")),
    st("BookOnChemicals", 711, &[711], Bookcase, Given("Volatile chemicals - Experimental Test Notes"), 12, Some("THE_DIG_SITE")),
    st("BookOPiracy", 7144, &[7144], Bookcase, Given("Book o' Piracy"), 13, Some("CABIN_FEVER")),
    st("BrewinGuide", 8989, &[8989], Bookcase, Given("Brewin' Guide"), 14, None),
    st("BurntDiary", 7965, &[7965], Bookcase, Given("Burnt Diary"), 15, Some("ROYAL_TROUBLE")),
    st("CadarnLineage", 4209, &[4209], Bookcase, Given("Cadarn Lineage"), 16, Some("ROVING_ELVES")),
    st("ClockworkBook", 10594, &[10594], Bookcase, Given("Clockwork Toys - A Clockwork Mechanism, Chapter 1.0"), 17, Some("COLD_WAR")),
    st("CocktailGuide", 2023, &[2023], Bookcase, Given("The Blurberry Cocktail Guide"), 18, None),
    st("ConstructionGuide", 8463, &[8463], Bookcase, Given("Guide to Construction"), 19, None),
    st("CrumblingTome", 4707, &[4707], Bookcase, Given("Legend of the Brothers"), 20, None),
    st("CrystalSinging", 4313, &[4313], Bookcase, Given("Crystal singing for beginners"), 21, Some("ROVING_ELVES")),
    st("DagonhaiHistory", 11001, &[11001], Bookcase, Given("History of the Dagon'hai"), 22, None),
    st("DemonicTome", 6749, &[6749], Bookcase, Given("The Confessions of Ellemar"), 23, Some("SHADOW_OF_THE_STORM")),
    st("DiaryHerbi", 3395, &[3395], Bookcase, Given("Diary of Herbi Flax"), 24, Some("SHADES_OF_MORTTON")),
    st("DrozalsJournal", 6755, &[6755], Bookcase, Given("Drozal's Journal"), 25, Some("MAKING_HISTORY")),
    st("DwarvenLore", 4568, &[4568], Bookcase, Given("The Arzinian Being of Bordanzan"), 26, Some("BETWEEN_A_ROCK")),
    st("EasternDiscovery", 6075, &[6075], Bookcase, Given("The Exploration of the Eastern Realm"), 27, Some("MOURNINGS_END_PART_I")),
    st("EasternSettlement", 6077, &[6077], Bookcase, Given("The Settlement of the East"), 28, Some("MOURNINGS_END_PART_I")),
    st("EdernsJournal", 6649, &[6649], Bookcase, Given("Journal of Nissyen Edern"), 29, Some("MOURNINGS_END_PART_II")),
    st("ExplorersNotes", 11677, &[11677], Bookcase, Given("Beyond Trollheim"), 30, None),
    st("EmbalmingManual", 4686, &[4686], Bookcase, Given("The Little Book of Embalming"), 31, Some("ICTHLARINS_LITTLE_HELPER")),
    st("FarmingManual", 9903, &[9903], Bookcase, Given("Farmer Gricoller's Farming Manual"), 32, Some("MY_ARMS_BIG_ADVENTURE")),
    st("FeatheredJournal", 10179, &[10179], Bookcase, Given("Feathered Journal of Arthur Artimus"), 33, Some("EAGLES_PEAK")),
    st("GameBook", 7681, &[7681], Bookcase, Given("Party Pete's Bumper Book of Games"), 34, None),
    st("GhrimsBook", 3901, &[3901], Bookcase, Given("Managing Thine Kingdom for Noobes"), 35, Some("THRONE_OF_MISCELLANIA")),
    st("GiannesCookBook", 2167, &[2167], Bookcase, Given("Gianne's Cook Book"), 36, None),
    st("GlassblowingBook", 11656, &[11656], Bookcase, Given("Glassblowing Book"), 37, None),
    st("GoblinBook", 10999, &[10999], Bookcase, Given("The Book of the Big High War God"), 38, None),
    st("GoblinSymbolBook", 5009, &[5009], Bookcase, Given("A History of the Goblin Race"), 39, Some("THE_LOST_TRIBE")),
    st("ElvenBook", 6079, &[6079], Bookcase, Given("The Great Divide"), 40, Some("MOURNINGS_END_PART_I")),
    st("GuideBook", 1856, &[1856], Bookcase, Given("Tourist Guide to Ardougne"), 41, None),
    st("AHandwrittenBook", 9627, &[9627], Bookcase, Given("Crystal Singing for Beginners (trans. Oaknock) (Transcribed from the original Elvish by Oaknock the Engineer)"), 42, Some("THE_EYES_OF_GLOUPHRIE")),
    st("HermansBook", 7951, &[7951], Bookcase, Given("Dionysius: A Legend in His Own Lifetime"), 43, Some("SWAN_SONG")),
    st("HistoryOfIban", 1494, &[1494], Bookcase, Given("The Tale of Iban"), 44, Some("UNDERGROUND_PASS")),
    st("InstructionManual", 5, &[5], Bookcase, Given("Dwarf Multicannon Manual"), 45, Some("DWARF_CANNON")),
    st("JossiksJournal", 3845, &[3845], Bookcase, Given("Jossik's Diary"), 46, Some("HORROR_FROM_THE_DEEP")),
    st("LeatherBook", 7635, &[7635], Bookcase, Given("Modern Day Morytania"), 47, Some("IN_AID_OF_THE_MYREQUE")),
    st("Manual", 3847, &[3847], Bookcase, Given("Lighthouse Manual"), 48, Some("HORROR_FROM_THE_DEEP")),
    st("MoonclanManual", 9078, &[9078], Bookcase, Given("Basics of Magic"), 49, Some("LUNAR_DIPLOMACY")),
    st("MyNotes", 11339, &[11339], Bookcase, Given("'My notes'"), 50, None),
    st("OldJournal", 1493, &[1493], Bookcase, Given("The Journal of Randas"), 51, Some("UNDERGROUND_PASS")),
    st("OldTome", 13593, &[13593], Bookcase, Given("Old Tome"), 52, Some("MEETING_HISTORY")),
    st("PrayerBook", 10890, &[10890], Bookcase, Given("Prayer of Deliverance from Poisons"), 53, Some("THE_GREAT_BRAIN_ROBBERY")),
    st("PieRecipeBook", 7162, &[7162], Bookcase, Given("Pie Recipe Book"), 54, None),
    st("PrifddinasHistory", 6073, &[6073], Bookcase, Given("The Creation of Prifddinas"), 55, None),
    st("QueenHelpBook", 10562, &[10562], Bookcase, Given("Queen Help Book"), 56, None),
    st("RatPitsManual", 6767, &[6767], Bookcase, Given("The RatPits Manual"), 57, Some("RATCATCHERS")),
    st("ScabariteNotes", 11975, &[11975], Bookcase, Given("My Notes, Archaeological exploration and the cult of Scabaras"), 58, Some("DEALING_WITH_SCABARAS")),
    st("SecurityBook", 9003, &[9003], Bookcase, Security, 59, None),
    st("ShamansTome", 729, &[729], Bookcase, Given("Shaman's Tome"), 60, Some("LEGENDS_QUEST")),
    st("TheShieldOfArravBook", 757, &[757], Bookcase, Given("The Shield of Arrav"), 61, Some("SHIELD_OF_ARRAV")),
    st("SinkethsDiary", 11002, &[11002], Bookcase, Given("Sin'keth's Diary"), 62, Some("WHAT_LIES_BELOW")),
    st("StrongholdNotes", 9004, &[9004], Bookcase, Given("Stronghold of Security - Notes"), 63, None),
    st("TarnsDiary", 10587, &[10587], Bookcase, Given("The Diary of Tarn Razorlor"), 64, None),
    st("Translation", 4655, &[4655], Bookcase, Given("Translation Primer (Four Diamonds Translation)"), 65, Some("DESERT_TREASURE")),
    st("TranslationBook", 784, &[784], Bookcase, Given("Gnome-English Translation Dictionary"), 66, Some("THE_EYES_OF_GLOUPHRIE")),
    st("TzhaarTouristGuide", 13244, &[13244], Bookcase, Given("Tzhaar Tourist Guide"), 67, Some("TOKTZ_KET_DILL")),
    st("VarmensNotes", 4616, &[4616], Bookcase, Given("Notes from Varmen's Expedition to Uzer"), 68, Some("THE_GOLEM")),
    st("WitchesDiary", 2408, &[2408], Bookcase, Given("Witch's Diary"), 69, Some("WITCHS_HOUSE")),
    st("YewnocksNotes", 11750, &[11750], Bookcase, Given("Yewnock's Notes on Crystals"), 70, Some("THE_PATH_OF_GLOUPHRIE")),
    st("LegendsCape", 1052, &[1052], CapeRack, Given("Legends cape"), -1, None),
    st("ObsidianCape", 6568, &[6568], CapeRack, Item, -1, None),
    st("FireCape", 6570, &[6570], CapeRack, Item, -1, None),
    st("TeamCape", 10638, &[4315, 4317, 4319, 4321, 4323, 4325, 4327, 4329, 4331, 4333, 4335, 4337, 4339, 4341, 4343, 4345, 4347, 4349, 4351, 4353, 4355, 4357, 4359, 4361, 4363, 4365, 4367, 4369, 4371, 4373, 4375, 4377, 4379, 4381, 4383, 4385, 4387, 4389, 4391, 4393, 4395, 4397, 4399, 4401, 4403, 4405, 4407, 4409, 4411, 4413], CapeRack, Given("Wilderness cape"), -1, None),
    st("GodCape", 2413, &[2413, 2412, 2414], CapeRack, Given("God cape"), -1, None),
    st("AttackCape", 10639, &[9747, 9749, 9748], CapeRackSkill, Item, -1, None),
    st("DefenceCape", 10641, &[9753, 9754, 9755], CapeRackSkill, Item, -1, None),
    st("StrengthCape", 10640, &[9750, 9751, 9752], CapeRackSkill, Item, -1, None),
    st("HitpointsCape", 10647, &[9768, 9769, 9770], CapeRackSkill, Item, -1, None),
    st("AgilityCape", 10648, &[9771, 9772, 9773], CapeRackSkill, Item, -1, None),
    st("CookingCape", 10658, &[9801, 9802, 9803], CapeRackSkill, Item, -1, None),
    st("ConstructionCape", 10654, &[9789, 9790, 9791], CapeRackSkill, Given("Construction cape"), -1, None),
    st("CraftingCape", 10651, &[9780, 9781, 9782], CapeRackSkill, Item, -1, None),
    st("FarmingCape", 10661, &[9810, 9811, 9812], CapeRackSkill, Item, -1, None),
    st("FiremakingCape", 10659, &[9804, 9805, 9806], CapeRackSkill, Item, -1, None),
    st("FishingCape", 10657, &[9798, 9799, 9800], CapeRackSkill, Item, -1, None),
    st("FletchingCape", 10652, &[9783, 9784, 9785], CapeRackSkill, Item, -1, None),
    st("HerbloreCape", 10649, &[9774, 9775, 9776], CapeRackSkill, Item, -1, None),
    st("MagicCape", 10644, &[9762, 9763, 9764], CapeRackSkill, Item, -1, None),
    st("MiningCape", 10655, &[9792, 9793, 9794], CapeRackSkill, Item, -1, None),
    st("PrayerCape", 10643, &[9759, 9760, 9761], CapeRackSkill, Item, -1, None),
    st("RangingCape", 10642, &[9756, 9757, 9758], CapeRackSkill, Item, -1, None),
    st("RunecraftCape", 10645, &[9765, 9766, 9767], CapeRackSkill, Given("Runecrafting cape"), -1, None),
    st("SlayerCape", 10653, &[9786, 9787, 9788], CapeRackSkill, Item, -1, None),
    st("SmithingCape", 10656, &[9795, 9796, 9797], CapeRackSkill, Item, -1, None),
    st("ThievingCape", 10650, &[9777, 9778, 9779], CapeRackSkill, Item, -1, None),
    st("WoodcuttingCape", 10660, &[9807, 9808, 9809], CapeRackSkill, Item, -1, None),
    st("HunterCape", 10646, &[9948, 9949, 9950], CapeRackSkill, Item, -1, None),
    st("QuestCape", 10662, &[9813, 9814], CapeRackSkill, Item, -1, None),
    st("SummoningCape", 12524, &[12169, 12170, 12171], CapeRackSkill, Item, -1, None),
    st("SpottedCape", 10663, &[10069], CapeRack, Given("Spotted hunting cape"), -1, None),
    st("SpottierCape", 10664, &[10071], CapeRack, Given("Spottier hunting cape"), -1, None),
    st("MimeCostume", 10629, &[3057, 3058, 3059, 3060, 3061], FancyDress, Given("Mime Costume"), -1, None),
    st("RoyalFrogCostume", 10630, &[6184, 6185, 6186, 6187], FancyDress, Given("Royal frog costume"), -1, None),
    st("FrogMask", 10721, &[6188], FancyDress, Item, -1, None),
    st("ZombieOutfit", 10631, &[7594, 7592, 7593, 7595, 7596], FancyDress, Given("Zombie Outfit"), -1, None),
    st("CamoOutfit", 10632, &[6656, 6654, 6655], FancyDress, Given("Camo outfit"), -1, None),
    st("LederhosenOutfit", 10633, &[6180, 6181, 6182], FancyDress, Given("Lederhosen outfit"), -1, None),
    st("ShadeRobes", 10634, &[546, 548], FancyDress, Given("Shade robes"), -1, None),
    st("BunnyEars", 10734, &[1037], ToyBox, Item, -1, None),
    st("Scythe", 10735, &[1419], ToyBox, Item, -1, None),
    st("YoYo", 10733, &[4079], ToyBox, Item, -1, None),
    st("RubberChicken", 10732, &[4566], ToyBox, Item, -1, None),
    st("ZombieHead", 10731, &[6722], ToyBox, Item, -1, None),
    st("EasterRing", 10729, &[7927], ToyBox, Item, -1, None),
    st("BobbleHat", 9815, &[6856], ToyBox, Item, -1, None),
    st("BobbleScarf", 9816, &[6857], ToyBox, Item, -1, None),
    st("JesterHat", 6858, &[6858], ToyBox, Item, -1, None),
    st("JesterScarf", 6859, &[6859], ToyBox, Item, -1, None),
    st("TriJesterHat", 6860, &[6860], ToyBox, Item, -1, None),
    st("TriJesterScarf", 6861, &[6861], ToyBox, Item, -1, None),
    st("WoollyHat", 6862, &[6862], ToyBox, Item, -1, None),
    st("WoollyScarf", 6863, &[6863], ToyBox, Item, -1, None),
    st("Marionette", 10730, &[6865, 6866, 6867], ToyBox, Item, -1, None),
    st("JackLanternMask", 10723, &[9920], ToyBox, Item, -1, None),
    st("SkeletonBoots", 10724, &[9921], ToyBox, Item, -1, None),
    st("SkeletonGloves", 10725, &[9922], ToyBox, Item, -1, None),
    st("SkeletonLeggings", 10726, &[9923], ToyBox, Item, -1, None),
    st("SkeletonShirt", 10727, &[9924], ToyBox, Item, -1, None),
    st("SkeletonMask", 10728, &[9925], ToyBox, Item, -1, None),
    st("ReindeerHat", 10722, &[10507], ToyBox, Item, -1, None),
    st("WintumberTree", 10508, &[10508], ToyBox, Item, -1, None),
    st("ChickenFeet", 11019, &[11019], ToyBox, Item, -1, None),
    st("ChickenLegs", 11022, &[11022], ToyBox, Item, -1, None),
    st("ChickenWings", 11020, &[11020], ToyBox, Item, -1, None),
    st("ChickenHead", 11021, &[11021], ToyBox, Item, -1, None),
    st("GrimReaperHood", 11789, &[11789], ToyBox, Item, -1, None),
    st("SnowGlobe", 11949, &[11949], ToyBox, Item, -1, None),
    st("ChocaticeCape", 12634, &[12645], ToyBox, Item, -1, None),
    st("WarlockTop", 14076, &[14076, 14078], ToyBox, Item, -1, None),
    st("WarlockLegs", 14077, &[14077, 14079], ToyBox, Item, -1, None),
    st("WarlockCloak", 14081, &[14081, 14088], ToyBox, Item, -1, None),
    st("SantaCostumeTop", 14595, &[14595, 14600], ToyBox, Item, -1, None),
    st("SantaCostumeLegs", 14603, &[14603, 14604], ToyBox, Item, -1, None),
    st("SantaCostumeGloves", 14602, &[14602], ToyBox, Item, -1, None),
    st("SantaCostumeBoots", 14605, &[14605], ToyBox, Item, -1, None),
    st("IceAmulet", 14596, &[14596], ToyBox, Item, -1, None),
    st("Cornucopia", 14570, &[14537], ToyBox, Item, -1, None),
    st("TrimmedBlackArmour", 10690, &[2587, 2583, 2585, 2589, 3472], TreasureChestLow, Given("Trimmed black armour"), -1, None),
    st("GoldTrimmedBlackArmour", 10691, &[2595, 2591, 2593, 2597, 3473], TreasureChestLow, Given("Gold-trimmed black armour"), -1, None),
    st("BlackHeraldicH1", 10699, &[10306], TreasureChestLow, Given("Black heraldic helm"), -1, None),
    st("BlackHeraldicH2", 10700, &[10308], TreasureChestLow, Given("Black heraldic helm"), -1, None),
    st("BlackHeraldicH3", 10701, &[10310], TreasureChestLow, Given("Black heraldic helm"), -1, None),
    st("BlackHeraldicH4", 10702, &[10312], TreasureChestLow, Given("Black heraldic helm"), -1, None),
    st("BlackHeraldicH5", 10703, &[10314], TreasureChestLow, Given("Black heraldic helm"), -1, None),
    st("BlackHeraldicKiteshieldH1", 10665, &[7332], TreasureChestLow, Given("Black heraldic kiteshield"), -1, None),
    st("BlackHeraldicKiteshieldH2", 10668, &[7338], TreasureChestLow, Given("Black heraldic kiteshield"), -1, None),
    st("BlackHeraldicKiteshieldH3", 10671, &[7344], TreasureChestLow, Given("Black heraldic kiteshield"), -1, None),
    st("BlackHeraldicKiteshieldH4", 10674, &[7350], TreasureChestLow, Given("Black heraldic kiteshield"), -1, None),
    st("BlackHeraldicKiteshieldH5", 10677, &[7356], TreasureChestLow, Given("Black heraldic kiteshield"), -1, None),
    st("TrimmedStuddedArmour", 10681, &[7364, 7368], TreasureChestLow, Given("Fur-trimmed studded leather"), -1, None),
    st("GoldTrimmedStuddedArmour", 10680, &[7362, 7366], TreasureChestLow, Given("Gold-trimmed studded leather"), -1, None),
    st("TrimmedWizardRobes", 10687, &[7396, 7392, 7388], TreasureChestLow, Given("Trimmed wizard's robes"), -1, None),
    st("GoldTrimmedWizardRobes", 10686, &[7394, 7390, 7386], TreasureChestLow, Given("Gold-trimmed wizard's robes"), -1, None),
    st("WizardBoots", 10689, &[2579], TreasureChestLow, Item, -1, None),
    st("TrimmedAmuletOfMagic", 10738, &[10366], TreasureChestLow, Given("Trimmed amulet of magic"), -1, None),
    st("HighwaymanMask", 10692, &[2631], TreasureChestLow, Item, -1, None),
    st("Pantaloons", 10744, &[10396], TreasureChestLow, Item, -1, None),
    st("PowderedWig", 10740, &[10392], TreasureChestLow, Item, -1, None),
    st("FlaredTrousers", 10742, &[10394], TreasureChestLow, Item, -1, None),
    st("SleepingCap", 10746, &[10398], TreasureChestLow, Item, -1, None),
    st("BlackBeret", 10694, &[2635], TreasureChestLow, Item, -1, None),
    st("WhiteBeret", 10695, &[2637], TreasureChestLow, Item, -1, None),
    st("BlueBeret", 10693, &[2633], TreasureChestLow, Item, -1, None),
    st("BobTheCatShirt", 10714, &[10316], TreasureChestLow, Given("Bob the Cat shirt (red)"), -1, None),
    st("BobTheCatShirt1", 10715, &[10318], TreasureChestLow, Given("Bob the Cat shirt (blue)"), -1, None),
    st("BobTheCatShirt2", 10716, &[10320], TreasureChestLow, Given("Bob the Cat shirt (green)"), -1, None),
    st("BobTheCatShirt3", 10717, &[10322], TreasureChestLow, Given("Bob the Cat shirt (black)"), -1, None),
    st("BobTheCatShirt4", 10718, &[10324], TreasureChestLow, Given("Bob the Cat shirt (purple)"), -1, None),
    st("RedElegant", 10750, &[10404, 10406, 10424, 10426], TreasureChestLow, Given("Elegant clothes (red)"), -1, None),
    st("BlueElegant", 10752, &[10408, 10410, 10428, 10430], TreasureChestLow, Given("Elegant clothes (blue)"), -1, None),
    st("GreenElegant", 10754, &[10412, 10414, 10432, 10434], TreasureChestLow, Given("Elegant clothes (green)"), -1, None),
    st("BeretAndMask", 11278, &[11282], TreasureChestLow, Item, -1, None),
    st("BlackCane", 13163, &[13095], TreasureChestLow, Item, -1, None),
    st("SpikedHelmet", 13168, &[13105], TreasureChestLow, Item, -1, None),
    st("TrimmedAdamantiteArmour", 10697, &[2605, 2599, 2601, 2603, 3474], TreasureChestMed, Given("Trimmed adamantite armour"), -1, None),
    st("GoldTrimmedAdamantiteArmour", 10698, &[2613, 2607, 2609, 2611, 3475], TreasureChestMed, Given("Gold-trimmed adamantite armour"), -1, None),
    st("AdamantHeraldicH1", 10709, &[10296], TreasureChestMed, Given("Adamant heraldic helm"), -1, None),
    st("AdamantHeraldicH2", 10710, &[10298], TreasureChestMed, Given("Adamant heraldic helm"), -1, None),
    st("AdamantHeraldicH3", 10711, &[10300], TreasureChestMed, Given("Adamant heraldic helm"), -1, None),
    st("AdamantHeraldicH4", 10712, &[10302], TreasureChestMed, Given("Adamant heraldic helm"), -1, None),
    st("AdamantHeraldicH5", 10713, &[10304], TreasureChestMed, Given("Adamant heraldic helm"), -1, None),
    st("AdamantKiteshieldH1", 10666, &[7334], TreasureChestMed, Given("Adamant heraldic kiteshield"), -1, None),
    st("AdamantKiteshieldH2", 10669, &[7340], TreasureChestMed, Given("Adamant heraldic kiteshield"), -1, None),
    st("AdamantKiteshieldH3", 10672, &[7346], TreasureChestMed, Given("Adamant heraldic kiteshield"), -1, None),
    st("AdamantKiteshieldH4", 10675, &[7352], TreasureChestMed, Given("Adamant heraldic kiteshield"), -1, None),
    st("AdamantKiteshieldH5", 10678, &[7358], TreasureChestMed, Given("Adamant heraldic kiteshield"), -1, None),
    st("TrimmedGreenDhide", 10683, &[7372, 7380], TreasureChestMed, Given("Trimmed green dragonhide armour"), -1, None),
    st("GoldTrimmedGreenDhide", 10682, &[7370, 7378], TreasureChestMed, Given("Gold-trimmed green dragonhide armour"), -1, None),
    st("RangerBoots", 10696, &[2577], TreasureChestMed, Item, -1, None),
    st("TrimmedAmuletOfStrength", 10736, &[10364], TreasureChestMed, Given("Trimmed amulet of strength"), -1, None),
    st("RedHeadband", 10768, &[2645], TreasureChestMed, Item, -1, None),
    st("BlackHeadband", 10770, &[2647], TreasureChestMed, Item, -1, None),
    st("BrownHeadband", 10772, &[2649], TreasureChestMed, Item, -1, None),
    st("RedBoater", 10758, &[7319], TreasureChestMed, Given("Red straw boater"), -1, None),
    st("OrangeBoater", 10760, &[7321], TreasureChestMed, Given("Orange straw boater"), -1, None),
    st("GreenBoater", 10762, &[7323], TreasureChestMed, Given("Green straw boater"), -1, None),
    st("BlueBoater", 10764, &[7325], TreasureChestMed, Given("Blue straw boater"), -1, None),
    st("BlackBoater", 10766, &[7327], TreasureChestMed, Given("Black straw boater"), -1, None),
    st("BlackElegant", 10748, &[10400, 10402, 10420, 10422], TreasureChestMed, Given("Elegant clothes (black)"), -1, None),
    st("PurpleElegant", 10756, &[10436, 10438], TreasureChestMed, Given("Elegant clothes (purple)"), -1, None),
    st("AdamantCane", 13164, &[13097], TreasureChestMed, Item, -1, None),
    st("SheepMask", 13169, &[13107], TreasureChestMed, Item, -1, None),
    st("BatMask", 13171, &[13111], TreasureChestMed, Item, -1, None),
    st("WolfMask", 13173, &[13115], TreasureChestMed, Item, -1, None),
    st("PenguinMask", 13170, &[13109], TreasureChestMed, Item, -1, None),
    st("CatMask", 13172, &[13113], TreasureChestMed, Item, -1, None),
    st("PithHelmet", 13167, &[13103], TreasureChestMed, Item, -1, None),
    st("TrimmedRuneArmour", 10800, &[2627, 2623, 2625, 2629, 3477], TreasureChestHigh, Given("Trimmed rune armour"), -1, None),
    st("GoldTrimmedRuneArmour", 10798, &[2619, 2615, 2617, 2621, 3476], TreasureChestHigh, Given("Gold-trimmed rune armour"), -1, None),
    st("GildedArmour", 10782, &[3486, 3481, 3483, 3488, 3485], TreasureChestHigh, Given("Gold-plated rune armour"), -1, None),
    st("RuneHelmH1", 10704, &[10286], TreasureChestHigh, Given("Rune heraldic helm"), -1, None),
    st("RuneHelmH2", 10705, &[10288], TreasureChestHigh, Given("Rune heraldic helm"), -1, None),
    st("RuneHelmH3", 10706, &[10290], TreasureChestHigh, Given("Rune heraldic helm"), -1, None),
    st("RuneHelmH4", 10707, &[10292], TreasureChestHigh, Given("Rune heraldic helm"), -1, None),
    st("RuneHelmH5", 10708, &[10294], TreasureChestHigh, Given("Rune heraldic helm"), -1, None),
    st("RuneShieldH1", 10667, &[7336], TreasureChestHigh, Given("Rune heraldic kiteshield"), -1, None),
    st("RuneShieldH2", 10670, &[7342], TreasureChestHigh, Given("Rune heraldic kiteshield"), -1, None),
    st("RuneShieldH3", 10673, &[7348], TreasureChestHigh, Given("Rune heraldic kiteshield"), -1, None),
    st("RuneShieldH4", 10676, &[7354], TreasureChestHigh, Given("Rune heraldic kiteshield"), -1, None),
    st("RuneShieldH5", 10679, &[7360], TreasureChestHigh, Given("Rune heraldic kiteshield"), -1, None),
    st("ZamorakRuneArmour", 10776, &[2657, 2653, 2655, 2659, 3478], TreasureChestHigh, Given("Zamorak rune armour"), -1, None),
    st("SaradominRuneArmour", 10778, &[2665, 2661, 2663, 2667, 3479], TreasureChestHigh, Given("Saradomin rune armour"), -1, None),
    st("GuthixRuneArmour", 10780, &[2673, 2669, 2671, 2675, 3480], TreasureChestHigh, Given("Guthix rune armour"), -1, None),
    st("TrimmedBlueDhide", 10685, &[7376, 7384], TreasureChestHigh, Given("Trimmed blue dragonhide armour"), -1, None),
    st("GoldTrimmedBlueDhide", 10684, &[7374, 7382], TreasureChestHigh, Given("Gold-trimmed blue dragonhide armour"), -1, None),
    st("SaradominBlessedDhide", 10792, &[10386, 10388, 10384, 10390], TreasureChestHigh, Given("Saradomin blessed dragonhide"), -1, None),
    st("GuthixBlessedDhide", 10794, &[10378, 10380, 10376, 10382], TreasureChestHigh, Given("Guthix blessed dragonhide"), -1, None),
    st("ZamorakBlessedDhide", 10790, &[10370, 10372, 10368, 10374], TreasureChestHigh, Given("Zamorak blessed dragonhide"), -1, None),
    st("RobinHoodHat", 10796, &[2581], TreasureChestHigh, Item, -1, None),
    st("EnchantedRobes", 10688, &[7400, 7399, 7398], TreasureChestHigh, Given("Enchanted robes"), -1, None),
    st("SaradominVestments", 10784, &[10452, 10458, 10464, 10470, 10446, 10440], TreasureChestHigh, Given("Saradomin vestments"), -1, None),
    st("ZamorakVestments", 10786, &[10456, 10460, 10468, 10474, 10450, 10444], TreasureChestHigh, Given("Zamorak vestments"), -1, None),
    st("GuthixVestments", 10788, &[10454, 10462, 10466, 10472, 10448, 10442], TreasureChestHigh, Given("Guthix vestments"), -1, None),
    st("TrimmedAmuletOfGlory", 10719, &[10362], TreasureChestHigh, Given("Trimmed amulet of glory"), -1, None),
    st("PiratesHat", 10774, &[2651], TreasureChestHigh, Item, -1, None),
    st("CavalierMask", 11277, &[11280], TreasureChestHigh, Item, -1, None),
    st("DarkCavalier", 10804, &[2641], TreasureChestHigh, Given("Dark brown cavalier"), -1, None),
    st("TanCavalier", 10802, &[2639], TreasureChestHigh, Item, -1, None),
    st("BlackCavalier", 10806, &[2643], TreasureChestHigh, Item, -1, None),
    st("RuneCane", 13165, &[13099], TreasureChestHigh, Item, -1, None),
    st("TopHat", 13166, &[13101], TreasureChestHigh, Item, -1, None),
    st("MysticBlueSet", 10601, &[4089, 4091, 4093, 4095, 4097], MagicWardrobe, Given("Mystic robes"), -1, None),
    st("MysticDarkSet", 10602, &[4099, 4101, 4103, 4105, 4107], MagicWardrobe, Given("Dark mystic robes"), -1, None),
    st("MysticLightSet", 10603, &[4109, 4111, 4113, 4115, 4117], MagicWardrobe, Given("Light mystic robes"), -1, None),
    st("SkeletalSet", 10604, &[6137, 6139, 6141, 6153, 6147], MagicWardrobe, Given("Skeletal"), -1, None),
    st("InfinitySet", 10605, &[6918, 6916, 6924, 6922, 6920], MagicWardrobe, Given("Infinity robes"), -1, None),
    st("SplitbarkSet", 10606, &[3385, 3387, 3389, 3391, 3393], MagicWardrobe, Given("Splitbark armour"), -1, None),
    st("GhostlySet", 10607, &[6107, 6108, 6109, 6110, 6106, 6111], MagicWardrobe, Given("Ghostly robes"), -1, None),
    st("MoonclanSet", 10608, &[9068, 9070, 9071, 9072, 9073], MagicWardrobe, Given("Moonclan robes"), -1, None),
    st("LunarSet", 10609, &[9096, 9097, 9098, 9099, 9100, 9101, 9102, 9104], MagicWardrobe, Given("Lunar robes"), -1, None),
    st("RunecrafterYellow", 13656, &[13615, 13614, 13617], MagicWardrobe, Given("Runecrafter robes (yellow)"), -1, None),
    st("RunecrafterGreen", 13657, &[13620, 13619, 13622], MagicWardrobe, Given("Runecrafter robes (green)"), -1, None),
    st("RunecrafterBlue", 13658, &[13625, 13624, 13627], MagicWardrobe, Given("Runecrafter robes (blue)"), -1, None),
    st("DagonHaiSet", 14497, &[14499, 14497, 14501], MagicWardrobe, Given("Dagon'Hai Robes"), -1, None),
    st("DecorativeArmour", 10610, &[4069, 4068, 4070, 4071, 4072, 4504, 4503, 4505, 4506, 4507, 4509, 4508, 4510, 4511, 4512], ArmourCase, Given("Castlewars armour"), -1, None),
    st("VoidKnightArmour", 10611, &[8839, 8840, 8842], ArmourCase, Given("Void Knight armour"), -1, None),
    st("RogueArmour", 10612, &[5554, 5553, 5555], ArmourCase, Given("Rogue armour"), -1, None),
    st("SpinedArmour", 10614, &[6131, 6133, 6135, 6143, 6149], ArmourCase, Given("Spined armour"), -1, None),
    st("RockshellArmour", 10613, &[6128, 6129, 6130, 6145, 6151], ArmourCase, Given("Rockshell armour"), -1, None),
    st("TribalMaskP", 10615, &[6335], ArmourCase, Given("Broodoo mask (poison)"), -1, None),
    st("TribalMaskD", 10616, &[6337], ArmourCase, Given("Broodoo mask (disease)"), -1, None),
    st("TribalMaskC", 10617, &[6339], ArmourCase, Given("Broodoo mask (combat)"), -1, None),
    st("WhiteKnightArmour", 10618, &[6617, 6623, 6625, 6627], ArmourCase, Given("White knight armour"), -1, None),
    st("TempleKnightInitiateArmour", 10619, &[5574, 5575, 5576], ArmourCase, Given("Temple Knight initiate armour"), -1, None),
    st("TempleKnightProselyteArmour", 10620, &[9672, 9674, 9676, 9678], ArmourCase, Given("Temple Knight proselyte armour"), -1, None),
    st("MournerGear", 10621, &[6065, 6066, 6069, 6070], ArmourCase, Given("Mourner gear"), -1, None),
    st("GraahkHunterGear", 10624, &[10049, 10047, 10051], ArmourCase, Given("Graahk hunter gear"), -1, None),
    st("LarupiaHunterGear", 10623, &[10043, 10041, 10045], ArmourCase, Given("Larupia hunter gear"), -1, None),
    st("KyattHunterGear", 10622, &[10037, 10035, 10039], ArmourCase, Given("Kyatt hunter gear"), -1, None),
    st("PolarCamouflageGear", 10628, &[10628, 10067], ArmourCase, Given("Polar camouflage gear"), -1, None),
    st("JungleCamouflageGear", 10626, &[10057, 10059], ArmourCase, Given("Jungle camouflage gear"), -1, None),
    st("WoodCamouflageGear", 10625, &[10053, 10055], ArmourCase, Given("Wood camouflage gear"), -1, None),
    st("DesertCamouflageGear", 10627, &[10061, 10063], ArmourCase, Given("Desert camouflage gear"), -1, None),
    st("BuildersCostume", 10863, &[10863, 10864, 10865], ArmourCase, Given("Builder's costume"), -1, None),
    st("LumberjackCostume", 10945, &[10939, 10940, 10941], ArmourCase, Given("Lumberjack costume"), -1, None),
    st("BomberJacketCostume", 11135, &[9944, 9945], ArmourCase, Given("Bomber jacket costume"), -1, None),
    st("HAMRobes", 11274, &[4298, 4300, 4302, 4304, 4306, 4310, 4308], ArmourCase, Given("H.A.M. robes"), -1, None),
    st("VoidMelee", 11676, &[11665], ArmourCase, Given("Void melee helm"), -1, None),
    st("VoidRanger", 11675, &[11664], ArmourCase, Given("Void ranger helm"), -1, None),
    st("VoidMage", 11674, &[11663], ArmourCase, Given("Void mage helm"), -1, None),
    st("BlackNaval", 13185, &[8956, 8995, 8963], ArmourCase, Given("Black naval costume"), -1, None),
    st("RedNaval", 13183, &[8961, 8954, 8993], ArmourCase, Given("Red naval costume"), -1, None),
    st("BlueNaval", 13181, &[8959, 8952, 8991], ArmourCase, Given("Blue naval costume"), -1, None),
    st("BrownNaval", 13184, &[8962, 8955, 8994], ArmourCase, Given("Brown naval costume"), -1, None),
    st("GreenNaval", 13182, &[8960, 8953, 8992], ArmourCase, Given("Green naval costume"), -1, None),
    st("GreyNaval", 13187, &[8965, 8958, 8997], ArmourCase, Given("Grey naval costume"), -1, None),
    st("PurpleNaval", 13186, &[8964, 8957, 8996], ArmourCase, Given("Purple naval costume"), -1, None),
    st("EliteBlackArmour", 14492, &[14494, 14492, 14490], ArmourCase, Given("Elite Black Armour"), -1, None),
    ]
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storables_as_the_enum() {
        assert_eq!(STORABLES.len(), 300);
        let count = |f| STORABLES.iter().filter(|s| s.family == f).count();
        assert_eq!(count(Family::Bookcase), 71);
        assert_eq!(count(Family::ToyBox), 39);
        let team = STORABLES.iter().find(|s| s.name == "TeamCape").unwrap();
        assert_eq!(team.take.len(), 50);
        assert_eq!((team.take[0], team.take[49]), (4315, 4413));
        let bits: Vec<i32> = STORABLES
            .iter()
            .map(|s| s.bit)
            .filter(|b| *b >= 0)
            .collect();
        assert_eq!(bits, (0..=70).collect::<Vec<_>>());
    }

    #[test]
    fn pages_of_twenty_nine() {
        let all: Vec<&Storable> = STORABLES.iter().collect();
        let first = slots(&all, 0);
        assert!(matches!(first[29], Slot::More));
        let second = slots(&all, 1);
        assert!(matches!(second[29], Slot::More));
        let few = &all[..30];
        let last = slots(few, 1);
        assert!(matches!(last[0], Slot::Item(_)));
        assert!(matches!(last[1], Slot::Back));
    }

    #[test]
    fn the_bits_span_two_longs() {
        let b = set_bit(set_bit((0, 0), 34), 70);
        assert_eq!(b, (1 << 34, 1 << 6));
        assert!(is_bit_set(b, 34) && is_bit_set(b, 70) && !is_bit_set(b, 6));
    }
}
