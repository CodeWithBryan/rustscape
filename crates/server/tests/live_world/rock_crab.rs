//! RockCrabNPC (`rockcrab`, docs/rock-crab.md): the rocks north of
//! Rellekka turn into rock crabs when they attack, and back into rocks once
//! their target has walked away (seen when the player comes back in view).
use super::*;

/// `crabber` (combat low enough for the rocks' default aggression) stands
/// among the rocks north of Rellekka: a rock (1266 or 1268) attacks and is
/// seen as its crab (1265 or 1267, the TypeSwap mask); `crabber` hits it
/// for Attack experience; then walks off south, and the crab, out of combat
/// and more than 12 tiles from its target, becomes a rock again.
pub(super) async fn rock_crab_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let levels = [(0, 10), (1, 10), (2, 10), (3, 12)];
    super::npc_magic::write_caster_save(&players, "crabber", [2708, 3718, 0], &levels);
    // The test accounts are administrators: AggressiveHandler passes them
    // over unless allow_admin_aggression is set.
    let path = players.join("crabber.json");
    let mut save: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    save["attributes"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"key": "allow_admin_aggression", "type": "bool", "value": true}));
    std::fs::write(&path, serde_json::to_string(&save).unwrap()).unwrap();
    let mut one = enter_welcomed(address, "crabber", 0).await;
    let masks_from = one.npc_masks.len();
    one.until_pinging(Duration::from_secs(10), "rocks in view", |c| {
        !nearest_npcs(c, &[1266, 1268]).is_empty()
    })
    .await;
    // A rock's aggression attacks crabber; onAttack transforms it (the
    // swap may come before the client follows the masks: a crab already in
    // view counts too).
    one.until_pinging(Duration::from_secs(90), "a rock becoming a crab", |c| {
        c.npc_masks[masks_from..]
            .iter()
            .any(|(_, m)| matches!(m.type_id, Some(1265) | Some(1267)))
            || !nearest_npcs(c, &[1265, 1267]).is_empty()
    })
    .await;
    let (crab, swapped) = one.npc_masks[masks_from..]
        .iter()
        .find_map(|(i, m)| {
            m.type_id
                .filter(|t| [1265, 1267].contains(t))
                .map(|t| (*i, t))
        })
        .unwrap_or_else(|| {
            let (i, _) = nearest_npcs(&one, &[1265, 1267])[0];
            (i, one.npcs.actors[&i].type_id)
        });
    eprintln!("crabber: rock {crab} became crab {swapped}");
    // Combat experience in any melee skill or hitpoints (the attack style
    // decides which).
    let combat_xp = |c: &Client| -> i64 {
        (0..4)
            .map(|s| c.skills.get(&s).map_or(0, |v| i64::from(v.1)))
            .sum()
    };
    let xp = combat_xp(&one);
    let hit = attack_nearest(&mut one, &[swapped], "rock crab").await;
    one.until_pinging(Duration::from_secs(60), "combat experience", |c| {
        combat_xp(c) > xp
    })
    .await;
    eprintln!(
        "crabber: hit crab {hit}, combat experience {xp} -> {}",
        combat_xp(&one)
    );
    // Walk away south: the crab is left out of combat, more than 12 tiles off.
    let back = one.npc_masks.len();
    one.send(frame(93, &[])).await;
    let target = [2709, 3696, 0];
    one.send(actions::worldspace_walk(target[0], target[1], false))
        .await;
    let steps = track_walk(&mut one, Duration::from_secs(30), target).await;
    eprintln!("crabber walked {:?} -> {:?}", steps.first(), steps.last());
    // Out of view the client is sent no masks: wait away, then come back
    // and see the crab (a TypeSwap mask, or the NPC added again) as a rock.
    let end = Instant::now() + Duration::from_secs(20);
    let mut ping = Instant::now();
    while Instant::now() < end {
        one.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    // 14 tiles from the crab: still more than 12, but in view.
    let near = [2708, 3705, 0];
    one.send(actions::worldspace_walk(near[0], near[1], false))
        .await;
    track_walk(&mut one, Duration::from_secs(30), near).await;
    let rock = |c: &Client, i: usize| {
        c.npc_masks[back..]
            .iter()
            .any(|(j, m)| *j == i && matches!(m.type_id, Some(1266) | Some(1268)))
            || c.npcs
                .actors
                .get(&i)
                .is_some_and(|n| [1266, 1268].contains(&n.type_id))
    };
    one.until_pinging(
        Duration::from_secs(90),
        "the crabs becoming rocks again",
        |c| rock(c, hit) || (hit != crab && rock(c, crab)),
    )
    .await;
    eprintln!("crabber: the crab is a rock again");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
