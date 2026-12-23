//! The Wilderness levers (`wildernesslevers`, docs/wilderness-levers.md),
//! each pulled through the live bindings:
//!
//! - `leverardy` pulls the Ardougne lever 1814 (2561,3311): LeverDialogue's
//!   warning, its options, "Yes I'm brave." teleports it to 3154,3923 with
//!   "...And teleport into the wilderness."; the lever 1815 there sends it
//!   back to 2561,3311 with no warning.
//! - `levermage` pulls 5959 (3090,3956) into the mage's cave (2539,4712)
//!   and 5960 back out (3090,3956).
//! - `leverarena` (Kolodion not beaten) is refused 9706 by Kolodion's
//!   chat and stays put; `leverchamp` (kolodionStage 2) pulls it to
//!   3105,3951 and 9707 back to 3105,3956.
//! - `leverkbd` pulls 1816 by the King Black Dragon's ladder (KBDPlugin)
//!   into the lair (2272,4680), with the message five ticks later, and 1817
//!   back out to 3067,10253.
//! - `wildgate` goes through the gate 1597 at 3224,3904 (to its own tile)
//!   and back (to 3224,3903)
//!   (WildernessGateHandler without the enhanced deep wilderness: a plain
//!   autowalk door).
use super::*;

const ARDY_IN: (i32, [i32; 2]) = (1814, [2561, 3311]);
const ARDY_OUT: (i32, [i32; 2]) = (1815, [3153, 3923]);
const MAGE_IN: (i32, [i32; 2]) = (5959, [3090, 3956]);
const MAGE_OUT: (i32, [i32; 2]) = (5960, [2539, 4712]);
const ARENA_IN: (i32, [i32; 2]) = (9706, [3104, 3956]);
const ARENA_OUT: (i32, [i32; 2]) = (9707, [3105, 3952]);
const KBD_IN: (i32, [i32; 2]) = (1816, [3067, 10252]);
const KBD_OUT: (i32, [i32; 2]) = (1817, [2273, 4680]);
const GATE: (i32, [i32; 2]) = (1597, [3224, 3904]);
/// Past TeleportManager's lock(12), which outlasts a NORMAL teleport by
/// eight ticks: a click during it is dropped.
const TELEPORT_LOCK: Duration = Duration::from_secs(6);
const WARNING: &str = "Warning! Pulling the lever will teleport you deep into the wilderness.";

/// The messages since `from` include `text`.
fn said(c: &Client, from: usize, text: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == text)
}

/// The interface texts shown since `from`, joined (a wrapped line is
/// several texts).
fn shown(c: &Client, from: usize) -> String {
    c.texts[from..]
        .iter()
        .map(|(_, _, t)| t.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

async fn wait_shown(c: &mut Client, from: usize, what: &str) {
    let what = what.to_owned();
    c.until_pinging(Duration::from_secs(30), &what.clone(), move |c| {
        shown(c, from).contains(&what)
    })
    .await;
}

/// Option 1 ("pull", "open") on `id` at `at` until `done`.
async fn pull_until(
    c: &mut Client,
    (id, at): (i32, [i32; 2]),
    what: &str,
    done: impl Fn(&Client) -> bool,
) {
    c.send(scenery_option(1, id, at[0], at[1])).await;
    c.until_pinging(Duration::from_secs(40), what, done).await;
    eprintln!("{}: {what} ({:?})", c.name, c.position());
}

async fn logout(mut c: Client) {
    c.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(1)).await;
}

pub(super) async fn wilderness_levers_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");

    // Ardougne: the warning, the options, then the pull.
    write_spell_save(&players, "leverardy", [2561, 3310, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "leverardy", 0).await;
    let from = c.texts.len();
    c.send(scenery_option(1, ARDY_IN.0, ARDY_IN.1[0], ARDY_IN.1[1]))
        .await;
    wait_shown(&mut c, from, WARNING).await;
    let from = c.texts.len();
    c.send(super::skill_items::continue_after(&c, "Warning! Pulling"))
        .await;
    wait_shown(&mut c, from, "Yes I'm brave.").await;
    let messages = c.messages.len();
    c.send(continue_option(228, 2)).await;
    c.until_pinging(Duration::from_secs(30), "into the wilderness", |c| {
        c.position() == [3154, 3923, 0]
    })
    .await;
    assert!(
        said(&c, messages, "You pull the lever..."),
        "leverardy pulled"
    );
    assert!(
        said(&c, messages, "...And teleport into the wilderness."),
        "leverardy told"
    );
    c.pump(TELEPORT_LOCK).await;
    let messages = c.messages.len();
    pull_until(&mut c, ARDY_OUT, "out of the wilderness", |c| {
        c.position() == [2561, 3311, 0]
    })
    .await;
    assert!(
        said(&c, messages, "...And teleport out of the wilderness."),
        "leverardy told out"
    );
    logout(c).await;

    // The Mage Bank.
    write_spell_save(&players, "levermage", [3090, 3955, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "levermage", 0).await;
    pull_until(&mut c, MAGE_IN, "into the mage's cave", |c| {
        c.position() == [2539, 4712, 0]
    })
    .await;
    c.pump(TELEPORT_LOCK).await;
    pull_until(&mut c, MAGE_OUT, "out of the mage's cave", |c| {
        c.position() == [3090, 3956, 0]
    })
    .await;
    logout(c).await;

    // The Mage Arena: refused without Kolodion beaten.
    write_spell_save(&players, "leverarena", [3104, 3957, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "leverarena", 0).await;
    let from = c.texts.len();
    c.send(scenery_option(1, ARENA_IN.0, ARENA_IN.1[0], ARENA_IN.1[1]))
        .await;
    wait_shown(&mut c, from, "You're not allowed in there.").await;
    let at = c.position();
    c.pump(Duration::from_secs(4)).await;
    assert_eq!(c.position(), at, "leverarena stays out");
    assert_ne!(at, [3105, 3951, 0], "leverarena not let in");
    logout(c).await;

    write_spell_save(&players, "leverchamp", [3104, 3957, 0], &[], &[], |save| {
        save["activityData"]["kolodionStage"] = Value::String("2".into());
    });
    let mut c = enter_welcomed(address, "leverchamp", 0).await;
    pull_until(&mut c, ARENA_IN, "into the arena", |c| {
        c.position() == [3105, 3951, 0]
    })
    .await;
    c.pump(TELEPORT_LOCK).await;
    pull_until(&mut c, ARENA_OUT, "out of the arena", |c| {
        c.position() == [3105, 3956, 0]
    })
    .await;
    logout(c).await;

    // The King Black Dragon's levers.
    write_spell_save(&players, "leverkbd", [3067, 10253, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "leverkbd", 0).await;
    let messages = c.messages.len();
    pull_until(&mut c, KBD_IN, "into the lair", |c| {
        c.position() == [2272, 4680, 0]
    })
    .await;
    c.until_pinging(Duration::from_secs(10), "the lair message", |c| {
        said(
            c,
            messages,
            "... and teleport into the lair of the King Black Dragon!",
        )
    })
    .await;
    c.pump(TELEPORT_LOCK).await;
    pull_until(&mut c, KBD_OUT, "out of the lair", |c| {
        c.position() == [3067, 10253, 0]
    })
    .await;
    logout(c).await;

    // The wilderness gate: a plain door without the enhanced wilderness.
    write_spell_save(&players, "wildgate", [3224, 3902, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "wildgate", 0).await;
    // The gate stands on its tile's south edge: through is its own tile
    // (DoorActionHandler.getEndLocation), back is the tile south of it.
    pull_until(&mut c, GATE, "through the gate", |c| {
        c.position() == [3224, 3904, 0]
    })
    .await;
    c.pump(Duration::from_secs(3)).await;
    pull_until(&mut c, GATE, "back through the gate", |c| {
        c.position() == [3224, 3903, 0]
    })
    .await;
    logout(c).await;
}
