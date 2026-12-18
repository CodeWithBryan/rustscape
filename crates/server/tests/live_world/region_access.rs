//! The Gnome Stronghold's region access (`gnomestronghold`,
//! docs/region-access.md), every part walked. `gnomegate` walks up to the
//! main gate 190 from the south, opens it and is walked through
//! (GnomeStrongholdPlugin's Pathfinder walk to 2461,3385), then opens it
//! again from the north once its charge is back and is walked out.
//! `gnometree` opens the Grand Tree's door 1967 from outside (AgilityHandler
//! walk two tiles in) and from inside. `gnomelow` (Agility 36) is refused at
//! the rocks 9316; `gnomerock` (Agility 37) climbs up them (ForceMovement to
//! 2490,3521) and back down 9317. `gnomeladder` climbs the ladder 1747 at
//! 2408,3435 (GnomeStrongholdLadderListener: walked to 2408,3434, up to
//! 2408,3436,1) and back down 1746.
use super::*;

const GATE: (i32, [i32; 2]) = (190, [2459, 3383]);
const TREE_DOOR: (i32, [i32; 2]) = (1967, [2464, 3492]);
const ROCKS_UP: (i32, [i32; 2]) = (9316, [2487, 3515]);
const ROCKS_DOWN: (i32, [i32; 2]) = (9317, [2489, 3520]);
const LADDER_UP: (i32, [i32; 2]) = (1747, [2408, 3435]);
const LADDER_DOWN: (i32, [i32; 2]) = (1746, [2408, 3435]);
const DITCH: (i32, [i32; 2]) = (23271, [3087, 3521]);
const KELD_IN: (i32, [i32; 2]) = (5973, [2781, 10161]);
const KELD_BACK: (i32, [i32; 2]) = (5998, [2838, 10123]);
const KELD_OUT: (i32, [i32; 2]) = (5014, [2771, 10161]);
const ROCKS_MESSAGE: &str = "You must be level 37 agility or higher to climb down the rocks.";

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}

async fn option_until(
    c: &mut Client,
    who: &str,
    (id, at): (i32, [i32; 2]),
    what: &str,
    done: impl Fn(&Client) -> bool,
) {
    c.send(scenery_option(1, id, at[0], at[1])).await;
    c.until_pinging(Duration::from_secs(40), what, done).await;
    eprintln!("{who}: {what} ({:?})", c.position());
}

pub(super) async fn gnome_stronghold_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");

    // The main gate, from the south and back.
    write_spell_save(&players, "gnomegate", [2461, 3378, 0], &[], &[], |_| {});
    let mut gate = enter_welcomed(address, "gnomegate", 0).await;
    option_until(&mut gate, "gnomegate", GATE, "through the gate", |c| {
        c.position() == [2461, 3385, 0]
    })
    .await;
    // GnomeStrongholdPlugin$2 gives the gate its charge back after 4 ticks.
    gate.pump(Duration::from_secs(4)).await;
    option_until(&mut gate, "gnomegate", GATE, "out of the gate", |c| {
        c.position() == [2461, 3382, 0]
    })
    .await;
    gate.writer.close(1000, "logout").await.unwrap();

    // The Grand Tree's door, in and out.
    write_spell_save(&players, "gnometree", [2464, 3487, 0], &[], &[], |_| {});
    let mut tree = enter_welcomed(address, "gnometree", 0).await;
    option_until(&mut tree, "gnometree", TREE_DOOR, "into the tree", |c| {
        c.position()[1] == 3493
    })
    .await;
    tree.pump(Duration::from_secs(4)).await;
    option_until(&mut tree, "gnometree", TREE_DOOR, "out of the tree", |c| {
        c.position()[1] == 3491
    })
    .await;
    tree.writer.close(1000, "logout").await.unwrap();

    // The rocks: Agility 36 is refused, 37 climbs up and back down.
    write_spell_save(
        &players,
        "gnomelow",
        [2486, 3514, 0],
        &[],
        &[(16, 36)],
        |_| {},
    );
    let mut low = enter_welcomed(address, "gnomelow", 0).await;
    let from = low.messages.len();
    option_until(&mut low, "gnomelow", ROCKS_UP, "the refusal", |c| {
        said(c, from, ROCKS_MESSAGE)
    })
    .await;
    low.pump(Duration::from_millis(1800)).await;
    assert_ne!(low.position(), [2490, 3521, 0], "gnomelow stays below");
    low.writer.close(1000, "logout").await.unwrap();

    write_spell_save(
        &players,
        "gnomerock",
        [2486, 3514, 0],
        &[],
        &[(16, 37)],
        |_| {},
    );
    let mut rock = enter_welcomed(address, "gnomerock", 0).await;
    option_until(&mut rock, "gnomerock", ROCKS_UP, "up the rocks", |c| {
        c.position() == [2490, 3521, 0]
    })
    .await;
    rock.pump(Duration::from_secs(2)).await;
    option_until(&mut rock, "gnomerock", ROCKS_DOWN, "down the rocks", |c| {
        c.position() == [2486, 3514, 0]
    })
    .await;
    rock.writer.close(1000, "logout").await.unwrap();

    // The ladder at 2408,3435: up and down.
    write_spell_save(&players, "gnomeladder", [2408, 3431, 0], &[], &[], |_| {});
    let mut ladder = enter_welcomed(address, "gnomeladder", 0).await;
    option_until(
        &mut ladder,
        "gnomeladder",
        LADDER_UP,
        "up the ladder",
        |c| {
            let [x, y, _] = c.position();
            [x, y, c.players.plane] == [2408, 3436, 1]
        },
    )
    .await;
    ladder.pump(Duration::from_secs(2)).await;
    option_until(
        &mut ladder,
        "gnomeladder",
        LADDER_DOWN,
        "down the ladder",
        |c| {
            let [x, y, _] = c.position();
            [x, y, c.players.plane] == [2408, 3434, 0]
        },
    )
    .await;
    ladder.writer.close(1000, "logout").await.unwrap();
}

/// The Wilderness ditch (`wildernessditch`, docs/region-access.md):
/// `ditchfar` clicks "cross" on 23271 at 3087,3521 from two tiles south
/// (the option's walk up to the ditch, then WildernessDitchPlugin's jump to
/// 3087,3523), and back from the north side (distance 2: the jump to
/// 3087,3520).
pub(super) async fn wilderness_ditch_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    write_spell_save(&players, "ditchfar", [3087, 3519, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "ditchfar", 0).await;
    option_until(&mut c, "ditchfar", DITCH, "over the ditch", |c| {
        c.position() == [3087, 3523, 0]
    })
    .await;
    c.pump(Duration::from_secs(2)).await;
    assert_eq!(c.position(), [3087, 3523, 0], "ditchfar stays north");
    option_until(&mut c, "ditchfar", DITCH, "back over the ditch", |c| {
        c.position() == [3087, 3520, 0]
    })
    .await;
    c.writer.close(1000, "logout").await.unwrap();
}

/// Keldagrim's tunnel (`keldagrim`, docs/region-access.md):
/// `keldtunnel` goes through 5973 at 2781,10161 (KeldagrimOptionHandlers:
/// to 2838,10125), back through 5998 at 2838,10123 (to 2780,10161), then
/// enters 5014 at 2771,10161 (out to 2730,3713).
pub(super) async fn keldagrim_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(&players, "keldtunnel", [2776, 10161, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "keldtunnel", 0).await;
    option_until(&mut c, "keldtunnel", KELD_IN, "into Keldagrim", |c| {
        c.position() == [2838, 10125, 0]
    })
    .await;
    c.pump(Duration::from_secs(2)).await;
    option_until(&mut c, "keldtunnel", KELD_BACK, "back to the tunnel", |c| {
        c.position() == [2780, 10161, 0]
    })
    .await;
    c.pump(Duration::from_secs(2)).await;
    option_until(&mut c, "keldtunnel", KELD_OUT, "out of the tunnel", |c| {
        c.position() == [2730, 3713, 0]
    })
    .await;
    c.writer.close(1000, "logout").await.unwrap();
}

const SHANTAY: i32 = 836;
const PASS: i32 = 1854;
const COINS: i32 = 995;
/// The east gate of the Shantay Pass (ShantayPassPlugin's destination:
/// 3305 on the player's side).
const PASS_GATE: (i32, [i32; 2]) = (35544, [3306, 3116]);

/// The interface texts shown since `from`, joined (a wrapped line is
/// several texts).
fn shown(c: &Client, from: usize) -> String {
    c.texts[from..]
        .iter()
        .map(|(_, _, t)| t.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A gate option (1 go-through, 2 look-at, 3 quick-pass) until `done`.
async fn gate_until(c: &mut Client, option: i32, what: &str, done: impl Fn(&Client) -> bool) {
    let (id, [x, y]) = PASS_GATE;
    c.send(scenery_option(option, id, x, y)).await;
    c.until_pinging(Duration::from_secs(40), what, done).await;
    eprintln!("shantay: {what} ({:?})", c.position());
}

/// The Shantay Pass (`shantaypass`, docs/region-access.md): `shantay` buys
/// a pass from Shantay ("buy-pass", ShantayOptionPlugin: five coins), reads
/// the gate ("look-at"), hands the pass over at the gate from the north
/// ("quick-pass": walked to 3305,3117, forced south to 3305,3115), goes back
/// through from the south ("go-through": walked north two tiles), is shown
/// the warning (565) by "go-through" from the north and stays out (button
/// 18), and is refused "quick-pass" without a pass.
pub(super) async fn shantay_pass_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(
        &players,
        "shantay",
        [3304, 3122, 0],
        &[(0, COINS, 5)],
        &[],
        |_| {},
    );
    let mut c = enter_welcomed(address, "shantay", 1).await;

    // Shantay's fourth option, "Buy-pass".
    let found = nearest_npcs(&c, &[SHANTAY]);
    let (index, _) = *found.first().expect("Shantay in view");
    let from = c.texts.len();
    c.send(npc_option(4, index as i32)).await;
    c.until_pinging(Duration::from_secs(30), "the pass bought", |c| {
        inventory_amount(c, PASS) == 1 && shown(c, from).contains("You purchase a Shantay Pass.")
    })
    .await;
    assert_eq!(inventory_amount(&c, COINS), 0, "five coins paid");
    c.send(close_interface()).await;
    c.pump(Duration::from_millis(600)).await;

    // Look-at: the warning lines.
    let from = c.texts.len();
    gate_until(&mut c, 2, "the gate read", |c| {
        shown(c, from).contains("The Desert is a VERY Dangerous place.")
    })
    .await;
    c.send(close_interface()).await;
    c.pump(Duration::from_millis(600)).await;

    // Quick-pass from the north: the pass handed over, forced through.
    let from = c.messages.len();
    gate_until(&mut c, 3, "through with the pass", |c| {
        c.position() == [3305, 3115, 0]
    })
    .await;
    assert!(
        said(
            &c,
            from,
            "You hand your Shantay pass to the guard and pass through the gate."
        ),
        "the quick-pass message"
    );
    assert_eq!(inventory_amount(&c, PASS), 0, "the pass handed over");
    c.pump(Duration::from_secs(2)).await;

    // Go-through from the south: walked back north.
    let from = c.messages.len();
    gate_until(&mut c, 1, "back out of the desert", |c| {
        c.position() == [3305, 3117, 0]
    })
    .await;
    assert!(
        said(&c, from, "You go through the gate."),
        "the go-through message"
    );
    c.pump(Duration::from_secs(2)).await;

    // Go-through from the north: the warning, then "stay out".
    let opened = c.opened.len();
    gate_until(&mut c, 1, "the desert warning", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 565)
    })
    .await;
    let from = c.texts.len();
    c.send(button(565, 18)).await;
    c.until_pinging(Duration::from_secs(20), "stayed out", |c| {
        shown(c, from).contains("You decide that your visit to the desert can be postponed.")
    })
    .await;
    c.send(close_interface()).await;
    c.pump(Duration::from_millis(600)).await;

    // Quick-pass without a pass: the guard refuses.
    let from = c.texts.len();
    gate_until(&mut c, 3, "the quick-pass refused", |c| {
        shown(c, from).contains("You need a Shantay pass to get through this gate.")
    })
    .await;
    assert_eq!(c.position(), [3305, 3117, 0], "still north of the gate");
    c.writer.close(1000, "logout").await.unwrap();
}

const GATE_GUARD: i32 = 837;
const DESERT_GUARD: i32 = 838;

async fn wait_shown(c: &mut Client, from: usize, what: &str) {
    let what = what.to_owned();
    c.until_pinging(Duration::from_secs(30), &what.clone(), move |c| {
        shown(c, from).contains(&what)
    })
    .await;
}

/// Talk-to on the nearest `npc` until `then` is shown.
async fn talk_to(c: &mut Client, npc: i32, then: &str) {
    let found = nearest_npcs(c, &[npc]);
    let (index, _) = *found.first().expect("the npc in view");
    let from = c.texts.len();
    c.send(npc_option1(index as i32)).await;
    wait_shown(c, from, then).await;
}

/// Continue on the chatbox showing `line` until `then` is shown.
async fn next(c: &mut Client, line: &str, then: &str) {
    let from = c.texts.len();
    let frame = super::skill_items::continue_after(c, line);
    c.send(frame).await;
    wait_shown(c, from, then).await;
}

/// Option `button` of the options interface `iface` until `then` is shown.
async fn choose(c: &mut Client, iface: i32, button: i32, then: &str) {
    let from = c.texts.len();
    c.send(continue_option(iface, button)).await;
    wait_shown(c, from, then).await;
}

/// ShantayDialogue and ShantayGuard (`shantaydialogue`,
/// docs/region-access.md), played through the chatbox:
///
/// - `shantaytalk` (ten coins) buys a pass in Shantay's talk ("I want to
///   buy a Shantay pass for 5 gold coins."), then answers "What is this
///   place?" with "I am definitely an outlaw": arrested, put in the jail
///   (3298,3123) by the three-tick pulse with the fine asked, and pays it
///   ("Yes, okay.").
/// - `shantayguard` (with a pass) asks the desert guard 838 to go into the
///   desert: the pass handed over, walked to 3303,3117 and through two
///   tiles south (handleShantayPass). The gate guard 837 sends them to
///   Shantay.
pub(super) async fn shantay_dialogue_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    write_spell_save(
        &players,
        "shantaytalk",
        [3303, 3122, 0],
        &[(0, COINS, 10)],
        &[],
        |_| {},
    );
    let mut c = enter_welcomed(address, "shantaytalk", 1).await;

    // The pass bought in the talk.
    talk_to(&mut c, SHANTAY, "Hello effendi, I am Shantay.").await;
    next(&mut c, "Hello effendi", "I see you're new.").await;
    next(&mut c, "I see you're new.", "Irena").await;
    next(&mut c, "Irena", "I want to buy a Shantay pass").await;
    choose(
        &mut c,
        232,
        5,
        "I want to buy a Shantay pass for 5 gold coins.",
    )
    .await;
    next(
        &mut c,
        "I want to buy a Shantay pass for 5 gold coins.",
        "You purchase a Shantay Pass.",
    )
    .await;
    assert_eq!(inventory_amount(&c, PASS), 1, "the pass bought");
    assert_eq!(inventory_amount(&c, COINS), 5, "five coins paid");
    c.send(super::skill_items::continue_after(
        &c,
        "You purchase a Shantay Pass.",
    ))
    .await;
    c.pump(Duration::from_millis(1200)).await;
    eprintln!("shantaytalk: pass bought");

    // The outlaw: arrested and jailed, then the fine paid.
    talk_to(&mut c, SHANTAY, "Hello effendi, I am Shantay.").await;
    next(&mut c, "Hello effendi", "I see you're new.").await;
    next(&mut c, "I see you're new.", "Irena").await;
    next(&mut c, "Irena", "What is this place?").await;
    choose(&mut c, 232, 2, "What is this place?").await;
    next(
        &mut c,
        "What is this place?",
        "This is the pass of Shantay.",
    )
    .await;
    next(
        &mut c,
        "This is the pass of Shantay.",
        "Which would you say you were?",
    )
    .await;
    next(
        &mut c,
        "Which would you say you were?",
        "I am definitely an outlaw",
    )
    .await;
    choose(&mut c, 230, 2, "I am definitely an outlaw, prepare to die.").await;
    next(&mut c, "prepare to die.", "Ha, very funny").await;
    next(&mut c, "Ha, very funny", "Guards arrest him!").await;
    let from = c.texts.len();
    let messages = c.messages.len();
    c.send(super::skill_items::continue_after(&c, "Guards arrest him!"))
        .await;
    c.until_pinging(Duration::from_secs(30), "jailed", |c| {
        c.position() == [3298, 3123, 0] && shown(c, from).contains("You'll have to stay in there")
    })
    .await;
    assert!(
        said(
            &c,
            messages,
            "The guards arrest you and place you in the jail."
        ),
        "the arrest message"
    );
    eprintln!("shantaytalk: jailed ({:?})", c.position());
    next(
        &mut c,
        "You'll have to stay in there",
        "No thanks, you're not having my money.",
    )
    .await;
    choose(&mut c, 228, 2, "Yes, okay.").await;
    let messages = c.messages.len();
    next(
        &mut c,
        "Yes, okay.",
        "Great, Effendi, now please try to keep the peace.",
    )
    .await;
    assert!(
        said(&c, messages, "Shantay unlocks the door to the cell."),
        "the cell unlocked"
    );
    assert_eq!(inventory_amount(&c, COINS), 0, "the fine paid");
    eprintln!("shantaytalk: fine paid");
    c.writer.close(1000, "logout").await.unwrap();

    // The desert guard takes the pass and walks the player through.
    write_spell_save(
        &players,
        "shantayguard",
        [3304, 3119, 0],
        &[(0, PASS, 1)],
        &[],
        |_| {},
    );
    let mut g = enter_welcomed(address, "shantayguard", 1).await;
    talk_to(&mut g, GATE_GUARD, "Go talk to Shantay.").await;
    next(
        &mut g,
        "Go talk to Shantay.",
        "The guard seems quite bad tempered",
    )
    .await;
    g.send(super::skill_items::continue_after(
        &g,
        "The guard seems quite bad tempered",
    ))
    .await;
    g.pump(Duration::from_millis(1200)).await;
    talk_to(&mut g, DESERT_GUARD, "Hello there!").await;
    next(&mut g, "Hello there!", "What can I do for you?").await;
    next(
        &mut g,
        "What can I do for you?",
        "I'd like to go into the desert please.",
    )
    .await;
    choose(&mut g, 228, 2, "I'd like to go into the desert please.").await;
    next(
        &mut g,
        "I'd like to go into the desert please.",
        "Of course!",
    )
    .await;
    next(&mut g, "Of course!", "Can I see your Desert Pass please?").await;
    next(
        &mut g,
        "Can I see your Desert Pass please?",
        "You hand over a Shantay Pass.",
    )
    .await;
    next(
        &mut g,
        "You hand over a Shantay Pass.",
        "Sure, here you go!",
    )
    .await;
    g.send(super::skill_items::continue_after(&g, "Sure, here you go!"))
        .await;
    g.until_pinging(Duration::from_secs(40), "through the gate", |c| {
        c.position() == [3303, 3115, 0]
    })
    .await;
    assert_eq!(inventory_amount(&g, PASS), 0, "the pass handed over");
    eprintln!("shantayguard: through ({:?})", g.position());
    g.writer.close(1000, "logout").await.unwrap();
}

/// KeldagrimListeners' doorways: 23287 (in the cart tunnel) and 23286 (in
/// Keldagrim; the cache puts it on plane 1, on a bridge tile).
const DOOR_TO_KELDAGRIM: (i32, [i32; 2]) = (23287, [2942, 10179]);
const DOOR_FROM_KELDAGRIM: (i32, [i32; 2]) = (23286, [2434, 5535]);
/// The Grand Exchange trapdoor (KeldagrimOptionHandlers' "open").
const GE_TRAPDOOR: (i32, [i32; 2]) = (28094, [3141, 3507]);
/// Cook's Assistant (1 point) and Druidic Ritual (4) by their quest
/// index: The Giant Dwarf is not a registered quest, so hasRequirement asks
/// its requirements' levels and five quest points.
const FIVE_POINTS: [i32; 2] = [14, 47];

fn keldagrim_save(save: &mut Value, visited: bool, points: bool) {
    if points {
        let stages = save["quests"]["questStages"]
            .as_array_mut()
            .expect("the save's quest stages");
        for quest in FIVE_POINTS {
            stages.push(serde_json::json!({"questId": quest.to_string(), "questStage": "100"}));
        }
    }
    if !save["attributes"].is_array() {
        save["attributes"] = serde_json::json!([]);
    }
    if visited {
        save["attributes"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"key": "keldagrim-visited", "type": "bool", "value": true}));
    }
}

/// Keldagrim's leftovers (`keldagrimcart`, docs/region-access.md):
/// `keldoor` goes through the doorway 23287 (to 2435,5535) and back through
/// 23286 (to 2941,10179) (KeldagrimListeners). `keldnew` opens the Grand
/// Exchange trapdoor without having visited Keldagrim ("Perhaps I should
/// visit Keldagrim first."). `keldlow` (visited, without The Giant Dwarf's
/// requirements) is refused the ride by hasRequirement's message.
/// `keldcart` (visited, with the requirements' levels and five quest
/// points) opens it and takes "Travel to Keldagrim": TravelToKeldagrimPulse fades,
/// rides the cart from 2942,10175 west and puts the player down a tile north
/// of where the ride ends (y 10176).
pub(super) async fn keldagrim_cart_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");

    write_spell_save(&players, "keldoor", [2943, 10179, 0], &[], &[], |_| {});
    let mut door = enter_welcomed(address, "keldoor", 0).await;
    option_until(
        &mut door,
        "keldoor",
        DOOR_TO_KELDAGRIM,
        "into Keldagrim",
        |c| c.position() == [2435, 5535, 0],
    )
    .await;
    door.pump(Duration::from_secs(2)).await;
    option_until(
        &mut door,
        "keldoor",
        DOOR_FROM_KELDAGRIM,
        "out of Keldagrim",
        |c| c.position() == [2941, 10179, 0],
    )
    .await;
    door.writer.close(1000, "logout").await.unwrap();

    write_spell_save(&players, "keldnew", [3141, 3505, 0], &[], &[], |save| {
        keldagrim_save(save, false, true)
    });
    let mut new = enter_welcomed(address, "keldnew", 0).await;
    let from = new.texts.len();
    option_until(
        &mut new,
        "keldnew",
        GE_TRAPDOOR,
        "the trapdoor refused",
        |c| shown(c, from).contains("Perhaps I should visit Keldagrim first."),
    )
    .await;
    new.writer.close(1000, "logout").await.unwrap();

    // Without The Giant Dwarf's requirements (its skill levels):
    // hasRequirement's message, no ride.
    write_spell_save(&players, "keldlow", [3141, 3505, 0], &[], &[], |save| {
        keldagrim_save(save, true, false)
    });
    let mut low = enter_welcomed(address, "keldlow", 0).await;
    let from = low.texts.len();
    option_until(
        &mut low,
        "keldlow",
        GE_TRAPDOOR,
        "the trapdoor's options",
        |c| shown(c, from).contains("Travel to Keldagrim"),
    )
    .await;
    let messages = low.messages.len();
    low.send(continue_option(228, 2)).await;
    low.until_pinging(Duration::from_secs(20), "the requirement refused", |c| {
        said(
            c,
            messages,
            "You need the pre-reqs for The Giant Dwarf to access this.",
        )
    })
    .await;
    low.pump(Duration::from_secs(2)).await;
    assert_eq!(low.position(), [3141, 3506, 0], "no ride");
    low.writer.close(1000, "logout").await.unwrap();

    // QuestRequirements' GIANT_DWARF: Crafting 12, Firemaking 16, Magic 33,
    // Thieving 14, and five quest points.
    let levels = [(12, 12), (11, 16), (6, 33), (17, 14)];
    write_spell_save(
        &players,
        "keldcart",
        [3141, 3505, 0],
        &[],
        &levels,
        |save| keldagrim_save(save, true, true),
    );
    let mut cart = enter_welcomed(address, "keldcart", 0).await;
    let from = cart.texts.len();
    option_until(
        &mut cart,
        "keldcart",
        GE_TRAPDOOR,
        "the trapdoor's options",
        |c| shown(c, from).contains("Travel to Keldagrim"),
    )
    .await;
    let opened = cart.opened.len();
    cart.send(continue_option(228, 2)).await;
    cart.until_pinging(Duration::from_secs(60), "the cart ride", |c| {
        let [x, y, z] = c.position();
        z == 0 && y == 10176 && (2900..=2943).contains(&x)
    })
    .await;
    assert!(
        cart.opened[opened..].iter().any(|(_, id)| *id == 115),
        "the ride's fade (115)"
    );
    eprintln!("keldcart: rode to Keldagrim ({:?})", cart.position());
    cart.writer.close(1000, "logout").await.unwrap();
}

/// The rug merchant at the Shantay Pass and the one at Bedabin Camp.
const RUG_SHANTAY: i32 = 2291;
const BRONZE_SWORD: i32 = 1277;
const MAGIC_CARPET: i32 = 5614;

/// RugMerchantDialogue and the magic carpet (`rugmerchant`,
/// docs/region-access.md), played through the chatbox:
///
/// - `rugpoor` (150 coins) asks the Shantay Pass merchant 2291 for a ride
///   to North Pollnivneach: "A travel on one of my rugs costs 200 gold
///   coins.".
/// - `rugsword` (200 coins, a bronze sword wielded) takes "Travel" (the NPC
///   option, RugMerchantPlugin: the destinations at once) and is refused by
///   the red unequip message; the coins stay.
/// - `rugfly` (200 coins) talks the merchant through ("Yes, please.",
///   North Pollnivneach): the coins paid, the carpet (5614) in the weapon
///   slot while flying, the carpet pulse's waypoints flown and the player
///   put down a step from 3349,3003 with the carpet gone.
pub(super) async fn rug_merchant_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");

    write_spell_save(
        &players,
        "rugpoor",
        [3310, 3109, 0],
        &[(0, COINS, 150)],
        &[],
        |_| {},
    );
    let mut poor = enter_welcomed(address, "rugpoor", 1).await;
    talk_to(&mut poor, RUG_SHANTAY, "Hello.").await;
    next(&mut poor, "Hello.", "Greetings, desert traveller.").await;
    next(&mut poor, "Greetings, desert traveller.", "No thanks.").await;
    choose(&mut poor, 228, 2, "Yes, please.").await;
    next(&mut poor, "Yes, please.", "North Pollnivneach").await;
    choose(
        &mut poor,
        230,
        4,
        "A travel on one of my rugs costs 200 gold",
    )
    .await;
    assert_eq!(inventory_amount(&poor, COINS), 150, "nothing paid");
    eprintln!("rugpoor: refused the fare");
    poor.writer.close(1000, "logout").await.unwrap();

    write_spell_save(
        &players,
        "rugsword",
        [3310, 3109, 0],
        &[(0, COINS, 200)],
        &[],
        |save| {
            save["core_data"]["equipment"] = serde_json::json!([
                {"slot": "3", "id": BRONZE_SWORD.to_string(), "amount": "1", "charge": "1000"}
            ]);
        },
    );
    let mut sword = enter_welcomed(address, "rugsword", 1).await;
    let found = nearest_npcs(&sword, &[RUG_SHANTAY]);
    let (index, _) = *found.first().expect("the rug merchant in view");
    let from = sword.texts.len();
    sword.send(npc_option(3, index as i32)).await;
    wait_shown(&mut sword, from, "North Pollnivneach").await;
    let messages = sword.messages.len();
    sword.send(continue_option(230, 4)).await;
    sword
        .until_pinging(Duration::from_secs(20), "the weapon refused", |c| {
            c.messages[messages..].iter().any(|(_, m)| {
                m.contains("You must unequip all your weapons before you can fly on a carpet.")
            })
        })
        .await;
    sword.pump(Duration::from_secs(1)).await;
    assert_eq!(inventory_amount(&sword, COINS), 200, "the fare kept");
    eprintln!("rugsword: refused with a weapon");
    sword.writer.close(1000, "logout").await.unwrap();

    write_spell_save(
        &players,
        "rugfly",
        [3310, 3109, 0],
        &[(0, COINS, 200)],
        &[],
        |_| {},
    );
    let mut fly = enter_welcomed(address, "rugfly", 1).await;
    talk_to(&mut fly, RUG_SHANTAY, "Hello.").await;
    next(&mut fly, "Hello.", "Greetings, desert traveller.").await;
    next(&mut fly, "Greetings, desert traveller.", "No thanks.").await;
    choose(&mut fly, 228, 2, "Yes, please.").await;
    next(&mut fly, "Yes, please.", "North Pollnivneach").await;
    fly.send(continue_option(230, 4)).await;
    fly.until_pinging(Duration::from_secs(20), "the carpet worn", |c| {
        c.containers
            .get(&94)
            .and_then(|e| e.get(&3))
            .is_some_and(|(id, _)| *id == MAGIC_CARPET)
    })
    .await;
    assert_eq!(inventory_amount(&fly, COINS), 0, "the fare paid");
    eprintln!("rugfly: took off ({:?})", fly.position());
    fly.until_pinging(
        Duration::from_secs(120),
        "landed at North Pollnivneach",
        |c| {
            let [x, y, z] = c.position();
            let worn = c
                .containers
                .get(&94)
                .and_then(|e| e.get(&3))
                .is_some_and(|(id, _)| *id == MAGIC_CARPET);
            z == 0 && (x - 3349).abs() + (y - 3003).abs() == 1 && !worn
        },
    )
    .await;
    eprintln!("rugfly: landed ({:?})", fly.position());
    fly.writer.close(1000, "logout").await.unwrap();
}

/// CartConductorDialogue (`keldconductor`, docs/region-access.md), played
/// through the chatbox. `condnew` (not visited) is refused by the Ice
/// Mountain conductor 2180; `condpoor` (visited, 50 coins) cannot afford
/// the White Wolf Mountain conductor 2181's 100; `condice` (visited, The
/// Giant Dwarf's requirements, 150 coins) pays 2180 and rides the cart to
/// Keldagrim (put down at y 10176); `condout` asks the Keldagrim conductor
/// 2182 for the Grand Exchange and rides out (TravelFromKeldagrimPulse) to
/// 3140,3507.
pub(super) async fn cart_conductor_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    let levels = [(12, 12), (11, 16), (6, 33), (17, 14)];

    write_spell_save(&players, "condnew", [2997, 9836, 0], &[], &[], |save| {
        keldagrim_save(save, false, true)
    });
    let mut new = enter_welcomed(address, "condnew", 0).await;
    talk_to(&mut new, 2180, "I'd like to use your cart, please.").await;
    next(
        &mut new,
        "I'd like to use your cart, please.",
        "who have been there before.",
    )
    .await;
    eprintln!("condnew: refused");
    new.writer.close(1000, "logout").await.unwrap();

    write_spell_save(
        &players,
        "condpoor",
        [2874, 9870, 0],
        &[(0, COINS, 50)],
        &[],
        |save| keldagrim_save(save, true, true),
    );
    let mut poor = enter_welcomed(address, "condpoor", 1).await;
    talk_to(&mut poor, 2181, "I'd like to use your cart, please.").await;
    next(
        &mut poor,
        "I'd like to use your cart, please.",
        "that'll cost ye 100gp.",
    )
    .await;
    next(&mut poor, "that'll cost ye 100gp.", "No, thanks.").await;
    choose(&mut poor, 228, 2, "You can not afford that.").await;
    assert_eq!(inventory_amount(&poor, COINS), 50, "nothing paid");
    eprintln!("condpoor: cannot afford it");
    poor.writer.close(1000, "logout").await.unwrap();

    write_spell_save(
        &players,
        "condice",
        [2997, 9836, 0],
        &[(0, COINS, 150)],
        &levels,
        |save| keldagrim_save(save, true, true),
    );
    let mut ice = enter_welcomed(address, "condice", 1).await;
    talk_to(&mut ice, 2180, "I'd like to use your cart, please.").await;
    next(
        &mut ice,
        "I'd like to use your cart, please.",
        "that'll cost ye 150gp.",
    )
    .await;
    next(&mut ice, "that'll cost ye 150gp.", "No, thanks.").await;
    ice.send(continue_option(228, 2)).await;
    ice.until_pinging(Duration::from_secs(60), "the cart ride in", |c| {
        let [x, y, z] = c.position();
        z == 0 && y == 10176 && (2900..=2943).contains(&x)
    })
    .await;
    assert_eq!(inventory_amount(&ice, COINS), 0, "the fare paid");
    eprintln!("condice: rode to Keldagrim ({:?})", ice.position());
    ice.writer.close(1000, "logout").await.unwrap();

    write_spell_save(
        &players,
        "condout",
        [2908, 10175, 0],
        &[],
        &levels,
        |save| keldagrim_save(save, true, true),
    );
    let mut out = enter_welcomed(address, "condout", 0).await;
    talk_to(&mut out, 2182, "I'd like to use your cart, please.").await;
    next(
        &mut out,
        "I'd like to use your cart, please.",
        "where would ye like to go?",
    )
    .await;
    next(&mut out, "where would ye like to go?", "Ice Mountain").await;
    out.send(continue_option(230, 2)).await;
    out.until_pinging(Duration::from_secs(60), "the cart ride out", |c| {
        c.position() == [3140, 3507, 0]
    })
    .await;
    eprintln!("condout: rode to the Grand Exchange ({:?})", out.position());
    out.writer.close(1000, "logout").await.unwrap();
}

/// DwarvenBoatmanForthDialogue and DwarvenBoatmanBackDialogue
/// (`keldboatman`, docs/region-access.md), played through the chatbox:
///
/// - `boatnew` (keldagrim-visited unset) hears the boatman out at the
///   White Wolf Mountain mines (2205 at 2842,10129), takes "That's a deal!",
///   answers "Yes" to the Giant Dwarf options and is ferried by
///   TravelForthPulse to Keldagrim (2892,10225).
/// - `boatnew` then takes the Back boatman (2206) up on "Yes, please take
///   me." and is ferried back to the mines (2838,10127); talking to the Forth
///   boatman again greets them as a visitor ("Hello again, boatnew!"): the
///   pulse set keldagrim-visited.
/// - `boatno` declines at the mines ("I prefer the mines to the city."): no
///   ride.
pub(super) async fn boatman_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");

    write_spell_save(&players, "boatno", [2841, 10129, 0], &[], &[], |save| {
        keldagrim_save(save, false, false)
    });
    let mut no = enter_welcomed(address, "boatno", 0).await;
    talk_to(&mut no, 2205, "Ho there, human!").await;
    next(&mut no, "Ho there, human!", "boatno.").await;
    next(&mut no, "boatno.", "Want to take a ride with me?").await;
    next(&mut no, "Want to take a ride with me?", "Across the river?").await;
    next(&mut no, "Across the river?", "Keldagrim, my home!").await;
    next(
        &mut no,
        "Keldagrim, my home!",
        "How much will that cost me then?",
    )
    .await;
    next(
        &mut no,
        "How much will that cost me then?",
        "I can do it for free!",
    )
    .await;
    next(
        &mut no,
        "I can do it for free!",
        "I prefer the mines to the city.",
    )
    .await;
    choose(&mut no, 228, 3, "I prefer the mines to the city.").await;
    next(
        &mut no,
        "I prefer the mines to the city.",
        "Well, suit yourself then!",
    )
    .await;
    assert_eq!(no.position(), [2841, 10129, 0], "no ride");
    eprintln!("boatno: declined");
    no.writer.close(1000, "logout").await.unwrap();

    write_spell_save(&players, "boatnew", [2841, 10129, 0], &[], &[], |save| {
        keldagrim_save(save, false, false)
    });
    let mut new = enter_welcomed(address, "boatnew", 0).await;
    talk_to(&mut new, 2205, "Ho there, human!").await;
    next(&mut new, "Ho there, human!", "boatnew.").await;
    next(&mut new, "boatnew.", "Want to take a ride with me?").await;
    next(
        &mut new,
        "Want to take a ride with me?",
        "Across the river?",
    )
    .await;
    next(&mut new, "Across the river?", "Keldagrim, my home!").await;
    next(
        &mut new,
        "Keldagrim, my home!",
        "How much will that cost me then?",
    )
    .await;
    next(
        &mut new,
        "How much will that cost me then?",
        "I can do it for free!",
    )
    .await;
    next(&mut new, "I can do it for free!", "That's a deal!").await;
    choose(&mut new, 228, 2, "That's a deal!").await;
    next(&mut new, "That's a deal!", "waiting for my ship").await;
    next(&mut new, "waiting for my ship", "Are you sure").await;
    next(&mut new, "Are you sure", "Start The Giant Dwarf quest?").await;
    choose(&mut new, 228, 2, "don't mind it taking a few minutes.").await;
    next(
        &mut new,
        "don't mind it taking a few minutes.",
        "let's not waste any more time then!",
    )
    .await;
    let frame = super::skill_items::continue_after(&new, "let's not waste any more time then!");
    new.send(frame).await;
    new.until_pinging(Duration::from_secs(30), "the boat to Keldagrim", |c| {
        c.position() == [2892, 10225, 0]
    })
    .await;
    eprintln!("boatnew: ferried to Keldagrim ({:?})", new.position());
    // The pulse unlocks the player three ticks after the teleport.
    tokio::time::sleep(Duration::from_secs(4)).await;

    talk_to(&mut new, 2206, "Want me to take you back to the mines?").await;
    next(
        &mut new,
        "Want me to take you back to the mines?",
        "Yes, please take me.",
    )
    .await;
    choose(&mut new, 228, 2, "Yes, please take me.").await;
    let frame = super::skill_items::continue_after(&new, "Yes, please take me.");
    new.send(frame).await;
    new.until_pinging(Duration::from_secs(30), "the boat back", |c| {
        c.position() == [2838, 10127, 0]
    })
    .await;
    eprintln!("boatnew: ferried back ({:?})", new.position());
    tokio::time::sleep(Duration::from_secs(4)).await;
    talk_to(&mut new, 2205, "Hello again, boatnew!").await;
    eprintln!("boatnew: greeted as a visitor");
    new.writer.close(1000, "logout").await.unwrap();
}
