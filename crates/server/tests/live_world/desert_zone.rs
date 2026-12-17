//! DesertZone's heat (`desertheat`, docs/desert-zone.md). `deserthot`
//! (the tutorial complete, a jug of water 1937 and a full waterskin 1823)
//! and `desertdry` (Hitpoints 99, nothing held) stand in the Kharidian
//! desert, outside every exception, and step one tile (the zone's enter:
//! the delay of 116 ticks, the heat pulse submitted). Once the delay has
//! passed `deserthot`'s jug evaporates ("The water in your jug evaporates
//! in the desert heat.", the empty jug 1935) and it drinks a mouthful (the
//! skin 1825, "You take a drink of water."); `desertdry` hears the
//! waterskin advice and takes the thirst's hit ("You start dying of thirst
//! while you're in the desert.", Hitpoints below 99).
use super::*;

const AT: [i32; 2] = [3300, 3000];

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}

pub(super) async fn desert_heat_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let complete = |save: &mut Value| {
        save["skills"][3]["static"] = Value::String("99".into());
        save["skills"][3]["dynamic"] = Value::String("99".into());
        save["skills"][3]["experience"] = Value::String(format!("{:.1}", experience_at(99)));
        save["skills"][3]["lifepoints"] = Value::String("99".into());
        // ImpactHandler.handleImpact turns a hit on a player who has not
        // finished the tutorial into a miss; the heat pulse skips them.
        save.as_object_mut()
            .unwrap()
            .entry("attributes")
            .or_insert_with(|| Value::Array(vec![]))
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}));
    };
    let [x, y] = AT;
    write_save_with(
        &players,
        "traceone",
        "deserthot",
        [x, y, 0],
        &[(0, 1937, 1), (1, 1823, 1)],
        complete,
    );
    write_save_with(
        &players,
        "traceone",
        "desertdry",
        [x + 2, y, 0],
        &[],
        complete,
    );
    let mut hot = enter_welcomed(address, "deserthot", 2).await;
    let mut dry = enter_welcomed(address, "desertdry", 0).await;
    let (hot_from, dry_from) = (hot.messages.len(), dry.messages.len());
    hot.send(actions::worldspace_walk(x, y + 1, false)).await;
    dry.send(actions::worldspace_walk(x + 2, y + 1, false))
        .await;
    // The delay is 116 ticks (about 70 seconds) from the zone's enter.
    let end = Instant::now() + Duration::from_secs(150);
    let (mut hot_ping, mut dry_ping) = (Instant::now(), Instant::now());
    let done = |hot: &Client, dry: &Client| {
        said(
            hot,
            hot_from,
            "The water in your jug evaporates in the desert heat.",
        ) && said(hot, hot_from, "You take a drink of water.")
            && inventory_amount(hot, 1935) == 1
            && inventory_amount(hot, 1825) == 1
            && said(
                dry,
                dry_from,
                "You should get a waterskin for any travelling in the desert.",
            )
            && said(
                dry,
                dry_from,
                "You start dying of thirst while you're in the desert.",
            )
            && dry.skills.get(&3).is_some_and(|s| s.0 < 99)
    };
    while !done(&hot, &dry) {
        assert!(
            Instant::now() < end,
            "the desert's heat: deserthot {:?} {:?}, desertdry {:?} {:?}",
            &hot.messages[hot_from..],
            hot.containers.get(&93),
            &dry.messages[dry_from..],
            dry.skills.get(&3)
        );
        hot.pump_pinging(&mut hot_ping, Duration::from_millis(100))
            .await;
        dry.pump_pinging(&mut dry_ping, Duration::from_millis(100))
            .await;
    }
    // A single effect each: neither has a second message yet.
    assert!(!said(
        &hot,
        hot_from,
        "You start dying of thirst while you're in the desert."
    ));
    eprintln!(
        "desertheat: deserthot's jug evaporated and it drank; desertdry thirsted ({:?})",
        dry.skills.get(&3)
    );
    hot.writer.close(1000, "logout").await.unwrap();
    dry.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
