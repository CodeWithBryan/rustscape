//! The Rogues' Den (`roguesden`, docs/rogues-den.md): ThievingGuidePlugin's
//! wall safe (refused below level 50, cracked at 99 for the loot, the
//! experience) and its door's line from Brian O'Richard. The floor trap's
//! registered "disarm" is no option of its definition (only "Search", the
//! fifth), so no client reaches it.
use super::*;

/// A wall safe (7236) and the maze's door (7256).
const SAFE: [i32; 2] = [3055, 4970];
const DOOR: [i32; 2] = [3056, 4991];
/// Where the scenario's players stand: beside the safe.
const STAND: [i32; 3] = [3055, 4971, 1];

fn thief(level: i32) -> impl FnOnce(&mut Value) {
    move |save: &mut Value| {
        save["skills"][17]["static"] = Value::String(level.to_string());
        save["skills"][17]["dynamic"] = Value::String(level.to_string());
        save["skills"][17]["experience"] = Value::String("0".into());
    }
}

async fn player(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    at: [i32; 3],
    level: i32,
) -> Client {
    write_save_with(
        &saves.join("players"),
        "traceone",
        name,
        at,
        &[],
        thief(level),
    );
    enter(address, name).await
}

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}

pub(super) async fn rogues_den_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    // Below level 50: the safe refuses.
    let mut low = player(address, saves, "rdlow", STAND, 1).await;
    let from = low.messages.len();
    low.send(scenery_option(1, 7236, SAFE[0], SAFE[1])).await;
    low.until(Duration::from_secs(15), "the level refusal", |c| {
        said(c, from, "You need to be level 50 thief to crack this safe.")
    })
    .await;
    eprintln!("rdlow was refused the safe");
    low.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Level 99 always succeeds: the loot, 70 experience and the cracked safe.
    let mut cracker = player(address, saves, "rdcracker", STAND, 99).await;
    let xp = |c: &Client| c.skills.get(&17).map_or(0, |(_, e)| *e);
    let before = xp(&cracker);
    let from = cracker.messages.len();
    cracker
        .send(scenery_option(1, 7236, SAFE[0], SAFE[1]))
        .await;
    cracker
        .until(Duration::from_secs(15), "the crack's start", |c| {
            said(c, from, "You start cracking the safe.")
        })
        .await;
    cracker
        .until(Duration::from_secs(15), "the loot", |c| {
            said(c, from, "You get some loot.")
                && [995, 1617, 1619, 1621, 1623]
                    .iter()
                    .any(|id| c.slot_of(93, *id).is_some())
        })
        .await;
    cracker
        .until(Duration::from_secs(5), "the experience", |c| xp(c) > before)
        .await;
    eprintln!(
        "rdcracker cracked the safe: {} experience",
        xp(&cracker) - before
    );

    // The door: Brian O'Richard's line.
    let from = cracker.texts.len();
    cracker
        .send(scenery_option(1, 7256, DOOR[0], DOOR[1]))
        .await;
    cracker
        .until(Duration::from_secs(15), "Brian O'Richard's line", |c| {
            c.texts[from..]
                .iter()
                .any(|(_, _, t)| t.contains("And where do you think"))
        })
        .await;
    eprintln!("rdcracker was stopped at the door");
    cracker.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
