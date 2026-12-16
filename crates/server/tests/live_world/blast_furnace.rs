//! The Blast Furnace (`blastfurnace`, docs/blast-furnace.md): `bfone`
//! (Smithing 60, so no fee) climbs down, fills a bucket at the sink, shovels
//! coke into the stove, reads the gauge, puts iron ore on the belt, pedals it
//! into the furnace and pumps until the ore is smelted (repairing whatever
//! breaks on the way), cools the bars with the water, takes them from the
//! dispenser's bar stock and climbs up; its save carries the furnace state.
//! `bfpay` (Smithing 1) pays the 2500 gp fee through the door dialogue and
//! comes back in on the entrance timer without paying again. The foreman
//! (BlastFurnaceForemanNPC) calls out one of his messages meanwhile.
use super::*;

const ENTRANCE: [i32; 3] = [1940, 4958, 0];
const EXIT: [i32; 3] = [2931, 10197, 0];
const STAIRS_DOWN: (i32, [i32; 2]) = (9084, [2930, 10196]);
const STAIRS_UP: (i32, [i32; 2]) = (9138, [1939, 4956]);
const SINK: (i32, [i32; 2]) = (9143, [1942, 4956]);
const COKE: (i32, [i32; 2]) = (9088, [1950, 4964]);
const STOVE: [i32; 2] = [1948, 4963];
const GAUGE: (i32, [i32; 2]) = (9089, [1945, 4961]);
const BELT: (i32, [i32; 2]) = (9100, [1943, 4967]);
const PEDALS: (i32, [i32; 2]) = (9097, [1947, 4966]);
const PUMP: (i32, [i32; 2]) = (9090, [1950, 4961]);
const DISPENSER: (i32, [i32; 2]) = (9092, [1940, 4963]);
/// The breakable parts: (tile, broken id).
const BELT_PARTS: [([i32; 2], i32); 2] = [([1944, 4967], 9103), ([1945, 4967], 9105)];
const PIPES: [([i32; 2], i32); 2] = [([1943, 4961], 9117), ([1947, 4961], 9121)];

const SPADE: i32 = 952;
const SPADEFUL: i32 = 6448;
const HAMMER: i32 = 2347;
const BUCKET: i32 = 1925;
const WATER: i32 = 1929;
const IRON_ORE: i32 = 440;
const IRON_BAR: i32 = 2351;
const IRON_ORE_NPC: i32 = 2556;
const COINS: i32 = 995;
const FOREMAN: i32 = 2553;

fn skills(levels: &[(usize, i32)]) -> impl FnOnce(&mut Value) + '_ {
    move |save: &mut Value| {
        for (skill, level) in levels {
            save["skills"][*skill]["static"] = Value::String(level.to_string());
            save["skills"][*skill]["dynamic"] = Value::String(level.to_string());
            save["skills"][*skill]["experience"] = Value::String("0".into());
        }
    }
}

fn xp(c: &Client, skill: i32) -> i32 {
    c.skills.get(&skill).map_or(0, |(_, e)| *e)
}

/// The scenery last sent at a tile: Some(id) added, None removed, or the
/// map's own when nothing was sent.
fn loc_at(c: &Client, at: [i32; 2], map: i32) -> Option<i32> {
    c.locs
        .iter()
        .rev()
        .find(|(_, _, tile, _, _)| *tile == at)
        .map_or(Some(map), |(_, added, _, _, id)| added.then_some(*id))
}

fn broken(c: &Client, parts: &[([i32; 2], i32)]) -> Option<([i32; 2], i32)> {
    parts
        .iter()
        .copied()
        .find(|(at, id)| loc_at(c, *at, -1) == Some(*id))
}

fn ore_on_belt(c: &Client) -> bool {
    c.npcs.local_ids.iter().any(|i| {
        c.npcs
            .actors
            .get(i)
            .is_some_and(|n| n.type_id == IRON_ORE_NPC)
    })
}

async fn scenery(one: &mut Client, option: i32, (id, at): (i32, [i32; 2])) {
    one.send(scenery_option(option, id, at[0], at[1])).await;
}

async fn use_on(one: &mut Client, item: i32, (id, at): (i32, [i32; 2])) {
    let slot = one.slot_of(93, item).expect("the item to use");
    one.send(use_with_scenery(item, slot, id, at[0], at[1]))
        .await;
}

/// Repairs the first broken part of `parts` with the hammer.
async fn repair(one: &mut Client, parts: &[([i32; 2], i32)]) {
    let Some((at, id)) = broken(one, parts) else {
        return;
    };
    eprintln!("bfone repairs {id} at {at:?}");
    let before = xp(one, 12);
    scenery(one, 1, (id, at)).await;
    one.until_pinging(Duration::from_secs(30), "the repair", |c| {
        loc_at(c, at, -1) != Some(id) && xp(c, 12) > before
    })
    .await;
}

/// A spadeful of coke from the pile into the stove, `n` times.
async fn refuel(one: &mut Client, n: usize) {
    for k in 0..n {
        scenery(one, 1, COKE).await;
        one.until_pinging(Duration::from_secs(20), "a spadeful of coke", |c| {
            c.slot_of(93, SPADEFUL).is_some()
        })
        .await;
        let before = xp(one, 11);
        let stove = loc_at(one, STOVE, 9085).expect("the stove");
        scenery(one, 1, (stove, STOVE)).await;
        one.until_pinging(Duration::from_secs(20), "the refuel", |c| {
            c.slot_of(93, SPADE).is_some() && xp(c, 11) > before
        })
        .await;
        eprintln!("bfone refuelled the stove ({k})");
    }
}

/// Starts `start` until `done`, repairing `parts` whenever one breaks.
/// With `stove`, a cold stove (9085: its coke burnt out while the parts
/// were repaired, and a cold stove heats nothing) is refuelled first. A
/// start that brings neither `done` nor a breakage in 90 seconds is
/// started again.
async fn work(
    one: &mut Client,
    what: &str,
    start: (i32, [i32; 2]),
    parts: &[([i32; 2], i32)],
    stove: bool,
    done: impl Fn(&Client) -> bool,
) {
    let mut ping = Instant::now();
    for _ in 0..12 {
        repair(one, parts).await;
        if stove && loc_at(one, STOVE, 9085) == Some(9085) {
            refuel(one, 4).await;
        }
        scenery(one, 1, start).await;
        let end = Instant::now() + Duration::from_secs(90);
        while Instant::now() < end && !done(one) && broken(one, parts).is_none() {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if done(one) {
            return;
        }
        if broken(one, parts).is_none() {
            eprintln!(
                "bfone: {what}: neither done nor a breakage in 90 s at {:?} (stove {:?}); again",
                one.position(),
                loc_at(one, STOVE, 9085)
            );
        }
    }
    panic!("{what}: too many breakages");
}

fn said(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == what)
}

async fn next(one: &mut Client, expect: &str) {
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    let from = one.texts.len();
    one.send(continue_option(last >> 16, 5)).await;
    one.until_pinging(Duration::from_secs(20), expect, |c| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(expect))
    })
    .await;
}

pub(super) async fn blast_furnace_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    // The tutorial complete: before it addExperience caps a skill at 175
    // experience, which the repairs' Crafting would reach.
    write_spell_save(
        &players,
        "bfone",
        EXIT,
        &[
            (0, SPADE, 1),
            (1, HAMMER, 1),
            (2, BUCKET, 1),
            (3, IRON_ORE, 1),
            (4, IRON_ORE, 1),
            (5, IRON_ORE, 1),
            (6, IRON_ORE, 1),
            (7, IRON_ORE, 1),
        ],
        &[(2, 60), (11, 60), (12, 60), (13, 60), (16, 60)],
        |_| {},
    );
    let mut one = enter_welcomed(address, "bfone", 8).await;

    // Smithing 60: the stairs take bfone straight down.
    scenery(&mut one, 1, STAIRS_DOWN).await;
    one.until_pinging(Duration::from_secs(20), "the climb down", |c| {
        c.position() == ENTRANCE
    })
    .await;
    eprintln!("bfone climbed down");

    // The sink fills the bucket.
    let from = one.messages.len();
    scenery(&mut one, 1, SINK).await;
    one.until_pinging(Duration::from_secs(20), "the bucket of water", |c| {
        said(c, from, "You fill the bucket from the sink.") && c.slot_of(93, WATER).is_some()
    })
    .await;
    eprintln!("bfone filled the bucket");

    // Coke into the stove, a spadeful at a time.
    refuel(&mut one, 8).await;

    // The gauge's interface, closed again.
    scenery(&mut one, 1, GAUGE).await;
    one.until_pinging(Duration::from_secs(20), "the gauge", |c| {
        c.opened.iter().any(|(_, i)| *i == 30)
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    one.send(close_interface()).await;
    eprintln!("bfone read the gauge");

    // The iron ore onto the belt: one ore NPC carries all five.
    use_on(&mut one, IRON_ORE, BELT).await;
    one.until_pinging(Duration::from_secs(20), "the ore on the belt", |c| {
        c.slot_of(93, IRON_ORE).is_none() && ore_on_belt(c)
    })
    .await;
    eprintln!("bfone put the ore on the belt");

    // Pedalling carries it into the furnace.
    let agility = xp(&one, 16);
    work(
        &mut one,
        "the ore's delivery",
        PEDALS,
        &BELT_PARTS,
        false,
        |c| !ore_on_belt(c) && xp(c, 16) > agility,
    )
    .await;
    eprintln!("bfone pedalled the ore into the furnace");

    // Pumping heats the furnace until the ore smelts.
    let smithing = xp(&one, 13);
    let strength = xp(&one, 2);
    // The furnace heats only while every part is whole (BlastState's
    // adjustFurnaceTemperature): the belt can break on the delivery's last
    // pedal, so the smelting repairs the belt's parts too.
    let parts = [PIPES, BELT_PARTS].concat();
    work(&mut one, "the smelting", PUMP, &parts, true, |c| {
        xp(c, 13) > smithing
    })
    .await;
    assert!(xp(&one, 2) > strength, "the pumping's strength experience");
    eprintln!("bfone smelted the ore");

    // The water cools the bars, then the bar stock hands them out.
    use_on(&mut one, WATER, DISPENSER).await;
    one.until_pinging(Duration::from_secs(30), "the cooling", |c| {
        c.slot_of(93, WATER).is_none() && c.slot_of(93, BUCKET).is_some()
    })
    .await;
    let opened = one.opened.len();
    scenery(&mut one, 1, DISPENSER).await;
    one.until_pinging(Duration::from_secs(20), "the bar stock", |c| {
        c.opened[opened..].iter().any(|(_, i)| *i == 28)
    })
    .await;
    one.send(button(28, 41)).await;
    one.until_pinging(Duration::from_secs(20), "the iron bars", |c| {
        inventory_amount(c, IRON_BAR) == 5
    })
    .await;
    one.send(close_interface()).await;
    eprintln!("bfone took five iron bars");

    // BlastFurnaceForemanNPC: one tick in 20 the foreman calls out one of
    // his messages (seen over the whole visit).
    one.until_pinging(Duration::from_secs(90), "the foreman's chat", |c| {
        c.npc_masks.iter().any(|(i, m)| {
            c.npcs.actors.get(i).is_some_and(|n| n.type_id == FOREMAN)
                && m.chat.as_deref().is_some_and(|t| {
                    rs09_server::world::blast_furnace::FOREMAN_MESSAGES
                        .iter()
                        .any(|f| f.as_bytes() == t)
                })
        })
    })
    .await;
    eprintln!("bfone heard the foreman");

    // Up the stairs and out; the save keeps the furnace state.
    scenery(&mut one, 1, STAIRS_UP).await;
    one.until_pinging(Duration::from_secs(20), "the climb up", |c| {
        c.position() == EXIT
    })
    .await;
    one.writer.close(1000, "logout").await.unwrap();
    let path = players.join("bfone.json");
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        let save: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap_or(Value::Null);
        if save.get("bf-state").is_some() {
            break;
        }
        assert!(Instant::now() < end, "bfone's save has no bf-state");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    eprintln!("bfone's save has the furnace state");

    // Smithing 1: the door dialogue's fee, then the entrance timer.
    write_save_with(
        &players,
        "traceone",
        "bfpay",
        EXIT,
        &[(0, COINS, 2500)],
        skills(&[(13, 1)]),
    );
    let mut pay = enter(address, "bfpay").await;
    let from = pay.texts.len();
    scenery(&mut pay, 1, STAIRS_DOWN).await;
    pay.until_pinging(Duration::from_secs(20), "the door dialogue", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, _, t)| t.contains("Smithing Level 60 or higher"))
    })
    .await;
    next(&mut pay, "you may enter for 10 minutes").await;
    next(&mut pay, "Yes").await;
    let at = pay
        .texts
        .iter()
        .rev()
        .find(|(_, _, t)| t == "Yes")
        .map(|(_, p, _)| *p)
        .expect("the Yes option");
    pay.send(continue_option(at >> 16, at & 0xffff)).await;
    pay.until_pinging(Duration::from_secs(20), "the paid entrance", |c| {
        c.position() == ENTRANCE && inventory_amount(c, COINS) == 0
    })
    .await;
    eprintln!("bfpay paid the fee and went down");
    scenery(&mut pay, 1, STAIRS_UP).await;
    pay.until_pinging(Duration::from_secs(20), "bfpay's climb up", |c| {
        c.position() == EXIT
    })
    .await;
    let from = pay.texts.len();
    scenery(&mut pay, 1, STAIRS_DOWN).await;
    pay.until_pinging(Duration::from_secs(20), "the timer's entrance", |c| {
        c.position() == ENTRANCE
    })
    .await;
    assert!(
        !pay.texts[from..]
            .iter()
            .any(|(_, _, t)| t.contains("Smithing Level 60")),
        "the timer skips the door dialogue"
    );
    eprintln!("bfpay came back in on the entrance timer");
    pay.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
