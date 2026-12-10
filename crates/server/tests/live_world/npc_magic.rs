//! NPC autocast spells (`npcmagic`, docs/spells.md): a magic NPC's
//! MagicSwingHandler casts its `properties.autocastSpell`, the
//! `DefaultCombatSpell` that `NPC.configure` made or a class's spell.
use super::*;

/// A save with those levels and `tutorial:complete` (otherwise
/// ImpactHandler turns every hit on the player into a miss).
pub(super) fn write_caster_save(
    players: &std::path::Path,
    name: &str,
    at: [i32; 3],
    levels: &[(usize, i32)],
) {
    write_save_with(players, "traceone", name, at, &[], |save| {
        for (skill, level) in levels {
            save["skills"][*skill]["static"] = Value::String(level.to_string());
            save["skills"][*skill]["dynamic"] = Value::String(level.to_string());
            save["skills"][*skill]["experience"] =
                Value::String(format!("{:.1}", experience_at(*level)));
            if *skill == 3 {
                save["skills"][3]["lifepoints"] = Value::String(level.to_string());
            }
        }
        save.as_object_mut()
            .unwrap()
            .entry("attributes")
            .or_insert_with(|| Value::Array(vec![]))
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}));
    });
}

/// Attacks the nearest NPC of those ids and waits for a projectile with
/// the graphic `spot` (the NPC's spell flying back).
#[allow(clippy::too_many_arguments)]
async fn cast_back(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    at: [i32; 3],
    levels: &[(usize, i32)],
    ids: &[i32],
    spot: i32,
    what: &str,
) {
    let players = saves.join("players");
    write_caster_save(&players, name, at, levels);
    let mut one = enter_welcomed(address, name, 0).await;
    one.until_pinging(Duration::from_secs(10), what, |c| {
        !nearest_npcs(c, ids).is_empty()
    })
    .await;
    let shots_from = one.projectiles.len();
    let started = Instant::now();
    let index = attack_nearest(&mut one, ids, what).await;
    one.until_pinging(Duration::from_secs(60), "the NPC's spell", |c| {
        c.projectiles[shots_from..]
            .iter()
            .any(|(_, p)| p.spot == spot)
    })
    .await;
    let shot = one.projectiles[shots_from..]
        .iter()
        .find(|(_, p)| p.spot == spot)
        .map(|(_, p)| *p);
    eprintln!(
        "{name}: {what} {index} cast projectile {spot} after {:.1} s: {shot:?}",
        started.elapsed().as_secs_f64()
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// `wizardbait` attacks a Wizard (13, combat style magic, no `spell_id`)
/// by Draynor: its `DefaultCombatSpell` (from the NPC's magic animation and
/// combat graphics) sends the definition's projectile 2729.
/// `magebait` (Slayer 45) attacks an Infernal Mage (1643, InfernalMageNPC)
/// on the Slayer Tower's first floor: `init` set Fire Strike
/// (`SpellBook.MODERN.getSpell(8)`) as its autocast, whose projectile is 100.
pub(super) async fn npc_magic_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let levels = [(0, 60), (1, 60), (2, 60), (3, 99)];
    cast_back(
        address,
        saves,
        "wizardbait",
        [3105, 3168, 0],
        &levels,
        &[13],
        2729,
        "wizard",
    )
    .await;
    let levels = [(0, 70), (1, 70), (2, 70), (3, 99), (18, 45)];
    cast_back(
        address,
        saves,
        "magebait",
        [3437, 3565, 1],
        &levels,
        &[1643],
        100,
        "infernal mage",
    )
    .await;
}
