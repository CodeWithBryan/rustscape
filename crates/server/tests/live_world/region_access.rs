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
