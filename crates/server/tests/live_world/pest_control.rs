//! Pest Control's rewards (`pcrewards`, docs/pest-control.md): a Void
//! Knight's "exchange" opens PCRewardInterface (267); 10 points of Attack
//! experience are chosen and confirmed.
use super::*;

/// `pcvoid` (Attack 70, 30 pest points) stands by the Void Knight 3789 on
/// the outpost: "exchange" opens 267 ("Points: 30"), the Attack 10-point
/// option (49) and Confirm (96) grant 10 * (int)(70 * 70 / 600) * 35 * 1.01
/// = 2828 experience, and the dialogue names the 20 points left.
pub(super) async fn pest_control_rewards_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    let levels = [(0, 70), (1, 70), (2, 70), (3, 70)];
    super::npc_magic::write_caster_save(&players, "pcvoid", [2659, 2650, 0], &levels);
    let path = players.join("pcvoid.json");
    let mut save: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    save["activityData"]["pestPoints"] = Value::String("30".into());
    std::fs::write(&path, serde_json::to_string(&save).unwrap()).unwrap();
    let mut one = enter_welcomed(address, "pcvoid", 0).await;
    one.until_pinging(Duration::from_secs(10), "the Void Knight in view", |c| {
        !nearest_npcs(c, &[3789]).is_empty()
    })
    .await;
    let knight = nearest_npcs(&one, &[3789])[0].0 as i32;
    // The definition's "Exchange" slot is not read here: each option is
    // tried until 267 opens (a talk dialogue on the way is closed).
    let mut opened = false;
    for option in [3, 4, 2, 5] {
        let from = one.opened.len();
        one.send(npc_option(option, knight)).await;
        let end = Instant::now() + Duration::from_secs(12);
        let mut ping = Instant::now();
        while Instant::now() < end && !one.opened[from..].iter().any(|(_, i)| *i == 267) {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if one.opened[from..].iter().any(|(_, i)| *i == 267) {
            eprintln!("pcvoid: option {option} opened the rewards");
            opened = true;
            break;
        }
        one.send(frame(93, &[])).await;
    }
    assert!(opened, "pcvoid: no option of the Void Knight opened 267");
    assert!(
        one.texts
            .iter()
            .any(|(_, c, t)| *c == (267 << 16 | 105) && t == "Points: 30"),
        "pcvoid: the points line: {:?}",
        one.texts.iter().rev().take(10).collect::<Vec<_>>()
    );
    let xp = one.skills.get(&0).map_or(0, |s| s.1);
    one.send(button(267, 49)).await;
    one.until_pinging(Duration::from_secs(10), "the confirm line", |c| {
        c.texts
            .iter()
            .any(|(_, ptr, t)| *ptr == (267 << 16 | 104) && t == "Attack xp")
    })
    .await;
    one.send(button(267, 96)).await;
    one.until_pinging(Duration::from_secs(10), "the Attack experience", |c| {
        c.skills.get(&0).is_some_and(|s| s.1 > xp)
    })
    .await;
    let gained = one.skills[&0].1 - xp;
    assert_eq!(gained, 2828, "pcvoid: Attack experience gained");
    one.until_pinging(Duration::from_secs(10), "the reward dialogue", |c| {
        c.texts
            .iter()
            .any(|(_, _, t)| t.contains("Remaining Void Knight Commendation Points: 20"))
    })
    .await;
    eprintln!("pcvoid: granted {gained} Attack experience, 20 points left");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
