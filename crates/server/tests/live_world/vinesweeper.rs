//! Vinesweeper (`vinesweeper`, docs/vinesweeper.md).
use super::*;

const FALADOR: [i32; 3] = [3053, 3302, 0];
const FARM: [i32; 3] = [1637, 4709, 0];
const LEPRECHAUN: i32 = 3021;
const WINKIN: i32 = 7132;
const BLINKIN: i32 = 7131;
const RABBITS: [i32; 3] = [7125, 7126, 7127];
const FARMERS: [i32; 3] = [7128, 7129, 7130];
const SPADE: i32 = 952;
const COINS: i32 = 995;
const FLAG: i32 = 12625;
const ROOT: i32 = 12624;
const FLAG_SCENERY: i32 = 29457;
const TOMATO_SEED: i32 = 5322;
const PORTAL: (i32, [i32; 2]) = (29534, [1637, 4710]);
const SEED_DUG: &str = "Oh dear! It looks like you dug up a potato seed by mistake.";
/// The farmyard's west stile (StileShortcut): the field of holes is
/// outside the yard's fence.
const STILE: (i32, [i32; 2]) = (29460, [1622, 4704]);
/// Holes west of the stile (tile, the map's hole id), tried in turn until
/// one is reached.
const DIG_HOLES: [([i32; 2], i32); 4] = [
    ([1620, 4704], 29476),
    ([1620, 4703], 29476),
    ([1620, 4705], 29476),
    ([1619, 4704], 29477),
];
const FLAG_HOLES: [([i32; 2], i32); 4] = [
    ([1621, 4702], 29476),
    ([1621, 4706], 29476),
    ([1620, 4702], 29476),
    ([1620, 4706], 29478),
];

/// Climbs over the west stile until `there` holds of the position.
async fn climb_stile(c: &mut Client, there: impl Fn([i32; 3]) -> bool) {
    let from = c.messages.len();
    c.send(scenery_option(1, STILE.0, STILE.1[0], STILE.1[1]))
        .await;
    c.until_pinging(Duration::from_secs(30), "over the stile", |c| {
        there(c.position())
    })
    .await;
    c.pump(Duration::from_millis(1800)).await;
    eprintln!(
        "VS climbed the stile to {:?}: {:?} {:?}",
        c.position(),
        echoed_option(c, from),
        &c.messages[from..]
    );
}

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}

/// The dialogue texts since `from`, wrapped lines joined with spaces.
fn shown(c: &Client, from: usize, what: &str) -> bool {
    let joined: Vec<&str> = c.texts[from..].iter().map(|(_, _, t)| t.as_str()).collect();
    joined.join(" ").contains(what)
}

/// "Option: Name[n]" of the debug echo since `from`.
fn echoed_option(c: &Client, from: usize) -> Option<String> {
    c.messages[from..].iter().find_map(|(_, m)| {
        m.strip_prefix("Option: ")
            .map(|o| o.split('[').next().unwrap_or("").to_string())
    })
}

fn npc_chat_since(c: &Client, from: usize, ids: &[i32], line: &str) -> bool {
    c.npc_masks[from..].iter().any(|(i, m)| {
        c.npcs
            .actors
            .get(i)
            .is_some_and(|n| ids.contains(&n.type_id))
            && m.chat.as_deref() == Some(line.as_bytes())
    })
}

/// Uses `item` on the holes in turn until `done` holds; a hole out of
/// reach ("I can't reach that.") or no longer a hole ("Nothing interesting
/// happens.") moves on to the next. Returns the hole used and the message
/// index the use started at.
async fn use_on_hole(
    c: &mut Client,
    item: i32,
    holes: &[([i32; 2], i32)],
    done: impl Fn(&Client, usize, [i32; 2]) -> bool,
) -> ([i32; 2], usize) {
    for &(at, id) in holes {
        let from = c.messages.len();
        let slot = c.slot_of(93, item).unwrap();
        c.send(use_with_scenery(item, slot, id, at[0], at[1])).await;
        c.until_pinging(Duration::from_secs(30), "the hole", |c| {
            done(c, from, at)
                || said(c, from, "I can't reach that.")
                || said(c, from, "Nothing interesting happens.")
        })
        .await;
        if done(c, from, at) {
            return (at, from);
        }
        eprintln!(
            "VS hole {at:?} ({id}) not used from {:?}: {:?}",
            c.position(),
            &c.messages[from..]
        );
        c.pump(Duration::from_millis(1200)).await;
    }
    panic!("no hole reached with {item}");
}

/// Sends the NPC options one by one until the debug echo names `name`.
async fn npc_named(c: &mut Client, id: i32, name: &str) -> i32 {
    let idx = nearest_npcs(c, &[id])[0].0 as i32;
    for option in 1..=5 {
        let from = c.messages.len();
        c.send(npc_option(option, idx)).await;
        c.pump(Duration::from_millis(1800)).await;
        let echoed = echoed_option(c, from);
        eprintln!("VS npc {id} option {option}: {echoed:?}");
        if echoed
            .as_deref()
            .is_some_and(|o| o.eq_ignore_ascii_case(name))
        {
            return option;
        }
        c.send(close_interface()).await;
        c.pump(Duration::from_millis(1200)).await;
    }
    panic!("no option {name} on {id}");
}

async fn next(c: &mut Client, expect: &str) {
    let last = c.texts.last().map_or(0, |(_, p, _)| *p);
    let from = c.texts.len();
    c.send(continue_option(last >> 16, 5)).await;
    c.until_pinging(Duration::from_secs(20), expect, |c| shown(c, from, expect))
        .await;
}

async fn pick(c: &mut Client, option: &str, expect: &str) {
    let at = c
        .texts
        .iter()
        .rev()
        .find(|(_, _, t)| t == option)
        .map(|(_, p, _)| *p)
        .unwrap_or_else(|| panic!("no option {option:?} shown"));
    let from = c.texts.len();
    c.send(continue_option(at >> 16, at & 0xffff)).await;
    c.until_pinging(Duration::from_secs(20), expect, |c| shown(c, from, expect))
        .await;
}

pub(super) async fn vinesweeper_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let points_varbit = cache_varbit(4449);
    write_spell_save(
        &players,
        "vsone",
        FALADOR,
        &[(0, SPADE, 1), (1, COINS, 20000)],
        &[(19, 30)],
        |save| {
            save["attributes"].as_array_mut().unwrap().push(
                serde_json::json!({"key": "vinesweeper:points", "type": "int", "value": "100"}),
            );
        },
    );
    let mut one = enter_welcomed(address, "vsone", 2).await;
    one.pump(Duration::from_secs(2)).await;

    // The tool leprechaun's teleport: Avach nimporto!
    let opened = one.opened.len();
    npc_named(&mut one, LEPRECHAUN, "Teleport").await;
    one.until_pinging(Duration::from_secs(20), "the farm", |c| {
        c.position() == FARM
    })
    .await;
    one.until_pinging(Duration::from_secs(10), "the overlay and points", |c| {
        c.opened[opened..].iter().any(|(_, i)| *i == 689)
            && client_varbit(c, points_varbit) == Some(100)
    })
    .await;
    one.pump(Duration::from_secs(3)).await;
    eprintln!("VS vsone is at the farm with 100 points");

    // Mrs. Winkin's "buy flags": the ten stored flags.
    let from = one.texts.len();
    npc_named(&mut one, WINKIN, "Buy flags").await;
    one.until_pinging(Duration::from_secs(20), "Winkin", |c| {
        shown(c, from, "Let me check for you.")
    })
    .await;
    next(&mut one, "One of the farmers dropped off some flags").await;
    assert_eq!(inventory_amount(&one, FLAG), 10);
    next(&mut one, "you have all the flags you need").await;
    one.send(close_interface()).await;
    eprintln!("VS vsone took ten flags");

    // Farmer Blinkin's "buy-roots": three ogleroots for 30 coins.
    let from = one.texts.len();
    npc_named(&mut one, BLINKIN, "Buy-roots").await;
    one.until_pinging(Duration::from_secs(20), "Blinkin", |c| {
        shown(c, from, "Do you have any Ogleroots")
    })
    .await;
    next(&mut one, "They'll cost ya 10 gold each.").await;
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    one.send(continue_option(last >> 16, 5)).await;
    one.pump(Duration::from_secs(2)).await;
    let from = one.texts.len();
    one.send(frame(23, &[&3i32.to_be_bytes()])).await;
    one.until_pinging(Duration::from_secs(20), "the roots", |c| {
        inventory_amount(c, ROOT) == 3 && shown(c, from, "There ya go! Good luck!")
    })
    .await;
    assert_eq!(inventory_amount(&one, COINS), 20000 - 30);
    one.send(close_interface()).await;
    eprintln!("VS vsone bought three ogleroots");

    // Out over the stile into the field.
    climb_stile(&mut one, |at| at[0] < STILE.1[0]).await;

    // Dig a hole: a number (+1 point or more) or a seed (-10).
    let locs = one.loc_changes.len();
    let (dug, from) = use_on_hole(&mut one, SPADE, &DIG_HOLES, |c, from, at| {
        said(c, from, SEED_DUG)
            || c.loc_changes[locs..].iter().any(|(_, tile, id)| {
                tile[..2] == at && id.is_some_and(|id| (29447..=29455).contains(&id))
            })
    })
    .await;
    eprintln!("VS vsone dug {dug:?}");
    one.pump(Duration::from_secs(2)).await;
    let points = client_varbit(&one, points_varbit).unwrap();
    if said(&one, from, SEED_DUG) {
        assert_eq!(points, 90, "a seed dug up costs ten points");
    } else {
        assert!(points > 100, "a dug hole adds a point or more: {points}");
    }
    eprintln!("VS vsone dug: {points} points");

    // Plant a flag: the farmers come to clear it.
    let masks = one.npc_masks.len();
    let (flagged, _) = use_on_hole(&mut one, FLAG, &FLAG_HOLES, |c, from, _| {
        said(c, from, "You add a flag to the patch.") && inventory_amount(c, FLAG) == 9
    })
    .await;
    eprintln!("VS vsone planted a flag at {flagged:?}");
    one.until_pinging(Duration::from_secs(90), "a farmer at the flag", |c| {
        npc_chat_since(
            c,
            masks,
            &FARMERS,
            "Ah, another flag to clear. Let's see what's there.",
        ) || npc_chat_since(c, masks, &FARMERS, "Hmm. Looks like there's a plant here.")
    })
    .await;
    one.until_pinging(Duration::from_secs(30), "the farmer's verdict", |c| {
        npc_chat_since(
            c,
            masks,
            &FARMERS,
            "Ah! A seed. Points for everyone near me!",
        ) || npc_chat_since(
            c,
            masks,
            &FARMERS,
            "I'll have to keep this 'ere flag. Sorry.",
        ) || npc_chat_since(c, masks, &FARMERS, "Gracious me! This one's dead")
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    let seed = npc_chat_since(
        &one,
        masks,
        &FARMERS,
        "Ah! A seed. Points for everyone near me!",
    );
    let after = client_varbit(&one, points_varbit).unwrap();
    if seed {
        assert!(
            after >= points + 30,
            "the farmer's points: {points} -> {after}"
        );
        assert_eq!(inventory_amount(&one, FLAG), 10, "the flag returned");
    } else {
        assert_eq!(after, points);
        assert_eq!(inventory_amount(&one, FLAG), 9);
    }
    let points = after;
    eprintln!("VS the farmers cleared the flag (seed {seed}): {points} points");

    // A flag planted right before a logout: the farmers still come and clear
    // it with its player gone (the destination names a stand-in of the
    // departed player), and the world keeps running. `vswatch`, near the
    // flag, gets half the farmer's points on a seed; the relogged vsone
    // gets nothing of the verdict (the departed Player's points are lost
    // with it, and "everyone near me" skips the departed player's name).
    let field = one.position();
    write_spell_save(&players, "vswatch", field, &[], &[(19, 30)], |_| {});
    let mut watch = enter_welcomed(address, "vswatch", 0).await;
    watch.pump(Duration::from_secs(3)).await;
    let watch_points = client_varbit(&watch, points_varbit).unwrap_or(0);
    // The flag goes up (PlantFlag's Pulse(2, player), which schedules the
    // farmers) before the logout: a logout before it stops that pulse, as
    // Pulse.hasInactiveNode does.
    let locs = one.loc_changes.len();
    let (quit_flag, _) = use_on_hole(&mut one, FLAG, &FLAG_HOLES, |c, from, at| {
        said(c, from, "You add a flag to the patch.")
            && c.loc_changes[locs..]
                .iter()
                .any(|(_, tile, id)| tile[..2] == at && *id == Some(FLAG_SCENERY))
    })
    .await;
    let flags_left = inventory_amount(&one, FLAG);
    let held = one.containers.get(&93).map_or(0, |c| c.len());
    eprintln!("VS vsone planted a flag at {quit_flag:?} and logs out");
    let masks = watch.npc_masks.len();
    let before = save_stamp(&players, "vsone");
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(
        &players,
        "vsone",
        before,
        "the quit flag",
        Some(&mut watch),
        |_| true,
    )
    .await;
    watch
        .until_pinging(
            Duration::from_secs(120),
            "the verdict on the departed flag",
            |c| {
                npc_chat_since(
                    c,
                    masks,
                    &FARMERS,
                    "Ah! A seed. Points for everyone near me!",
                ) || npc_chat_since(
                    c,
                    masks,
                    &FARMERS,
                    "I'll have to keep this 'ere flag. Sorry.",
                ) || npc_chat_since(c, masks, &FARMERS, "Gracious me! This one's dead")
            },
        )
        .await;
    watch.pump(Duration::from_secs(3)).await;
    let quit_seed = npc_chat_since(
        &watch,
        masks,
        &FARMERS,
        "Ah! A seed. Points for everyone near me!",
    );
    let watched = client_varbit(&watch, points_varbit).unwrap_or(0);
    if quit_seed {
        assert!(
            watched >= watch_points + 15,
            "half the farmer's points for vswatch: {watch_points} -> {watched}"
        );
    } else {
        assert_eq!(watched, watch_points);
    }
    eprintln!("VS the farmers cleared the departed flag (seed {quit_seed}); vswatch {watched}");
    watch.writer.close(1000, "logout").await.unwrap();
    let mut one = enter_welcomed(address, "vsone", held).await;
    one.pump(Duration::from_secs(3)).await;
    assert_eq!(client_varbit(&one, points_varbit), Some(points));
    assert_eq!(inventory_amount(&one, FLAG), flags_left);
    eprintln!("VS vsone is back with {points} points and {flags_left} flags");

    // An ogleroot for a rabbit.
    let rabbit = nearest_npcs(&one, &RABBITS)[0].0;
    let masks = one.npc_masks.len();
    let hunter = one.skills.get(&21).map_or(0, |s| s.1);
    let slot = one.slot_of(93, ROOT).unwrap();
    one.send(use_with_npc(ROOT, slot, rabbit as i32)).await;
    one.until_pinging(Duration::from_secs(40), "the rabbit fed", |c| {
        npc_chat_since(c, masks, &RABBITS, "Squeak!") && inventory_amount(c, ROOT) == 2
    })
    .await;
    one.until_pinging(Duration::from_secs(10), "the hunter xp", |c| {
        c.skills.get(&21).is_some_and(|s| s.1 > hunter)
    })
    .await;
    eprintln!(
        "VS vsone fed a rabbit: hunter {hunter} -> {:?}",
        one.skills.get(&21)
    );

    // Back over the stile into the farmyard.
    climb_stile(&mut one, |at| at[0] > STILE.1[0]).await;

    // Flags bought back from Mrs. Winkin.
    let flags = inventory_amount(&one, FLAG);
    let coins = inventory_amount(&one, COINS);
    let from = one.texts.len();
    npc_named(&mut one, WINKIN, "Buy flags").await;
    one.until_pinging(Duration::from_secs(20), "Winkin", |c| {
        shown(c, from, "Let me check for you.")
    })
    .await;
    if flags < 10 {
        next(&mut one, "You can have a total of 10 flags.").await;
        assert!(shown(
            &one,
            from,
            &format!("cost you {} coins", 500 * (10 - flags))
        ));
        next(&mut one, "Yes, please.").await;
        pick(&mut one, "Yes, please.", "Yes, please.").await;
        next(&mut one, "Here you are then, dear.").await;
        assert_eq!(inventory_amount(&one, FLAG), 10);
        assert_eq!(inventory_amount(&one, COINS), coins - 500 * (10 - flags));
    } else {
        next(&mut one, "you have all the flags you need").await;
    }
    one.send(close_interface()).await;
    one.pump(Duration::from_millis(1200)).await;
    eprintln!("VS vsone has ten flags again");

    // The reward shop: a tomato seed for ten points, then the rest for
    // Farming experience.
    let opened = one.opened.len();
    npc_named(&mut one, WINKIN, "Trade").await;
    one.until_pinging(Duration::from_secs(20), "the shop", |c| {
        c.opened[opened..].iter().any(|(_, i)| *i == 686)
    })
    .await;
    one.send(if_button(196, 686, 18, 0)).await;
    one.until_pinging(Duration::from_secs(20), "the seed", |c| {
        inventory_amount(c, TOMATO_SEED) == 1
            && client_varbit(c, points_varbit) == Some(points - 10)
    })
    .await;
    let points = points - 10;
    eprintln!("VS vsone bought a tomato seed: {points} points");
    let farming = one.skills.get(&19).map_or(0, |s| s.1);
    one.send(if_button(155, 686, 53, 0)).await;
    one.pump(Duration::from_millis(1200)).await;
    one.send(if_button(155, 686, 72, 0)).await;
    one.until_pinging(Duration::from_secs(20), "the experience", |c| {
        client_varbit(c, points_varbit) == Some(0)
            && c.skills.get(&19).is_some_and(|s| s.1 > farming)
    })
    .await;
    eprintln!(
        "VS vsone traded {points} points for Farming xp: {farming} -> {:?}",
        one.skills.get(&19)
    );
    one.send(close_interface()).await;
    one.pump(Duration::from_millis(1200)).await;

    // Out through the portal: the roots refunded, the flags kept.
    let coins = inventory_amount(&one, COINS);
    let from = one.messages.len();
    one.send(scenery_option(1, PORTAL.0, PORTAL.1[0], PORTAL.1[1]))
        .await;
    one.until_pinging(Duration::from_secs(30), "back in Falador", |c| {
        let [x, y, _] = c.position();
        (3043..=3063).contains(&x)
            && (3292..=3312).contains(&y)
            && said(c, from, "Winkin's Farm thanks you for your visit.")
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    assert_eq!(inventory_amount(&one, ROOT), 0);
    assert_eq!(inventory_amount(&one, FLAG), 0);
    assert_eq!(inventory_amount(&one, COINS), coins + 20);
    let back = one.position();
    eprintln!("VS vsone left the farm to {back:?}");
    one.writer.close(1000, "logout").await.unwrap();

    // The portal's destination is the saved return tile: where the
    // leprechaun stood at the teleport.
    let path = players.join("vsone.json");
    let end = Instant::now() + Duration::from_secs(20);
    let saved = |save: &Value, key: &str| {
        save.get("attributes")?
            .as_array()?
            .iter()
            .find(|a| a["key"] == key)?["value"]
            .as_str()?
            .parse::<i32>()
            .ok()
    };
    loop {
        let save: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap_or(Value::Null);
        if let (Some(x), Some(y)) = (
            saved(&save, "vinesweeper:return-tele:x"),
            saved(&save, "vinesweeper:return-tele:y"),
        ) {
            assert_eq!([x, y, 0], back, "the portal's return tile");
            break;
        }
        assert!(Instant::now() < end, "vsone's save has no return tile");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}
