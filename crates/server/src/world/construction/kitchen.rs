//! The kitchen's furniture: LarderListener and ShelfListener ("Search" on
//! the larders and shelves: AbstractContainer, a DialogueFile that pages the
//! container's items four at a time with a "More" topic and gives the one
//! picked), BeerBarrelInteraction (a beer glass used on a barrel) and
//! StoveInteraction (a full kettle used on a stove: the boiling form, the
//! "kettle_boiled" attribute and a SOFT script of `secondsToTicks(10)`;
//! "take-kettle" on a stove holding one).
//!
//! Checked by fixtures/construction-house (cases flagged `kitchen`).
use super::{
    Result,
    chapel::Chapel,
    workshop::{self, Next, Script, Workshop},
};
use crate::world::doors::Handle as Scenery;

pub const BARREL_CLASS: &str =
    "content.global.skill.construction.decoration.kitchen.BeerBarrelInteraction";
pub const LARDER_CLASS: &str =
    "content.global.skill.construction.decoration.kitchen.LarderListener";
pub const SHELF_CLASS: &str = "content.global.skill.construction.decoration.kitchen.ShelfListener";
pub const STOVE_CLASS: &str =
    "content.global.skill.construction.decoration.kitchen.StoveInteraction";
pub const LARDER_DIALOGUE_CLASS: &str =
    "content.global.skill.construction.decoration.kitchen.LarderListener$LarderDialogue";
pub const SHELF_DIALOGUE_CLASS: &str =
    "content.global.skill.construction.decoration.kitchen.ShelfListener$ShelfDialogue";

/// Items.BEER_GLASS_7742, FULL_KETTLE_7690, HOT_KETTLE_7691.
pub const BEER_GLASS: i32 = 7742;
pub const FULL_KETTLE: i32 = 7690;
pub const HOT_KETTLE: i32 = 7691;
/// StoveInteraction.kettleBoiled.
pub const KETTLE_BOILED: &str = "kettle_boiled";
/// `secondsToTicks(10)`: 10000 ms over 600.
pub const BOIL_TICKS: i32 = 10_000 / 600;

/// BeerBarrelInteraction.barrelMap.
pub const BARRELS: [(i32, i32); 6] = [
    (13568, 7740),
    (13569, 7752),
    (13570, 7744),
    (13571, 7746),
    (13572, 7748),
    (13573, 7754),
];
/// StoveInteraction.valid_stoves, in_progress_stoves, stoves_with_kettle.
pub const VALID_STOVES: [i32; 6] = [13529, 13531, 13533, 13536, 13539, 13542];
pub const IN_PROGRESS_STOVES: [i32; 6] = [13530, 13532, 13534, 13537, 13541, 13544];
pub const STOVES_WITH_KETTLE: [i32; 6] = [13530, 13532, 13535, 13538, 13540, 13543];
/// The two fire pits, whose boiling form is already their kettle form.
const FIREPITS: [i32; 2] = [13529, 13531];
/// The larders and the shelves.
pub const LARDERS: [i32; 3] = [13565, 13566, 13567];
pub const SHELVES: [i32; 7] = [13545, 13546, 13547, 13548, 13549, 13550, 13551];
/// AbstractContainer.itemsPerPage.
const PER_PAGE: usize = 4;

type Items = Vec<(&'static str, i32)>;

/// The cup and teapot upgrade of ShelfListener's `map`s.
fn upgraded(items: &Items, swaps: &[(&str, &'static str, i32)]) -> Items {
    items
        .iter()
        .map(|&(name, id)| {
            swaps
                .iter()
                .find(|(from, _, _)| *from == name)
                .map_or((name, id), |&(_, to, new)| (to, new))
        })
        .collect()
}

fn plus(mut items: Items, more: &[(&'static str, i32)]) -> Items {
    items.extend_from_slice(more);
    items
}

/// LarderListener.larders and ShelfListener.shelves: the container's items
/// (name, item id) in their order, if `id` is one.
pub fn items(id: i32) -> Option<Items> {
    let wooden_larder = vec![("Tea Leaves", 7738), ("Bucket of Milk", 1927)];
    let oak_larder = plus(
        wooden_larder.clone(),
        &[("Eggs", 1944), ("Pot of Flour", 1933)],
    );
    let teak_larder = plus(
        oak_larder.clone(),
        &[
            ("Potatoes", 1942),
            ("Garlic", 1550),
            ("Onions", 1957),
            ("Cheese", 1985),
        ],
    );
    let cup = [("Cup", "Porcelain cup", 7732), ("Teapot", "Teapot", 7714)];
    let wood_1 = vec![("Kettle", 7688), ("Teapot", 7702), ("Cup", 7728)];
    let wood_2 = plus(wood_1.clone(), &[("Beer glass", BEER_GLASS)]);
    let wood_3 = plus(upgraded(&wood_2, &cup), &[("Cake tin", 1887)]);
    let oak_1 = plus(wood_2.clone(), &[("Cake tin", 1887), ("Bowl", 1923)]);
    let oak_2 = plus(upgraded(&oak_1, &cup), &[("Pie dish", 2313)]);
    let teak_1 = plus(oak_2.clone(), &[("Pot", 1931)]);
    let teak_2 = plus(
        upgraded(
            &teak_1,
            &[
                ("Porcelain cup", "Porcelain cup", 7735),
                ("Teapot", "Teapot", 7726),
            ],
        ),
        &[("Chef's Hat", 1949)],
    );
    Some(match id {
        13565 => wooden_larder,
        13566 => oak_larder,
        13567 => teak_larder,
        13545 => wood_1,
        13546 => wood_2,
        13547 => wood_3,
        13548 => oak_1,
        13549 => oak_2,
        13550 => teak_1,
        13551 => teak_2,
        _ => return None,
    })
}

/// The container's name in AbstractContainer's message.
pub fn container_name(id: i32) -> &'static str {
    if LARDERS.contains(&id) {
        "larder"
    } else {
        "shelf"
    }
}

/// The class of the DialogueFile a container opens.
pub fn dialogue_class(id: i32) -> &'static str {
    if LARDERS.contains(&id) {
        LARDER_DIALOGUE_CLASS
    } else {
        SHELF_DIALOGUE_CLASS
    }
}

/// The services of the kitchen beyond the workshop's and the chapel's
/// (`add_item`: `addItem(player, id)`).
pub trait Kitchen: Workshop + Chapel {
    /// The scenery's `getName()` (its definition's name).
    fn scenery_name(&mut self, id: i32) -> Result<String>;
    /// `openDialogue(player, LarderDialogue(id))` or `ShelfDialogue(id)`.
    fn open_container(&mut self, player: &Self::P, id: i32) -> Result<()>;
}

/// The open AbstractContainer: its player's inventory, the file's stage and
/// the interpreter's topics.
pub trait ContainerFile {
    type P;
    fn free_slots(&mut self, player: &Self::P) -> Result<i32>;
    fn add_item(&mut self, player: &Self::P, id: i32) -> Result<bool>;
    /// ContentAPI `sendDialogue(player, text)` (its lines split).
    fn send_dialogue(&mut self, player: &Self::P, text: &str) -> Result<()>;
    fn stage(&mut self) -> Result<i32>;
    fn set_stage(&mut self, stage: i32) -> Result<()>;
    /// `showTopics(*topics)`: every topic skips the player's line.
    fn show_topics(&mut self, topics: &[(&str, i32)]) -> Result<()>;
    /// `end()`.
    fn end(&mut self) -> Result<()>;
}

/// The four listeners' `on` registrations: (class, object, option).
pub fn registrations() -> Vec<(&'static str, i32, &'static str)> {
    let mut out: Vec<_> = LARDERS
        .iter()
        .map(|&id| (LARDER_CLASS, id, "Search"))
        .chain(SHELVES.iter().map(|&id| (SHELF_CLASS, id, "Search")))
        .collect();
    out.extend(
        STOVES_WITH_KETTLE
            .iter()
            .map(|&id| (STOVE_CLASS, id, "take-kettle")),
    );
    out
}

/// LarderListener's and ShelfListener's "Search".
pub fn search<H: Kitchen>(host: &mut H, player: &H::P, object: &Scenery) -> Result<bool> {
    let id = object.read().id;
    host.open_container(player, id)?;
    Ok(true)
}

/// BeerBarrelInteraction's `onUseWith`.
pub fn fill_glass<H: Kitchen>(
    host: &mut H,
    player: &H::P,
    used: i32,
    barrel: &Scenery,
) -> Result<bool> {
    let id = barrel.read().id;
    let name = host.scenery_name(id)?;
    let drink = format!("{}.", name.to_lowercase().replace("barrel", "").trim());
    if host.remove(player, used, 1)? {
        host.message(player, &format!("You fill up your glass with {drink}"))?;
        let filled = BARRELS
            .iter()
            .find(|(b, _)| *b == id)
            .ok_or(super::Error::Null)?
            .1;
        Chapel::add_item(host, player, filled)?;
    }
    Ok(true)
}

/// StoveInteraction's `onUseWith` of the full kettle.
pub fn place_kettle<H: Kitchen>(
    host: &mut H,
    player: &H::P,
    used: i32,
    stove: &Scenery,
) -> Result<bool> {
    let id = stove.read().id;
    let index = VALID_STOVES
        .iter()
        .position(|s| *s == id)
        .ok_or(super::Error::Index)?;
    if host.remove(player, used, 1)? {
        workshop::replace_scenery(host, stove, IN_PROGRESS_STOVES[index])?;
        host.message(player, "You place the kettle over the fire.")?;
        host.set_int_attribute(player, KETTLE_BOILED, 1)?;
        host.queue(
            player,
            Script::Kettle {
                stove: stove.clone(),
                index,
            },
        )?;
    }
    Ok(true)
}

/// The kettle's queued script: boiled.
pub fn kettle_boils<W: Workshop>(
    host: &mut W,
    player: &W::P,
    stove: &Scenery,
    index: usize,
) -> Result<Next> {
    host.message(player, "The kettle boils.")?;
    host.set_int_attribute(player, KETTLE_BOILED, 2)?;
    let (id, location) = {
        let s = stove.read();
        (s.id, s.location.clone())
    };
    if FIREPITS.contains(&id) {
        return Ok(Next::Stop);
    }
    // `getScenery(with.location)?.let { replaceScenery(it, ...) }`.
    let current = host.with_world(|w, _| {
        w.object(location, -1, -1)
            .map_err(super::build::dynamic_error)
    })?;
    if let Some(current) = current {
        workshop::replace_scenery(host, &current, STOVES_WITH_KETTLE[index])?;
    }
    Ok(Next::Stop)
}

/// StoveInteraction's "take-kettle".
pub fn take_kettle<H: Kitchen>(host: &mut H, player: &H::P, stove: &Scenery) -> Result<bool> {
    match host.int_attribute(player, KETTLE_BOILED)?.unwrap_or(0) {
        0 => {
            host.message(player, "This is not your kettle.")?;
            return Ok(false);
        }
        1 => {
            host.message(player, "The kettle has not boiled yet.")?;
            return Ok(false);
        }
        _ => {}
    }
    if Chapel::add_item(host, player, HOT_KETTLE)? {
        let id = stove.read().id;
        let index = STOVES_WITH_KETTLE
            .iter()
            .position(|s| *s == id)
            .ok_or(super::Error::Index)?;
        workshop::replace_scenery(host, stove, VALID_STOVES[index])?;
        host.set_int_attribute(player, KETTLE_BOILED, 0)?;
        Ok(true)
    } else {
        host.message(player, "You do not have space to do that.")?;
        Ok(false)
    }
}

/// AbstractContainer.createTopics(page): the page's items (each to its
/// 1-based index) and "More" (to the index after the page) when there is
/// another page or this is not the first.
fn topics(items: &Items, page: usize) -> Vec<(&'static str, i32)> {
    let start = (page - 1) * PER_PAGE;
    let end = (start + PER_PAGE).min(items.len());
    let mut out: Vec<_> = items[start..end]
        .iter()
        .enumerate()
        .map(|(i, (name, _))| (*name, (start + i + 1) as i32))
        .collect();
    if end < items.len() || page > 1 {
        out.push(("More", end as i32 + 1));
    }
    out
}

/// AbstractContainer.handle(componentID, buttonID) of the container `id`.
pub fn container_handle<H: ContainerFile>(
    host: &mut H,
    player: &H::P,
    id: i32,
    button: i32,
) -> Result<()> {
    let items = items(id).ok_or(super::Error::Null)?;
    let name = container_name(id);
    let refusal = format!("You need at least one free inventory space to take from the {name}.");
    if host.free_slots(player)? == 0 {
        host.send_dialogue(player, &refusal)?;
        return host.set_stage(super::END_DIALOGUE);
    }
    let size = items.len() as i32;
    let stage = host.stage()?;
    if stage == 0 || stage == size + 1 {
        host.show_topics(&topics(&items, 1))?;
        return host.set_stage(1);
    }
    if (1..=size).contains(&stage) {
        let page = ((stage - 1) / PER_PAGE as i32) as usize;
        let start = page * PER_PAGE;
        if button == PER_PAGE as i32 + 1 {
            host.show_topics(&topics(&items, page + 1))?;
            return host.set_stage((page * PER_PAGE) as i32 + 1);
        }
        let index = start as i64 + (button as i64 - 1);
        if index < size as i64 {
            let index = usize::try_from(index).map_err(|_| super::Error::Index)?;
            if host.add_item(player, items[index].1)? {
                host.end()?;
            } else {
                host.send_dialogue(player, &refusal)?;
                host.set_stage(super::END_DIALOGUE)?;
            }
        }
        return Ok(());
    }
    host.end()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_containers_hold_the_listeners_items() {
        assert_eq!(items(13565).unwrap().len(), 2);
        assert_eq!(items(13567).unwrap().len(), 8);
        let teak = items(13551).unwrap();
        assert_eq!(teak.len(), 9);
        assert_eq!(teak[1], ("Teapot", 7726));
        assert_eq!(teak[2], ("Porcelain cup", 7735));
        assert_eq!(teak[8], ("Chef's Hat", 1949));
        let wood = items(13547).unwrap();
        assert_eq!(
            wood,
            vec![
                ("Kettle", 7688),
                ("Teapot", 7714),
                ("Porcelain cup", 7732),
                ("Beer glass", 7742),
                ("Cake tin", 1887)
            ]
        );
        assert!(items(13552).is_none());
    }

    #[test]
    fn pages_of_four_with_more() {
        let teak = items(13551).unwrap();
        assert_eq!(topics(&teak, 1).last(), Some(&("More", 5)));
        assert_eq!(topics(&teak, 2).last(), Some(&("More", 9)));
        assert_eq!(topics(&teak, 3), vec![("Chef's Hat", 9), ("More", 10)]);
        assert_eq!(topics(&items(13566).unwrap(), 1).len(), 4);
        assert_eq!(BOIL_TICKS, 16);
    }
}
