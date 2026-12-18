//! The Warriors' Guild (`warriorsguild`): in through the door, the
//! guild's tokens claimed, a bronze armour set animated and killed for its
//! tokens, a dummy hit with the matching style, the shot put thrown, then
//! the cyclopes room entered through Kamfreena's dialogue and a cyclops
//! killed.
use super::skill_items::said;
use super::*;

const TOKEN: i32 = 8851;
/// The bronze set: full helm, platebody, platelegs.
const BRONZE: [i32; 3] = [1155, 1117, 1075];
const BRONZE_ARMOUR: i32 = 4278;
const ANIMATOR: i32 = 15621;
/// The dummy every unarmed style (crush) hits: the crush dummy
/// (`DummyRoom.Dummy`).
const CRUSH_DUMMY: i32 = 15628;
const DUMMIES: [i32; 7] = [15629, 15625, 15628, 15627, 15630, 15626, 15624];
const CYCLOPES: [i32; 2] = [4291, 4292];
const DEFENDERS: [i32; 7] = [8844, 8845, 8846, 8847, 8848, 8849, 8850];
/// The defensive shield (CatapultRoom.SHIELD_ID).
const SHIELD: i32 = 8856;
/// CatapultRoom.TARGET.
const TARGET: [i32; 3] = [2842, 3545, 1];
/// Two keg piles on the guild's first floor: the map's wrappers (15669,
/// 15670), each showing BarrelRoom's "pick-up" pile 15668 until a pick-up
/// hides it for the player (`setChildIndex(player, 1)`).
const KEG_PILES: [(i32, [i32; 2]); 2] = [(15669, [2867, 3536]), (15670, [2871, 3536])];
/// The kegs on the head, one to five.
const KEGS: [i32; 5] = [8860, 8861, 8862, 8863, 8864];
/// Shanomi, in the animator's room, whose definition holds "Claim-Tokens"
/// (its third option; Ajjat's too).
const CLAIMERS: [i32; 1] = [4290];

/// The amount of `id` held in the inventory (stacks summed).
fn held(c: &Client, id: i32) -> i32 {
    c.containers
        .get(&93)
        .map(|slots| {
            slots
                .values()
                .filter(|(item, _)| *item == id)
                .map(|(_, n)| *n)
                .sum()
        })
        .unwrap_or(0)
}

/// The tile within `radius` of `around` holding `id`.
fn ground_with(c: &Client, id: i32, around: [i32; 3], radius: i32) -> Option<[i32; 3]> {
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            let at = [around[0] + dx, around[1] + dy, around[2]];
            if c.ground_ids(at).contains(&id) {
                return Some(at);
            }
        }
    }
    None
}

/// The player's tile: the rebuild base keeps the plane of the last region
/// rebuild, a teleport within the region changes only the player's plane.
fn at(c: &Client) -> [i32; 3] {
    let [x, y, _] = c.position();
    [x, y, c.players.plane]
}

/// Teleports with the admin command and waits to arrive.
async fn tele(one: &mut Client, to: [i32; 3]) {
    one.send(command(&format!("tele {} {} {}", to[0], to[1], to[2])))
        .await;
    one.until_pinging(Duration::from_secs(15), "the teleport", |c| at(c) == to)
        .await;
}

/// WarriorsGuild, ClaimTokenDialogue, AnimationRoom with AnimatedArmour,
/// DummyRoom, ShotPutRoom and CyclopesRoom in `rs09-server --world`
/// (docs/warriors-guild.md). Test hooks: the save holds 150 earned tokens
/// (`activityData.warriorGuildTokens`) so the claim gives the cyclopes
/// room's 100, and `::tele` moves between the floors. The cyclops's
/// defender is a 1-in-50 roll of the room's `death`: the kill is checked,
/// the drop is logged, not required.
pub(super) async fn warriors_guild_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "wgone",
        [2878, 3546, 0],
        &[
            (0, BRONZE[0], 1),
            (1, BRONZE[1], 1),
            (2, BRONZE[2], 1),
            (3, SHIELD, 1),
        ],
        |save| {
            for skill in [0, 1, 2, 3] {
                save["skills"][skill]["static"] = Value::String("99".into());
                save["skills"][skill]["dynamic"] = Value::String("99".into());
                save["skills"][skill]["experience"] = Value::String("13034431.0".into());
            }
            save["skills"][3]["lifepoints"] = Value::String("99".into());
            save["activityData"]["warriorGuildTokens"] = Value::String("150".into());
            save.as_object_mut()
                .unwrap()
                .entry("attributes")
                .or_insert_with(|| Value::Array(vec![]))
                .as_array_mut()
                .unwrap()
                .push(
                    serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}),
                );
        },
    );
    let mut one = enter_welcomed(address, "wgone", 4).await;

    // In through the guild door (world::guild_doors).
    one.send(scenery_option1(15653, 2877, 3546)).await;
    one.until_pinging(Duration::from_secs(20), "inside the guild", |c| {
        c.position()[0] <= 2876
    })
    .await;
    eprintln!("wgone: inside at {:?}", one.position());
    // The door's walk keeps the player locked a few ticks.
    one.pump(Duration::from_secs(3)).await;

    // "Claim-Tokens", Shanomi's third option, opens ClaimTokenDialogue.
    tele(&mut one, [2851, 3537, 0]).await;
    one.until_pinging(Duration::from_secs(10), "a token claimer", |c| {
        !nearest_npcs(c, &CLAIMERS).is_empty()
    })
    .await;
    let from = one.texts.len();
    let npc = nearest_npcs(&one, &CLAIMERS)[0].0 as i32;
    one.send(npc_option(3, npc)).await;
    one.until_pinging(Duration::from_secs(20), "ClaimTokenDialogue", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, _, t)| t.contains("May I claim my tokens please?"))
    })
    .await;
    converse(&mut one, npc, Press::Next, "you've earned 150 tokens!", 241).await;
    converse(&mut one, npc, Press::Next, "Thanks!", 64).await;
    one.until_pinging(Duration::from_secs(10), "the tokens", |c| {
        held(c, TOKEN) == 150
    })
    .await;

    // The armour animator: the bronze set placed, the armour comes alive
    // and attacks; killed, it drops its pieces and five tokens.
    tele(&mut one, [2851, 3537, 0]).await;
    let from = one.texts.len();
    let animator = [2851, 3536];
    let slot = one.slot_of(93, BRONZE[1]).expect("the platebody");
    one.send(use_with_scenery(
        BRONZE[1],
        slot,
        ANIMATOR,
        animator[0],
        animator[1],
    ))
    .await;
    one.until_pinging(Duration::from_secs(20), "the animator", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, _, t)| t.contains("You place your armour on the platform where it"))
    })
    .await;
    one.until_pinging(Duration::from_secs(20), "the animated armour", |c| {
        !nearest_npcs(c, &[BRONZE_ARMOUR]).is_empty()
    })
    .await;
    assert!(
        BRONZE.iter().all(|id| held(&one, *id) == 0),
        "the set left the inventory"
    );
    let around = nearest_npcs(&one, &[BRONZE_ARMOUR])[0].1;
    let armour = nearest_npcs(&one, &[BRONZE_ARMOUR])[0].0 as i32;
    one.send(npc_option(2, armour)).await;
    one.until_pinging(Duration::from_secs(120), "the armour's death", |c| {
        ground_with(c, TOKEN, around, 6).is_some()
    })
    .await;
    let at = ground_with(&one, TOKEN, around, 6).unwrap();
    one.send(take(TOKEN, at[0], at[1])).await;
    one.until_pinging(Duration::from_secs(20), "the armour's tokens", |c| {
        held(c, TOKEN) == 155
    })
    .await;
    eprintln!("wgone: the bronze armour dropped 5 tokens at {at:?}");

    // The dummies: the active one is the last a replace sent (a new one
    // every 14 ticks). An unarmed hit is crush, and its style accurate,
    // aggressive or defensive: the dummies that may take it, each dropped
    // once it answers "the wrong attack style".
    tele(&mut one, [2857, 3551, 0]).await;
    let from = one.messages.len();
    let mut candidates = vec![CRUSH_DUMMY, 15624, 15626, 15630];
    let (mut hits, mut clicked) = (0, None);
    let started = Instant::now();
    let mut ping = Instant::now();
    while !said(&one, from, "You whack the dummy successfully!") {
        assert!(
            started.elapsed() < Duration::from_secs(300),
            "no dummy whacked: {:?}; the last dummy updates {:?}",
            &one.messages[from..],
            one.locs
                .iter()
                .filter(|(_, _, _, _, id)| DUMMIES.contains(id))
                .rev()
                .take(8)
                .collect::<Vec<_>>()
        );
        // The last dummy replace, clicked once.
        let active = one
            .locs
            .iter()
            .enumerate()
            .rev()
            .find(|(_, (_, added, _, _, id))| *added && DUMMIES.contains(id))
            .map(|(i, (_, _, at, _, id))| (i, *id, *at));
        if let Some((i, id, at)) = active
            && candidates.contains(&id)
            && clicked != Some(i)
        {
            clicked = Some(i);
            let messages = one.messages.len();
            one.send(scenery_option1(id, at[0], at[1])).await;
            hits += 1;
            for _ in 0..15 {
                one.pump_pinging(&mut ping, Duration::from_millis(200))
                    .await;
                if one.messages[messages..]
                    .iter()
                    .any(|(_, m)| m.starts_with("You whack the dummy"))
                {
                    break;
                }
            }
            if said(
                &one,
                messages,
                "You whack the dummy with the wrong attack style.",
            ) {
                candidates.retain(|c| *c != id);
            }
        } else {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
    }
    eprintln!("wgone: whacked a dummy ({hits} clicks)");

    // The shot put: the 18lb pile's "throw", the style, the throw.
    tele(&mut one, [2861, 3553, 1]).await;
    let (texts, messages) = (one.texts.len(), one.messages.len());
    let pile = [2861, 3554];
    one.send(scenery_option1(15664, pile[0], pile[1])).await;
    one.until_pinging(Duration::from_secs(20), "the throwing styles", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, _, t)| t.contains("Standing throw"))
    })
    .await;
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    one.send(continue_option(last >> 16, 2)).await;
    one.until_pinging(Duration::from_secs(30), "the throw", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, _, t)| t.contains("Well done. You threw the shot"))
            || said(c, messages, "You fumble and drop the shot on your toe. Ow!")
    })
    .await;
    assert!(
        said(
            &one,
            messages,
            "You take a deep breath and prepare yourself."
        ),
        "{:?}",
        &one.messages[messages..]
    );
    // The throw's pulse unlocks the player only on its last run, with the
    // shot dropped east of the thrower: a fumble's message comes a few
    // ticks before it, and a click while still locked is lost.
    // (The test client files ground items under the plane of its last
    // rebuild, not the teleport's.)
    let from = [one.position()[0], one.position()[1], one.ground.plane];
    one.until_pinging(
        Duration::from_secs(10),
        "the thrown shot on the ground",
        |c| ground_with(c, 8858, from, 13).is_some(),
    )
    .await;
    eprintln!("wgone: threw the shot: {:?}", &one.messages[messages..]);

    // The cyclopes room: Kamfreena's dialogue the first time, then in for
    // ten tokens.
    tele(&mut one, [2846, 3541, 2]).await;
    let tokens = held(&one, TOKEN);
    let door = [2847, 3541];
    let texts = one.texts.len();
    one.send(scenery_option1(15644, door[0], door[1])).await;
    one.until_pinging(Duration::from_secs(20), "Kamfreena", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, _, t)| t.contains("haven't shown me a defender"))
    })
    .await;
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    one.send(continue_option(last >> 16, 5)).await;
    one.until_pinging(Duration::from_secs(10), "the release line", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, _, t)| t.contains("drop bronze"))
    })
    .await;
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    one.send(continue_option(last >> 16, 5)).await;
    let messages = one.messages.len();
    for _ in 0..5 {
        one.pump(Duration::from_millis(200)).await;
    }
    one.send(scenery_option1(15644, door[0], door[1])).await;
    one.until_pinging(Duration::from_secs(20), "the room", |c| {
        said(c, messages, "10 tokens are taken as you enter the room.") && c.position()[0] >= 2847
    })
    .await;
    assert_eq!(held(&one, TOKEN), tokens - 10, "the entry's ten tokens");

    // A cyclops killed.
    one.until_pinging(Duration::from_secs(20), "a cyclops", |c| {
        !nearest_npcs(c, &CYCLOPES).is_empty()
    })
    .await;
    // The nearest cyclops the player's attack reaches (a hit mark on it
    // within 30 seconds), then its death.
    let started = Instant::now();
    let mut ping = Instant::now();
    let mut chosen = None;
    for (cyclops, tile) in nearest_npcs(&one, &CYCLOPES).into_iter().take(4) {
        let hits_from = one.npc_hits.len();
        one.send(npc_option(2, cyclops as i32)).await;
        let end = Instant::now() + Duration::from_secs(30);
        while Instant::now() < end
            && one.npcs.actors.contains_key(&cyclops)
            && !one.npc_hits[hits_from..]
                .iter()
                .any(|(i, _, _)| *i == cyclops)
        {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if one.npc_hits[hits_from..]
            .iter()
            .any(|(i, _, _)| *i == cyclops)
        {
            chosen = Some(cyclops);
            break;
        }
        eprintln!(
            "wgone: no hit on the cyclops {cyclops} at {tile:?} from {:?}",
            one.position()
        );
    }
    let cyclops = chosen.expect("a hit mark on a cyclops");
    while one.npcs.actors.contains_key(&cyclops) {
        assert!(
            started.elapsed() < Duration::from_secs(240),
            "the cyclops still stands"
        );
        one.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    assert!(
        !said(&one, messages, "Oh dear, you are dead!") && one.players.plane == 2,
        "the player, not the cyclops, died: {:?}",
        &one.messages[messages..]
    );
    let [x, y, _] = one.position();
    let here = [x, y, one.players.plane];
    let defender = DEFENDERS
        .iter()
        .find_map(|id| ground_with(&one, *id, here, 8).map(|at| (*id, at)));
    eprintln!(
        "wgone: killed a cyclops in {:?}; defender dropped: {defender:?}; tokens {} ({:?})",
        started.elapsed(),
        held(&one, TOKEN),
        &one.messages[messages..]
    );

    catapult_part(&mut one).await;
    barrel_part(&mut one).await;

    // The tokens the activities earned since the first claim (the dummy's
    // 2, the shot put's, the catapult's and the kegs'), claimed again.
    tele(&mut one, [2851, 3537, 0]).await;
    one.until_pinging(Duration::from_secs(10), "Shanomi again", |c| {
        !nearest_npcs(c, &CLAIMERS).is_empty()
    })
    .await;
    let (texts, before) = (one.texts.len(), held(&one, TOKEN));
    let npc = nearest_npcs(&one, &CLAIMERS)[0].0 as i32;
    one.send(npc_option(3, npc)).await;
    one.until_pinging(Duration::from_secs(20), "the second claim", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, _, t)| t.contains("May I claim my tokens please?"))
    })
    .await;
    converse(&mut one, npc, Press::Next, "you've earned", 241).await;
    let line = one.texts[texts..]
        .iter()
        .find(|(_, _, t)| t.contains("you've earned"))
        .map(|(_, _, t)| t.clone())
        .unwrap();
    let earned: i32 = line
        .split("earned ")
        .nth(1)
        .and_then(|t| t.split(' ').next())
        .and_then(|n| n.parse().ok())
        .expect("the earned tokens");
    converse(&mut one, npc, Press::Next, "Thanks!", 64).await;
    one.until_pinging(Duration::from_secs(10), "the earned tokens", |c| {
        held(c, TOKEN) == before + earned
    })
    .await;
    eprintln!("wgone: claimed {earned} more tokens");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// CatapultRoom and WGuildListeners: on the target spot the shield is
/// wielded (the defence tab 411 opens), a defence picked, a launch defended
/// or not; a step off the spot takes the shield off.
async fn catapult_part(one: &mut Client) {
    // The catapult zone's borders (2837-2847, 3542-3556) have no plane, so
    // they also cover the cyclopes room's west end on plane 2: a cyclops
    // fight that ends there has entered the zone on plane 2 (`enter` adds
    // only plane-1 players) and a teleport to the target keeps it in the
    // zone with no second `enter`, so no launch ever reaches the player.
    // Out of the borders first, so the target's teleport enters the zone.
    tele(one, [TARGET[0] + 1, TARGET[1] - 4, 1]).await;
    tele(one, TARGET).await;
    let messages = one.messages.len();
    let slot = one.slot_of(93, SHIELD).expect("the defensive shield");
    one.send(item_option2(SHIELD, slot)).await;
    one.until_pinging(Duration::from_secs(10), "the shield worn", |c| {
        c.containers
            .get(&94)
            .and_then(|e| e.get(&5))
            .is_some_and(|(id, _)| *id == SHIELD)
    })
    .await;
    // The spiky ball's defence: button 9 of 411 (index button - 9).
    one.send(button(411, 9)).await;
    one.until_pinging(Duration::from_secs(40), "a catapult launch", |c| {
        c.messages[messages..].iter().any(|(_, m)| {
            m.starts_with("You successfully defend against the")
                || m.starts_with("You fail defending against the")
        })
    })
    .await;
    let outcome = one.messages[messages..]
        .iter()
        .find(|(_, m)| m.starts_with("You "))
        .map(|(_, m)| m.clone());
    eprintln!("wgone: the catapult: {outcome:?}");
    // A step off the target (its locationUpdate): the shield back to the
    // inventory.
    // CatapultRoom sends a shieldless player east (`addPath(x + 1, y)`);
    // whichever neighbour the walk reaches first.
    let mut ping = Instant::now();
    'off: for (dx, dy) in [(1, 0), (-1, 0), (0, -1), (0, 1)] {
        one.send(actions::worldspace_walk(
            TARGET[0] + dx,
            TARGET[1] + dy,
            false,
        ))
        .await;
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(4) {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
            if at(one) != TARGET {
                eprintln!("wgone: stepped off the target to {:?}", at(one));
                break 'off;
            }
        }
    }
    one.until_pinging(Duration::from_secs(10), "the shield taken off", |c| {
        held(c, SHIELD) == 1 && c.containers.get(&94).is_none_or(|e| !e.contains_key(&5))
    })
    .await;
}

/// After the kegs fell: a pile click still walking when they fell is
/// handled afterwards (the hat is empty and `barrel_count` removed, so it
/// is a first keg: message, lock(5), Pulse(3) to the hat), and its message
/// can come before the next attempt counts messages while its lock drops
/// that attempt's click. Waits past that lock and pulse, and a late keg
/// leaves with the room (BarrelRoom.leave), so every attempt starts bare.
async fn settle_after_drop(one: &mut Client) {
    let mut ping = Instant::now();
    for _ in 0..25 {
        one.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    if one.containers.get(&94).is_some_and(|e| e.contains_key(&0)) {
        eprintln!("wgone: a late pick-up balanced a keg after the fall; out of the room");
        tele(one, [2857, 3551, 0]).await;
        one.until_pinging(Duration::from_secs(10), "the late keg gone", |c| {
            c.containers.get(&94).is_none_or(|e| !e.contains_key(&0))
        })
        .await;
    }
}

/// BarrelRoom: two kegs picked up and balanced on the head (the hat slot,
/// the equipment lock's refusal), then out of the room the kegs are gone.
/// The room's pulse drops the kegs on a roll (run energy against the kegs):
/// a drop starts the balancing over.
async fn barrel_part(one: &mut Client) {
    const DROPPED: &str = "Some of the barrels hit you on their way to the floor.";
    // The settle after a fall must not stretch the part past the wall time
    // its four attempts had before it: each could take the teleport (15 s),
    // two kegs (20 s + the 2 s lock wait), the equipment lock (10 s) and
    // the 2 s pump after a fall.
    const BUDGET: Duration = Duration::from_secs(4 * (15 + 2 * (20 + 2) + 10 + 2));
    let deadline = Instant::now() + BUDGET;
    let mut attempt = 0;
    let messages = 'balanced: loop {
        attempt += 1;
        assert!(attempt <= 4, "the kegs fell on every attempt");
        assert!(
            Instant::now() < deadline,
            "the kegs fell on every attempt in {BUDGET:?}"
        );
        tele(one, [2869, 3537, 1]).await;
        let mut dropped = false;
        for (n, (keg, (pile, at))) in KEGS.iter().zip(KEG_PILES).enumerate() {
            let messages = one.messages.len();
            one.send(scenery_option1(pile, at[0], at[1])).await;
            one.until_pinging(Duration::from_secs(20), "a keg on the head", |c| {
                said(c, messages, DROPPED)
                    || said(
                        c,
                        messages,
                        "You pick up the keg and balance it on your head carefully.",
                    ) && c
                        .containers
                        .get(&94)
                        .and_then(|e| e.get(&0))
                        .is_some_and(|(id, _)| id == keg)
            })
            .await;
            if said(one, messages, DROPPED) {
                dropped = true;
                break;
            }
            eprintln!("wgone: keg {} on the head", n + 1);
            // The pick-up's lock(5).
            one.pump(Duration::from_secs(2)).await;
        }
        if dropped {
            eprintln!("wgone: the kegs fell, balancing again");
            settle_after_drop(one).await;
            continue;
        }
        // Remove (the worn items 387:28, the hat slot): the equipment lock.
        let messages = one.messages.len();
        one.send(frame(
            81,
            &[&sa16(0), &be16(KEGS[1]), &be16(28), &be16(387)],
        ))
        .await;
        one.until_pinging(Duration::from_secs(10), "the equipment lock", |c| {
            said(c, messages, "You're too busy balancing barrels to do that!")
                || said(c, messages, DROPPED)
        })
        .await;
        if said(
            one,
            messages,
            "You're too busy balancing barrels to do that!",
        ) {
            break 'balanced messages;
        }
        eprintln!("wgone: the kegs fell, balancing again");
        settle_after_drop(one).await;
    };
    // Balanced for a few of the room's pulses, then out of the room.
    let mut ping = Instant::now();
    for _ in 0..40 {
        one.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    tele(one, [2857, 3551, 0]).await;
    one.until_pinging(Duration::from_secs(10), "the kegs gone", |c| {
        c.containers.get(&94).is_none_or(|e| !e.contains_key(&0))
    })
    .await;
    eprintln!(
        "wgone: out of the barrel room: {:?}",
        &one.messages[messages..]
    );
}
