//! The familiars' dialogues and option plugins (`familiardialogues`,
//! docs/summoning-dialogues.md), from a save at the Lumbridge swamp with
//! Wolf Whistle done, Summoning 99 and three pouches:
//! - the spirit kyatt's "Interact" (SpiritKyattOptionPlugin opens 7365):
//!   "Chat" answers "The Kyatt does not feel like talking now."; the
//!   summoning tab's "Dismiss" (DismissDialoguePlugin) asks "Dismiss
//!   Familiar" and "Yes" dismisses the kyatt;
//! - the spirit graahk's "Interact" (SpiritGraahkOptionPlugin opens 7364):
//!   "Chat" at Summoning 67+ opens SpiritGraahkDialogueFile on one of its
//!   four labels; "Teleport" sends the owner to 2786, 3002;
//! - the lava titan's "Interact" (LavaTitanOptionPlugin opens 8700):
//!   "Chat" answers "The lava titan does not feel like talking now.";
//!   "Teleport to Lava Maze" sends the owner to 3048, 3820.
use super::*;

pub(super) async fn familiar_dialogues_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "famtalk",
        [3226, 3146, 0],
        &[(0, 12812, 1), (1, 12810, 1), (2, 12788, 1)],
        |save| {
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "146", "questStage": "100"}));
            for skill in [3, 23] {
                save["skills"][skill]["static"] = Value::String("99".into());
                save["skills"][skill]["dynamic"] = Value::String("99".into());
            }
        },
    );
    let mut one = enter(address, "famtalk").await;
    let said =
        |c: &Client, from: usize, what: &str| c.messages[from..].iter().any(|(_, m)| m == what);
    let shown = |c: &Client, from: usize, what: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
    };
    async fn summon(one: &mut Client, pouch: i32, npc: i32, what: &str) -> usize {
        let slot = one.slot_of(93, pouch).expect("the pouch");
        one.send(item_option4(pouch, slot)).await;
        one.until_pinging(Duration::from_secs(15), what, |c| {
            c.slot_of(93, pouch).is_none() && !nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(2)).await;
        nearest_npcs(one, &[npc])[0].0
    }

    // The spirit kyatt: Chat, then the tab's Dismiss dialogue.
    let kyatt = summon(&mut one, 12812, 7365, "the kyatt summoned").await;
    let from = one.texts.len();
    one.send(npc_option1(kyatt as i32)).await;
    one.until_pinging(Duration::from_secs(15), "the kyatt's options", |c| {
        shown(c, from, "Teleport")
    })
    .await;
    let from = one.messages.len();
    one.send(continue_option(228, 2)).await;
    one.until_pinging(Duration::from_secs(10), "the kyatt's chat", |c| {
        said(c, from, "The Kyatt does not feel like talking now.")
    })
    .await;
    eprintln!("famtalk: the kyatt does not feel like talking");
    let from = one.texts.len();
    one.send(if_button(155, 662, 53, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the dismiss dialogue", |c| {
        shown(c, from, "Dismiss Familiar")
    })
    .await;
    one.send(continue_option(228, 2)).await;
    one.until_pinging(Duration::from_secs(10), "the kyatt dismissed", |c| {
        nearest_npcs(c, &[7365]).is_empty()
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    eprintln!("famtalk: the tab's Dismiss dialogue dismissed the kyatt");

    // The spirit graahk: Chat opens its file, Teleport sends the owner.
    let graahk = summon(&mut one, 12810, 7363, "the graahk summoned").await;
    let from = one.texts.len();
    one.send(npc_option1(graahk as i32)).await;
    one.until_pinging(Duration::from_secs(15), "the graahk's options", |c| {
        shown(c, from, "Teleport")
    })
    .await;
    let from = one.texts.len();
    one.send(continue_option(228, 2)).await;
    let firsts = [
        "Your spikes are looking particularly spiky today.",
        "(My spikes hurt, could you pet them for me?)",
        "(Hi!)",
        "How's your day going?",
    ];
    one.until_pinging(Duration::from_secs(10), "the graahk's conversation", |c| {
        firsts.iter().any(|t| shown(c, from, t))
    })
    .await;
    let first = firsts.iter().find(|t| shown(&one, from, t)).unwrap();
    eprintln!("famtalk: the graahk's file opened on {first:?}");
    one.send(close_interface()).await;
    one.pump(Duration::from_secs(1)).await;
    let graahk = nearest_npcs(&one, &[7363])[0].0;
    let from = one.texts.len();
    one.send(npc_option1(graahk as i32)).await;
    one.until_pinging(Duration::from_secs(15), "the graahk's options again", |c| {
        shown(c, from, "Teleport")
    })
    .await;
    one.send(continue_option(228, 3)).await;
    one.until_pinging(Duration::from_secs(15), "the graahk's teleport", |c| {
        c.position() == [2786, 3002, 0]
    })
    .await;
    eprintln!("famtalk: the graahk's teleport reached 2786, 3002");
    // The NORMAL teleport's pulse ends a tick after the move and its stop()
    // locks the owner for 4 more ticks: an item option sent before is
    // dropped (the pouch would not be summoned).
    one.pump(Duration::from_secs(4)).await;
    one.send(if_button(196, 662, 53, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the graahk dismissed", |c| {
        nearest_npcs(c, &[7363]).is_empty()
    })
    .await;
    one.pump(Duration::from_secs(1)).await;

    // The lava titan: Chat, then the Lava Maze teleport.
    let titan = summon(&mut one, 12788, 7341, "the lava titan summoned").await;
    let from = one.texts.len();
    one.send(npc_option1(titan as i32)).await;
    one.until_pinging(Duration::from_secs(15), "the titan's options", |c| {
        shown(c, from, "Teleport to Lava Maze")
    })
    .await;
    let from = one.messages.len();
    one.send(continue_option(228, 2)).await;
    one.until_pinging(Duration::from_secs(10), "the titan's chat", |c| {
        said(c, from, "The lava titan does not feel like talking now.")
    })
    .await;
    let titan = nearest_npcs(&one, &[7341])[0].0;
    let from = one.texts.len();
    one.send(npc_option1(titan as i32)).await;
    one.until_pinging(Duration::from_secs(15), "the titan's options again", |c| {
        shown(c, from, "Teleport to Lava Maze")
    })
    .await;
    one.send(continue_option(228, 3)).await;
    one.until_pinging(Duration::from_secs(15), "the Lava Maze teleport", |c| {
        c.position() == [3048, 3820, 0]
    })
    .await;
    eprintln!("famtalk: the lava titan's teleport reached the Lava Maze");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// CarvedEvilTurnipListener (`carvedturnip`,
/// docs/carved-evil-turnip-listener.md): a knife used on an evil turnip
/// takes the turnip, sends the two messages and gives a carved evil turnip;
/// the knife stays.
pub(super) async fn carved_turnip_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "turnipcarve",
        [3222, 3218, 0],
        &[(0, 946, 1), (1, 12134, 1)],
    );
    let mut one = enter(address, "turnipcarve").await;
    let from = one.messages.len();
    one.send(use_item_on_item(946, 0, 12134, 1)).await;
    one.until_pinging(Duration::from_secs(15), "the turnip carved", |c| {
        c.slot_of(93, 12153).is_some()
            && c.slot_of(93, 12134).is_none()
            && c.messages[from..]
                .iter()
                .any(|(_, m)| m == "You carve a scary face into the evil turnip.")
            && c.messages[from..]
                .iter()
                .any(|(_, m)| m == "Wooo! It's enough to give you nightmares.")
    })
    .await;
    assert!(one.slot_of(93, 946).is_some(), "the knife stays");
    eprintln!("carvedturnip: the knife carved the evil turnip");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
