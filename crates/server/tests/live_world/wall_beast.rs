//! The Lumbridge Swamp Caves' wall beasts (`wallbeast`, docs/wall-beast.md):
//! WallBeastBehavior and WallBeastNTrigger played through the live binding.
use super::*;

async fn logout(mut c: Client) {
    c.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(1)).await;
}

/// The trigger tile south of the hole at (3162, 9574), west of where the
/// swamp hole's rope lands (3168, 9572).
const TILE: [i32; 3] = [3162, 9573, 0];
const HOLE: [i32; 3] = [3162, 9574, 0];
const START: [i32; 3] = [3168, 9572, 0];
/// A lit bullseye lantern (4550): the caves' DarkZone opens no overlay for it
/// (the darkness overlay itself is refused live, and a refused zone enter
/// stops the monitor before the wall beast's trigger zone is reached).
const LANTERN: &[(i32, i32, i32)] = &[(0, 4550, 1)];

/// `beastbare` (40 hitpoints, no helmet) walks onto the trigger tile below
/// the hole in the wall: seven ticks later the grab hits for 13 to 18. `beasthelm` (a spiny helmet) walks onto the same
/// tile: no hit, and the hole turns into the attackable wall beast (7823).
pub(super) async fn wall_beast_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(&players, "beastbare", START, LANTERN, &[(3, 40)], |save| {
        save["skills"][3]["lifepoints"] = serde_json::Value::String("40".into());
    });
    let mut c = enter_welcomed(address, "beastbare", 1).await;
    c.until_pinging(Duration::from_secs(10), "the hole in view", |c| {
        !nearest_npcs(c, &[2058]).is_empty()
    })
    .await;
    c.send(actions::worldspace_walk(TILE[0], TILE[1], false))
        .await;
    c.until_pinging(Duration::from_secs(20), "the grab's hit", |c| {
        c.skills.get(&3).is_some_and(|s| (22..=27).contains(&s.0))
    })
    .await;
    assert_eq!(c.position(), TILE, "grabbed on the tile");
    eprintln!(
        "beastbare was grabbed at {:?}: hitpoints {:?}",
        c.position(),
        c.skills.get(&3)
    );
    logout(c).await;

    write_spell_save(&players, "beasthelm", START, LANTERN, &[(3, 40)], |save| {
        save["skills"][3]["lifepoints"] = serde_json::Value::String("40".into());
        save["core_data"]["equipment"] = serde_json::json!([
            {"slot": "0", "id": "4551", "amount": "1", "charge": "1000"}
        ]);
    });
    let mut c = enter_welcomed(address, "beasthelm", 1).await;
    c.until_pinging(Duration::from_secs(10), "the hole in view", |c| {
        !nearest_npcs(c, &[2058]).is_empty()
    })
    .await;
    c.send(actions::worldspace_walk(TILE[0], TILE[1], false))
        .await;
    c.until_pinging(Duration::from_secs(20), "the wall beast", |c| {
        nearest_npcs(c, &[7823]).iter().any(|(_, at)| *at == HOLE)
    })
    .await;
    assert_eq!(
        c.skills.get(&3).map(|s| s.0),
        Some(40),
        "the helmet keeps the grab off"
    );
    eprintln!("beasthelm faced the wall beast at {:?}", c.position());
    logout(c).await;
}
