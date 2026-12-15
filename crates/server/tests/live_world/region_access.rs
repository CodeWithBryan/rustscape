//! The Gnome Stronghold's region access (`gnomestronghold`,
//! docs/region-access.md), every part walked. `gnomegate` walks up to the
//! main gate 190 from the south, opens it and is walked through
//! (GnomeStrongholdPlugin's Pathfinder walk to 2461,3385), then opens it
//! again from the north once its charge is back and is walked out.
//! `gnometree` opens the Grand Tree's door 1967 from outside (AgilityHandler
//! walk two tiles in) and from inside. `gnomelow` (Agility 36) is refused at
//! the rocks 9316; `gnomerock` (Agility 37) climbs up them (ForceMovement to
//! 2490,3521) and back down 9317. `gnomeladder` climbs the ladder 1747 at
//! 2408,3435 (GnomeStrongholdLadderListener: walked to 2408,3434, up to
//! 2408,3436,1) and back down 1746.
use super::*;

const GATE: (i32, [i32; 2]) = (190, [2459, 3383]);
const TREE_DOOR: (i32, [i32; 2]) = (1967, [2464, 3492]);
const ROCKS_UP: (i32, [i32; 2]) = (9316, [2487, 3515]);
const ROCKS_DOWN: (i32, [i32; 2]) = (9317, [2489, 3520]);
const LADDER_UP: (i32, [i32; 2]) = (1747, [2408, 3435]);
const LADDER_DOWN: (i32, [i32; 2]) = (1746, [2408, 3435]);
const DITCH: (i32, [i32; 2]) = (23271, [3087, 3521]);
const KELD_IN: (i32, [i32; 2]) = (5973, [2781, 10161]);
const KELD_BACK: (i32, [i32; 2]) = (5998, [2838, 10123]);
const KELD_OUT: (i32, [i32; 2]) = (5014, [2771, 10161]);
const ROCKS_MESSAGE: &str = "You must be level 37 agility or higher to climb down the rocks.";

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}

async fn option_until(
    c: &mut Client,
    who: &str,
    (id, at): (i32, [i32; 2]),
    what: &str,
    done: impl Fn(&Client) -> bool,
) {
    c.send(scenery_option(1, id, at[0], at[1])).await;
    c.until_pinging(Duration::from_secs(40), what, done).await;
    eprintln!("{who}: {what} ({:?})", c.position());
}

pub(super) async fn gnome_stronghold_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");

    // The main gate, from the south and back.
    write_spell_save(&players, "gnomegate", [2461, 3378, 0], &[], &[], |_| {});
    let mut gate = enter_welcomed(address, "gnomegate", 0).await;
    option_until(&mut gate, "gnomegate", GATE, "through the gate", |c| {
        c.position() == [2461, 3385, 0]
    })
    .await;
    // GnomeStrongholdPlugin$2 gives the gate its charge back after 4 ticks.
    gate.pump(Duration::from_secs(4)).await;
    option_until(&mut gate, "gnomegate", GATE, "out of the gate", |c| {
        c.position() == [2461, 3382, 0]
    })
    .await;
    gate.writer.close(1000, "logout").await.unwrap();

    // The Grand Tree's door, in and out.
    write_spell_save(&players, "gnometree", [2464, 3487, 0], &[], &[], |_| {});
    let mut tree = enter_welcomed(address, "gnometree", 0).await;
    option_until(&mut tree, "gnometree", TREE_DOOR, "into the tree", |c| {
        c.position()[1] == 3493
    })
    .await;
    tree.pump(Duration::from_secs(4)).await;
    option_until(&mut tree, "gnometree", TREE_DOOR, "out of the tree", |c| {
        c.position()[1] == 3491
    })
    .await;
    tree.writer.close(1000, "logout").await.unwrap();

    // The rocks: Agility 36 is refused, 37 climbs up and back down.
    write_spell_save(
        &players,
        "gnomelow",
        [2486, 3514, 0],
        &[],
        &[(16, 36)],
        |_| {},
    );
    let mut low = enter_welcomed(address, "gnomelow", 0).await;
    let from = low.messages.len();
    option_until(&mut low, "gnomelow", ROCKS_UP, "the refusal", |c| {
        said(c, from, ROCKS_MESSAGE)
    })
    .await;
    low.pump(Duration::from_millis(1800)).await;
    assert_ne!(low.position(), [2490, 3521, 0], "gnomelow stays below");
    low.writer.close(1000, "logout").await.unwrap();

    write_spell_save(
        &players,
        "gnomerock",
        [2486, 3514, 0],
        &[],
        &[(16, 37)],
        |_| {},
    );
    let mut rock = enter_welcomed(address, "gnomerock", 0).await;
    option_until(&mut rock, "gnomerock", ROCKS_UP, "up the rocks", |c| {
        c.position() == [2490, 3521, 0]
    })
    .await;
    rock.pump(Duration::from_secs(2)).await;
    option_until(&mut rock, "gnomerock", ROCKS_DOWN, "down the rocks", |c| {
        c.position() == [2486, 3514, 0]
    })
    .await;
    rock.writer.close(1000, "logout").await.unwrap();

    // The ladder at 2408,3435: up and down.
    write_spell_save(&players, "gnomeladder", [2408, 3431, 0], &[], &[], |_| {});
    let mut ladder = enter_welcomed(address, "gnomeladder", 0).await;
    option_until(
        &mut ladder,
        "gnomeladder",
        LADDER_UP,
        "up the ladder",
        |c| {
            let [x, y, _] = c.position();
            [x, y, c.players.plane] == [2408, 3436, 1]
        },
    )
    .await;
    ladder.pump(Duration::from_secs(2)).await;
    option_until(
        &mut ladder,
        "gnomeladder",
        LADDER_DOWN,
        "down the ladder",
        |c| {
            let [x, y, _] = c.position();
            [x, y, c.players.plane] == [2408, 3434, 0]
        },
    )
    .await;
    ladder.writer.close(1000, "logout").await.unwrap();
}

/// The Wilderness ditch (`wildernessditch`, docs/region-access.md):
/// `ditchfar` clicks "cross" on 23271 at 3087,3521 from two tiles south
/// (the option's walk up to the ditch, then WildernessDitchPlugin's jump to
/// 3087,3523), and back from the north side (distance 2: the jump to
/// 3087,3520).
pub(super) async fn wilderness_ditch_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    write_spell_save(&players, "ditchfar", [3087, 3519, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "ditchfar", 0).await;
    option_until(&mut c, "ditchfar", DITCH, "over the ditch", |c| {
        c.position() == [3087, 3523, 0]
    })
    .await;
    c.pump(Duration::from_secs(2)).await;
    assert_eq!(c.position(), [3087, 3523, 0], "ditchfar stays north");
    option_until(&mut c, "ditchfar", DITCH, "back over the ditch", |c| {
        c.position() == [3087, 3520, 0]
    })
    .await;
    c.writer.close(1000, "logout").await.unwrap();
}

/// Keldagrim's tunnel (`keldagrim`, docs/region-access.md):
/// `keldtunnel` goes through 5973 at 2781,10161 (KeldagrimOptionHandlers:
/// to 2838,10125), back through 5998 at 2838,10123 (to 2780,10161), then
/// enters 5014 at 2771,10161 (out to 2730,3713).
pub(super) async fn keldagrim_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(&players, "keldtunnel", [2776, 10161, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "keldtunnel", 0).await;
    option_until(&mut c, "keldtunnel", KELD_IN, "into Keldagrim", |c| {
        c.position() == [2838, 10125, 0]
    })
    .await;
    c.pump(Duration::from_secs(2)).await;
    option_until(&mut c, "keldtunnel", KELD_BACK, "back to the tunnel", |c| {
        c.position() == [2780, 10161, 0]
    })
    .await;
    c.pump(Duration::from_secs(2)).await;
    option_until(&mut c, "keldtunnel", KELD_OUT, "out of the tunnel", |c| {
        c.position() == [2730, 3713, 0]
    })
    .await;
    c.writer.close(1000, "logout").await.unwrap();
}

const SHANTAY: i32 = 836;
const PASS: i32 = 1854;
const COINS: i32 = 995;
/// The east gate of the Shantay Pass (ShantayPassPlugin's destination:
/// 3305 on the player's side).
const PASS_GATE: (i32, [i32; 2]) = (35544, [3306, 3116]);

/// The interface texts shown since `from`, joined (a wrapped line is
/// several texts).
fn shown(c: &Client, from: usize) -> String {
    c.texts[from..]
        .iter()
        .map(|(_, _, t)| t.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A gate option (1 go-through, 2 look-at, 3 quick-pass) until `done`.
async fn gate_until(c: &mut Client, option: i32, what: &str, done: impl Fn(&Client) -> bool) {
    let (id, [x, y]) = PASS_GATE;
    c.send(scenery_option(option, id, x, y)).await;
    c.until_pinging(Duration::from_secs(40), what, done).await;
    eprintln!("shantay: {what} ({:?})", c.position());
}

/// The Shantay Pass (`shantaypass`, docs/region-access.md): `shantay` buys
/// a pass from Shantay ("buy-pass", ShantayOptionPlugin: five coins), reads
/// the gate ("look-at"), hands the pass over at the gate from the north
/// ("quick-pass": walked to 3305,3117, forced south to 3305,3115), goes back
/// through from the south ("go-through": walked north two tiles), is shown
/// the warning (565) by "go-through" from the north and stays out (button
/// 18), and is refused "quick-pass" without a pass.
pub(super) async fn shantay_pass_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(
        &players,
        "shantay",
        [3304, 3122, 0],
        &[(0, COINS, 5)],
        &[],
        |_| {},
    );
    let mut c = enter_welcomed(address, "shantay", 1).await;

    // Shantay's fourth option, "Buy-pass".
    let found = nearest_npcs(&c, &[SHANTAY]);
    let (index, _) = *found.first().expect("Shantay in view");
    let from = c.texts.len();
    c.send(npc_option(4, index as i32)).await;
    c.until_pinging(Duration::from_secs(30), "the pass bought", |c| {
        inventory_amount(c, PASS) == 1 && shown(c, from).contains("You purchase a Shantay Pass.")
    })
    .await;
    assert_eq!(inventory_amount(&c, COINS), 0, "five coins paid");
    c.send(close_interface()).await;
    c.pump(Duration::from_millis(600)).await;

    // Look-at: the warning lines.
    let from = c.texts.len();
    gate_until(&mut c, 2, "the gate read", |c| {
        shown(c, from).contains("The Desert is a VERY Dangerous place.")
    })
    .await;
    c.send(close_interface()).await;
    c.pump(Duration::from_millis(600)).await;

    // Quick-pass from the north: the pass handed over, forced through.
    let from = c.messages.len();
    gate_until(&mut c, 3, "through with the pass", |c| {
        c.position() == [3305, 3115, 0]
    })
    .await;
    assert!(
        said(
            &c,
            from,
            "You hand your Shantay pass to the guard and pass through the gate."
        ),
        "the quick-pass message"
    );
    assert_eq!(inventory_amount(&c, PASS), 0, "the pass handed over");
    c.pump(Duration::from_secs(2)).await;

    // Go-through from the south: walked back north.
    let from = c.messages.len();
    gate_until(&mut c, 1, "back out of the desert", |c| {
        c.position() == [3305, 3117, 0]
    })
    .await;
    assert!(
        said(&c, from, "You go through the gate."),
        "the go-through message"
    );
    c.pump(Duration::from_secs(2)).await;

    // Go-through from the north: the warning, then "stay out".
    let opened = c.opened.len();
    gate_until(&mut c, 1, "the desert warning", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 565)
    })
    .await;
    let from = c.texts.len();
    c.send(button(565, 18)).await;
    c.until_pinging(Duration::from_secs(20), "stayed out", |c| {
        shown(c, from).contains("You decide that your visit to the desert can be postponed.")
    })
    .await;
    c.send(close_interface()).await;
    c.pump(Duration::from_millis(600)).await;

    // Quick-pass without a pass: the guard refuses.
    let from = c.texts.len();
    gate_until(&mut c, 3, "the quick-pass refused", |c| {
        shown(c, from).contains("You need a Shantay pass to get through this gate.")
    })
    .await;
    assert_eq!(c.position(), [3305, 3117, 0], "still north of the gate");
    c.writer.close(1000, "logout").await.unwrap();
}
