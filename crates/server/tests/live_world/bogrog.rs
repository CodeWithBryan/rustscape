//! Bogrog's pouch swap in Gu'Tanoth (`bogrog`, docs/summoning.md "Bogrog's
//! pouch swap"), played as a player would:
//!
//! - `boglow` (Summoning 20) clicks Bogrog's "Swap" and is refused with
//!   the level message.
//! - `bogrog` (Summoning 21; three spirit wolf pouches and 20 howl
//!   scrolls) talks to Bogrog: "Can I buy some summoning supplies?" opens
//!   his shop (620). Talking again, "Are you interested in buying pouch
//!   pouches or scrolls?" ends in `openSwap`: the item select (12) opens.
//!   Value on a pouch says 5 shards; Swap 1 trades one pouch for 5 shards;
//!   Swap 5 on another trades the two left for 10; Swap X on the scrolls
//!   asks for an amount and 20 scrolls give 4 shards (20 x 7 x 0.7 / 20,
//!   floored). Then "Swap" on the NPC opens the item select directly.
use super::*;

const BOGROG: i32 = 4472;
const WOLF_POUCH: i32 = 12047;
const HOWL_SCROLL: i32 = 12425;
const SHARD: i32 = 12183;
/// Bogrog's "Swap" (his fourth option).
const SWAP: i32 = 4;
const AT: [i32; 3] = [2524, 3054, 0];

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

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}

fn bogrog_index(c: &Client) -> i32 {
    let found = nearest_npcs(c, &[BOGROG]);
    found.first().expect("Bogrog in view").0 as i32
}

async fn talk(c: &mut Client) {
    let from = c.texts.len();
    let index = bogrog_index(c);
    c.send(npc_option1(index)).await;
    wait_shown(c, from, "Hey, yooman, what you wanting?").await;
}

async fn next(c: &mut Client, line: &str, then: &str) {
    let from = c.texts.len();
    let frame = super::skill_items::continue_after(c, line);
    c.send(frame).await;
    wait_shown(c, from, then).await;
}

async fn choose(c: &mut Client, button: i32, then: &str) {
    let from = c.texts.len();
    c.send(continue_option(228, button)).await;
    wait_shown(c, from, then).await;
}

pub(super) async fn bogrog_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");

    // Summoning 20: refused.
    write_spell_save(&players, "boglow", AT, &[], &[(23, 20)], |_| {});
    let mut low = enter_welcomed(address, "boglow", 0).await;
    let from = low.messages.len();
    let index = bogrog_index(&low);
    low.send(npc_option(SWAP, index)).await;
    low.until_pinging(Duration::from_secs(30), "the level refusal", |c| {
        said(
            c,
            from,
            "You need a Summoning level of at least 21 in order to do that.",
        )
    })
    .await;
    assert!(
        !low.opened.iter().any(|(_, id)| *id == 12),
        "no item select below level 21"
    );
    low.writer.close(1000, "logout").await.unwrap();
    eprintln!("boglow: refused below Summoning 21");

    write_spell_save(
        &players,
        "bogrog",
        AT,
        &[
            (0, WOLF_POUCH, 1),
            (1, WOLF_POUCH, 1),
            (2, WOLF_POUCH, 1),
            (3, HOWL_SCROLL, 20),
        ],
        &[(23, 21)],
        |_| {},
    );
    let mut c = enter_welcomed(address, "bogrog", 4).await;

    // The shop branch.
    talk(&mut c).await;
    next(
        &mut c,
        "Hey, yooman, what you wanting?",
        "Can I buy some summoning supplies?",
    )
    .await;
    choose(&mut c, 2, "Can I buy some summoning supplies?").await;
    next(
        &mut c,
        "Can I buy some summoning supplies?",
        "Yooman's gotta buy lotsa stuff",
    )
    .await;
    let opened = c.opened.len();
    let go = super::skill_items::continue_after(&c, "Yooman's gotta buy lotsa stuff");
    c.send(go).await;
    c.until_pinging(Duration::from_secs(20), "Bogrog's shop", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 620)
    })
    .await;
    c.send(close_interface()).await;
    c.pump(Duration::from_secs(1)).await;
    eprintln!("bogrog: the shop opened from the dialogue");

    // The swap branch: the item select.
    talk(&mut c).await;
    next(
        &mut c,
        "Hey, yooman, what you wanting?",
        "Are you interested in buying pouch pouches or scrolls?",
    )
    .await;
    choose(
        &mut c,
        3,
        "Are you interested in buying pouch pouches or scrolls?",
    )
    .await;
    next(
        &mut c,
        "Are you interested in buying pouch pouches or scrolls?",
        "Des other ogre's stealin' Bogrog's stock.",
    )
    .await;
    next(&mut c, "Des other ogre's stealin' Bogrog's stock.", "Ok.").await;
    let opened = c.opened.len();
    let go = super::skill_items::continue_after(&c, "Ok.");
    c.send(go).await;
    c.until_pinging(Duration::from_secs(20), "the item select", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 12)
    })
    .await;
    eprintln!("bogrog: the item select opened from the dialogue");

    // Value of a pouch.
    let from = c.messages.len();
    c.send(if_button(155, 12, 18, 0)).await;
    c.until_pinging(Duration::from_secs(20), "the pouch's value", |c| {
        said(c, from, "Bogrog will give you 5 shards for that.")
    })
    .await;
    assert_eq!(inventory_amount(&c, WOLF_POUCH), 3, "Value swaps nothing");

    // Swap 1.
    c.send(if_button(196, 12, 18, 0)).await;
    c.until_pinging(Duration::from_secs(20), "one pouch swapped", |c| {
        inventory_amount(c, SHARD) == 5 && inventory_amount(c, WOLF_POUCH) == 2
    })
    .await;

    // Swap 5 with two held: both swapped.
    let slot = c.slot_of(93, WOLF_POUCH).expect("a pouch left");
    c.send(if_button(124, 12, 18, slot as i32)).await;
    c.until_pinging(Duration::from_secs(20), "the two pouches swapped", |c| {
        inventory_amount(c, SHARD) == 15 && inventory_amount(c, WOLF_POUCH) == 0
    })
    .await;

    // Swap X of the scrolls: 20 for 4 shards.
    let slot = c.slot_of(93, HOWL_SCROLL).expect("the scrolls");
    c.send(if_button(234, 12, 18, slot as i32)).await;
    c.pump(Duration::from_secs(2)).await;
    c.send(frame(23, &[&20i32.to_be_bytes()])).await;
    c.until_pinging(Duration::from_secs(20), "the scrolls swapped", |c| {
        inventory_amount(c, SHARD) == 19 && inventory_amount(c, HOWL_SCROLL) == 0
    })
    .await;
    eprintln!("bogrog: valued and swapped (Value, Swap 1, Swap 5, Swap X)");

    // Bogrog's own "Swap" opens the item select too.
    c.send(close_interface()).await;
    c.pump(Duration::from_secs(1)).await;
    let opened = c.opened.len();
    let index = bogrog_index(&c);
    c.send(npc_option(SWAP, index)).await;
    c.until_pinging(Duration::from_secs(30), "Swap's item select", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 12)
    })
    .await;
    eprintln!("bogrog: Swap opened the item select");
    c.writer.close(1000, "logout").await.unwrap();
}
