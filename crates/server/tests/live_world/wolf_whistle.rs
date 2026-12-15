//! Wolf Whistle played start to finish in the live world, no
//! `::setqueststage` (docs/wolf-whistle.md, docs/activities.md): a fresh
//! character in Pikkupstix's house in Taverley
//! - hears the story and starts the quest (stage 10);
//! - climbs the stairs (28572): FluffyCutscene starts through the activity
//!   framework (a dynamic copy of region 11573, the giant wolpertinger 6990),
//!   FluffyDialogue plays through its pulses and the cutscene stops (20);
//! - hears Pikkupstix on the wolpertinger (30), searches the dead body
//!   (28586 at 2853, 3473) for the two wolf bones, and takes the supplies
//!   and the trapdoor key for them (40);
//! - opens the trapdoor with the key, climbs to the obelisk cellar, infuses
//!   two spirit wolf pouches at the obelisk (28716) and transforms one into
//!   ten howl scrolls, climbs back and shows them to Pikkupstix (50);
//! - climbs the stairs again: in the cutscene the spirit wolf is summoned
//!   (SummonFamiliarPlugin lets an unfinished quest summon while
//!   "in-cutscene" is set) and its Howl on the wolpertinger (the special
//!   move's cutscene branch) drives FluffyDialogue to its end (60), the howl
//!   scroll taken;
//! - hears the rest from Pikkupstix and finishes (100); the save holds
//!   stage 100.
use super::*;

/// The chatbox interfaces a dialogue line can be on.
fn chat_line(pointer: i32) -> bool {
    matches!(pointer >> 16, 64..=67 | 210..=214 | 241..=244)
}

/// The last dialogue line's pointer.
fn last_line(c: &Client) -> Option<(usize, i32, String)> {
    c.texts
        .iter()
        .enumerate()
        .rev()
        .find(|(_, (_, p, _))| chat_line(*p))
        .map(|(i, (_, p, t))| (i, *p, t.clone()))
}

/// Continue on the shown line, waiting for a line containing `expect`.
async fn next_until(one: &mut Client, expect: &str) {
    let (_, pointer, _) = last_line(one).expect("a dialogue line shown");
    let from = one.texts.len();
    one.send(continue_option(pointer >> 16, 5)).await;
    one.until_pinging(Duration::from_secs(20), expect, |c| {
        c.texts[from..]
            .iter()
            .any(|(_, p, t)| chat_line(*p) && t.contains(expect))
    })
    .await;
}

/// Presses Continue until a line containing `last` is shown; each press
/// waits for the next line.
async fn through(one: &mut Client, last: &str) {
    let start = one.texts.len().saturating_sub(4);
    for _ in 0..80 {
        if one.texts[start..]
            .iter()
            .any(|(_, p, t)| chat_line(*p) && t.contains(last))
        {
            return;
        }
        let (at, pointer, text) = last_line(one).expect("a dialogue line shown");
        one.send(continue_option(pointer >> 16, 5)).await;
        let end = Instant::now() + Duration::from_secs(20);
        let mut ping = Instant::now();
        while last_line(one).is_some_and(|(i, _, _)| i == at) {
            assert!(
                Instant::now() < end,
                "{}: nothing after {text:?} (waiting for {last:?})",
                one.name
            );
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
    }
    panic!("{}: {last:?} never shown", one.name);
}

/// The Continue that ends the conversation.
async fn end_conversation(one: &mut Client) {
    let (_, pointer, _) = last_line(one).expect("a dialogue line shown");
    one.send(continue_option(pointer >> 16, 5)).await;
    one.pump(Duration::from_secs(2)).await;
}

async fn talk(one: &mut Client, expect: &str) {
    let from = one.texts.len();
    npc_action_until(
        one,
        &format!("Pikkupstix's {expect:?}"),
        |c| nearest_npcs(c, &[6971]).first().map(|(i, _)| *i as i32),
        npc_option1,
        |c| {
            c.texts[from..]
                .iter()
                .any(|(_, p, t)| chat_line(*p) && t.contains(expect))
        },
    )
    .await;
}

fn held(c: &Client, id: i32) -> i32 {
    c.containers
        .get(&93)
        .map(|slots| {
            slots
                .values()
                .filter(|(item, _)| *item == id)
                .map(|(_, amount)| *amount)
                .sum()
        })
        .unwrap_or(0)
}

/// Walks toward each of `points` in turn: the next is sent once the player
/// stands on the point or has stood still for three seconds (a walk can
/// end short of a blocked tile).
async fn walk_through(one: &mut Client, points: &[[i32; 2]]) {
    for &[x, y] in points {
        one.send(actions::worldspace_walk(x, y, false)).await;
        let end = Instant::now() + Duration::from_secs(90);
        let mut ping = Instant::now();
        let (mut last, mut still) = (one.position(), Instant::now());
        loop {
            let at = one.position();
            if at[0] == x && at[1] == y {
                break;
            }
            if at != last {
                (last, still) = (at, Instant::now());
            } else if still.elapsed() > Duration::from_secs(3) {
                eprintln!("{}: the walk to {x}, {y} stopped at {at:?}", one.name);
                break;
            }
            assert!(Instant::now() < end, "{}: walking to {x}, {y}", one.name);
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
    }
}

/// The stairs up (28572): FluffyCutscene starts, the player is moved into
/// the copied region and FluffyDialogue opens on `first`.
async fn climb_into_cutscene(one: &mut Client, first: &str) {
    const STAIRS: (i32, i32, i32) = (28572, 2925, 3442);
    let from = one.texts.len();
    one.send(scenery_option(1, STAIRS.0, STAIRS.1, STAIRS.2))
        .await;
    one.until_pinging(Duration::from_secs(30), "FluffyDialogue opened", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, p, t)| chat_line(*p) && t.contains(first))
    })
    .await;
    let at = one.position();
    assert_eq!(at[2], 1, "{}: the cutscene's start is on plane 1", one.name);
    assert!(
        !(2880..2944).contains(&at[0]) || !(3392..3456).contains(&at[1]),
        "{}: the cutscene runs in a dynamic copy, not at {at:?}",
        one.name
    );
    assert!(
        !nearest_npcs(one, &[6990]).is_empty(),
        "{}: the giant wolpertinger is shown",
        one.name
    );
    eprintln!("{}: FluffyCutscene started at {at:?}", one.name);
}

pub(super) async fn wolf_whistle_play_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "wolfplay",
        [2925, 3443, 0],
        &[],
        |_| {},
    );
    let mut one = enter(address, "wolfplay").await;
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);

    // Stage 0: the story; the quest starts.
    talk(
        &mut one,
        "You there! What are you doing here, as if I didn't",
    )
    .await;
    through(
        &mut one,
        "Very well, young fool. You go see how well you do",
    )
    .await;
    end_conversation(&mut one).await;
    talk(&mut one, "Have you met the monster upstairs?").await;
    through(&mut one, "Sorry, I'll go right now.").await;
    end_conversation(&mut one).await;
    eprintln!("wolfplay: Wolf Whistle started (stage 10)");

    // Stage 10: a logout inside the cutscene puts the player back where it
    // started (CutscenePlugin.leave's setLocation), and the save keeps that
    // location, not the dynamic copy's.
    climb_into_cutscene(&mut one, "Come on then little, fluffy...").await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(3)).await;
    let text = std::fs::read_to_string(players.join("wolfplay.json")).unwrap();
    let save: Value = serde_json::from_str(&text).unwrap();
    let saved = save["core_data"]["location"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let at: Vec<i32> = saved.split(',').filter_map(|v| v.parse().ok()).collect();
    assert!(
        at.len() == 3 && (2880..2944).contains(&at[0]) && (3392..3456).contains(&at[1]),
        "wolfplay: a logout in the cutscene saves the location outside it, not {saved:?}"
    );
    eprintln!("wolfplay: logged out of the cutscene, saved at {saved}");
    let mut one = enter(address, "wolfplay").await;

    // Stage 10: the first cutscene.
    climb_into_cutscene(&mut one, "Come on then little, fluffy...").await;
    for line in [
        "Gigantic...",
        "scary-looking...",
        "razor-fanged...",
        "bunny...",
        "What is that thing?",
        "Maybe, if I leave quitely, it won't notice me.",
        "A chilling, unnatural fear envelops you!",
        "It's coming to get me!",
    ] {
        next_until(&mut one, line).await;
    }
    let (_, pointer, _) = last_line(&one).unwrap();
    one.send(continue_option(pointer >> 16, 5)).await;
    one.until_pinging(Duration::from_secs(30), "the cutscene stopped", |c| {
        let [x, y, _] = c.position();
        (2900..2960).contains(&x) && (3400..3480).contains(&y)
    })
    .await;
    one.pump(Duration::from_secs(3)).await;
    eprintln!(
        "wolfplay: the first cutscene ended back at {:?} (stage 20)",
        one.position()
    );

    // Stage 20: Pikkupstix on the wolpertinger (30).
    talk(&mut one, "").await;
    let first = last_line(&one).map(|(_, _, t)| t).unwrap_or_default();
    eprintln!("wolfplay: stage 20 opens on {first:?}");
    assert!(
        !first.contains("Have you met the monster upstairs?"),
        "the cutscene moved the quest on from stage 10"
    );
    for _ in 0..60 {
        let (at, pointer, _) = last_line(&one).unwrap();
        one.send(continue_option(pointer >> 16, 5)).await;
        let end = Instant::now() + Duration::from_secs(4);
        let mut ping = Instant::now();
        while Instant::now() < end && last_line(&one).is_some_and(|(i, _, _)| i == at) {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if last_line(&one).is_some_and(|(i, _, _)| i == at) {
            break;
        }
    }
    eprintln!("wolfplay: heard Pikkupstix at stage 20");

    // Stage 30: the dead body's wolf bones.
    walk_through(&mut one, &[[2921, 3443], [2903, 3451]]).await;
    let from = one.messages.len();
    let mut found = false;
    for attempt in 0..4 {
        one.send(scenery_option(1, 28586, 2853, 3473)).await;
        let end = Instant::now() + Duration::from_secs(40);
        let mut ping = Instant::now();
        let (mut last, mut still) = (one.position(), Instant::now());
        while Instant::now() < end {
            if said(
                &one,
                from,
                "You search the dead body and find two wolf bones.",
            ) {
                found = true;
                break;
            }
            let at = one.position();
            if at != last {
                (last, still) = (at, Instant::now());
            } else if still.elapsed() > Duration::from_secs(4) {
                break;
            }
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if found {
            break;
        }
        eprintln!(
            "wolfplay: search attempt {attempt} stopped at {:?}",
            one.position()
        );
    }
    assert!(found, "the dead body searched");
    assert_eq!(held(&one, 2859), 2, "two wolf bones");
    eprintln!("wolfplay: searched the dead body at {:?}", one.position());
    walk_through(
        &mut one,
        &[[2874, 3460], [2896, 3451], [2919, 3445], [2925, 3444]],
    )
    .await;
    talk(&mut one, "I have the wolf bones right here.").await;
    through(&mut one, "It all sounds simple enough.").await;
    end_conversation(&mut one).await;
    assert_eq!(
        (
            held(&one, 12158),
            held(&one, 12155),
            held(&one, 12183),
            held(&one, 12528)
        ),
        (2, 2, 14, 1),
        "the charms, pouches, shards and the trapdoor key"
    );
    eprintln!("wolfplay: the bones found and the supplies given (stage 40)");

    // Stage 40: the trapdoor, the obelisk, the pouch and the scrolls.
    const TRAPDOOR: (i32, i32, i32) = (4039, 2927, 3444);
    one.send(scenery_option(1, TRAPDOOR.0, TRAPDOOR.1, TRAPDOOR.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "the trapdoor opened", |c| {
        held(c, 12528) == 0
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    one.send(scenery_option(1, TRAPDOOR.0, TRAPDOOR.1, TRAPDOOR.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "down to the obelisk", |c| {
        c.position() == [2209, 5348, 0]
    })
    .await;
    let obelisk = (28716, 2209, 5344);
    let opened = one.opened.len();
    one.send(scenery_option(1, obelisk.0, obelisk.1, obelisk.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "the pouch interface", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 669)
    })
    .await;
    one.send(if_button(196, 669, 15, 0)).await;
    one.until_pinging(Duration::from_secs(20), "two spirit wolf pouches", |c| {
        held(c, 12047) == 2
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    assert_eq!(
        (held(&one, 12158), held(&one, 12155), held(&one, 2859)),
        (0, 0, 0),
        "the charms, the pouches and the bones are used"
    );
    let opened = one.opened.len();
    let slot = one.slot_of(93, 12047).expect("a spirit wolf pouch");
    one.send(use_with_scenery(
        12047, slot, obelisk.0, obelisk.1, obelisk.2,
    ))
    .await;
    one.until_pinging(Duration::from_secs(20), "the scroll interface", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 673)
    })
    .await;
    one.send(if_button(155, 673, 15, 0)).await;
    one.until_pinging(Duration::from_secs(20), "ten howl scrolls", |c| {
        held(c, 12425) == 10
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    assert_eq!(held(&one, 12047), 1, "one pouch is transformed");
    eprintln!("wolfplay: infused two spirit wolf pouches and made ten howl scrolls");
    one.send(scenery_option(1, 28714, 2209, 5349)).await;
    one.until_pinging(Duration::from_secs(20), "back up the ladder", |c| {
        c.position() == [2926, 3444, 0]
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    talk(&mut one, "Here is the pouch and scroll.").await;
    through(&mut one, "Wish me luck!").await;
    end_conversation(&mut one).await;
    eprintln!("wolfplay: showed the pouch and scroll (stage 50)");

    // Stage 50: the second cutscene; the wolf's Howl.
    climb_into_cutscene(&mut one, "Mustn't look round, bunny will eat me.").await;
    for line in [
        "Okay, I have the spirit wolf pouch",
        "...I hope.",
        "Oh, good. It's too busy gnawing",
        "I spoke too soon!",
        "I'll use the spirit wolf pouch.",
    ] {
        next_until(&mut one, line).await;
    }
    // Stage 5 (the tab, the lock lifted), then -5 ("in-cutscene" set and
    // the chatbox closed): two presses on the same line.
    let (_, pointer, _) = last_line(&one).unwrap();
    one.send(continue_option(pointer >> 16, 5)).await;
    one.pump(Duration::from_secs(1)).await;
    one.send(continue_option(pointer >> 16, 5)).await;
    one.pump(Duration::from_secs(1)).await;
    let slot = one.slot_of(93, 12047).expect("the spirit wolf pouch");
    one.send(item_option4(12047, slot)).await;
    one.until_pinging(Duration::from_secs(20), "the spirit wolf summoned", |c| {
        c.slot_of(93, 12047).is_none() && !nearest_npcs(c, &[6829]).is_empty()
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    let (fluffy, _) = nearest_npcs(&one, &[6990])[0];
    let from = one.texts.len();
    one.send(spell_on_npc(662, 65, fluffy)).await;
    one.until_pinging(Duration::from_secs(20), "the wolf's growl", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, p, t)| chat_line(*p) && t.contains("Get that thing!"))
    })
    .await;
    assert_eq!(
        held(&one, 12425),
        10,
        "the cutscene's Howl takes no scroll itself"
    );
    next_until(
        &mut one,
        "Well, that certainly seems to have got rid of the",
    )
    .await;
    assert_eq!(held(&one, 12425), 9, "FluffyDialogue takes one howl scroll");
    next_until(&mut one, "Come on, let's go tell Pikkupstix.").await;
    next_until(&mut one, "They both vanished!").await;
    let (_, pointer, _) = last_line(&one).unwrap();
    one.send(continue_option(pointer >> 16, 5)).await;
    one.until_pinging(
        Duration::from_secs(30),
        "the second cutscene stopped",
        |c| {
            let [x, y, _] = c.position();
            (2900..2960).contains(&x) && (3400..3480).contains(&y)
        },
    )
    .await;
    one.pump(Duration::from_secs(3)).await;
    assert!(
        nearest_npcs(&one, &[6829]).is_empty(),
        "the wolf is dismissed with the cutscene"
    );
    eprintln!(
        "wolfplay: the wolf howled the wolpertinger away; back at {:?} (stage 60)",
        one.position()
    );

    // Stage 60: drained, Pikkupstix sends the player to the obelisk; the
    // points renewed, he finishes the quest.
    talk(&mut one, "So, how did it go?").await;
    through(
        &mut one,
        "You really need to renew your Summoning skill points",
    )
    .await;
    end_conversation(&mut one).await;
    one.send(scenery_option(1, TRAPDOOR.0, TRAPDOOR.1, TRAPDOOR.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "down to the obelisk again", |c| {
        c.position() == [2209, 5348, 0]
    })
    .await;
    let from = one.messages.len();
    one.send(scenery_option(2, obelisk.0, obelisk.1, obelisk.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "the points renewed", |c| {
        said(c, from, "You renew your summoning points.")
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    one.send(scenery_option(1, 28714, 2209, 5349)).await;
    one.until_pinging(Duration::from_secs(20), "back up the ladder again", |c| {
        c.position() == [2926, 3444, 0]
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    eprintln!("wolfplay: renewed the summoning points at the obelisk");
    talk(&mut one, "Feeling refreshed?").await;
    let from = one.texts.len();
    for _ in 0..40 {
        if one.texts[from..]
            .iter()
            .any(|(_, _, t)| t.contains("Access to the Summoning"))
        {
            break;
        }
        let (at, pointer, _) = last_line(&one).unwrap();
        one.send(continue_option(pointer >> 16, 5)).await;
        let end = Instant::now() + Duration::from_secs(6);
        let mut ping = Instant::now();
        while Instant::now() < end
            && last_line(&one).is_some_and(|(i, _, _)| i == at)
            && !one.texts[from..]
                .iter()
                .any(|(_, _, t)| t.contains("Access to the Summoning"))
        {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
    }
    assert!(
        one.texts[from..]
            .iter()
            .any(|(_, _, t)| t.contains("Access to the Summoning")),
        "the reward screen"
    );
    eprintln!("wolfplay: Wolf Whistle finished");
    one.pump(Duration::from_secs(2)).await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(3)).await;
    let text = std::fs::read_to_string(players.join("wolfplay.json")).unwrap();
    let save: Value = serde_json::from_str(&text).unwrap();
    let stage = save["quests"]["questStages"].as_array().and_then(|stages| {
        stages
            .iter()
            .find(|s| s["questId"] == "146")
            .map(|s| s["questStage"].clone())
    });
    assert_eq!(
        stage,
        Some(Value::String("100".into())),
        "the save holds stage 100"
    );
}
