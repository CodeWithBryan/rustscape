//! NechryaelBehavior and DeathspawnBehavior (`nechryael`,
//! docs/nechryael.md): a player's hits on a nechryael call up death spawns
//! (NPC 1614, made at runtime with `parent`, `target`, no respawn and
//! `init`), which attack the player and are cleared after 100 ticks.
use super::*;

/// `deathbait` (Slayer 80, weak attacks, strong defence) fights a
/// nechryael (1613) on the Slayer Tower's top floor until a death spawn
/// (1614) appears and the nechryael animates 9491; the spawn attacks
/// `deathbait` (its hit marks on the player); `DeathspawnBehavior.tick`
/// clears it once its `despawn-time` (100 ticks) has passed.
pub(super) async fn nechryael_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let levels = [(0, 40), (1, 99), (2, 1), (3, 99), (18, 80)];
    super::npc_magic::write_caster_save(&players, "deathbait", [3439, 3562, 2], &levels);
    let mut one = enter_welcomed(address, "deathbait", 0).await;
    one.until_pinging(Duration::from_secs(10), "a nechryael in view", |c| {
        !nearest_npcs(c, &[1613]).is_empty()
    })
    .await;
    let masks_from = one.npc_masks.len();
    let started = Instant::now();
    let nechryael = attack_nearest(&mut one, &[1613], "nechryael").await;
    one.until_pinging(Duration::from_secs(180), "a death spawn", |c| {
        !nearest_npcs(c, &[1614]).is_empty()
    })
    .await;
    let (spawn, tile) = nearest_npcs(&one, &[1614])[0];
    eprintln!(
        "deathbait: death spawn {spawn} at {tile:?} after {:.1} s",
        started.elapsed().as_secs_f64()
    );
    one.until_pinging(Duration::from_secs(5), "the nechryael's 9491", |c| {
        c.npc_masks[masks_from..]
            .iter()
            .any(|(i, m)| *i == nechryael && m.animation.is_some_and(|a| a[0] == 9491))
    })
    .await;
    // The spawn attacks its target: its swing animation on the client.
    one.until_pinging(Duration::from_secs(20), "the death spawn's attack", |c| {
        c.npc_masks[masks_from..]
            .iter()
            .any(|(i, m)| *i == spawn && m.animation.is_some())
    })
    .await;
    let spawned = Instant::now();
    // Leave the nechryael be (no more spawns): the spawn goes after its
    // despawn time (100 ticks, 60 s).
    one.send(frame(93, &[])).await;
    one.until_pinging(Duration::from_secs(90), "the death spawn cleared", |c| {
        !c.npcs
            .actors
            .iter()
            .any(|(i, n)| *i == spawn && n.type_id == 1614)
    })
    .await;
    eprintln!(
        "deathbait: death spawn {spawn} cleared {:.1} s after it attacked",
        spawned.elapsed().as_secs_f64()
    );
    assert!(
        spawned.elapsed() > Duration::from_secs(30),
        "the spawn went too early"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
