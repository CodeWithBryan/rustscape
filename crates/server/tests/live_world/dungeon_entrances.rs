//! The dungeon entrances (`edgeville`, docs/dungeon-entrances.md): each
//! entrance walked in and back out through the live bindings.
use super::*;

/// The messages since `from` include `text`.
fn said(c: &Client, from: usize, text: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == text)
}

/// An interface text since `from` contains `text`.
fn shown(c: &Client, from: usize, text: &str) -> bool {
    c.texts[from..].iter().any(|(_, _, t)| t.contains(text))
}

/// The scenery `id` was added at `tile` since `from`.
fn added(c: &Client, from: usize, id: i32, tile: [i32; 3]) -> bool {
    c.loc_changes[from..]
        .iter()
        .any(|(_, at, loc)| *at == tile && *loc == Some(id))
}

async fn logout(mut c: Client) {
    c.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(1)).await;
}

/// EdgevilleNodePlugin: `edgetrap` opens the Edgeville trapdoor (26933 to
/// 26934, "The trapdoor opens..."), climbs down ("You climb down through
/// the trapdoor...") into the dungeon and back up the ladder 29355.
/// `edgegate`, south of the dungeon's wilderness door 29319, opens it: the
/// warning 382; its "Yes" (18) walks it through the door; opened from the
/// north the door walks it back with no warning.
pub(super) async fn edgeville_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let trapdoor = [3097, 3468, 0];
    write_spell_save(&players, "edgetrap", [3097, 3469, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "edgetrap", 0).await;
    let (m, l) = (c.messages.len(), c.loc_changes.len());
    c.send(scenery_option(1, 26933, trapdoor[0], trapdoor[1]))
        .await;
    c.until_pinging(Duration::from_secs(20), "the trapdoor open", |c| {
        said(c, m, "The trapdoor opens...") && added(c, l, 26934, trapdoor)
    })
    .await;
    let m = c.messages.len();
    c.send(scenery_option(1, 26934, trapdoor[0], trapdoor[1]))
        .await;
    c.until_pinging(Duration::from_secs(20), "down the trapdoor", |c| {
        said(c, m, "You climb down through the trapdoor...") && c.position()[1] > 9000
    })
    .await;
    eprintln!("edgetrap climbed down the trapdoor to {:?}", c.position());
    c.send(scenery_option(1, 29355, 3097, 9867)).await;
    c.until_pinging(Duration::from_secs(20), "up the ladder", |c| {
        c.position()[1] < 4000
    })
    .await;
    eprintln!("edgetrap climbed back up to {:?}", c.position());
    logout(c).await;

    let door = [3131, 9918];
    write_spell_save(&players, "edgegate", [3131, 9917, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "edgegate", 0).await;
    let (o, l) = (c.opened.len(), c.loc_changes.len());
    c.send(scenery_option(1, 29319, door[0], door[1])).await;
    c.until_pinging(Duration::from_secs(20), "the wilderness warning", |c| {
        c.opened[o..].iter().any(|(_, id)| *id == 382)
    })
    .await;
    c.send(button(382, 18)).await;
    c.until_pinging(Duration::from_secs(20), "through the door", |c| {
        c.position()[1] >= 9918
    })
    .await;
    eprintln!(
        "edgegate went through the wilderness door to {:?}",
        c.position()
    );
    // The door walk opens the door (another id on another tile) and puts it
    // back a few ticks later: wait for the closed door before clicking it,
    // then for handleAutowalkDoor's lock(4), which outlasts the door's
    // two-tick opening by a tick (a click while locked is dropped).
    c.until_pinging(Duration::from_secs(20), "the door closed again", |c| {
        added(c, l, 29319, [door[0], door[1], 0])
    })
    .await;
    // Under load the 1.5 s can still fall short of the lock (the legacy
    // handler ignores an interaction-locked player): a dropped click is
    // repeated.
    c.pump(Duration::from_millis(1500)).await;
    let o = c.opened.len();
    let mut ping = Instant::now();
    for _ in 0..5 {
        c.send(scenery_option(1, 29319, door[0], door[1])).await;
        let end = Instant::now() + Duration::from_secs(4);
        while Instant::now() < end && c.position()[1] > 9917 {
            c.pump_pinging(&mut ping, Duration::from_millis(200)).await;
        }
        if c.position()[1] <= 9917 {
            break;
        }
    }
    c.until_pinging(Duration::from_secs(20), "back through the door", |c| {
        c.position()[1] <= 9917
    })
    .await;
    assert!(
        !c.opened[o..].iter().any(|(_, id)| *id == 382),
        "no warning leaving the wilderness"
    );
    eprintln!("edgegate came back to {:?}", c.position());
    logout(c).await;
}

/// VarrockInteractionListener: `varmanhole` opens the manhole 881 (882
/// added), climbs down into the sewers and back up the ladder 24366.
pub(super) async fn varrock_manhole_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    let manhole = [3237, 3458, 0];
    write_spell_save(&players, "varmanhole", [3237, 3459, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "varmanhole", 0).await;
    let l = c.loc_changes.len();
    c.send(scenery_option(1, 881, manhole[0], manhole[1])).await;
    c.until_pinging(Duration::from_secs(20), "the manhole open", |c| {
        added(c, l, 882, manhole)
    })
    .await;
    c.send(scenery_option(1, 882, manhole[0], manhole[1])).await;
    c.until_pinging(Duration::from_secs(20), "down the manhole", |c| {
        c.position()[1] > 9000
    })
    .await;
    eprintln!("varmanhole climbed down to {:?}", c.position());
    c.send(scenery_option(1, 24366, 3237, 9858)).await;
    c.until_pinging(Duration::from_secs(20), "up the ladder", |c| {
        c.position()[1] < 4000
    })
    .await;
    eprintln!("varmanhole climbed back up to {:?}", c.position());
    logout(c).await;
}

/// LumbridgeSwampHoleListener: `swampnorope` (no rope tied) is told it
/// needs a rope; `swamprope` (the rope tied) climbs down the dark hole 5947
/// to (3168, 9572) and climbs the rope 5946 back out to
/// (3169, 3173); it reads the warning sign 15566 (interface 220).
pub(super) async fn swamp_caves_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let hole = [3169, 3172];
    write_spell_save(&players, "swampnorope", [3169, 3173, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "swampnorope", 0).await;
    let t = c.texts.len();
    c.send(scenery_option(1, 5947, hole[0], hole[1])).await;
    c.until_pinging(Duration::from_secs(20), "the rope warning", |c| {
        shown(c, t, "There is a sheer drop below the hole.")
    })
    .await;
    assert!(c.position()[1] < 4000, "no climb without the rope");
    eprintln!("swampnorope needs a rope");
    logout(c).await;

    write_spell_save(&players, "swamprope", [3169, 3173, 0], &[], &[], |save| {
        save["globalData"]["lumbridgeRope"] = Value::Bool(true)
    });
    let mut c = enter_welcomed(address, "swamprope", 0).await;
    c.send(scenery_option(1, 5947, hole[0], hole[1])).await;
    c.until_pinging(Duration::from_secs(20), "down the hole", |c| {
        c.position() == [3168, 9572, 0]
    })
    .await;
    eprintln!("swamprope climbed down the hole");
    c.send(scenery_option(1, 5946, 3169, 9572)).await;
    c.until_pinging(Duration::from_secs(20), "up the rope", |c| {
        c.position() == [3169, 3173, 0]
    })
    .await;
    eprintln!("swamprope climbed the rope back out");
    let (o, t) = (c.opened.len(), c.texts.len());
    c.send(scenery_option(1, 15566, 3168, 3171)).await;
    c.until_pinging(Duration::from_secs(20), "the warning sign", |c| {
        c.opened[o..].iter().any(|(_, id)| *id == 220)
            && shown(c, t, "Beware of vicious head-grabbing beasts!")
    })
    .await;
    eprintln!("swamprope read the warning sign");
    logout(c).await;
}

/// TaverleyDungeonListeners: `tavnokey` finds the gate 2623 locked;
/// `tavkey` (a dusty key) walks through it and back.
pub(super) async fn taverley_gate_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let gate = [2924, 9803];
    write_spell_save(&players, "tavnokey", [2923, 9803, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "tavnokey", 0).await;
    let m = c.messages.len();
    c.send(scenery_option(1, 2623, gate[0], gate[1])).await;
    c.until_pinging(Duration::from_secs(20), "the locked gate", |c| {
        said(c, m, "This gate seems to be locked.")
    })
    .await;
    assert_eq!(c.position()[0], 2923, "a locked gate");
    eprintln!("tavnokey found the gate locked");
    logout(c).await;

    write_spell_save(
        &players,
        "tavkey",
        [2923, 9803, 0],
        &[(0, 1590, 1)],
        &[],
        |_| {},
    );
    let mut c = enter_welcomed(address, "tavkey", 1).await;
    let l = c.loc_changes.len();
    c.send(scenery_option(1, 2623, gate[0], gate[1])).await;
    c.until_pinging(Duration::from_secs(20), "through the gate", |c| {
        c.position()[0] >= 2924
    })
    .await;
    eprintln!("tavkey went through the gate to {:?}", c.position());
    c.until_pinging(Duration::from_secs(20), "the gate closed again", |c| {
        added(c, l, 2623, [gate[0], gate[1], 0])
    })
    .await;
    // handleAutowalkDoor's lock(4) outlasts the gate's opening by a tick.
    c.pump(Duration::from_millis(1500)).await;
    c.send(scenery_option(1, 2623, gate[0], gate[1])).await;
    c.until_pinging(Duration::from_secs(20), "back through the gate", |c| {
        c.position()[0] <= 2923
    })
    .await;
    eprintln!("tavkey came back to {:?}", c.position());
    logout(c).await;
}

/// KalphiteEntranceHandler: `kalphrope` uses a rope on the tunnel entrance
/// 3827 (the rope leaves, 3828 added), climbs down to (3483, 9509, 2) and
/// climbs the rope 3829 back out to (3229, 3109, 0).
pub(super) async fn kalphite_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let entrance = [3227, 3108, 0];
    write_spell_save(
        &players,
        "kalphrope",
        [3229, 3109, 0],
        &[(0, 954, 1)],
        &[],
        |_| {},
    );
    let mut c = enter_welcomed(address, "kalphrope", 1).await;
    let l = c.loc_changes.len();
    c.send(use_with_scenery(954, 0, 3827, entrance[0], entrance[1]))
        .await;
    c.until_pinging(Duration::from_secs(20), "the rope tied", |c| {
        added(c, l, 3828, entrance) && inventory_amount(c, 954) == 0
    })
    .await;
    eprintln!("kalphrope tied the rope");
    c.send(scenery_option(1, 3828, entrance[0], entrance[1]))
        .await;
    c.until_pinging(Duration::from_secs(20), "down the tunnel", |c| {
        c.position() == [3483, 9509, 2]
    })
    .await;
    eprintln!("kalphrope climbed down into the tunnel");
    c.send(scenery_option(1, 3829, 3483, 9510)).await;
    c.until_pinging(Duration::from_secs(20), "up the rope", |c| {
        c.position() == [3229, 3109, 0]
    })
    .await;
    eprintln!("kalphrope climbed back out");
    logout(c).await;
}

/// SanibochPlugin's "pay" on Saniboch (option 3) is shadowed in the
/// original: PacketProcessor runs InteractionListeners first, and the
/// unported BrimhavenDungeonListeners registers its own "pay" on him. So
/// `sanibochfee` (1000 coins) is refused by name (the log names
/// BrimhavenDungeonListeners), keeps the coins and gets no dialogue.
pub(super) async fn saniboch_pay_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(
        &players,
        "sanibochfee",
        [2746, 3152, 0],
        &[(0, 995, 1000)],
        &[],
        |_| {},
    );
    let mut c = enter_welcomed(address, "sanibochfee", 1).await;
    let tap = LOG_TAP.get().cloned().expect("the live world's log tap");
    tap.enable();
    let _ = (tap.take_world(), tap.take_for("sanibochfee"));
    let t = c.texts.len();
    let index = nearest_npcs(&c, &[1595])
        .first()
        .map(|n| n.0 as i32)
        .expect("Saniboch in view");
    let said = c.messages.len();
    let from = (c.position(), npc_tile(&c, index as usize));
    c.send(npc_option3(index)).await;
    let (start, mut ping, mut seen) = (Instant::now(), Instant::now(), Vec::<String>::new());
    while !seen.iter().any(|l| l.contains("BrimhavenDungeonListeners")) {
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "sanibochfee: no refusal of BrimhavenDungeonListeners' pay (sanibochfee, Saniboch at the click {from:?}, now {:?} {:?}; messages {:?}): {:?}",
            c.position(),
            npc_tile(&c, index as usize),
            &c.messages[said..],
            seen.iter()
                .filter(|l| !l.contains("ZoneMonitor.move") && !l.contains("skipped:"))
                .collect::<Vec<_>>()
        );
        c.pump_pinging(&mut ping, Duration::from_millis(200)).await;
        seen.extend(tap.take_world());
        seen.extend(tap.take_for("sanibochfee"));
    }
    tap.disable();
    c.pump(Duration::from_millis(1200)).await;
    assert_eq!(inventory_amount(&c, 995), 1000, "the fee stays unpaid");
    assert!(
        !shown(&c, t, "875 coins"),
        "no Saniboch dialogue after the refused pay"
    );
    eprintln!("sanibochfee: Pay refused by name (BrimhavenDungeonListeners)");
    logout(c).await;
}

/// KaramjaListeners: `karapothole` climbs down the volcano's pot hole 492
/// ("You climb down through the pot hole.") to (2856, 9567) and climbs the
/// rope 1764 back out. Its cache option is "Climb", which KaramjaListeners'
/// "climb-up" never matches, so the climb out is the global climbing
/// handler's, not this port's. `karafruit` picks a pineapple (1408 to
/// 1409, the pineapple 2114 added), searches the banana tree 2078 and
/// shakes the palm tree 2975 (2976, "You give the tree a good shake.",
/// then "A palm leaf falls to the ground.").
pub(super) async fn karamja_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(&players, "karapothole", [2856, 3169, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "karapothole", 0).await;
    let m = c.messages.len();
    c.send(scenery_option(1, 492, 2856, 3168)).await;
    c.until_pinging(Duration::from_secs(20), "down the pot hole", |c| {
        said(c, m, "You climb down through the pot hole.") && c.position() == [2856, 9567, 0]
    })
    .await;
    eprintln!("karapothole climbed down the pot hole");
    c.send(scenery_option(1, 1764, 2856, 9569)).await;
    c.until_pinging(Duration::from_secs(20), "up the rope", |c| {
        c.position()[1] < 4000
    })
    .await;
    eprintln!("karapothole climbed back out to {:?}", c.position());
    logout(c).await;

    write_spell_save(&players, "karafruit", [2752, 3155, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "karafruit", 0).await;
    let (m, l) = (c.messages.len(), c.loc_changes.len());
    c.send(scenery_option(1, 1408, 2752, 3154)).await;
    c.until_pinging(Duration::from_secs(20), "the pineapple", |c| {
        said(c, m, "You pick a pineapple.")
            && added(c, l, 1409, [2752, 3154, 0])
            && inventory_amount(c, 2114) == 1
    })
    .await;
    eprintln!("karafruit picked a pineapple");
    logout(c).await;

    write_spell_save(&players, "karapalm", [2777, 2907, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "karapalm", 0).await;
    let (m, l) = (c.messages.len(), c.loc_changes.len());
    c.send(scenery_option(1, 2975, 2777, 2906)).await;
    c.until_pinging(Duration::from_secs(20), "the palm leaf", |c| {
        said(c, m, "You give the tree a good shake.")
            && added(c, l, 2976, [2777, 2906, 0])
            && said(c, m, "A palm leaf falls to the ground.")
    })
    .await;
    eprintln!("karapalm shook a palm leaf down");
    logout(c).await;
}
