//! Ship travel (`shipkaramja`, `shipentrana`, `shipbrimhaven`;
//! docs/ships.md): characters made from traceone's save sail with the
//! seamen, the customs officers, the Monks of Entrana and Captain Barnaby,
//! cross the gangplanks (PortsObjectPlugin) and arrive through
//! ShipTravelPulse.
use super::*;

const COINS: i32 = 995;
const BRONZE_DAGGER: i32 = 1205;
/// Pirate's Treasure's quest index (`Quest(PIRATES_TREASURE, 23, ...)`).
const PIRATES_TREASURE: &str = "23";
/// The sailing interface ShipTravelPulse opens.
const SAILING: i32 = 299;

const SEAMEN: [i32; 3] = [376, 377, 378];
const CUSTOMS: [i32; 1] = [380];
const SARIM_MONKS: [i32; 3] = [2728, 657, 2729];
const ENTRANA_MONKS: [i32; 3] = [2730, 658, 2731];
/// Captain Barnaby's spawn (381) morphs into 4974 for every player.
const BARNABY: [i32; 2] = [381, 4974];

fn pirates_treasure(save: &mut Value) {
    let stages = save["quests"]["questStages"]
        .as_array_mut()
        .expect("the save's quest stages");
    match stages.iter_mut().find(|s| s["questId"] == PIRATES_TREASURE) {
        Some(stage) => stage["questStage"] = Value::String("100".into()),
        None => stages.push(serde_json::json!({"questId": PIRATES_TREASURE, "questStage": "100"})),
    }
}

fn nearest_of(c: &Client, ids: &[i32]) -> Option<i32> {
    let base = c.base?;
    let me = c.position();
    c.npcs
        .actors
        .iter()
        .filter(|(_, n)| ids.contains(&n.type_id))
        .min_by_key(|(_, n)| {
            let at = [base[0] + n.tile[0], base[1] + n.tile[1]];
            (at[0] - me[0]).abs().max((at[1] - me[1]).abs())
        })
        .map(|(i, _)| *i as i32)
}

/// The position with the plane of the last player update (the rebuild's
/// base keeps the plane of the last rebuild).
fn here(c: &Client) -> [i32; 3] {
    let [x, y, _] = c.position();
    [x, y, c.players.plane]
}

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}

/// Sends option `option` of the nearest NPC of `ids` until a text holding
/// `what` shows (the NPC is picked again when the walk ends short).
async fn npc_says(c: &mut Client, ids: &[i32], option: i32, what: &str) {
    let from = c.texts.len();
    npc_action_until(
        c,
        &format!("option {option}'s {what:?}"),
        |c| nearest_of(c, ids),
        |i| npc_option(option, i),
        |c| c.texts[from..].iter().any(|(_, _, t)| t.contains(what)),
    )
    .await;
}

/// Waits for ShipTravelPulse's arrival: at `to`, "The ship arrives at
/// `name`." shown, the sailing interface opened on the way.
async fn arrives(c: &mut Client, from: usize, opened: usize, name: &str, to: [i32; 3]) {
    let line = format!("The ship arrives at {name}.");
    c.until_pinging(Duration::from_secs(40), &line, |c| {
        here(c) == to && c.texts[from..].iter().any(|(_, _, t)| *t == line)
    })
    .await;
    assert!(
        c.opened[opened..].iter().any(|(_, id)| *id == SAILING),
        "{}: the sailing interface opened",
        c.name
    );
    eprintln!("{} arrived at {name} ({to:?})", c.name);
}

/// Crosses the gangplank `id` at `at` until the position is `to`.
async fn cross(c: &mut Client, id: i32, at: [i32; 2], to: [i32; 3]) {
    c.send(scenery_option(1, id, at[0], at[1])).await;
    c.until_pinging(Duration::from_secs(20), "across the gangplank", |c| {
        here(c) == to
    })
    .await;
    eprintln!("{} crossed gangplank {id} to {to:?}", c.name);
}

async fn settle(c: &mut Client) {
    let mut ping = Instant::now();
    for _ in 0..5 {
        c.pump_pinging(&mut ping, Duration::from_millis(200)).await;
    }
}

async fn leave(c: Client) {
    let mut c = c;
    c.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Port Sarim to Karamja and back. `seakaramja` (60 coins, Pirate's
/// Treasure not complete) uses Pay-fare on a seaman: the message that
/// Pay-fare needs the quest, then the talk; "Yes, please." pays 30 coins
/// and sails (PORT_SARIM_TO_KARAMAJA). On Karamja the gangplank (2082)
/// takes him to the dock, and the customs officer's talk ("Can I journey
/// on this ship?", the search, "Ok.") takes his other 30 coins and sails
/// him back to Port Sarim (KARAMJAMA_TO_PORT_SARIM). `searum` (Pirate's
/// Treasure complete, 30 coins and three karamjan rum) uses Pay-fare on the
/// customs officer: the rum is found, half of it confiscated (the loop
/// re-reads the amount), and he stays.
pub async fn ship_karamja_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "seakaramja",
        [3029, 3219, 0],
        &[(0, COINS, 60)],
    );
    let mut sea = enter(address, "seakaramja").await;
    settle(&mut sea).await;
    let messages = sea.messages.len();
    npc_says(
        &mut sea,
        &SEAMEN,
        3,
        "Do you want to go on a trip to Karamja?",
    )
    .await;
    assert!(
        said(
            &sea,
            messages,
            "You may only use the Pay-fare option after completing Pirate's Treasure."
        ),
        "seakaramja: Pay-fare refused without the quest: {:?}",
        &sea.messages[messages..]
    );
    tutor_continue(&mut sea, "The trip will cost you 30 coins.").await;
    tutor_continue(&mut sea, "Yes, please.").await;
    tutor_choose(&mut sea, "Yes, please.", "Yes, please.").await;
    let (texts, opened, messages) = (sea.texts.len(), sea.opened.len(), sea.messages.len());
    let last = sea.texts.last().map_or(0, |(_, p, _)| *p);
    sea.send(continue_option(last >> 16, 5)).await;
    arrives(&mut sea, texts, opened, "Karamja", [2956, 3143, 1]).await;
    assert!(said(&sea, messages, "You pay 30 coins and board the ship."));
    assert_eq!(tutor_held(&sea, COINS), 30, "seakaramja paid 30 coins");
    cross(&mut sea, 2082, [2956, 3144], [2956, 3146, 0]).await;

    npc_says(&mut sea, &CUSTOMS, 1, "Can I help you?").await;
    tutor_continue(&mut sea, "Can I journey on this ship?").await;
    tutor_choose(
        &mut sea,
        "Can I journey on this ship?",
        "Can I journey on this ship?",
    )
    .await;
    tutor_continue(&mut sea, "You need to be searched before you can board?").await;
    tutor_continue(&mut sea, "Search away, I have nothing to hide.").await;
    tutor_choose(
        &mut sea,
        "Search away, I have nothing to hide.",
        "Search away, I have nothing to hide.",
    )
    .await;
    tutor_continue(&mut sea, "but it's all legal.").await;
    tutor_continue(&mut sea, "Oh, I'll not bother then.").await;
    tutor_choose(&mut sea, "Ok.", "Ok.").await;
    let (texts, opened, messages) = (sea.texts.len(), sea.opened.len(), sea.messages.len());
    let last = sea.texts.last().map_or(0, |(_, p, _)| *p);
    sea.send(continue_option(last >> 16, 5)).await;
    arrives(&mut sea, texts, opened, "Port Sarim", [3029, 3217, 0]).await;
    assert!(said(&sea, messages, "You pay 30 coins and board the ship."));
    assert_eq!(
        tutor_held(&sea, COINS),
        0,
        "seakaramja paid the customs 30 coins"
    );
    leave(sea).await;

    // The rum: Pay-fare with Pirate's Treasure complete finds it.
    write_save_with(
        &players,
        "traceone",
        "searum",
        [2955, 3147, 0],
        &[(0, COINS, 30), (1, 431, 1), (2, 431, 1), (3, 431, 1)],
        pirates_treasure,
    );
    let mut rum = enter(address, "searum").await;
    settle(&mut rum).await;
    npc_says(&mut rum, &CUSTOMS, 3, "Aha, trying to smuggle rum are we?").await;
    tutor_continue(&mut rum, "Umm... it's for personal use?").await;
    let messages = rum.messages.len();
    let last = rum.texts.last().map_or(0, |(_, p, _)| *p);
    rum.send(continue_option(last >> 16, 5)).await;
    rum.until_pinging(Duration::from_secs(15), "the rum confiscated", |c| {
        said(c, messages, "The customs officer confiscates your rum.")
            && said(
                c,
                messages,
                "You will need to find some way to smuggle it off the island...",
            )
    })
    .await;
    rum.pump(Duration::from_millis(1200)).await;
    // `for (i = 0; i < getAmount(rum); i++) remove(rum)`: two of three.
    assert_eq!(tutor_held(&rum, 431), 1, "searum keeps one rum");
    assert_eq!(tutor_held(&rum, COINS), 30, "searum paid nothing");
    assert!(
        rum.position()[0] < 3000 && here(&rum)[2] == 0,
        "searum stays on Karamja: {:?}",
        here(&rum)
    );
    eprintln!("searum: two of three rum confiscated");
    leave(rum).await;
}

/// Port Sarim to Entrana and back. `seadagger` (a bronze dagger carried)
/// is refused by Take-boat (EntranaListeners' dialogue file) and by the
/// monk's talk after the search; `seamonk` (nothing to hide) is searched,
/// sails (PORT_SARIM_TO_ENTRANA), crosses the gangplank (2415) and takes
/// the boat back with an Entrana monk (ENTRANA_TO_PORT_SARIM).
pub async fn ship_entrana_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let quay = [3048, 3234, 0];
    write_save(
        &players,
        "traceone",
        "seadagger",
        quay,
        &[(0, BRONZE_DAGGER, 1)],
    );
    let mut dagger = enter(address, "seadagger").await;
    settle(&mut dagger).await;
    npc_says(
        &mut dagger,
        &SARIM_MONKS,
        3,
        "NO WEAPONS OR ARMOUR are permitted on holy",
    )
    .await;
    tutor_continue(&mut dagger, "Do not try to deceive us again.").await;
    eprintln!("seadagger: Take-boat refused");
    let last = dagger.texts.last().map_or(0, |(_, p, _)| *p);
    dagger.send(continue_option(last >> 16, 5)).await;
    dagger.pump(Duration::from_millis(1200)).await;

    npc_says(
        &mut dagger,
        &SARIM_MONKS,
        1,
        "Do you seek passage to holy Entrana?",
    )
    .await;
    tutor_continue(&mut dagger, "Yes, okay, I'm ready to go.").await;
    tutor_choose(
        &mut dagger,
        "Yes, okay, I'm ready to go.",
        "Yes, okay, I'm ready to go.",
    )
    .await;
    tutor_continue(&mut dagger, "Very well. One moment please.").await;
    tutor_continue(&mut dagger, "The monk quickly searches you.").await;
    tutor_continue(&mut dagger, "NO WEAPONS OR ARMOUR are permitted on holy").await;
    tutor_continue(&mut dagger, "Do not try to deceive us again.").await;
    let last = dagger.texts.last().map_or(0, |(_, p, _)| *p);
    dagger.send(continue_option(last >> 16, 5)).await;
    dagger.pump(Duration::from_millis(3000)).await;
    assert!(
        dagger.position()[1] > 3200 && dagger.position()[0] > 3000,
        "seadagger stays at Port Sarim: {:?}",
        dagger.position()
    );
    eprintln!("seadagger: the monk's search refused him");
    leave(dagger).await;

    write_save(&players, "traceone", "seamonk", quay, &[]);
    let mut monk = enter(address, "seamonk").await;
    settle(&mut monk).await;
    npc_says(
        &mut monk,
        &SARIM_MONKS,
        1,
        "Do you seek passage to holy Entrana?",
    )
    .await;
    tutor_continue(&mut monk, "Yes, okay, I'm ready to go.").await;
    tutor_choose(
        &mut monk,
        "Yes, okay, I'm ready to go.",
        "Yes, okay, I'm ready to go.",
    )
    .await;
    tutor_continue(&mut monk, "Very well. One moment please.").await;
    tutor_continue(&mut monk, "The monk quickly searches you.").await;
    tutor_continue(
        &mut monk,
        "All is satisfactory. You may board the boat now.",
    )
    .await;
    let (texts, opened) = (monk.texts.len(), monk.opened.len());
    let last = monk.texts.last().map_or(0, |(_, p, _)| *p);
    monk.send(continue_option(last >> 16, 5)).await;
    arrives(&mut monk, texts, opened, "Entrana", [2834, 3331, 1]).await;
    cross(&mut monk, 2415, [2834, 3333], [2834, 3335, 0]).await;

    let (texts, opened) = (monk.texts.len(), monk.opened.len());
    npc_action_until(
        &mut monk,
        "Take-boat off Entrana",
        |c| nearest_of(c, &ENTRANA_MONKS),
        |i| npc_option(3, i),
        |c| c.opened[opened..].iter().any(|(_, id)| *id == SAILING),
    )
    .await;
    arrives(&mut monk, texts, opened, "Port Sarim", [3048, 3234, 0]).await;
    leave(monk).await;
}

/// Ardougne to Brimhaven and back. `seabrim` (60 coins, Pirate's Treasure
/// complete) talks to Captain Barnaby (381, shown as 4974): "Yes please."
/// pays 30 coins and sails (ARDOUGNE_TO_BRIMHAVEN); the gangplank (2088)
/// takes him to the dock, where the customs officer's Pay-fare finds no
/// rum and takes 30 coins for BRIMHAVEN_TO_ARDOUGNE. At Ardougne,
/// Barnaby's Pay-fare with no coins left says so.
pub async fn ship_brimhaven_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "seabrim",
        [2683, 3274, 0],
        &[(0, COINS, 60)],
        pirates_treasure,
    );
    let mut brim = enter(address, "seabrim").await;
    settle(&mut brim).await;
    npc_says(
        &mut brim,
        &BARNABY,
        1,
        "Do you want to go on a trip to Brimhaven?",
    )
    .await;
    tutor_continue(&mut brim, "The trip will cost you 30 coins.").await;
    tutor_continue(&mut brim, "Yes please.").await;
    tutor_choose(&mut brim, "Yes please.", "Yes please.").await;
    let (texts, opened, messages) = (brim.texts.len(), brim.opened.len(), brim.messages.len());
    let last = brim.texts.last().map_or(0, |(_, p, _)| *p);
    brim.send(continue_option(last >> 16, 5)).await;
    arrives(&mut brim, texts, opened, "Brimhaven", [2775, 3234, 1]).await;
    assert!(said(
        &brim,
        messages,
        "You pay 30 coins and board the ship."
    ));
    assert_eq!(
        tutor_held(&brim, COINS),
        30,
        "seabrim paid Barnaby 30 coins"
    );
    cross(&mut brim, 2088, [2774, 3234], [2772, 3234, 0]).await;

    npc_says(&mut brim, &CUSTOMS, 3, "but it's all legal.").await;
    tutor_continue(&mut brim, "Oh, I'll not bother then.").await;
    tutor_choose(&mut brim, "Ok.", "Ok.").await;
    let (texts, opened, messages) = (brim.texts.len(), brim.opened.len(), brim.messages.len());
    let last = brim.texts.last().map_or(0, |(_, p, _)| *p);
    brim.send(continue_option(last >> 16, 5)).await;
    arrives(&mut brim, texts, opened, "Ardougne", [2683, 3268, 1]).await;
    assert!(said(
        &brim,
        messages,
        "You pay 30 coins and board the ship."
    ));
    assert_eq!(
        tutor_held(&brim, COINS),
        0,
        "seabrim paid the customs 30 coins"
    );

    cross(&mut brim, 2086, [2683, 3269], [2683, 3271, 0]).await;
    let messages = brim.messages.len();
    npc_action_until(
        &mut brim,
        "Barnaby's Pay-fare without coins",
        |c| nearest_of(c, &BARNABY),
        |i| npc_option(3, i),
        |c| said(c, messages, "You don't have enough coins."),
    )
    .await;
    eprintln!("seabrim: Barnaby's Pay-fare without coins refused");
    leave(brim).await;
}
