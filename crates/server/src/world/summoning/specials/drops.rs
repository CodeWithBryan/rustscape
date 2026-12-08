//! Three familiar classes that drop items on the ground: `SpiritSpiderNPC`
//! (red spiders' eggs around the owner, from its special and every 500
//! ticks or so from `handleFamiliarTick`), `MacawNPC` (a forager of herbs;
//! Herbcall drops one herb under it five ticks later) and `FruitBatNPC` (a
//! forager of fruit; Fruitfall drops a papaya and up to seven fruit of a
//! weighted table around the owner). The macaw's dialogue plugin
//! (`MacawDialogue`, "Interact") is refused with the other familiar
//! dialogues.
use super::*;

/// `SpiritSpiderNPC.EGG`: red spiders' eggs.
pub const EGG: i32 = 223;
/// The papaya Fruitfall always drops.
pub const PAPAYA: i32 = 5972;
/// `MacawNPC.HERBS`: the grimy herbs.
pub const HERBS: [i32; 15] = [
    249, 251, 253, 255, 257, 2998, 12172, 259, 261, 263, 3000, 265, 2481, 267, 269,
];
/// `FruitBatNPC.FRUIT_FORAGE`.
const FRUIT_FORAGE: [i32; 8] = [5972, 2108, 2114, 2102, 2120, 5504, 5982, 5974];
/// `FruitBatNPC.FRUIT_FALL`: `WeightedChanceItem(id, amount, weight)`.
const FRUIT_FALL: [(i32, i32, i32); 6] = [
    (2108, 1, 4),
    (2114, 1, 3),
    (2102, 1, 2),
    (2120, 1, 2),
    (1963, 1, 2),
    (0, 1, 4),
];
/// Fruitfall's tiles around the owner, in the order the pulse lists them.
const AROUND: [(i32, i32); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

pub(super) fn name(class: Class) -> &'static str {
    match class {
        Class::SpiritSpider => "content.global.skill.summoning.familiar.SpiritSpiderNPC",
        Class::Macaw => "content.global.skill.summoning.familiar.MacawNPC",
        Class::FruitBat => "content.global.skill.summoning.familiar.FruitBatNPC",
        other => unreachable!("{other:?} is not named here"),
    }
}

pub(super) fn construction(class: Class) -> Construction {
    let base = |ticks, pouch_id, special_cost, ids: &[i32]| Construction {
        ticks,
        pouch_id,
        special_cost,
        attack_style: STYLE_DEFENSIVE,
        burden: None,
        boosts: Vec::new(),
        ids: ids.to_vec(),
        poison_immune: false,
        style: Style::Magic,
        forager: None,
        prototype: ids[0],
    };
    let forager = |c: Construction, items: Vec<(i32, i32)>| Construction {
        burden: Some(30),
        forager: Some(items),
        ..c
    };
    match class {
        Class::SpiritSpider => Construction {
            attack_style: STYLE_CONTROLLED,
            ..base(1500, 12059, 6, &[6841, 6842])
        },
        Class::Macaw => forager(
            base(3100, 12071, 12, &[6851, 6852]),
            HERBS.iter().map(|&id| (id, 1)).collect(),
        ),
        Class::FruitBat => forager(
            base(4500, 12033, 6, &[6817]),
            FRUIT_FORAGE.iter().map(|&id| (id, 1)).collect(),
        ),
        other => unreachable!("{other:?} is not constructed here"),
    }
}

/// The field initializers the class's constructor runs after its super
/// call (the spider's `eggDelay = GameWorld.getTicks() + 500`).
pub(super) fn constructed<H: Host>(h: &mut H, class: Class) -> Result<()> {
    if class == Class::SpiritSpider {
        let ticks = h.ticks()?;
        h.set_field("eggDelay", ticks.wrapping_add(500))?;
    }
    Ok(())
}

pub(super) fn special_move<H: Host>(h: &mut H, class: Class) -> Result<bool> {
    match class {
        Class::SpiritSpider => {
            create_eggs(h)?;
            Ok(true)
        }
        Class::Macaw => {
            let owner = h.owner()?;
            if h.field("specialDelay")? > h.ticks()? {
                h.message(
                    &owner,
                    "You must wait one minute until using the macaws special again.",
                )?;
                return Ok(false);
            }
            let herb = HERBS[index(h.random(HERBS.len() as i32)?, HERBS.len())?];
            let me = h.this()?;
            h.animate(&me, Anim::mid(8013))?;
            h.graphics(&me, Gfx::of(1321), 2)?;
            h.submit(
                5,
                SpecialPulse::Macaw {
                    familiar: me,
                    owner,
                    herb,
                },
            )?;
            let ticks = h.ticks()?;
            h.set_field("specialDelay", ticks.wrapping_add(100))?;
            Ok(true)
        }
        Class::FruitBat => fruitfall(h),
        other => unreachable!("{other:?}'s special is not here"),
    }
}

/// `SpiritSpiderNPC.handleFamiliarTick`.
pub(super) fn familiar_tick<H: Host>(h: &mut H, class: Class) -> Result<()> {
    if class == Class::SpiritSpider && h.field("eggDelay")? < h.ticks()? && h.random(25)? == 5 {
        create_eggs(h)?;
        let me = h.this()?;
        h.send_chat(&me, "Clicketyclack")?;
        let ticks = h.ticks()?;
        h.set_field("eggDelay", ticks.wrapping_add(500))?;
    }
    Ok(())
}

/// `SpiritSpiderNPC.createEggs`: `random(8)` tries, each egg on a tile of
/// `getEggLocation` that is not the owner's, permits teleports and holds no
/// object.
fn create_eggs<H: Host>(h: &mut H) -> Result<()> {
    let amount = h.random(8)?;
    let owner = h.owner()?;
    for _ in 0..amount {
        let Some(location) = egg_location(h, &owner)? else {
            continue;
        };
        h.positioned_graphic(&owner, 1342, 0, 0, location)?;
        h.ground_item(Item::one(EGG), location, &owner)?;
    }
    let me = h.this()?;
    h.animate(&me, Anim::mid(5328))
}

/// `getEggLocation`: each offset is `-random(2)` after a draw of 1 of
/// `random(2)`, else `random(2)`.
fn egg_location<H: Host>(h: &mut H, owner: &H::Node) -> Result<Option<Loc>> {
    let at = h.location(owner)?.ok_or(Error::Null)?;
    let offset = |h: &mut H| -> Result<i32> {
        Ok(if h.random(2)? == 1 {
            h.random(2)?.wrapping_neg()
        } else {
            h.random(2)?
        })
    };
    let dx = offset(h)?;
    let dy = offset(h)?;
    let location = [at[0].wrapping_add(dx), at[1].wrapping_add(dy), at[2] % 4];
    if location == at || !h.teleport_permitted(location)? || h.object_at(location)? {
        return Ok(None);
    }
    Ok(Some(location))
}

/// `FruitBatNPC.specialMove` (Fruitfall).
fn fruitfall<H: Host>(h: &mut H) -> Result<bool> {
    let owner = h.owner()?;
    if h.attribute_int(&owner, "fruit-bat", 0)? > h.ticks()? {
        return Ok(false);
    }
    let any_fruit = h.random(10)? <= 8;
    let good_fruit = h.random(100)? <= 2;
    let other_fruit = if !good_fruit && h.random(10)? == 1 {
        h.random_range(0, 1)?
    } else {
        h.random_range(0, if good_fruit { 7 } else { 3 })?
    };
    let me = h.this()?;
    h.animate(&me, Anim::mid(8320))?;
    h.graphics(
        &me,
        Gfx {
            id: 1332,
            height: 200,
        },
        0,
    )?;
    h.animate_delayed(&me, Anim::mid(8321), 3)?;
    h.graphics(&me, Gfx::of(1331), 4)?;
    let ticks = h.ticks()?;
    h.set_attribute_int(&owner, "fruit-bat", ticks.wrapping_add(5))?;
    h.lock(&me, 4)?;
    h.submit(
        4,
        SpecialPulse::FruitBat {
            familiar: me,
            owner,
            any_fruit,
            other_fruit,
        },
    )?;
    Ok(true)
}

/// Fruitfall's `Pulse(4, this)`: the tiles shuffled, a papaya on the
/// first, then a tile taken for each fruit of the table that is not the
/// empty one (past the eighth tile the list throws).
pub(super) fn fruitfall_pulse<H: Host>(
    h: &mut H,
    owner: &H::Node,
    any_fruit: bool,
    other_fruit: i32,
) -> Result<bool> {
    if !any_fruit {
        return Ok(true);
    }
    let mut coords = AROUND.to_vec();
    shuffle(h, &mut coords)?;
    let take = |coords: &mut Vec<(i32, i32)>| -> Result<(i32, i32)> {
        if coords.is_empty() {
            return Err(Error::Index);
        }
        Ok(coords.remove(0))
    };
    let around = |h: &mut H, (dx, dy): (i32, i32)| -> Result<Loc> {
        let at = h.location(owner)?.ok_or(Error::Null)?;
        Ok([at[0].wrapping_add(dx), at[1].wrapping_add(dy), at[2] % 4])
    };
    let coord = take(&mut coords)?;
    let location = around(h, coord)?;
    h.ground_item(Item::one(PAPAYA), location, owner)?;
    for _ in 0..other_fruit {
        let item = roll_weighted(h, &FRUIT_FALL)?.ok_or(Error::Null)?;
        if item.id != 0 {
            let coord = take(&mut coords)?;
            let location = around(h, coord)?;
            h.ground_item(item, location, owner)?;
        }
    }
    Ok(true)
}

/// Herbcall's `Pulse(5, owner)`: the herb under the macaw.
pub(super) fn macaw_pulse<H: Host>(
    h: &mut H,
    familiar: &H::Node,
    owner: &H::Node,
    herb: i32,
) -> Result<bool> {
    let at = h.location(familiar)?.ok_or(Error::Null)?;
    h.ground_item(Item::one(herb), at, owner)?;
    Ok(true)
}

/// `Collections.shuffle(list)`: for `i` from the size down to 2, a swap of
/// `i - 1` with `nextInt(i)`.
fn shuffle<H: Host, T>(h: &mut H, list: &mut [T]) -> Result<()> {
    for i in (2..=list.len()).rev() {
        let j = h.shuffle_draw(i as i32)?;
        let j = usize::try_from(j)
            .ok()
            .filter(|j| *j < i)
            .ok_or(Error::Index)?;
        list.swap(i - 1, j);
    }
    Ok(())
}

/// `RandomFunction.rollWeightedChanceTable(table)`: `random(sum of the
/// weights)`, the table shuffled, then the first entry whose weight holds
/// the remainder; its item's amount is `random(minimum, maximum)`.
fn roll_weighted<H: Host>(h: &mut H, table: &[(i32, i32, i32)]) -> Result<Option<Item>> {
    let sum = table.iter().fold(0i32, |a, e| a.wrapping_add(e.2));
    let mut rand = h.random(sum)?;
    let mut list = table.to_vec();
    shuffle(h, &mut list)?;
    for (id, amount, weight) in list {
        if rand <= weight {
            let amount = h.random_range(amount, amount)?;
            return Ok(Some(Item::new(id, amount)));
        }
        rand = rand.wrapping_sub(weight);
    }
    Ok(None)
}
