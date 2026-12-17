//! Pest Control's rewards (`pcrewards`, docs/pest-control.md): a Void
//! Knight's "exchange" opens PCRewardInterface (267); 10 points of Attack
//! experience are chosen and confirmed.
use super::*;

/// `pcvoid` (Attack 70, 30 pest points) stands by the Void Knight 3789 on
/// the outpost: "exchange" opens 267 ("Points: 30"), the Attack 10-point
/// option (49) and Confirm (96) grant 10 * (int)(70 * 70 / 600) * 35 * 1.01
/// = 2828 experience, and the dialogue names the 20 points left.
pub(super) async fn pest_control_rewards_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    let levels = [(0, 70), (1, 70), (2, 70), (3, 70)];
    super::npc_magic::write_caster_save(&players, "pcvoid", [2659, 2650, 0], &levels);
    let path = players.join("pcvoid.json");
    let mut save: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    save["activityData"]["pestPoints"] = Value::String("30".into());
    std::fs::write(&path, serde_json::to_string(&save).unwrap()).unwrap();
    let mut one = enter_welcomed(address, "pcvoid", 0).await;
    one.until_pinging(Duration::from_secs(10), "the Void Knight in view", |c| {
        !nearest_npcs(c, &[3789]).is_empty()
    })
    .await;
    let knight = nearest_npcs(&one, &[3789])[0].0 as i32;
    // The definition's "Exchange" slot is not read here: each option is
    // tried until 267 opens (a talk dialogue on the way is closed).
    let mut opened = false;
    for option in [3, 4, 2, 5] {
        let from = one.opened.len();
        one.send(npc_option(option, knight)).await;
        let end = Instant::now() + Duration::from_secs(12);
        let mut ping = Instant::now();
        while Instant::now() < end && !one.opened[from..].iter().any(|(_, i)| *i == 267) {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if one.opened[from..].iter().any(|(_, i)| *i == 267) {
            eprintln!("pcvoid: option {option} opened the rewards");
            opened = true;
            break;
        }
        one.send(frame(93, &[])).await;
    }
    assert!(opened, "pcvoid: no option of the Void Knight opened 267");
    assert!(
        one.texts
            .iter()
            .any(|(_, c, t)| *c == (267 << 16 | 105) && t == "Points: 30"),
        "pcvoid: the points line: {:?}",
        one.texts.iter().rev().take(10).collect::<Vec<_>>()
    );
    let xp = one.skills.get(&0).map_or(0, |s| s.1);
    one.send(button(267, 49)).await;
    one.until_pinging(Duration::from_secs(10), "the confirm line", |c| {
        c.texts
            .iter()
            .any(|(_, ptr, t)| *ptr == (267 << 16 | 104) && t == "Attack xp")
    })
    .await;
    one.send(button(267, 96)).await;
    one.until_pinging(Duration::from_secs(10), "the Attack experience", |c| {
        c.skills.get(&0).is_some_and(|s| s.1 > xp)
    })
    .await;
    let gained = one.skills[&0].1 - xp;
    assert_eq!(gained, 2828, "pcvoid: Attack experience gained");
    one.until_pinging(Duration::from_secs(10), "the reward dialogue", |c| {
        c.texts
            .iter()
            .any(|(_, _, t)| t.contains("Remaining Void Knight Commendation Points: 20"))
    })
    .await;
    eprintln!("pcvoid: granted {gained} Attack experience, 20 points left");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The novice gangplank's candidate tiles (PestControlHelper's NOVICE
/// borders lie around it; the client holds no static scenery list).
const PLANK_TILES: [[i32; 2]; 6] = [
    [2659, 2639],
    [2658, 2639],
    [2660, 2639],
    [2659, 2640],
    [2658, 2640],
    [2659, 2638],
];

/// Whether the client stands on the Void Knights' Outpost (the novice
/// lander's surroundings), not on an island copy.
fn at_outpost(c: &Client) -> bool {
    let [x, y, _] = c.position();
    (x - 2659).abs() < 32 && (y - 2645).abs() < 32
}

/// Waits on every client at once (each pings), so none is dropped by the
/// server's ping timeout while another waits.
async fn all_until(
    crew: &mut [Client],
    limit: Duration,
    what: &str,
    done: impl Fn(&Client) -> bool,
) {
    futures_util::future::join_all(crew.iter_mut().map(|c| c.until_pinging(limit, what, &done)))
        .await;
}

/// The game overlay's (408) latest knight (child 1), zeal (11) and portal
/// (13 to 16) lines, and the client's position.
fn status(c: &Client) -> String {
    let line = |child: i32| {
        c.texts
            .iter()
            .rev()
            .find(|(_, p, _)| *p == (408 << 16 | child))
            .map_or("-", |(_, _, t)| t.as_str())
            .to_string()
    };
    format!(
        "{} at {:?}: knight {}, zeal {}, portals {} {} {} {}",
        c.name,
        c.position(),
        line(1),
        line(11),
        line(13),
        line(14),
        line(15),
        line(16)
    )
}

/// The Pest Control game (`pestcontrol`, docs/pest-control.md): five
/// players (MIN_TEAM_SIZE, the original's team minimum, no dev override)
/// cross the novice gangplank (14315) and wait on the lander (overlay 407)
/// until it leaves; the game starts on a copy of region 10536 (overlay
/// 408); four go out by the south gate (opened and closed behind them),
/// kill the spinners and the portals (6142 to 6145) in the order their
/// shields drop, while one guards the Void Knight; the game ends in a win:
/// each is back at the outpost with the squire's award (two points) and
/// 10 coins per combat level. Opt-in only (a game takes minutes).
pub(super) async fn pest_control_game_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    let levels = [(0, 99), (1, 99), (2, 99), (3, 99)];
    let names = ["pcone", "pctwo", "pcthree", "pcfour", "pcfive"];
    let mut crew = vec![];
    for name in names {
        super::npc_magic::write_caster_save(&players, name, [2657, 2639, 0], &levels);
        // An abyssal whip each (equipment slot 3), auto retaliate off (the
        // saved "retaliation"): each chooses between portal and pests.
        let path = players.join(format!("{name}.json"));
        let mut save: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        save["core_data"]["equipment"] = serde_json::json!([
            {"slot": "3", "id": "4151", "amount": "1", "charge": "1000"}
        ]);
        save["settings"]["retaliation"] = Value::Bool(false);
        std::fs::write(&path, serde_json::to_string(&save).unwrap()).unwrap();
        crew.push(enter_welcomed(address, name, 0).await);
    }
    let said =
        |c: &Client, from: usize, text: &str| c.messages[from..].iter().any(|(_, t)| t == text);
    // The first finds the gangplank's tile; the others cross the same one.
    let mut plank = None;
    for c in crew.iter_mut() {
        let tiles: Vec<[i32; 2]> = match plank {
            Some(t) => vec![t],
            None => PLANK_TILES.to_vec(),
        };
        for [x, y] in tiles {
            let from = c.messages.len();
            c.send(scenery_option(1, 14315, x, y)).await;
            let end = Instant::now() + Duration::from_secs(8);
            let mut ping = Instant::now();
            while Instant::now() < end && !said(c, from, "You board the lander.") {
                c.pump_pinging(&mut ping, Duration::from_millis(200)).await;
            }
            if said(c, from, "You board the lander.") {
                plank = Some([x, y]);
                break;
            }
        }
        assert!(plank.is_some(), "{}: no gangplank crossed", c.name);
        c.until_pinging(Duration::from_secs(10), "the lander overlay", |c| {
            c.opened.iter().any(|(_, i)| *i == 407)
        })
        .await;
        eprintln!("{} boarded the novice lander", c.name);
    }
    assert!(
        crew.last()
            .unwrap()
            .texts
            .iter()
            .any(|(_, p, t)| *p == (407 << 16 | 14) && t == "Players Ready: 5"),
        "five players ready"
    );
    // The lander leaves at the activity's 500th tick with five aboard.
    let opened: Vec<usize> = crew.iter().map(|c| c.opened.len()).collect();
    futures_util::future::join_all(crew.iter_mut().zip(opened).map(|(c, from)| {
        c.until_pinging(Duration::from_secs(420), "the game's start", move |c| {
            c.opened[from..].iter().any(|(_, i)| *i == 408) && !at_outpost(c)
        })
    }))
    .await;
    let start = crew[0].position();
    let base = [start[0] & !63, start[1] & !63, 0];
    for c in crew.iter() {
        let here = c.position();
        assert_eq!(
            [here[0] & !63, here[1] & !63],
            [base[0], base[1]],
            "{}: on the same copy",
            c.name
        );
        let local = [here[0] - base[0], here[1] - base[1]];
        assert!(
            (32..36).contains(&local[0]) && (49..55).contains(&local[1]),
            "{}: landed at {local:?}",
            c.name
        );
    }
    eprintln!("the team is on the island copy at base {base:?}");
    // The original's pests go for the Void Knight when no one engages them
    // (PCDefilerNPC, PCTorcherNPC and PCShifterNPC attack the squire when
    // out of combat), and the fort's gates keep them from him. pcthree
    // opens the south gate (PCObjectHandler's "open"; the closed halves are
    // 14233 and 14235, tried on both tiles), the four who go for the
    // portals walk out, and pcthree closes it behind them ("close" on the
    // open halves, 14234 and 14236).
    let outside = [base[0] + 32, base[1] + 19];
    let reach = |a: [i32; 3], b: [i32; 2]| (a[0] - b[0]).abs().max((a[1] - b[1]).abs());
    // The one who stays inside keeps his session pumped meanwhile.
    let out = std::cell::Cell::new(false);
    let (team, inside) = crew.split_at_mut(4);
    let going_out = async {
        let south = [[32, 25], [33, 25]];
        let gate_from = team[2].loc_changes.len();
        let mut opened = false;
        'gate: for [gx, gy] in south {
            let tile = [base[0] + gx, base[1] + gy];
            for id in [14233, 14235] {
                let (from, said) = (team[2].loc_changes.len(), team[2].messages.len());
                let changed = move |c: &Client| {
                    c.loc_changes[from..]
                        .iter()
                        .any(|(_, l, _)| (l[0] - tile[0]).abs() <= 1 && (l[1] - tile[1]).abs() <= 1)
                };
                let damaged = move |c: &Client| {
                    c.messages[said..]
                        .iter()
                        .any(|(_, m)| m == "It's too damaged to be moved!")
                };
                team[2].send(scenery_option(1, id, tile[0], tile[1])).await;
                let end = Instant::now() + Duration::from_secs(12);
                let mut ping = Instant::now();
                while Instant::now() < end && !changed(&team[2]) && !damaged(&team[2]) {
                    team[2]
                        .pump_pinging(&mut ping, Duration::from_millis(200))
                        .await;
                }
                if changed(&team[2]) {
                    eprintln!("pcthree opened gate {id} at local {:?}", [gx, gy]);
                    opened = true;
                    break 'gate;
                }
                assert!(!damaged(&team[2]), "pcthree: the south gate is too damaged");
            }
        }
        assert!(opened, "pcthree: the south gate did not open");
        futures_util::future::join_all(team.iter_mut().map(|c| async move {
            c.send(actions::worldspace_walk(outside[0], outside[1], true))
                .await;
            let end = Instant::now() + Duration::from_secs(40);
            let mut ping = Instant::now();
            // Out of the fort: south of the wall (local y 25).
            let mut sent = Instant::now();
            while Instant::now() < end && c.position()[1] > outside[1] + 4 {
                if sent.elapsed() > Duration::from_secs(8) {
                    c.send(actions::worldspace_walk(outside[0], outside[1], true))
                        .await;
                    sent = Instant::now();
                }
                c.pump_pinging(&mut ping, Duration::from_millis(200)).await;
            }
            eprintln!("{} at {:?} after the walk out", c.name, c.position());
        }))
        .await;
        let halves: Vec<(i32, [i32; 3])> = team[2].loc_changes[gate_from..]
            .iter()
            .filter_map(|(_, l, id)| match id {
                Some(id @ (14234 | 14236)) if reach(*l, [base[0] + 32, base[1] + 25]) <= 2 => {
                    Some((*id, *l))
                }
                _ => None,
            })
            .collect();
        let closed = if let Some(&(id, l)) = halves.first() {
            let from = team[2].loc_changes.len();
            team[2].send(scenery_option(1, id, l[0], l[1])).await;
            let shut = move |c: &Client| {
                c.loc_changes[from..].iter().any(|(_, l, id)| {
                    matches!(id, Some(14233 | 14235))
                        && reach(*l, [base[0] + 32, base[1] + 25]) <= 2
                })
            };
            let end = Instant::now() + Duration::from_secs(15);
            let mut ping = Instant::now();
            while Instant::now() < end && !shut(&team[2]) {
                team[2]
                    .pump_pinging(&mut ping, Duration::from_millis(200))
                    .await;
            }
            shut(&team[2])
        } else {
            false
        };
        eprintln!("pcthree closed the south gate behind the four: {closed} ({halves:?})");
        out.set(true);
    };
    let waiting = futures_util::future::join_all(inside.iter_mut().map(|c| {
        let out = &out;
        async move {
            let mut ping = Instant::now();
            while !out.get() {
                c.pump_pinging(&mut ping, Duration::from_millis(200)).await;
            }
        }
    }));
    futures_util::future::join(going_out, waiting).await;
    // The portals, west, east, south-east, south-west (6142 to 6145), and
    // the colours their shield messages name. Four of the team take each
    // portal in the order its shield drops, killing the spinners near it
    // first, then attacking it until it is gone from view; pcfive guards
    // the Void Knight (local 32, 32) against the pests near him (the original's
    // defilers, torchers and shifters attack the squire when out of
    // combat), until the game ends.
    let portals = [
        (6142, [10, 32], "purple"),
        (6143, [50, 30], "blue"),
        (6144, [44, 16], "yellow"),
        (6145, [24, 15], "red"),
    ];
    let pests: Vec<i32> = (3727..=3776).collect();
    let pests = &pests;
    let ended = at_outpost;
    let dead = std::cell::RefCell::new(std::collections::HashSet::new());
    let dead = &dead;
    let knight = [base[0] + 32, base[1] + 32];
    futures_util::future::join_all(crew.iter_mut().enumerate().map(|(i, c)| async move {
        let mut ping = Instant::now();
        let end = Instant::now() + Duration::from_secs(1100);
        let mut last = Instant::now() - Duration::from_secs(10);
        let mut status_at = Instant::now();
        let mut seen: Option<i32> = None;
        let mut spinner_target = None;
        while Instant::now() < end && !ended(c) {
            // The unshielded portals still standing, in the order their
            // shields dropped.
            let next = c
                .messages
                .iter()
                .filter_map(|(_, t)| {
                    portals.iter().find(|(_, _, colour)| {
                        t.starts_with(&format!("The {colour}, "))
                            && t.ends_with("shield has dropped!")
                    })
                })
                .find(|(id, _, _)| !dead.borrow().contains(id))
                .copied();
            let here = c.position();
            // pcfive stays with the knight throughout.
            let next = if i >= 4 { None } else { next };
            if let Some((id, [lx, ly], _)) = next {
                let spot = [base[0] + lx, base[1] + ly];
                // A spinner (3747 to 3751) near its portal heals it by a
                // tenth of its lifepoints (PCSpinnerNPC.heal): the spinners
                // go first (those within 5 of the portal heal it; the
                // portal's tile is its south-west corner).
                let portal = nearest_npcs(c, &[id]).first().copied();
                let near = portal.map_or(spot, |(_, t)| [t[0] + 1, t[1] + 1]);
                let spinner = nearest_npcs(c, &[3747, 3748, 3749, 3750, 3751])
                    .into_iter()
                    .find(|(_, t)| reach(*t, near) <= 8);
                match (portal, spinner) {
                    (Some(_), Some((index, _))) => {
                        seen = Some(id);
                        if spinner_target != Some(index) || last.elapsed() > Duration::from_secs(5)
                        {
                            c.send(frame(3, &[&la16(index as i32)])).await;
                            spinner_target = Some(index);
                            last = Instant::now();
                        }
                    }
                    (Some((index, _)), None) => {
                        seen = Some(id);
                        if spinner_target.is_some() || last.elapsed() > Duration::from_secs(5) {
                            c.send(frame(3, &[&la16(index as i32)])).await;
                            spinner_target = None;
                            last = Instant::now();
                        }
                    }
                    (None, _) if seen == Some(id) && reach(here, spot) <= 12 => {
                        if dead.borrow_mut().insert(id) {
                            eprintln!("{}: portal {id} is down", c.name);
                        }
                    }
                    (None, _) => {
                        if last.elapsed() > Duration::from_secs(3) {
                            c.send(actions::worldspace_walk(spot[0], spot[1], true))
                                .await;
                            last = Instant::now();
                        }
                    }
                }
            } else if last.elapsed() > Duration::from_secs(3) {
                // pcfive guards the knight, the four outside hold
                // south of the gate.
                let hold = if i >= 4 {
                    [knight[0], knight[1] + 3]
                } else {
                    outside
                };
                let pest = nearest_npcs(c, pests)
                    .into_iter()
                    .find(|(_, t)| reach(*t, hold) <= 10);
                match pest {
                    Some((index, _)) => c.send(frame(3, &[&la16(index as i32)])).await,
                    None if reach(here, hold) > 6 => {
                        c.send(actions::worldspace_walk(hold[0], hold[1], true))
                            .await
                    }
                    None => {}
                }
                last = Instant::now();
            }
            if i == 0 && status_at.elapsed() > Duration::from_secs(15) {
                eprintln!("{}", status(c));
                status_at = Instant::now();
            }
            c.pump_pinging(&mut ping, Duration::from_millis(200)).await;
        }
    }))
    .await;
    for c in crew.iter() {
        let shields = c
            .messages
            .iter()
            .filter(|(_, t)| t.ends_with("portal shield has dropped!"))
            .count();
        assert_eq!(
            shields,
            4,
            "{}: the four shields dropped (at {:?}, last messages {:?})",
            c.name,
            c.position(),
            &c.messages[c.messages.len().saturating_sub(8)..]
        );
    }
    // The win: back at the outpost, the award and the coins.
    all_until(&mut crew, Duration::from_secs(60), "the game's end", ended).await;
    for c in crew.iter_mut() {
        c.until_pinging(Duration::from_secs(10), "the squire's award", |c| {
            c.texts
                .iter()
                .any(|(_, _, t)| t == "portals! We've awarded you two Void Knight")
        })
        .await;
        assert_eq!(
            c.position(),
            [2657, 2639, 0],
            "{}: at the novice leave location",
            c.name
        );
        let coins = inventory_amount(c, 995);
        assert!(
            coins > 0 && coins % 10 == 0,
            "{}: the coins reward ({coins})",
            c.name
        );
        eprintln!("{} won: two points and {coins} coins", c.name);
    }
    for mut c in crew {
        c.writer.close(1000, "logout").await.ok();
    }
    tokio::time::sleep(Duration::from_secs(2)).await;
}
