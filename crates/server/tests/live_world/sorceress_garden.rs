//! The Sorceress's Garden (`sorceressgarden`, docs/sorceress-garden.md):
//! the apprentice's teleport into the garden and the fountain's back out,
//! the gates' Thieving check and pick, a winter sq'irk tree's fruit with
//! its Thieving and Farming experience and the elemental force's teleport,
//! a patrolling elemental's catch, squeezing sq'irks into juice with the
//! pestle, and Osman's Thieving reward for the juice.
use super::*;

const APPRENTICE: i32 = 5532;
const OSMAN: i32 = 924;
/// The scenery, from the cache's landscape of region 11605.
const FOUNTAIN: [i32; 3] = [21764, 2911, 5471];
const WINTER_GATE: [i32; 3] = [21709, 2903, 5470];
const SPRING_GATE: [i32; 3] = [21753, 2920, 5473];
const WINTER_TREE: [i32; 3] = [21769, 2891, 5475];
/// The winter garden's respawn (the tree's and its elementals').
const WINTER_OUT: [i32; 3] = [2907, 5470, 0];
const WINTER_SQIRK: i32 = 10847;
const WINTER_JUICE: i32 = 10851;
const PESTLE: i32 = 233;
const BEER_GLASS: i32 = 1919;

fn level(skill: usize, level: i32) -> impl Fn(&mut Value) {
    move |save: &mut Value| {
        save["skills"][skill]["static"] = Value::String(level.to_string());
        save["skills"][skill]["dynamic"] = Value::String(level.to_string());
    }
}

async fn player(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    at: [i32; 3],
    inventory: &[(i32, i32, i32)],
    edit: impl FnOnce(&mut Value),
) -> Client {
    write_save_with(
        &saves.join("players"),
        "traceone",
        name,
        at,
        inventory,
        edit,
    );
    enter(address, name).await
}

fn here(c: &Client) -> [i32; 3] {
    let [x, y, _] = c.position();
    [x, y, c.players.plane]
}

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}

fn shown(c: &Client, from: usize, what: &str) -> bool {
    c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
}

fn xp(c: &Client, skill: i32) -> i32 {
    c.skills.get(&skill).map_or(0, |(_, e)| *e)
}

fn held(c: &Client, id: i32) -> i32 {
    c.containers.get(&93).map_or(0, |slots| {
        slots
            .values()
            .filter(|(item, _)| *item == id)
            .map(|(_, n)| *n)
            .sum()
    })
}

async fn leave(mut one: Client) {
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Continue on the chatbox the last line went to, then waits for `what`.
async fn next(one: &mut Client, what: &str) {
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    let from = one.texts.len();
    one.send(continue_option(last >> 16, 5)).await;
    one.until_pinging(Duration::from_secs(15), what, |c| shown(c, from, what))
        .await;
}

pub(super) async fn sorceress_garden_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    // The apprentice's "Teleport" (spoken to her before, Prince Ali Rescue
    // done): into the garden's centre; the fountain takes the player back.
    let mut app = player(
        address,
        saves,
        "sgapprentice",
        [3321, 3139, 0],
        &[],
        |save| {
            save["globalData"]["apprentice"] = Value::Bool(true);
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "24", "questStage": "100"}));
        },
    )
    .await;
    app.until(Duration::from_secs(15), "the apprentice in view", |c| {
        !nearest_npcs(c, &[APPRENTICE]).is_empty()
    })
    .await;
    let (index, _) = nearest_npcs(&app, &[APPRENTICE])[0];
    app.send(npc_option(4, index as i32)).await;
    app.until_pinging(Duration::from_secs(20), "the garden's centre", |c| {
        here(c) == [2912, 5474, 0]
    })
    .await;
    eprintln!("sgapprentice was teleported into the garden");
    // The teleport pulse unlocks the player one tick after the move; a
    // click while locked is dropped.
    tokio::time::sleep(Duration::from_secs(2)).await;
    app.send(scenery_option(1, FOUNTAIN[0], FOUNTAIN[1], FOUNTAIN[2]))
        .await;
    app.until_pinging(Duration::from_secs(30), "the fountain's teleport", |c| {
        here(c) == [3321, 3141, 0]
    })
    .await;
    eprintln!("sgapprentice drank from the fountain and left");
    leave(app).await;

    // The spring gate below Thieving 25: refused.
    let mut low = player(address, saves, "sglowgate", [2919, 5473, 0], &[], |_| {}).await;
    let from = low.texts.len();
    low.send(scenery_option(
        1,
        SPRING_GATE[0],
        SPRING_GATE[1],
        SPRING_GATE[2],
    ))
    .await;
    low.until_pinging(Duration::from_secs(15), "the gate's refusal", |c| {
        shown(
            c,
            from,
            "You need Thieving level of 25 to pick the lock of this",
        )
    })
    .await;
    eprintln!("sglowgate was refused the spring gate");
    leave(low).await;

    // The winter gate (level 1): the door's autowalk through it.
    let mut gate = player(address, saves, "sggate", [2904, 5470, 0], &[], |_| {}).await;
    gate.send(scenery_option(
        1,
        WINTER_GATE[0],
        WINTER_GATE[1],
        WINTER_GATE[2],
    ))
    .await;
    gate.until_pinging(Duration::from_secs(20), "the walk through the gate", |c| {
        here(c)[0] <= 2902
    })
    .await;
    eprintln!("sggate walked through the winter gate to {:?}", here(&gate));
    leave(gate).await;

    // A winter sq'irk tree: the fruit, 70 Thieving and 30 Farming
    // experience, then the garden's force teleports the picker out.
    let mut pick = player(address, saves, "sgpicker", [2893, 5475, 0], &[], |_| {}).await;
    let (thieving, farming) = (xp(&pick, 17), xp(&pick, 19));
    let from = pick.messages.len();
    pick.send(scenery_option(
        1,
        WINTER_TREE[0],
        WINTER_TREE[1],
        WINTER_TREE[2],
    ))
    .await;
    pick.until_pinging(Duration::from_secs(20), "the sq'irk", |c| {
        held(c, WINTER_SQIRK) == 1
    })
    .await;
    pick.until_pinging(Duration::from_secs(20), "the teleport out", |c| {
        here(c) == WINTER_OUT
            && said(
                c,
                from,
                "An elemental force emanating from the garden teleports you away.",
            )
    })
    .await;
    assert!(xp(&pick, 17) > thieving, "the tree's Thieving experience");
    assert!(xp(&pick, 19) > farming, "the tree's Farming experience");
    eprintln!(
        "sgpicker picked a winter sq'irk: {} Thieving, {} Farming experience",
        xp(&pick, 17) - thieving,
        xp(&pick, 19) - farming
    );
    leave(pick).await;

    // A winter elemental's patrol (5554, west and east along y 5470): a
    // player in its sight is teleported out.
    let mut spot = player(address, saves, "sgspotted", [2894, 5470, 0], &[], |_| {}).await;
    // The catch can come while the login is still being awaited.
    let from = 0;
    spot.until_pinging(Duration::from_secs(90), "the elemental's catch", |c| {
        said(
            c,
            from,
            "You've been spotted by an elemental and teleported out of its garden.",
        )
    })
    .await;
    spot.until_pinging(Duration::from_secs(20), "the respawn", |c| {
        here(c) == WINTER_OUT
    })
    .await;
    eprintln!("sgspotted was caught by an elemental");
    leave(spot).await;

    // Five winter sq'irks on the pestle with a beer glass: the juice and 5
    // Cooking experience; Osman's reward, 350 Thieving experience (Skills
    // caps a player without "tutorial:complete" at 175 in the skill).
    let mut juicer = player(
        address,
        saves,
        "sgjuicer",
        [3287, 3181, 0],
        &[
            (0, PESTLE, 1),
            (1, BEER_GLASS, 1),
            (2, WINTER_SQIRK, 1),
            (3, WINTER_SQIRK, 1),
            (4, WINTER_SQIRK, 1),
            (5, WINTER_SQIRK, 1),
            (6, WINTER_SQIRK, 1),
        ],
        level(7, 1),
    )
    .await;
    let cooking = xp(&juicer, 7);
    let from = juicer.texts.len();
    juicer
        .send(use_item_on_item(WINTER_SQIRK, 2, PESTLE, 0))
        .await;
    juicer
        .until_pinging(Duration::from_secs(15), "the juice", |c| {
            held(c, WINTER_JUICE) == 1
                && held(c, WINTER_SQIRK) == 0
                && held(c, BEER_GLASS) == 0
                && shown(c, from, "You squeeze 5 sq'irks into an empty glass.")
        })
        .await;
    juicer
        .until_pinging(Duration::from_secs(5), "the Cooking experience", |c| {
            xp(c, 7) > cooking
        })
        .await;
    eprintln!("sgjuicer squeezed a winter sq'irk juice");
    juicer
        .until(Duration::from_secs(15), "Osman in view", |c| {
            !nearest_npcs(c, &[OSMAN]).is_empty()
        })
        .await;
    let (osman, _) = nearest_npcs(&juicer, &[OSMAN])[0];
    let thieving = xp(&juicer, 17);
    let from = juicer.texts.len();
    juicer.send(npc_option(1, osman as i32)).await;
    juicer
        .until_pinging(Duration::from_secs(20), "Osman's conversation", |c| {
            shown(c, from, "I'd like to talk about sq'irks.")
        })
        .await;
    next(&mut juicer, "I have some sq'riks juice for you.").await;
    next(&mut juicer, "Osman imparts some Thieving advice to").await;
    juicer
        .until_pinging(Duration::from_secs(5), "the reward", |c| {
            xp(c, 17) > thieving && held(c, WINTER_JUICE) == 0
        })
        .await;
    eprintln!(
        "sgjuicer was rewarded by Osman: {} Thieving experience",
        xp(&juicer, 17) - thieving
    );
    leave(juicer).await;
}
