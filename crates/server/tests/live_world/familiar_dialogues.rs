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

/// KittenInteractDialogue (`kittentalk`, docs/summoning-dialogues.md): a
/// kitten dropped in Lumbridge's courtyard; its "Interact-with" (the
/// fourth option) opens the three options. "Stroke" sends the player's line
/// and its continue ends the dialogue; "Chase vermin" with no NPC named
/// "...rat..." in reach answers "Your cat cannot get to its prey."; "Shoo
/// away", "Yes I am." dismisses the kitten for good ("The cat has run
/// away.").
pub(super) async fn kitten_talk_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "kittentalk",
        [3222, 3218, 0],
        &[(0, 1555, 1)],
    );
    let mut one = enter(address, "kittentalk").await;
    let shown = |c: &Client, from: usize, what: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
    };
    let said =
        |c: &Client, from: usize, what: &str| c.messages[from..].iter().any(|(_, m)| m == what);
    let slot = one.slot_of(93, 1555).expect("the kitten in the inventory");
    one.send(item_option5(1555, slot)).await;
    one.until_pinging(Duration::from_secs(15), "the kitten dropped", |c| {
        c.slot_of(93, 1555).is_none() && !nearest_npcs(c, &[761]).is_empty()
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    async fn interact(one: &mut Client, shown: impl Fn(&Client, usize, &str) -> bool) {
        let kitten = nearest_npcs(one, &[761])[0].0;
        let from = one.texts.len();
        one.send(rs09_protocol::game::menu::npc_option(3, kitten as i32).unwrap())
            .await;
        one.until_pinging(Duration::from_secs(15), "the kitten's options", |c| {
            shown(c, from, "Chase vermin")
        })
        .await;
    }

    // Stroke.
    interact(&mut one, shown).await;
    let from = one.texts.len();
    one.send(continue_option(230, 2)).await;
    one.until_pinging(Duration::from_secs(10), "the stroke line", |c| {
        shown(c, from, "That cat sure loves to be stroked.")
    })
    .await;
    one.send(continue_option(64, 5)).await;
    one.pump(Duration::from_secs(2)).await;
    eprintln!("kittentalk: the kitten was stroked");

    // Chase vermin, with no rat in reach.
    interact(&mut one, shown).await;
    let from = one.messages.len();
    one.send(continue_option(230, 3)).await;
    one.until_pinging(Duration::from_secs(10), "the chase refused", |c| {
        said(c, from, "Your cat cannot get to its prey.")
    })
    .await;
    eprintln!("kittentalk: the kitten cannot get to its prey");

    // Shoo away: Yes.
    interact(&mut one, shown).await;
    let from = one.texts.len();
    one.send(continue_option(230, 4)).await;
    one.until_pinging(Duration::from_secs(10), "the shoo question", |c| {
        shown(c, from, "Yes I am.")
    })
    .await;
    let from = one.messages.len();
    one.send(continue_option(228, 2)).await;
    one.until_pinging(Duration::from_secs(10), "the kitten gone", |c| {
        said(c, from, "The cat has run away.") && nearest_npcs(c, &[761]).is_empty()
    })
    .await;
    assert!(
        one.slot_of(93, 1555).is_none(),
        "the kitten is not given back"
    );
    eprintln!("kittentalk: the kitten ran away");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// MacawNPC's MacawDialogue, RemoteViewDialogue and RemoteViewer
/// (`macawview`, docs/summoning-dialogues.md): a summoned macaw's
/// "Interact": "Chat" (the macaw's line, the player's answer, the end);
/// "Remote view", "East": "You send the macaw to fly to the east...", the
/// camera's POSITION and ROTATION five ticks on, its RESET thirteen ticks
/// later; "Withdraw" from an empty macaw: "Your familiar is not carrying
/// any items that you can withdraw.".
pub(super) async fn macaw_view_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "macawview",
        [3222, 3218, 0],
        &[(0, 12071, 1)],
        |save| {
            // Wolf Whistle done (summoning needs it).
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "146", "questStage": "100"}));
            save["skills"][23]["static"] = Value::String("99".into());
            save["skills"][23]["dynamic"] = Value::String("99".into());
        },
    );
    let mut one = enter(address, "macawview").await;
    let shown = |c: &Client, from: usize, what: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
    };
    let said =
        |c: &Client, from: usize, what: &str| c.messages[from..].iter().any(|(_, m)| m == what);
    let slot = one.slot_of(93, 12071).expect("the macaw pouch");
    one.send(item_option4(12071, slot)).await;
    one.until_pinging(Duration::from_secs(15), "the macaw summoned", |c| {
        c.slot_of(93, 12071).is_none() && !nearest_npcs(c, &[6851]).is_empty()
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    async fn interact(one: &mut Client, shown: impl Fn(&Client, usize, &str) -> bool) {
        let macaw = nearest_npcs(one, &[6851])[0].0;
        let from = one.texts.len();
        one.send(npc_option1(macaw as i32)).await;
        one.until_pinging(Duration::from_secs(15), "the macaw's options", |c| {
            shown(c, from, "Remote view")
        })
        .await;
    }

    // Chat.
    interact(&mut one, shown).await;
    let from = one.texts.len();
    one.send(continue_option(230, 2)).await;
    one.until_pinging(Duration::from_secs(10), "the macaw's line", |c| {
        shown(c, from, "Gimme the rum!")
    })
    .await;
    let from = one.texts.len();
    one.send(continue_option(241, 5)).await;
    one.until_pinging(Duration::from_secs(10), "the player's answer", |c| {
        shown(c, from, "is a law about feeding birds alcohol.")
    })
    .await;
    one.send(continue_option(65, 6)).await;
    one.pump(Duration::from_secs(2)).await;
    eprintln!("macawview: the macaw wants the rum");

    // Remote view, East.
    interact(&mut one, shown).await;
    let from = one.texts.len();
    one.send(continue_option(230, 3)).await;
    one.until_pinging(Duration::from_secs(10), "the view directions", |c| {
        shown(c, from, "Straight up")
    })
    .await;
    let (messages, frames) = (one.messages.len(), one.frames.len());
    one.send(continue_option(234, 3)).await;
    one.until_pinging(Duration::from_secs(10), "the macaw sent east", |c| {
        said(c, messages, "You send the macaw to fly to the east...")
    })
    .await;
    one.until_pinging(Duration::from_secs(10), "the camera moved", |c| {
        let ops: Vec<u8> = c.frames[frames..].iter().map(|f| f.opcode).collect();
        ops.contains(&154) && ops.contains(&125)
    })
    .await;
    let moved = one.frames.len();
    one.until_pinging(Duration::from_secs(20), "the camera reset", |c| {
        c.frames[moved..].iter().any(|f| f.opcode == 24)
    })
    .await;
    eprintln!("macawview: the remote view moved the camera and reset it");

    // Withdraw from an empty macaw.
    interact(&mut one, shown).await;
    let from = one.messages.len();
    one.send(continue_option(230, 4)).await;
    one.until_pinging(Duration::from_secs(10), "the withdraw refusal", |c| {
        said(
            c,
            from,
            "Your familiar is not carrying any items that you can withdraw.",
        )
    })
    .await;
    eprintln!("macawview: an empty macaw has nothing to withdraw");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    macaw_expires_during_view(address, saves).await;
}

/// `macawexpire`: a saved macaw with 75 ticks left (FamiliarManager.parse,
/// spawned at login). Remote view starts so that the view pulse moves the
/// camera before the macaw vanishes (ticks 0, `dismiss()`) and the reset
/// pulse runs after: RemoteViewer still holds the familiar object, so
/// `reset()` calls it, unlocks the player and resets the camera (the player
/// walks again).
async fn macaw_expires_during_view(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "macawexpire",
        [3222, 3218, 0],
        &[],
        |save| {
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "146", "questStage": "100"}));
            save["skills"][23]["static"] = Value::String("99".into());
            save["skills"][23]["dynamic"] = Value::String("99".into());
            save["familiarManager"] = serde_json::json!({
                "petDetails": {},
                "familiar": {"originalId": "6851", "ticks": "75", "specialPoints": "60", "lifepoints": 8},
            });
        },
    );
    let mut one = enter(address, "macawexpire").await;
    let shown = |c: &Client, from: usize, what: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
    };
    let said_at = |c: &Client, what: &str| c.messages.iter().position(|(_, m)| m.contains(what));
    one.until_pinging(Duration::from_secs(15), "the saved macaw", |c| {
        !nearest_npcs(c, &[6851]).is_empty()
    })
    .await;
    // Ticks 50: "You have 30 seconds before your familiar vanishes."
    one.until_pinging(Duration::from_secs(30), "the 30-second warning", |c| {
        said_at(c, "30 seconds before your familiar vanishes").is_some()
    })
    .await;
    // Start the view about 37 ticks later: the camera moves 5 ticks after
    // (before ticks 0), the reset is 13 ticks after that (after ticks 0).
    // (Pinging: the server closes a session silent for 20 seconds.)
    let mut ping = Instant::now();
    for _ in 0..22 {
        one.pump_pinging(&mut ping, Duration::from_secs(1)).await;
    }
    let macaw = nearest_npcs(&one, &[6851])
        .first()
        .unwrap_or_else(|| {
            panic!(
                "macawexpire: no macaw before the view (closed: {}, messages {:?})",
                one.closed, one.messages
            )
        })
        .0;
    let from = one.texts.len();
    one.send(npc_option1(macaw as i32)).await;
    one.until_pinging(Duration::from_secs(10), "the macaw's options", |c| {
        shown(c, from, "Remote view")
    })
    .await;
    let from = one.texts.len();
    one.send(continue_option(230, 3)).await;
    one.until_pinging(Duration::from_secs(10), "the view directions", |c| {
        shown(c, from, "Straight up")
    })
    .await;
    let frames = one.frames.len();
    one.send(continue_option(234, 3)).await;
    one.until_pinging(Duration::from_secs(10), "the camera moved", |c| {
        let ops: Vec<u8> = c.frames[frames..].iter().map(|f| f.opcode).collect();
        ops.contains(&154) && ops.contains(&125)
    })
    .await;
    assert!(
        said_at(&one, "Your familiar has vanished.").is_none(),
        "the macaw vanished before the view: start the view earlier"
    );
    let moved = one.frames.len();
    one.until_pinging(Duration::from_secs(15), "the macaw vanished", |c| {
        said_at(c, "Your familiar has vanished.").is_some()
    })
    .await;
    assert!(
        !one.frames[moved..].iter().any(|f| f.opcode == 24),
        "the camera reset before the macaw vanished: start the view later"
    );
    one.until_pinging(Duration::from_secs(15), "the camera reset", |c| {
        c.frames[moved..].iter().any(|f| f.opcode == 24)
    })
    .await;
    // Unlocked: the player walks.
    let at = one.position();
    one.send(actions::worldspace_walk(at[0] + 2, at[1], false))
        .await;
    one.until_pinging(Duration::from_secs(10), "the player walked", |c| {
        c.position() != at
    })
    .await;
    eprintln!(
        "macawexpire: the macaw vanished during the view; the reset still unlocked the player"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
