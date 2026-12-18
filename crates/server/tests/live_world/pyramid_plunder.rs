//! Pyramid Plunder (`pyramidplunder`, docs/pyramid-plunder.md): the guardian
//! mummy's "Start-minigame" opens GuardianMummyDialogue for a first-timer,
//! whose "I know what I'm doing" branch joins the minigame (room 1's
//! entrance); an urn's "Search" there (looted or a bite, by the shared
//! generator), and the tomb door's "Leave Tomb" with the leave DialogueFile
//! back outside the pyramid. The chest and sarcophagus are not used: one
//! roll in 25 spawns an attacker class that is not ported.
//!
//! First, entry from outside (`tarik_part`): a new player's Search on the
//! pyramid's north entrance is refused until Tarik (TarikDialogue) has told
//! them about the pyramid; after his "Do you know anything about this
//! pyramid?" branch ("Tumeken?" sets "tarik-spoken-to") the same Search
//! opens a door into the pyramid (the guardian's room or an empty one).
use super::*;

const MUMMY: i32 = 4476;
/// Room 1: its entrance, a tile past the spear trap, an urn (base 16518,
/// varbit 2346, the sealed urn 16501 at 0) and its tomb door.
const ENTRANCE: [i32; 3] = [1927, 4477, 0];
const INSIDE: [i32; 3] = [1924, 4468, 0];
const URN: [i32; 2] = [1923, 4468];
const TOMB_DOOR: [i32; 2] = [1927, 4478];
const OUTSIDE: [i32; 3] = [3288, 2802, 0];
const TARIK: i32 = 4478;
/// The north entrance: the cache's location 16543 (shown as 16484 or its
/// open form through varbit 2371) north of the pyramid.
const NORTH_ENTRANCE: [i32; 2] = [3288, 2799];
/// Where pptarik searches the north entrance from.
const PPTARIK_START: [i32; 3] = [3288, 2801, 0];
const GUARDIAN_ROOM: [i32; 3] = [1968, 4420, 2];
const EMPTY_ROOM: [i32; 3] = [1934, 4450, 2];

fn thief(save: &mut Value) {
    save["skills"][17]["static"] = Value::String("99".into());
    save["skills"][17]["dynamic"] = Value::String("99".into());
    save["skills"][17]["experience"] = Value::String("0".into());
    save["skills"][3]["static"] = Value::String("99".into());
    save["skills"][3]["dynamic"] = Value::String("99".into());
    save["skills"][3]["experience"] = Value::String("13034431".into());
}

/// `thief` with the tutorial complete: without it the experience stops at
/// the tutorial's cap after five chests.
fn swarm_thief(save: &mut Value) {
    thief(save);
    if !save["attributes"].is_array() {
        save["attributes"] = serde_json::json!([]);
    }
    let attributes = save["attributes"].as_array_mut().unwrap();
    if !attributes.iter().any(|e| e["key"] == "tutorial:complete") {
        attributes
            .push(serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}));
    }
}

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}

pub(super) async fn pyramid_plunder_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    tarik_part(address, saves).await;
    let (mut one, mummy) = near_npc_of(
        address,
        saves,
        "ppthief",
        [1968, 4424, 2],
        &[],
        thief,
        &[MUMMY],
    )
    .await;
    join(&mut one, mummy).await;
    eprintln!("ppthief joined Pyramid Plunder");

    // Past the spear trap: an urn's "Search".
    one.send(command(&format!(
        "tele {} {} {}",
        INSIDE[0], INSIDE[1], INSIDE[2]
    )))
    .await;
    one.until(Duration::from_secs(10), "past the trap", |c| {
        c.position() == INSIDE
    })
    .await;
    let xp = |c: &Client| c.skills.get(&17).map_or(0, |(_, e)| *e);
    let before = xp(&one);
    let from = one.messages.len();
    one.send(scenery_option(1, 16518, URN[0], URN[1])).await;
    one.until(Duration::from_secs(15), "the urn's search", |c| {
        said(c, from, "You successfully loot the urn.")
            || said(
                c,
                from,
                "You've been bitten by something moving around in the urn.",
            )
    })
    .await;
    if said(&one, from, "You successfully loot the urn.") {
        one.until(
            Duration::from_secs(5),
            "the urn's experience and artefact",
            |c| {
                xp(c) > before
                    && [9026, 9032, 9036, 9030, 9038, 9042, 9028, 9034, 9040]
                        .iter()
                        .any(|id| c.slot_of(93, *id).is_some())
            },
        )
        .await;
        eprintln!("ppthief looted the urn: {} experience", xp(&one) - before);
    } else {
        eprintln!("ppthief was bitten by the urn");
    }

    // The tomb door: the leave dialogue, then outside.
    one.send(command(&format!(
        "tele {} {} {}",
        ENTRANCE[0], ENTRANCE[1], ENTRANCE[2]
    )))
    .await;
    one.until(Duration::from_secs(10), "back at the entrance", |c| {
        c.position() == ENTRANCE
    })
    .await;
    let from = one.texts.len();
    one.send(scenery_option(1, 16458, TOMB_DOOR[0], TOMB_DOOR[1]))
        .await;
    one.until(Duration::from_secs(15), "the leave options", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, _, t)| t.contains("I'm sure I want to leave"))
    })
    .await;
    tutor_choose_then(&mut one, "I'm sure I want to leave").await;
    one.until(Duration::from_secs(15), "outside the pyramid", |c| {
        c.position() == OUTSIDE
    })
    .await;
    eprintln!("ppthief left the tomb");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// "Start-minigame" (the third option) before the mummy was spoken to:
/// GuardianMummyDialogue to "I know what I'm doing", then room 1's entrance.
async fn join(one: &mut Client, mummy: i32) {
    // "Start-minigame" (the third option) before the mummy was spoken to:
    // GuardianMummyDialogue.
    let from = one.texts.len();
    npc_action_until(
        one,
        "the mummy's sigh",
        |_| Some(mummy),
        |i| npc_option(3, i),
        |c| {
            c.texts[from..]
                .iter()
                .any(|(_, _, t)| t.contains("Not another one"))
        },
    )
    .await;
    tutor_continue(one, "Another what?").await;
    tutor_continue(one, "archaeologist").await;
    tutor_continue(one, "That's a shame").await;
    tutor_continue(one, "keep you out of mischief").await;
    tutor_continue(one, "I know what I'm doing").await;
    tutor_choose(one, "I know what I'm doing", "I know what I'm doing").await;
    tutor_continue(one, "Alright, fine.").await;
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    one.send(continue_option(last >> 16, 5)).await;
    one.until(Duration::from_secs(15), "room 1's entrance", |c| {
        c.position() == ENTRANCE
    })
    .await;
}

/// Chooses the option whose text holds `option`.
async fn tutor_choose_then(one: &mut Client, option: &str) {
    let pointer = one
        .texts
        .iter()
        .rev()
        .find(|(_, _, t)| t.contains(option))
        .map(|(_, p, _)| *p)
        .unwrap_or_else(|| panic!("no option {option:?}"));
    one.send(continue_option(pointer >> 16, pointer & 0xffff))
        .await;
}

/// A new player outside the pyramid: the entrance refuses, Tarik's pyramid
/// branch to its end, then the entrance's search opens a door inside.
/// Continue on the last chatbox, then wait for `what` in the next one's
/// lines joined: Tarik's long lines are split (and wrapped) across a
/// chatbox's lines, so a phrase may straddle two of them.
async fn tarik_continue(one: &mut Client, what: &str) {
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    let from = one.texts.len();
    one.send(continue_option(last >> 16, 5)).await;
    one.until(Duration::from_secs(15), what, |c| {
        let joined: Vec<&str> = c.texts[from..].iter().map(|(_, _, t)| t.as_str()).collect();
        joined.join(" ").contains(what)
    })
    .await;
}

async fn tarik_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    // Tarik spawns at 3291,2787 and wanders up to 5 tiles from it (the
    // NPC's walk radius 11 / 2), sometimes past the 15-tile view of the
    // north entrance's side: the login 3 tiles north of the spawn keeps
    // his whole walk area in view, then the player is moved to the
    // entrance's side (his index stays his).
    let (mut one, tarik) = near_npc_of(
        address,
        saves,
        "pptarik",
        [3291, 2790, 0],
        &[],
        thief,
        &[TARIK],
    )
    .await;
    one.send(command(&format!(
        "tele {} {} {}",
        PPTARIK_START[0], PPTARIK_START[1], PPTARIK_START[2]
    )))
    .await;
    one.until_pinging(Duration::from_secs(10), "by the north entrance", |c| {
        c.position() == PPTARIK_START
    })
    .await;
    let from = one.texts.len();
    one.send(scenery_option(
        1,
        16543,
        NORTH_ENTRANCE[0],
        NORTH_ENTRANCE[1],
    ))
    .await;
    one.until(Duration::from_secs(15), "the entrance's refusal", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, _, t)| t.contains("I should probably try to find out more"))
    })
    .await;
    one.send(close_interface()).await;
    one.pump(Duration::from_secs(1)).await;

    let from = one.texts.len();
    npc_action_until(
        &mut one,
        "Tarik's Ouch",
        |_| Some(tarik),
        |i| npc_option(1, i),
        |c| c.texts[from..].iter().any(|(_, _, t)| t.contains("Ouch!")),
    )
    .await;
    tutor_continue(&mut one, "Are you alright?").await;
    tutor_continue(&mut one, "Just a scratch.").await;
    tutor_continue(&mut one, "Do you know anything about this pyramid?").await;
    tutor_choose(
        &mut one,
        "Do you know anything about this pyramid?",
        "So what's in the pyramid?",
    )
    .await;
    for line in [
        "something odd about",
        "a Mummy waiting",
        "What about this Mummy?",
        "I don't think he likes",
        "Bah, I laugh",
        "laughing a lot",
        "I managed to get into one room",
        "thieving level of 21",
        "poisonous snakes in the",
        "It all sounds like fun",
        "artefacts",
        "You mean Simon Templeton?",
        "legitimate",
        "I'll find a way.",
        "magic sceptre",
        "piqued my interest",
        "Not a lot.",
        "Tumeken?",
        "the sun god",
        "rich and powerful",
        "magical powers.",
        "What are they?",
        "when I find it!",
        "Not if I find it first!",
        "a share of the",
        "I'll think about it...",
    ] {
        tarik_continue(&mut one, line).await;
    }
    tutor_ends(&mut one).await;
    eprintln!("pptarik heard Tarik out");

    let from = one.messages.len();
    one.send(scenery_option(
        1,
        16543,
        NORTH_ENTRANCE[0],
        NORTH_ENTRANCE[1],
    ))
    .await;
    one.until(Duration::from_secs(60), "a door into the pyramid", |c| {
        said(c, from, "You find a door! You open it.")
            && [GUARDIAN_ROOM, EMPTY_ROOM].contains(&c.position())
    })
    .await;
    assert!(
        said(
            &one,
            from,
            "You use your thieving skills to search the stone panel."
        ),
        "the entrance's search after Tarik"
    );
    eprintln!(
        "pptarik entered the pyramid at {:?} ({})",
        one.position(),
        if one.position() == GUARDIAN_ROOM {
            "the guardian's room"
        } else {
            "an empty room"
        }
    );
    tutor_logout(one).await;
}

/// The grand gold chest in room 1: the wrapper 16537 the client clicks
/// (its child 16473 is the closed chest while its varbit is 0).
const CHEST: [i32; 2] = [1927, 4468];
const CHEST_WRAPPER: i32 = 16537;
const SWARM: i32 = 2001;
/// The wrapper's varbit (the chest is open while it is set).
const CHEST_VARBIT: i32 = 2363;

/// Pyramid Plunder's attackers (`plunderattackers`, docs/pyramid-plunder.md):
/// the grand gold chest's "Search" (one roll in 25 is the scarab swarm,
/// PyramidPlunderSwarmNPC; the chest's varbit is put back with `::setvarbit`
/// between searches, closing it again) until the swarm comes: it says
/// "bzzzzz", follows and attacks its player; when the player leaves (out
/// of its ten tiles) it is cleared.
pub(super) async fn plunder_attackers_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    // The tutorial is complete (no experience cap): the welcome screen.
    write_save_with(
        &saves.join("players"),
        "traceone",
        "ppswarm",
        [1968, 4424, 2],
        &[],
        swarm_thief,
    );
    let mut one = enter_welcomed(address, "ppswarm", 0).await;
    let find = |c: &Client| nearest_npcs(c, &[MUMMY]).first().map(|(i, _)| *i as i32);
    one.until(Duration::from_secs(15), "the guardian mummy in view", |c| {
        find(c).is_some()
    })
    .await;
    let mummy = find(&one).unwrap();
    join(&mut one, mummy).await;
    one.send(command(&format!(
        "tele {} {} {}",
        INSIDE[0], INSIDE[1], INSIDE[2]
    )))
    .await;
    one.until(Duration::from_secs(10), "past the trap", |c| {
        c.position() == INSIDE
    })
    .await;
    let masks_from = one.npc_masks.len();
    let mut searches = 0;
    let mut ping = Instant::now();
    let swarm = loop {
        searches += 1;
        assert!(searches <= 200, "no swarm in 200 searches");
        let from = one.messages.len();
        let xp = one.skills.get(&17).map_or(0, |(_, e)| *e);
        let before = varps(&one);
        one.send(scenery_option(1, CHEST_WRAPPER, CHEST[0], CHEST[1]))
            .await;
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut found = None;
        while Instant::now() < deadline {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
            if let Some((index, _)) = nearest_npcs(&one, &[SWARM]).first().copied() {
                found = Some(index);
                break;
            }
            if one.skills.get(&17).map_or(0, |(_, e)| *e) > xp {
                break;
            }
        }
        if let Some(index) = found {
            break index;
        }
        assert!(
            one.skills.get(&17).map_or(0, |(_, e)| *e) > xp,
            "search {searches}: neither the swarm nor the chest's experience ({:?})",
            &one.messages[from..]
        );
        // The chest is open now (its varbit, CHEST_VARBIT, is set): close it
        // again.
        assert!(
            varps(&one).len() > before.len(),
            "search {searches}: the chest's varp did not change"
        );
        one.send(command(&format!("setvarbit {CHEST_VARBIT} 0")))
            .await;
        one.pump_pinging(&mut ping, Duration::from_millis(600))
            .await;
    };
    eprintln!("ppswarm: the scarab swarm came on search {searches}");
    // Its greeting, then its attack on its player (facing them).
    one.until_pinging(Duration::from_secs(10), "the swarm's bzzzzz", |c| {
        c.npc_masks[masks_from..]
            .iter()
            .any(|(i, m)| *i == swarm && m.chat.as_deref() == Some(b"bzzzzz".as_slice()))
    })
    .await;
    let me = one.index;
    one.until_pinging(Duration::from_secs(20), "the swarm's attack", |c| {
        c.npc_masks[masks_from..]
            .iter()
            .any(|(i, m)| *i == swarm && m.animation.is_some())
            && c.npc_masks[masks_from..]
                .iter()
                .any(|(i, m)| *i == swarm && m.face_entity == Some(me + 32768))
    })
    .await;
    eprintln!("ppswarm: the swarm attacks");
    // Out of its ten tiles: it is cleared on its next tick.
    one.send(command(&format!(
        "tele {} {} {}",
        INSIDE[0] + 20,
        INSIDE[1],
        INSIDE[2]
    )))
    .await;
    one.until_pinging(Duration::from_secs(15), "the swarm gone", |c| {
        !c.npcs.actors.contains_key(&swarm)
    })
    .await;
    eprintln!("ppswarm: the swarm was cleared when its player left");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
