//! Barbarian pyre ships (`pyreship`, docs/pyre-site.md).
//!
//! - `pyreone` (Otto's pyre ship training started, `barbtraining:pyreship`
//!   at 1) holds logs, chewed bones, a tinderbox, a bronze axe and bones. The
//!   pyre site at 2507,3518 (rotation 0) takes "construct": the carved logs
//!   (25288, 25289) and the boat (25290 to 25294) appear at 2506,3516; at
//!   the fifth stage the logs and bones go, 10 Crafting and 40 Firemaking
//!   experience, the peaceful spirit (754) and the three "laid to rest"
//!   lines with a reward in the pack; the boat goes at the end. Saved:
//!   the training at 2 and one prayer bonus charge, which the next bone
//!   buried spends (4.5 x 4 = 18 Prayer experience).
//! - `pyretwo` (high combat stats, a whip, Protect from Melee, two mangled
//!   bones) burns one at 2519,3519: the
//!   ferocious spirit (752) appears; "construct" again is refused ("You must
//!   defeat the barbarian spirit first."); the player kills the spirit and
//!   the next "construct" at 2507,3518 starts a ritual (the carved log at
//!   2506,3516) that raises a second spirit.
use super::*;

const LOGS: i32 = 1511;
const CHEWED: i32 = 11338;
const MANGLED: i32 = 11337;
const TINDERBOX: i32 = 590;
const BRONZE_AXE: i32 = 1351;
const BONES: i32 = 526;
const SITE: i32 = 25286;

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}
fn shown(c: &Client, from: usize, what: &str) -> bool {
    c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
}
fn loc_added(c: &Client, from: usize, at: [i32; 2], id: i32) -> bool {
    c.locs[from..]
        .iter()
        .any(|(_, added, l, _, i)| *added && *l == at && *i == id)
}
fn xp(c: &Client, skill: i32) -> i32 {
    c.skills.get(&skill).map(|s| s.1).unwrap_or(0)
}

/// A save at `at` with Otto's pyre ship training started, the tutorial
/// complete (no 175 experience cap) and the given levels.
fn pyre_save(
    players: &std::path::Path,
    name: &str,
    at: [i32; 3],
    inventory: &[(i32, i32, i32)],
    levels: &[(usize, i32)],
    equipment: Value,
) {
    write_save_with(players, "traceone", name, at, inventory, |save| {
        save["core_data"]["equipment"] = equipment;
        if !save["attributes"].is_array() {
            save["attributes"] = serde_json::json!([]);
        }
        let attributes = save["attributes"].as_array_mut().unwrap();
        if !attributes.iter().any(|e| e["key"] == "tutorial:complete") {
            attributes.push(
                serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}),
            );
        }
        attributes
            .push(serde_json::json!({"key": "barbtraining:pyreship", "type": "int", "value": "1"}));
        for (skill, level) in levels {
            save["skills"][*skill]["static"] = Value::String(level.to_string());
            save["skills"][*skill]["dynamic"] = Value::String(level.to_string());
            // The current hitpoints and prayer points are saved apart.
            match skill {
                3 => save["skills"][3]["lifepoints"] = Value::String(level.to_string()),
                5 => save["skills"][5]["prayerPoints"] = Value::String(format!("{level}.0")),
                _ => {}
            }
        }
    });
}

/// The saved attribute `key`'s value, if any.
fn attribute(save: &Value, key: &str) -> Option<String> {
    save["attributes"].as_array().and_then(|a| {
        a.iter()
            .find(|e| e["key"] == key)
            .map(|e| e["value"].to_string().trim_matches('"').to_owned())
    })
}

pub(super) async fn pyre_ship_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    pyre_save(
        &players,
        "pyreone",
        [2507, 3520, 0],
        &[
            (0, LOGS, 1),
            (1, CHEWED, 1),
            (2, TINDERBOX, 1),
            (3, BRONZE_AXE, 1),
            (4, BONES, 1),
        ],
        &[],
        serde_json::json!([]),
    );
    let mut one = enter_welcomed(address, "pyreone", 5).await;
    one.pump(Duration::from_secs(2)).await;
    let (crafting, firemaking) = (xp(&one, 12), xp(&one, 11));

    let (from, locs) = (one.messages.len(), one.locs.len());
    one.send(scenery_option(1, SITE, 2507, 3518)).await;
    one.until_pinging(Duration::from_secs(20), "the carved log", |c| {
        loc_added(c, locs, [2506, 3516], 25288)
    })
    .await;
    eprintln!("pyreone carves the log at 2506,3516");
    one.until_pinging(Duration::from_secs(40), "the spirit laid to rest", |c| {
        said(c, from, "pack.")
    })
    .await;
    one.until_pinging(Duration::from_secs(5), "the peaceful spirit", |c| {
        !nearest_npcs(c, &[754]).is_empty()
    })
    .await;
    for line in pyre_lines() {
        assert!(
            said(&one, from, line),
            "{line:?} in {:?}",
            &one.messages[from..]
        );
    }
    one.pump(Duration::from_secs(1)).await;
    assert_eq!(inventory_amount(&one, LOGS), 0, "the logs are burnt");
    assert_eq!(inventory_amount(&one, CHEWED), 0, "the bones are burnt");
    assert_eq!(xp(&one, 12) - crafting, 10, "10 Crafting experience");
    assert_eq!(xp(&one, 11) - firemaking, 40, "40 Firemaking experience");
    // One reward (PyreSiteListener.getRandomItem): a two-of item that does
    // not stack (unfinished ranarr potions, diamonds, mithril grapples)
    // takes two slots.
    let pack = one.containers.get(&93).cloned().unwrap_or_default();
    let rewards: Vec<(i32, i32)> = pack
        .values()
        .filter(|(id, _)| ![TINDERBOX, BRONZE_AXE, BONES].contains(id))
        .copied()
        .collect();
    assert!(
        pack.len() == 3 + rewards.len()
            && matches!(rewards.len(), 1 | 2)
            && rewards.iter().all(|r| r.0 == rewards[0].0),
        "logs and bones gone, one reward: {pack:?}"
    );
    eprintln!("pyreone: 10 Crafting, 40 Firemaking, the spirit and a reward");
    one.until_pinging(Duration::from_secs(40), "the boat burnt away", |c| {
        loc_added(c, locs, [2506, 3516], 25294)
            && c.locs[locs..]
                .iter()
                .rev()
                .find(|(_, _, l, _, _)| *l == [2506, 3516])
                .is_some_and(|(_, added, _, _, _)| !*added)
    })
    .await;
    for id in [25289, 25290, 25291, 25292, 25293] {
        assert!(loc_added(&one, locs, [2506, 3516], id), "boat stage {id}");
    }
    eprintln!("pyreone's boat burnt and was removed");
    one.pump(Duration::from_secs(2)).await;

    // The blessing: the next bone buried gives four times the experience.
    let prayer = xp(&one, 5);
    let slot = one.slot_of(93, BONES).expect("the bones");
    one.send(item_option1(BONES, slot)).await;
    one.until_pinging(Duration::from_secs(10), "the bones buried", |c| {
        xp(c, 5) > prayer
    })
    .await;
    assert_eq!(xp(&one, 5) - prayer, 18, "4.5 x 4 Prayer experience");
    eprintln!("pyreone buries bones for 18 Prayer experience");
    one.pump(Duration::from_secs(2)).await;
    let before = save_stamp(&players, "pyreone");
    one.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(&players, "pyreone", before, "the pyre ship", None, |s| {
        attribute(s, "barbtraining:pyreship").as_deref() == Some("2")
    })
    .await;
    let bonus = attribute(&save, "barbtraining:pyre-prayer-bonus");
    assert!(
        matches!(bonus.as_deref(), None | Some("0")),
        "the one bonus charge is spent: {bonus:?}"
    );
    eprintln!("pyreone saved: the pyre ship training at 2, no bonus left");

    // Mangled bones: the ferocious spirit.
    pyre_save(
        &players,
        "pyretwo",
        [2519, 3521, 0],
        &[
            (0, LOGS, 1),
            (1, MANGLED, 1),
            (2, TINDERBOX, 1),
            (3, BRONZE_AXE, 1),
            (4, LOGS, 1),
            (5, MANGLED, 1),
        ],
        &[(0, 99), (1, 99), (2, 99), (3, 99), (5, 99)],
        // An abyssal whip: the spirit has 190 hitpoints.
        serde_json::json!([{"slot": "3", "id": "4151", "amount": "1", "charge": "1000"}]),
    );
    let mut two = enter_welcomed(address, "pyretwo", 6).await;
    two.pump(Duration::from_secs(2)).await;
    // Protect from Melee (the prayer tab 271, button 41): the spirit hits
    // hard and only in melee.
    let mut payload = ((271i32 << 16) | 41).to_be_bytes().to_vec();
    payload.extend((-1i16).to_be_bytes());
    two.send(Frame {
        opcode: 155,
        payload,
    })
    .await;
    two.pump(Duration::from_secs(1)).await;
    let locs = two.locs.len();
    two.send(scenery_option(1, SITE, 2519, 3519)).await;
    two.until_pinging(Duration::from_secs(20), "the carved log", |c| {
        loc_added(c, locs, [2518, 3517], 25288)
    })
    .await;
    two.until_pinging(Duration::from_secs(40), "the ferocious spirit", |c| {
        !nearest_npcs(c, &[752]).is_empty()
    })
    .await;
    assert_eq!(
        inventory_amount(&two, MANGLED),
        1,
        "one mangled bones burnt"
    );
    eprintln!("pyretwo raised the ferocious spirit");
    // The spirit is still about: the site refuses.
    two.pump(Duration::from_secs(1)).await;
    let texts = two.texts.len();
    two.send(scenery_option(1, SITE, 2507, 3518)).await;
    two.until_pinging(Duration::from_secs(30), "the refusal", |c| {
        shown(c, texts, "You must defeat the barbarian spirit first.")
    })
    .await;
    two.send(close_interface()).await;
    eprintln!("pyretwo must defeat the spirit first");
    // Kill it (its second option, Attack).
    let mut ping = Instant::now();
    let deadline = Instant::now() + Duration::from_secs(240);
    loop {
        let found = nearest_npcs(&two, &[752]);
        let Some((index, _)) = found.first().copied() else {
            break;
        };
        assert!(
            Instant::now() < deadline,
            "the spirit outlived four minutes"
        );
        two.send(npc_option(2, index as i32)).await;
        for _ in 0..15 {
            two.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
    }
    assert!(
        !said(&two, 0, "Oh dear, you are dead!"),
        "pyretwo outlived the spirit"
    );
    eprintln!("pyretwo killed the ferocious spirit");
    two.pump(Duration::from_secs(3)).await;
    let locs = two.locs.len();
    two.send(scenery_option(1, SITE, 2507, 3518)).await;
    two.until_pinging(Duration::from_secs(30), "a new ritual", |c| {
        loc_added(c, locs, [2506, 3516], 25288)
    })
    .await;
    eprintln!("pyretwo starts a new ritual once the spirit is dead");
    two.until_pinging(
        Duration::from_secs(40),
        "the second ferocious spirit",
        |c| !nearest_npcs(c, &[752]).is_empty(),
    )
    .await;
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

fn pyre_lines() -> [&'static str; 3] {
    [
        "The ancient barbarian is laid to rest. Your future prayer training is blessed,",
        "as his spirit ascends to a glorious afterlife. Spirits drop an object into your",
        "pack.",
    ]
}
