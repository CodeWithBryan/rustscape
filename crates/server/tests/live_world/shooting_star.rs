//! Shooting stars (`shootingstar`): a star lands, is mined through its
//! layers and frees the star sprite, whose reward is taken.
use super::skill_items::{count, said};
use super::*;

/// The star objects, LEVEL_1 to LEVEL_9 (`ShootingStarType`).
const STARS: [i32; 9] = [
    38668, 38667, 38666, 38665, 38664, 38663, 38662, 38661, 38660,
];
const STAR_DUST: i32 = 13727;
const STAR_SPRITE: i32 = 8091;
const RUNE_PICKAXE: i32 = 1275;
const RING: i32 = 14652;

/// The last star object the client was sent from frame `from` on: its
/// level (1-9) and its tile.
fn star_since(c: &Client, from: usize) -> Option<(usize, [i32; 2])> {
    c.locs
        .iter()
        .rev()
        .filter(|(n, added, ..)| *added && *n >= from)
        .find_map(|(_, _, at, _, id)| STARS.iter().position(|s| s == id).map(|l| (l + 1, *at)))
}

/// Inside the wilderness (Wilderness's borders: 2944-3392, 3520-3967).
fn in_wilderness([x, y]: [i32; 2]) -> bool {
    (2944..=3392).contains(&x) && (3520..=3967).contains(&y)
}

/// ShootingStarPlugin in `rs09-server --world` (dev mode: a 200-tick
/// delay, and every reward of a layer ends it). Test hook: the original's
/// admin commands `::submit` (a new star now) and `::tostar` (teleport next
/// to it) pick a star of level 4 or less outside the wilderness, so the
/// level 99 miner finishes in a few minutes; the star the world's own timer
/// dropped at its first tick is replaced by the first `::submit`.
/// `starone` prospects it (the dialogue's size and level), mines it with a
/// rune pickaxe through every layer (one stardust each, the discovery's
/// bonus experience), the last layer frees the star sprite (8091), and
/// Talk-to gives the stardust's reward: the runes, the gold ore and the
/// coins, and the StarBonus line. Then the ring of the star sprite's "rub"
/// opens RingDialogue, whose first page reads the star ("already been
/// freed"), and its teleport question is declined.
pub(super) async fn shooting_star_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "starone",
        [3222, 3218, 0],
        &[(0, RUNE_PICKAXE, 1), (1, RING, 1)],
        |save| {
            save["skills"][14]["static"] = Value::String("99".into());
            save["skills"][14]["dynamic"] = Value::String("99".into());
            save["skills"][14]["experience"] = Value::String("13034431.0".into());
            // Before the tutorial is complete addExperience caps a skill
            // at 175 experience.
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
    let mut one = enter_welcomed(address, "starone", 2).await;
    // ShootingStarPlugin.login: the world's timer dropped a star at its
    // first tick and nobody has mined it.
    assert!(
        one.messages.iter().any(|(_, m)| m
            .starts_with("<img=12><col=CC6600>News: A shooting star (Level ")
            && m.contains(") has just crashed near the ")),
        "starone's login messages: {:?}",
        one.messages
    );

    // A star of level 4 or less outside the wilderness.
    let mut found = None;
    for attempt in 0..60 {
        let from = one.frames.len();
        one.send(command("submit")).await;
        one.pump(Duration::from_millis(700)).await;
        one.send(command("tostar")).await;
        let mut star = None;
        for _ in 0..40 {
            one.pump(Duration::from_millis(200)).await;
            star = star_since(&one, from);
            if star.is_some() && one.position() != [3222, 3218, 0] {
                break;
            }
        }
        let Some((level, at)) = star else {
            eprintln!("starone: attempt {attempt}: no star sent");
            continue;
        };
        eprintln!("starone: attempt {attempt}: a level {level} star at {at:?}");
        if level <= 4 && !in_wilderness(at) {
            found = Some((level, at));
            break;
        }
    }
    let (level, at) = found.expect("a star of level 4 or less outside the wilderness");
    let here = one.position();
    assert!(
        (here[0] - at[0]).abs() <= 2 && (here[1] - at[1]).abs() <= 2,
        "::tostar put starone at {here:?} next to the star at {at:?}"
    );

    // Prospect (option 2): the size and the layer's level.
    let id = STARS[level - 1];
    let from = one.texts.len();
    one.send(scenery_option2(id, at[0], at[1])).await;
    let size = format!(
        "This is a size {level} star. A Mining level of at least {}",
        level * 10
    );
    one.until_pinging(Duration::from_secs(20), "the prospect", |c| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(&size))
    })
    .await;

    // Mine (option 1) through every layer: one stardust a layer.
    let from = one.messages.len();
    let before = one.skills.get(&14).map_or(0, |s| s.1);
    for layer in (1..=level).rev() {
        let id = STARS[layer - 1];
        let want = level - layer + 1;
        let mut clicks = 0;
        while stack(&one, STAR_DUST) < want as i32 {
            one.send(scenery_option1(id, at[0], at[1])).await;
            clicks += 1;
            for _ in 0..75 {
                one.pump(Duration::from_millis(200)).await;
                if stack(&one, STAR_DUST) >= want as i32 {
                    break;
                }
            }
            assert!(clicks < 20, "starone: layer {layer} gave no stardust");
        }
        eprintln!("starone: layer {layer} mined ({clicks} clicks)");
    }
    assert!(
        said(&one, from, "You swing your pickaxe at the rock."),
        "starone's messages: {:?}",
        &one.messages[from..]
    );
    let after = one.skills.get(&14).map_or(0, |s| s.1);
    // The discovery's 75 * 99 experience and the layers'.
    assert!(
        after - before > 75 * 99,
        "mining experience {before} -> {after}; skill packets {:?}; messages {:?}",
        one.skill_log
            .iter()
            .filter(|(_, s, _)| *s == 14)
            .collect::<Vec<_>>(),
        &one.messages[from..]
    );

    // The last layer frees the sprite.
    one.until_pinging(Duration::from_secs(20), "the star sprite", |c| {
        !nearest_npcs(c, &[STAR_SPRITE]).is_empty()
    })
    .await;
    assert!(
        one.locs
            .iter()
            .any(|(_, added, tile, _, _)| !*added && *tile == at),
        "the star object was removed"
    );
    let sprite = nearest_npcs(&one, &[STAR_SPRITE])[0].0 as i32;
    converse(
        &mut one,
        sprite,
        Press::Talk,
        "Thank you for helping me out of here.",
        241,
    )
    .await;
    let from = one.messages.len();
    converse(
        &mut one,
        sprite,
        Press::Next,
        "I have rewarded you by making it so you can mine",
        244,
    )
    .await;
    let dust = level as i32;
    let share = |factor: f64| (factor * f64::from(dust)).ceil() as i32;
    assert_eq!(stack(&one, STAR_DUST), 0, "the stardust was taken");
    assert_eq!(stack(&one, 564), share(0.76), "cosmic runes");
    assert_eq!(stack(&one, 9075), share(0.26), "astral runes");
    assert_eq!(count(&one, 445) as i32, share(0.1), "gold ore");
    assert_eq!(stack(&one, 995), share(250.0), "coins");
    eprintln!(
        "starone mined a level {level} star at {at:?} (mining experience {before} -> {after}) and took the sprite's reward: {:?}",
        &one.messages[from..]
    );
    ring_part(&mut one).await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The ring's "rub" (its fourth inventory option): the file's first handler
/// runs as it opens and reads the star, then asks about the teleport.
async fn ring_part(one: &mut Client) {
    let from = one.texts.len();
    one.send(item_option4(RING, 1)).await;
    one.until_pinging(Duration::from_secs(10), "the ring's first page", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, _, t)| t.contains("The star sprite has already been freed."))
    })
    .await;
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    let from = one.texts.len();
    one.send(continue_option(last >> 16, 5)).await;
    one.until_pinging(
        Duration::from_secs(10),
        "the ring's teleport question",
        |c| {
            c.texts[from..]
                .iter()
                .any(|(_, _, t)| t.contains("Teleport to the star?"))
        },
    )
    .await;
    let here = one.position();
    let at = one
        .texts
        .iter()
        .rev()
        .find(|(_, _, t)| t == "No")
        .map(|(_, p, _)| *p)
        .expect("the ring's No option");
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.pump(Duration::from_secs(2)).await;
    assert_eq!(one.position(), here, "No keeps starone where it was");
    assert_eq!(stack(one, RING), 1, "the ring is kept");
    eprintln!("starone rubbed the ring: freed sprite page, teleport declined");
}

/// The amount of `id` held in the inventory (stacks summed).
fn stack(c: &Client, id: i32) -> i32 {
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
