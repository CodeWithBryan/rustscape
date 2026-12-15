//! Tutorial Island's start and Skippy's skip (the test
//! `live_world_tutorial_island_start_and_skip`, docs/tutorial-island.md), in
//! a world of its own: the shared world runs with
//! `Options::skip_tutorial_login` (its scenarios' fresh characters predate
//! the port), this one with TutorialLoginCheck installed. A brand-new character (no save) logs in on the
//! island (the shipped `new_player_location`), and `TutorialLoginCheck`'s
//! pulse loads stage 0: the character design (771) and the "Getting
//! started" message. The design is accepted (771:362); Skippy (2796) offers
//! the skip, which loads stage 71 and puts the player by Terrova (946);
//! Terrova's leave sets `tutorial:complete`, teleports the player to
//! Lumbridge with the starter pack and welcomes them. Logged in again (the
//! lobby: the tutorial is complete) with five logs, the character lights
//! them: 200 firemaking experience, past the 175 the original allows
//! before the tutorial is complete.
use super::*;

/// The shipped `new_player_location` and stage 0's teleport.
const START: [i32; 3] = [3094, 3107, 0];
/// SkipTutorialDialogue's teleport (by Terrova).
const SKIPPED_TO: [i32; 3] = [3141, 3089, 0];
/// The leave's NORMAL teleport.
const LUMBRIDGE: [i32; 3] = [3233, 3230, 0];
const SKIPPY: i32 = 2796;
const TERROVA: i32 = 946;
/// The starter pack's 18 items, then five logs in slots 18 to 22.
const LOGS: std::ops::Range<i32> = 18..23;

fn shown(c: &Client, from: usize, what: &str) -> bool {
    c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
}

/// Sends `frame` and waits for a text containing `expect`.
async fn step(one: &mut Client, frame: Frame, expect: &str) {
    let from = one.texts.len();
    one.send(frame).await;
    one.until_pinging(Duration::from_secs(20), expect, |c| shown(c, from, expect))
        .await;
}

/// Continue on the chatbox of the last text.
fn next(one: &Client) -> Frame {
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    continue_option(last >> 16, 5)
}

/// The option with this text on the options chatbox just shown.
fn pick(one: &Client, option: &str) -> Frame {
    let at = one
        .texts
        .iter()
        .rev()
        .find(|(_, _, t)| t == option)
        .map(|(_, p, _)| *p)
        .unwrap_or_else(|| panic!("{}: no option {option:?} shown", one.name));
    continue_option(at >> 16, at & 0xffff)
}

/// Talk-to on the nearest NPC of type `id`, until a text containing
/// `expect`.
async fn talk(one: &mut Client, id: i32, expect: &str) {
    one.until_pinging(Duration::from_secs(15), "the NPC in view", |c| {
        !nearest_npcs(c, &[id]).is_empty()
    })
    .await;
    let from = one.texts.len();
    npc_action_until(
        one,
        &format!("Talk-to's {expect:?}"),
        |c| nearest_npcs(c, &[id]).first().map(|(i, _)| *i as i32),
        npc_option1,
        |c| shown(c, from, expect),
    )
    .await;
}

async fn tutorial_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let _ = std::fs::remove_file(players.join("tutnew.json"));
    // A brand-new character starts on the island; two ticks after the login
    // TutorialLoginCheck's pulse loads stage 0.
    let mut one = enter(address, "tutnew").await;
    assert_eq!(
        one.position(),
        START,
        "a new character starts on the island"
    );
    one.until_pinging(Duration::from_secs(20), "the character design (771)", |c| {
        c.opened.iter().any(|(_, id)| *id == 771)
    })
    .await;
    one.until_pinging(Duration::from_secs(20), "stage 0's message", |c| {
        shown(c, 0, "Please take a moment to design your character.")
    })
    .await;
    assert!(
        one.texts
            .iter()
            .any(|(_, p, t)| *p >> 16 == 371 && t == "0% Done"),
        "the progress bar (371:1) reads 0% Done"
    );
    eprintln!("tutnew started on the island in the character design");

    // Accept the design (CharacterDesign.confirm, the interface closed).
    one.send(button(771, 362)).await;
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Skippy's skip: stage 71 and the teleport by Terrova.
    talk(&mut one, SKIPPY, "Choose wisely!").await;
    let frame = next(&one);
    step(&mut one, frame, "Yes, I'd like to skip the tutorial.").await;
    let frame = pick(&one, "Yes, I'd like to skip the tutorial.");
    step(&mut one, frame, "You have almost completed the tutorial!").await;
    one.until_pinging(Duration::from_secs(10), "the skip's teleport", |c| {
        c.position() == SKIPPED_TO
    })
    .await;
    eprintln!("tutnew skipped to stage 71 by Terrova");

    // Terrova's leave.
    talk(&mut one, TERROVA, "Well, you're all finished here now.").await;
    let frame = next(&one);
    step(&mut one, frame, "Yes, I'm ready.").await;
    let frame = pick(&one, "Yes, I'm ready.");
    step(&mut one, frame, "I'm ready to go now, thank you.").await;
    let frame = next(&one);
    step(&mut one, frame, "Welcome to Lumbridge!").await;
    one.until_pinging(Duration::from_secs(20), "the teleport to Lumbridge", |c| {
        c.position() == LUMBRIDGE
    })
    .await;
    one.until_pinging(Duration::from_secs(10), "the starter pack", |c| {
        c.containers.get(&93).is_some_and(|items| items.len() == 18)
            && c.slot_of(93, 590) == Some(1)
    })
    .await;
    eprintln!("tutnew left the island for Lumbridge with the starter pack");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The save holds tutorial:complete; five logs are added to it.
    let path = players.join("tutnew.json");
    let mut save: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(
        save["attributes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["key"] == "tutorial:complete" && a["value"] == true),
        "the save holds tutorial:complete"
    );
    let inventory = save["core_data"]["inventory"].as_array_mut().unwrap();
    for slot in LOGS {
        inventory.push(serde_json::json!({"slot": slot.to_string(), "id": "1511",
            "amount": "1", "charge": "1000"}));
    }
    std::fs::write(&path, serde_json::to_string(&save).unwrap()).unwrap();

    // Five logs lit: 200 experience, past the tutorial's 175.
    let mut one = enter_welcomed(address, "tutnew", 23).await;
    for slot in LOGS {
        let from = one.messages.len();
        one.send(use_item_on_item(590, 1, 1511, slot)).await;
        one.until_pinging(Duration::from_secs(40), "the fire", |c| {
            c.messages[from..]
                .iter()
                .any(|(_, m)| m == "The fire catches and the logs begin to burn.")
        })
        .await;
    }
    one.until_pinging(Duration::from_secs(10), "the experience", |c| {
        c.skills.get(&11).is_some_and(|s| s.1 == 200)
    })
    .await;
    eprintln!("tutnew lit five logs: 200 firemaking experience, past the tutorial's 175");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

#[test]
fn live_world_tutorial_island_start_and_skip() {
    let Some((cache, data)) = inputs() else {
        eprintln!(
            "SKIPPED: the live world needs assets/cache and runs/startup-loaders-oracle/template (or RS09_CACHE / RS09_STARTUP_WORLD)"
        );
        return;
    };
    let saves = std::env::temp_dir().join(format!("rs09-live-tutorial-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&saves);
    let running = server::start(Options {
        data,
        cache: cache.clone(),
        saves: saves.clone(),
        verbose: std::env::var_os("RS09_LIVE_VERBOSE").is_some(),
        event_probe: Vec::new(),
        content_probe: None,
        quest_probe: false,
        skip_tutorial_login: false,
    })
    .expect("the live world boots");
    let limits = rs09_cache::Limits::default();
    let catalog = Arc::new(
        rs09_server::catalog::Catalog::new(
            rs09_cache::store::Store::open(
                &cache,
                rs09_cache::store::StorageMode::Resident,
                limits,
            )
            .unwrap(),
            limits,
            1024,
            16 * 1024 * 1024,
        )
        .unwrap(),
    );
    let tokio = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    let service = Service::new(
        catalog,
        Config {
            authenticator: Some(running.authenticator.clone()),
            world: Some(running.gate.clone()),
            ..Config::default()
        },
        530,
    )
    .unwrap();
    tokio.block_on(async {
        let server = service
            .start("127.0.0.1:0".parse().unwrap(), None)
            .await
            .unwrap();
        tutorial_scenario(server.tcp, &saves).await;
        server.shutdown().await.unwrap();
    });
    running.stop();
    let _ = std::fs::remove_dir_all(&saves);
}
