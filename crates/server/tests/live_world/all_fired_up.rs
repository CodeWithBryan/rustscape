//! All Fired Up's beacon network (`allfiredup`, docs/all-fired-up.md).
//!
//! A player who has finished All Fired Up (and Priest in Peril), with five
//! other beacons still burning in their saved AFU timer, fills the beacon
//! north of the Jolly Boar (38450 at 3278,3525: its child 38437 while
//! empty) with twenty logs, lights it (38438 while filled) for the
//! Firemaking experience and the six-beacon line, and hands the keeper
//! (8067) five logs as backup. Logged in again beside King Roald (648) they
//! tell him and get the ring of fire (13659). A second player repairs the
//! Death Plateau windbreak (38489 at 2953,3623: its child 38470 before the
//! repair) with a hammer, two planks and four nails, and climbs the rocks
//! it becomes (38471) to the other side (2949,3623).
use super::*;

const LOGS: i32 = 1511;
const TINDERBOX: i32 = 590;
const RING_OF_FIRE: i32 = 13659;
const BEACON: [i32; 2] = [3278, 3525];
const WINDBREAK: [i32; 2] = [2953, 3623];

fn afu_save(save: &mut Value, skills: &[(usize, i32)], burning: bool) {
    let stages = save["quests"]["questStages"]
        .as_array_mut()
        .expect("the save's quest stages");
    // All Fired Up and Priest in Peril, complete (the saved questId is the
    // Quest's index: AllFiredUp 157, PriestInPeril 99).
    for quest in [157, 99] {
        stages.push(serde_json::json!({"questId": quest.to_string(), "questStage": "100"}));
    }
    for (skill, level) in skills {
        save["skills"][*skill]["static"] = Value::String(level.to_string());
        save["skills"][*skill]["dynamic"] = Value::String(level.to_string());
    }
    // Before the tutorial is complete addExperience caps a skill at 175.
    if !save["attributes"].is_array() {
        save["attributes"] = serde_json::json!([]);
    }
    save["attributes"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}));
    if burning {
        // AFUTimer.save: River Salve, the Rag and Bone Man, Varrock Palace,
        // the Grand Exchange and Edgeville still burning.
        let mut beacons = [0; 14];
        for i in [0, 1, 3, 4, 5] {
            beacons[i] = 3000;
        }
        let core = save["core_data"].as_object_mut().unwrap();
        let timers = core
            .entry("timers")
            .or_insert_with(|| serde_json::json!({}));
        timers["AFU timer"] = serde_json::json!({"beacons": beacons.to_vec()});
    }
}

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}
fn shown(c: &Client, from: usize, what: &str) -> bool {
    c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
}

/// Continues the chatbox showing `line` once it is shown after `from`.
async fn next(one: &mut Client, from: usize, line: &str) {
    one.until_pinging(Duration::from_secs(15), line, |c| shown(c, from, line))
        .await;
    let frame = super::skill_items::continue_after(one, line);
    one.send(frame).await;
}

pub(super) async fn all_fired_up_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let mut items = vec![(0, TINDERBOX, 1)];
    for slot in 1..=25 {
        items.push((slot, LOGS, 1));
    }
    write_save_with(
        &players,
        "traceone",
        "afuone",
        [3277, 3524, 0],
        &items,
        |save| afu_save(save, &[(11, 99)], true),
    );
    let mut one = enter_welcomed(address, "afuone", 26).await;
    let xp = |c: &Client| c.skills.get(&11).map_or(0, |(_, e)| *e);

    // Fill: twenty logs onto the empty beacon.
    one.send(scenery_option(1, 38450, BEACON[0], BEACON[1]))
        .await;
    one.until_pinging(Duration::from_secs(20), "the beacon filled", |c| {
        inventory_amount(c, LOGS) == 5
    })
    .await;
    eprintln!("afuone filled the Jolly Boar beacon");
    one.pump(Duration::from_secs(3)).await;

    // Light: the experience and the sixth beacon's line.
    let before = xp(&one);
    let from = one.messages.len();
    one.send(scenery_option(1, 38450, BEACON[0], BEACON[1]))
        .await;
    one.until_pinging(Duration::from_secs(20), "the six-beacon line", |c| {
        said(
            c,
            from,
            "Congratulations on lighting 6 beacons at once! King Roald has something for you.",
        )
    })
    .await;
    one.until_pinging(Duration::from_secs(10), "the experience", |c| {
        xp(c) > before
    })
    .await;
    eprintln!("afuone lit it: {} experience", xp(&one) - before);

    // The keeper takes five logs as backup.
    let keeper = nearest_npcs(&one, &[8067])
        .first()
        .map(|(index, _)| *index)
        .expect("the Jolly Boar's keeper");
    let from = one.texts.len();
    one.send(npc_option1(keeper as i32)).await;
    next(&mut one, from, "Hello, adventurer.").await;
    next(&mut one, from, "Hello!").await;
    one.until_pinging(Duration::from_secs(15), "the keeper's options", |c| {
        shown(c, from, "Can you watch this beacon for me?")
    })
    .await;
    let from = one.texts.len();
    one.send(continue_option(228, 2)).await;
    next(&mut one, from, "Can you watch this beacon for me?").await;
    next(&mut one, from, "Do you have logs for me?").await;
    next(&mut one, from, "Yes, I do!").await;
    next(&mut one, from, "Great, hand them over.").await;
    one.until_pinging(
        Duration::from_secs(15),
        "the backup logs handed over",
        |c| shown(c, from, "Here you go!") && inventory_amount(c, LOGS) == 0,
    )
    .await;
    eprintln!("afuone gave the keeper five logs");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(3)).await;

    // King Roald: the saved "afu-mini:ring" and the ring of fire.
    let path = players.join("afuone.json");
    let mut save: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(
        save["core_data"]["timers"]["AFU timer"]["beacons"].is_array(),
        "afuone's saved AFU timer: {}",
        save["core_data"]["timers"]
    );
    save["core_data"]["location"] = Value::String("3221,3472,0".into());
    std::fs::write(&path, serde_json::to_string(&save).unwrap()).unwrap();
    let mut one = enter_welcomed(address, "afuone", 1).await;
    let roald = nearest_npcs(&one, &[648])
        .first()
        .map(|(index, _)| *index)
        .expect("King Roald");
    let from = one.texts.len();
    one.send(npc_option1(roald as i32)).await;
    next(&mut one, from, "Your Majesty! I did it!").await;
    next(&mut one, from, "Did what?").await;
    next(&mut one, from, "I lit 6 beacons at once!").await;
    one.until_pinging(Duration::from_secs(15), "the ring of fire", |c| {
        shown(c, from, "Oh, wonderful! Here is your reward then.")
            && c.slot_of(93, RING_OF_FIRE).is_some()
    })
    .await;
    eprintln!("afuone got the ring of fire from King Roald");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The Death Plateau windbreak: repair, then climb.
    let items = [(0, 2347, 1), (1, 960, 1), (2, 960, 1), (3, 4820, 4)];
    write_save_with(
        &players,
        "traceone",
        "afuclimb",
        [2954, 3623, 0],
        &items,
        |save| afu_save(save, &[(11, 99), (22, 42)], false),
    );
    let mut two = enter_welcomed(address, "afuclimb", 4).await;
    two.send(scenery_option(1, 38489, WINDBREAK[0], WINDBREAK[1]))
        .await;
    two.until_pinging(Duration::from_secs(20), "the windbreak repaired", |c| {
        inventory_amount(c, 960) == 0 && inventory_amount(c, 4820) == 0
    })
    .await;
    eprintln!("afuclimb repaired the Death Plateau windbreak");
    two.pump(Duration::from_secs(2)).await;
    two.send(scenery_option(1, 38489, WINDBREAK[0], WINDBREAK[1]))
        .await;
    two.until_pinging(Duration::from_secs(20), "the climb", |c| {
        c.position() == [2949, 3623, 0]
    })
    .await;
    eprintln!("afuclimb climbed the rocks");
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
