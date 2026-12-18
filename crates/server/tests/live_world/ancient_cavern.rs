//! The Ancient Cavern (`ancientcavern`, docs/ancient-cavern.md):
//! AncientCavern played through the live binding.
use super::*;

/// The whirlpool off the Barbarian Outpost's bank.
const WHIRLPOOL: (i32, i32, i32) = (25274, 2510, 3506);
/// The bank tile the dive starts from (getDestination for a player at x
/// 2511 or less).
const BANK: [i32; 3] = [2511, 3516, 0];
/// Where the dive lands without the pyre ship training.
const RIVER_BANK: [i32; 3] = [2531, 3446, 0];
/// Where it lands with it.
const CAVERN: [i32; 3] = [1763, 5365, 1];
/// The log ride's end.
const LOG_END: [i32; 3] = [2532, 3412, 0];
/// A skeleton pile (25362) and the log (25216) on the cavern's lower
/// level (cache region 27,83), and the tiles the player is moved to first.
const PILE: [i32; 3] = [1757, 5353, 0];
const BY_PILE: [i32; 3] = [1758, 5355, 0];
const LOG: [i32; 3] = [1761, 5362, 0];
const BY_LOG: [i32; 3] = [1763, 5362, 0];

fn said(c: &Client, from: usize, text: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == text)
}
fn shown(c: &Client, from: usize, text: &str) -> bool {
    c.texts[from..].iter().any(|(_, _, t)| t.contains(text))
}
fn hitpoints(c: &Client) -> i32 {
    c.skills.get(&3).map_or(0, |s| s.0)
}

/// A save at `at` with 99 Hitpoints and Defence (the tutorial complete),
/// and Otto's pyre ship training at `pyre` when given.
fn cavern_save(players: &std::path::Path, name: &str, at: [i32; 3], pyre: Option<&str>) {
    write_save_with(players, "traceone", name, at, &[], |save| {
        if !save["attributes"].is_array() {
            save["attributes"] = serde_json::json!([]);
        }
        let attributes = save["attributes"].as_array_mut().unwrap();
        if !attributes.iter().any(|e| e["key"] == "tutorial:complete") {
            attributes.push(
                serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}),
            );
        }
        if let Some(pyre) = pyre {
            attributes.push(
                serde_json::json!({"key": "barbtraining:pyreship", "type": "int", "value": pyre}),
            );
        }
        for skill in [1, 3] {
            save["skills"][skill]["static"] = Value::String("99".into());
            save["skills"][skill]["dynamic"] = Value::String("99".into());
        }
        save["skills"][3]["lifepoints"] = Value::String("99".into());
    });
}

async fn tele(c: &mut Client, at: [i32; 3], what: &str) {
    c.send(command(&format!("tele {} {} {}", at[0], at[1], at[2])))
        .await;
    // A move within the scene has no rebuild: the plane is the player
    // update's, not the base's.
    c.until_pinging(Duration::from_secs(10), what, |c| {
        let [x, y, _] = c.position();
        [x, y, c.players.plane] == at
    })
    .await;
}

async fn logout(mut c: Client) {
    c.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// `cavernriver` (no pyre ship training) dives into the whirlpool: the
/// swim to the river bank at 2531,3446 with the three river lines and a
/// hit of 12% of 99 (12). `caverndiver` (training started) gets
/// WhirlpoolWarningDialogue: the three warning lines, the options, "Yes"
/// dives (the handler runs again) into the cavern at 1763,5365,1 with the
/// three cavern lines and no hit. In the cavern a skeleton pile takes
/// "search" (AncientCavern.interact through the zone: the rummage line,
/// then one of its outcomes), and the log (25216) rides to 2532,3412.
pub(super) async fn ancient_cavern_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    let (whirlpool, wx, wy) = WHIRLPOOL;

    cavern_save(&players, "cavernriver", BANK, None);
    let mut c = enter_welcomed(address, "cavernriver", 0).await;
    c.pump(Duration::from_secs(2)).await;
    let hp = hitpoints(&c);
    let m = c.messages.len();
    c.send(scenery_option(1, whirlpool, wx, wy)).await;
    c.until_pinging(Duration::from_secs(30), "the river bank", |c| {
        c.position() == RIVER_BANK
    })
    .await;
    c.until_pinging(Duration::from_secs(10), "the dive's hit", |c| {
        hitpoints(c) < hp
    })
    .await;
    for line in [
        "You are swept, out of control, through horrific underwater currents.",
        "You are swirled beneath the water, dashed against sharp rocks.",
        "You find yourself on the banks of the river, far below the lake.",
    ] {
        assert!(said(&c, m, line), "{line:?} in {:?}", &c.messages[m..]);
    }
    assert_eq!(hp - hitpoints(&c), 12, "12% of 99 lifepoints");
    eprintln!("cavernriver was swept to the river bank and hit for 12");
    logout(c).await;

    cavern_save(&players, "caverndiver", BANK, Some("1"));
    let mut c = enter_welcomed(address, "caverndiver", 0).await;
    c.pump(Duration::from_secs(2)).await;
    let hp = hitpoints(&c);
    let (m, t) = (c.messages.len(), c.texts.len());
    c.send(scenery_option(1, whirlpool, wx, wy)).await;
    // The lines are rewrapped by the owner's dialogue line wrap: match the
    // start of the first.
    let line = "You realise that you are about to attempt entry";
    c.until_pinging(Duration::from_secs(20), "the whirlpool warning", |c| {
        shown(c, t, line)
    })
    .await;
    let frame = super::skill_items::continue_after(&c, line);
    c.send(frame).await;
    c.until_pinging(Duration::from_secs(10), "the warning's options", |c| {
        shown(c, t, "Yes, I wish to enter the unknown.")
    })
    .await;
    c.send(continue_option(228, 2)).await;
    c.until_pinging(Duration::from_secs(30), "the cavern", |c| {
        c.position() == CAVERN
    })
    .await;
    c.pump(Duration::from_secs(2)).await;
    for line in [
        "You dive into the swirling maelstorm of the whirlpool.",
        "You are swirled beneath the water, the darkness and pressure are overwhelming.",
        "Mystical forces guide you into a cavern below the whirlpool.",
    ] {
        assert!(said(&c, m, line), "{line:?} in {:?}", &c.messages[m..]);
    }
    assert_eq!(hitpoints(&c), hp, "no hit into the cavern");
    eprintln!("caverndiver was warned, said yes and dove into the cavern");

    // A skeleton pile's search.
    let rummage = "You rummage in the sharp, slimy pile of bones in search of something useful...";
    let outcomes = [
        "...you find something and stow it in your pack.",
        "...you find something, but it drops to the floor.",
        "...the bones object.",
    ];
    tele(&mut c, BY_PILE, "beside the pile").await;
    let m = c.messages.len();
    c.send(scenery_option(1, 25362, PILE[0], PILE[1])).await;
    c.until_pinging(Duration::from_secs(30), "the rummage", |c| {
        said(c, m, rummage) && outcomes.iter().any(|o| said(c, m, o))
    })
    .await;
    let outcome = outcomes.iter().find(|o| said(&c, m, o)).unwrap();
    if *outcome == outcomes[2] {
        c.until_pinging(Duration::from_secs(10), "the skeleton", |c| {
            !nearest_npcs(c, &[6103, 6106]).is_empty()
        })
        .await;
    }
    eprintln!("caverndiver rummaged a skeleton pile: {outcome:?}");

    // The log ride.
    tele(&mut c, BY_LOG, "beside the log").await;
    c.send(scenery_option(1, 25216, LOG[0], LOG[1])).await;
    c.until_pinging(Duration::from_secs(40), "the log ride's end", |c| {
        c.position() == LOG_END
    })
    .await;
    eprintln!("caverndiver rode the log to 2532,3412");
    c.pump(Duration::from_secs(3)).await;
    let before = save_stamp(&players, "caverndiver");
    c.writer.close(1000, "logout").await.unwrap();
    logout_save(
        &players,
        "caverndiver",
        before,
        "the whirlpool warning",
        None,
        |s| {
            s["attributes"].as_array().is_some_and(|a| {
                a.iter().any(|e| {
                    e["key"] == "barbtraining:whirlpool" && e["value"].to_string().contains("true")
                })
            })
        },
    )
    .await;
    eprintln!("caverndiver saved the whirlpool warning as seen");
}
