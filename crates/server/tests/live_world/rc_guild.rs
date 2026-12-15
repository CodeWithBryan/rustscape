//! The Runecrafting Guild (`rcguild`, docs/rc-guild.md): `rclow`
//! (Runecrafting 49) is turned away at the Wizards' Tower portal. `rcone`
//! (Runecrafting 50) enters it and arrives in the guild, activates the four
//! machines (each a scenery animation), searches a bookcase, studies the map
//! table (780 with its side tab 778 listing the inventory), uses the air
//! talisman in the side tab (its altar shown on the map), examines it, uses a
//! tiara on the table (registered, nothing happens), turns the runecrafter
//! hat's goggles down in the inventory and up again once worn, and leaves
//! through the portal back to the tower.
use super::*;

const TOWER: [i32; 3] = [3106, 3160, 1];
const GUILD: [i32; 3] = [1696, 5460, 2];
const TOWER_PORTAL: (i32, [i32; 2]) = (38279, [3107, 3160]);
const GUILD_PORTAL: (i32, [i32; 2]) = (38279, [1696, 5460]);
/// (scenery, tile, its animation).
const MACHINES: [(i32, [i32; 2], i32); 4] = [
    (38331, [1688, 5467], 10128),
    (38329, [1688, 5469], 10196),
    (38327, [1697, 5460], 10197),
    (38330, [1699, 5476], 10127),
];
const BOOKCASE: (i32, [i32; 2]) = (38322, [1696, 5476]);
const MAP_TABLE: (i32, [i32; 2]) = (38315, [1694, 5466]);
const MAP: i32 = 780;
const MAP_SIDE: i32 = 778;
const AIR_TALISMAN: i32 = 1438;
const AIR_CHILD: i32 = 35;
const AIR_TIARA: i32 = 5527;
const HAT_UP: i32 = 13615;
const HAT_DOWN: i32 = 13616;

/// A LocAnim (20) of `sequence`, alone or in a chunk batch (230).
fn loc_anim_since(c: &Client, from: usize, sequence: i32) -> bool {
    let [lo, hi] = [sequence as u8, (sequence >> 8) as u8];
    c.frames[from..].iter().any(|f| {
        (f.opcode == 20 && f.payload.get(2..4) == Some(&[lo, hi][..]))
            || (f.opcode == 230
                && f.payload
                    .windows(5)
                    .any(|w| w[0] == 20 && w[3] == lo && w[4] == hi))
    })
}

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}

async fn enter_portal(c: &mut Client, who: &str, (id, at): (i32, [i32; 2]), to: [i32; 3]) {
    let from = c.messages.len();
    c.send(scenery_option(1, id, at[0], at[1])).await;
    c.until_pinging(Duration::from_secs(30), "the portal", |c| {
        c.position() == to && said(c, from, "You enter the portal.")
    })
    .await;
    eprintln!("{who} entered the portal to {to:?}");
}

pub(super) async fn rc_guild_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");

    // Runecrafting 49: refused.
    write_spell_save(&players, "rclow", TOWER, &[], &[(20, 49)], |_| {});
    let mut low = enter_welcomed(address, "rclow", 0).await;
    let from = low.messages.len();
    low.send(scenery_option(
        1,
        TOWER_PORTAL.0,
        TOWER_PORTAL.1[0],
        TOWER_PORTAL.1[1],
    ))
    .await;
    low.until_pinging(Duration::from_secs(20), "the refusal", |c| {
        said(
            c,
            from,
            "You need level 50 Runecrafting to access the Runecrafting Guild.",
        )
    })
    .await;
    low.pump(Duration::from_millis(1800)).await;
    assert_eq!(low.position(), TOWER, "rclow stays in the tower");
    eprintln!("rclow was refused");
    low.writer.close(1000, "logout").await.unwrap();

    write_spell_save(
        &players,
        "rcone",
        TOWER,
        &[(0, AIR_TALISMAN, 1), (1, AIR_TIARA, 1), (2, HAT_UP, 1)],
        &[(20, 50)],
        |_| {},
    );
    let mut one = enter_welcomed(address, "rcone", 3).await;
    enter_portal(&mut one, "rcone", TOWER_PORTAL, GUILD).await;
    // The teleport's lock passes before the next click is taken.
    one.pump(Duration::from_secs(3)).await;

    for (id, at, sequence) in MACHINES {
        let from = one.frames.len();
        one.send(scenery_option(1, id, at[0], at[1])).await;
        one.until_pinging(Duration::from_secs(30), "the machine's animation", |c| {
            loc_anim_since(c, from, sequence)
        })
        .await;
        eprintln!("rcone activated {id} ({sequence})");
    }

    let from = one.messages.len();
    one.send(scenery_option(1, BOOKCASE.0, BOOKCASE.1[0], BOOKCASE.1[1]))
        .await;
    one.until_pinging(Duration::from_secs(30), "the bookcase", |c| {
        said(c, from, "You search the books...")
            && said(c, from, "None of them look very interesting.")
    })
    .await;
    eprintln!("rcone searched the bookcase");

    // The map table: 780 and its side tab.
    let frames = one.frames.len();
    one.send(scenery_option(
        1,
        MAP_TABLE.0,
        MAP_TABLE.1[0],
        MAP_TABLE.1[1],
    ))
    .await;
    one.until_pinging(Duration::from_secs(30), "the map", |c| {
        c.opened.iter().any(|(n, i)| *n >= frames && *i == MAP)
    })
    .await;
    one.pump(Duration::from_millis(1200)).await;
    assert_ne!(
        interface_hidden_since(&one, frames, MAP << 16 | AIR_CHILD),
        Some(false),
        "the air altar is not shown before the talisman is used"
    );
    eprintln!("rcone studies the map");
    let slot = one.slot_of(93, AIR_TALISMAN).expect("the air talisman");
    let frames = one.frames.len();
    one.send(if_button(155, MAP_SIDE, 0, slot)).await;
    one.until_pinging(Duration::from_secs(20), "the air altar", |c| {
        interface_hidden_since(c, frames, MAP << 16 | AIR_CHILD) == Some(false)
    })
    .await;
    eprintln!("rcone's air talisman shows its altar");
    let from = one.messages.len();
    one.send(if_button(9, MAP_SIDE, 0, slot)).await;
    one.until_pinging(Duration::from_secs(20), "the examine", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m.to_lowercase().contains("talisman"))
    })
    .await;
    eprintln!("rcone examined the talisman: {:?}", one.messages.last());
    one.send(close_interface()).await;
    one.pump(Duration::from_millis(1200)).await;

    // A tiara on the table: registered, and nothing happens.
    let from = one.messages.len();
    let slot = one.slot_of(93, AIR_TIARA).expect("the tiara");
    one.send(use_with_scenery(
        AIR_TIARA,
        slot,
        MAP_TABLE.0,
        MAP_TABLE.1[0],
        MAP_TABLE.1[1],
    ))
    .await;
    one.pump(Duration::from_secs(4)).await;
    assert!(
        !said(&one, from, "Nothing interesting happens."),
        "the tiara's use is handled: {:?}",
        &one.messages[from..]
    );
    assert_eq!(one.slot_of(93, AIR_TIARA), Some(slot));
    eprintln!("rcone used the tiara on the table");

    // The hat: goggles in the inventory, then worn and operated.
    let slot = one.slot_of(93, HAT_UP).expect("the hat");
    one.send(item_option3(HAT_UP, slot)).await;
    one.until_pinging(Duration::from_secs(20), "the goggles down", |c| {
        c.slot_of(93, HAT_DOWN) == Some(slot)
    })
    .await;
    eprintln!("rcone pulled the goggles down");
    one.send(item_option2(HAT_DOWN, slot)).await;
    one.until_pinging(Duration::from_secs(20), "the hat worn", |c| {
        c.slot_of(94, HAT_DOWN).is_some()
    })
    .await;
    let worn = one.slot_of(94, HAT_DOWN).unwrap();
    one.send(frame(
        206,
        &[&sa16(HAT_DOWN), &le16(worn), &li32(387 << 16 | 28)],
    ))
    .await;
    one.until_pinging(Duration::from_secs(20), "the goggles up", |c| {
        c.slot_of(94, HAT_UP) == Some(worn)
    })
    .await;
    eprintln!("rcone pushed the worn goggles up");

    enter_portal(&mut one, "rcone", GUILD_PORTAL, TOWER).await;
    one.writer.close(1000, "logout").await.unwrap();
}
