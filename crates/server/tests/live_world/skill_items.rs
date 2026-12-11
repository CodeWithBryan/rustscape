//! The skill-side item content (`skillitems`): each part plays one ported
//! handler as a player would, from a saved character.
use super::*;

/// Every part, in order (`RS09_LIVE_SCENARIOS=skillitems`).
pub(super) async fn skill_items_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    bird_nest_part(address, saves).await;
    pickaxe_granite_part(address, saves).await;
    anvil_dialogues_part(address, saves).await;
    ammo_mould_part(address, saves).await;
    barb_spear_part(address, saves).await;
    ectofuntus_part(address, saves).await;
    spirit_shield_part(address, saves).await;
    ghost_disciple_part(address, saves).await;
    withitem_part(address, saves).await;
    godsword_part(address, saves).await;
    lava_firelighter_part(address, saves).await;
    poison_part(address, saves).await;
    imp_jar_part(address, saves).await;
    imp_still_part(address, saves).await;
    ectophial_part(address, saves).await;
    decant_part(address, saves).await;
    fruit_part(address, saves).await;
    bolt_pouch_part(address, saves).await;
    fur_clothing_part(address, saves).await;
}

/// The items held in the inventory, by id.
pub(super) fn count(c: &Client, id: i32) -> usize {
    c.containers
        .get(&93)
        .map(|slots| slots.values().filter(|(item, _)| *item == id).count())
        .unwrap_or(0)
}

/// The game messages since `from`.
pub(super) fn said(c: &Client, from: usize, line: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == line)
}

/// BirdNestScript's "search" (world::global_items2::everyday::search, the
/// live Everyday host): the red egg nest gives its red egg, the seed nest
/// one of its seeds, each nest becomes an empty one in its slot; with no
/// free slot the nest is kept.
async fn bird_nest_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "nestone",
        [3222, 3218, 0],
        &[(0, 5070, 1), (1, 5073, 1)],
    );
    let mut one = enter(address, "nestone").await;
    let from = one.messages.len();
    one.send(item_option1(5070, 0)).await;
    one.until_pinging(Duration::from_secs(15), "the red egg", |c| {
        count(c, 5076) == 1 && c.slot_of(93, 5075) == Some(0)
    })
    .await;
    assert!(
        said(&one, from, "You take a bird's egg out of the bird's nest."),
        "nestone: {:?}",
        &one.messages[from..]
    );
    // The search locks the player for a tick.
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let seeds = [
        5312, 5283, 5313, 5284, 5285, 5286, 5314, 5287, 5288, 5315, 5289, 5290, 5317, 5316,
    ];
    let from = one.messages.len();
    one.send(item_option1(5073, 1)).await;
    one.until_pinging(Duration::from_secs(15), "a seed", |c| {
        count(c, 5075) == 2 && seeds.iter().any(|&s| count(c, s) == 1)
    })
    .await;
    assert!(
        one.messages[from..]
            .iter()
            .any(|(_, m)| m.starts_with("You take ") && m.ends_with(" out of the bird's nest.")),
        "nestone: {:?}",
        &one.messages[from..]
    );
    eprintln!(
        "nestone searched a red egg nest and a seed nest: {:?}",
        &one.messages[from..]
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // A full inventory: the nest stays.
    let mut full = vec![(0, 5072, 1)];
    full.extend((1..28).map(|slot| (slot, 1511, 1)));
    write_save(&players, "traceone", "nesttwo", [3222, 3218, 0], &full);
    let mut two = enter(address, "nesttwo").await;
    let from = two.messages.len();
    two.send(item_option1(5072, 0)).await;
    two.until_pinging(Duration::from_secs(15), "the refusal", |c| {
        said(c, from, "You don't have enough inventory space.")
    })
    .await;
    assert_eq!(count(&two, 5072), 1, "nesttwo keeps the blue egg nest");
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// PickaxeRepairPlugin (a bronze pickaxe head used on a pickaxe handle) and
/// GraniteSplittingPlugin (a chisel used on 5kg, then on 2kg granite),
/// through `UseWithHandler.run`'s item-on-item pulse
/// (world::skill_items over the live world).
async fn pickaxe_granite_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "pickfix",
        [3222, 3218, 0],
        &[(0, 466, 1), (1, 480, 1), (2, 1755, 1), (3, 6983, 1)],
    );
    let mut one = enter(address, "pickfix").await;
    let from = one.messages.len();
    one.send(use_item_on_item(480, 1, 466, 0)).await;
    one.until_pinging(Duration::from_secs(15), "the bronze pickaxe", |c| {
        count(c, 1265) == 1 && count(c, 466) == 0 && count(c, 480) == 0
    })
    .await;
    assert!(
        said(&one, from, "You carefully reattach the head to the handle."),
        "pickfix: {:?}",
        &one.messages[from..]
    );
    let from = one.messages.len();
    one.send(use_item_on_item(1755, 2, 6983, 3)).await;
    one.until_pinging(Duration::from_secs(15), "the 5kg granite split", |c| {
        count(c, 6983) == 0 && count(c, 6981) == 2 && count(c, 6979) == 2
    })
    .await;
    assert!(
        said(
            &one,
            from,
            "You chisel the 5kg granite into four smaller pieces."
        ),
        "pickfix: {:?}",
        &one.messages[from..]
    );
    let slot = one.slot_of(93, 6981).unwrap();
    let from = one.messages.len();
    one.send(use_item_on_item(6981, slot, 1755, 2)).await;
    one.until_pinging(Duration::from_secs(15), "the 2kg granite split", |c| {
        count(c, 6981) == 1 && count(c, 6979) == 6
    })
    .await;
    assert!(
        said(
            &one,
            from,
            "You chisel the 2kg granite into four smaller pieces."
        ),
        "pickfix: {:?}",
        &one.messages[from..]
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Three free slots: the granite is kept.
    let mut full = vec![(0, 1755, 1), (1, 6981, 1)];
    full.extend((2..25).map(|slot| (slot, 1511, 1)));
    write_save(&players, "traceone", "granitefull", [3222, 3218, 0], &full);
    let mut two = enter(address, "granitefull").await;
    let from = two.messages.len();
    two.send(use_item_on_item(1755, 0, 6981, 1)).await;
    two.until_pinging(Duration::from_secs(15), "the refusal", |c| {
        said(c, from, "You need four inventory slots to split this.")
    })
    .await;
    assert_eq!(count(&two, 6981), 1, "granitefull keeps the granite");
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Continue on the chatbox that last showed `line`.
pub(super) fn continue_after(c: &Client, line: &str) -> Frame {
    let at = c
        .texts
        .iter()
        .rev()
        .find(|(_, _, t)| t.contains(line))
        .map(|(_, p, _)| *p)
        .unwrap_or_else(|| panic!("{}: no {line:?} shown", c.name));
    continue_option(at >> 16, 5)
}

/// A save with the Smithing level set by hand (experience kept low:
/// traceone's tutorial cap).
fn smith_save(players: &std::path::Path, name: &str, level: i32, items: &[(i32, i32, i32)]) {
    write_save_with(players, "traceone", name, [3186, 3424, 0], items, |save| {
        save["skills"][13]["static"] = Value::String(level.to_string());
        save["skills"][13]["dynamic"] = Value::String(level.to_string());
    });
}

/// SmithingPlugin opening DragonShieldDialogue and GodswordDialogue at the
/// Varrock anvil 2783 (world::skill_items::anvil as dialogue plugins of the
/// native interpreter): the dragon square shield's halves joined, two
/// godsword shards joined, then the joined shard and the third made into
/// the blade; a Continue on the blade's last line runs stage 0 again and
/// ends with the original's message.
async fn anvil_dialogues_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    smith_save(
        &players,
        "shieldsmith",
        60,
        &[(0, 2347, 1), (1, 2366, 1), (2, 2368, 1)],
    );
    let mut one = enter(address, "shieldsmith").await;
    let from = one.texts.len();
    one.send(use_with_scenery(2366, 1, 2783, 3188, 3424)).await;
    let opening = "You set to work trying to fix the ancient shield.";
    one.until_pinging(Duration::from_secs(20), opening, |c| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(opening))
    })
    .await;
    converse(
        &mut one,
        0,
        Press::Next,
        "Even for an experienced armourer",
        212,
    )
    .await;
    one.until_pinging(Duration::from_secs(10), "the dragon square shield", |c| {
        count(c, 1187) == 1 && count(c, 2366) == 0 && count(c, 2368) == 0
    })
    .await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    smith_save(
        &players,
        "swordsmith",
        80,
        &[(0, 2347, 1), (1, 11710, 1), (2, 11712, 1), (3, 11714, 1)],
    );
    let mut two = enter(address, "swordsmith").await;
    let from = two.texts.len();
    two.send(use_with_scenery(11710, 1, 2783, 3188, 3424)).await;
    let opening = "You set to work, trying to fix the ancient sword.";
    two.until_pinging(Duration::from_secs(20), opening, |c| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(opening))
    })
    .await;
    converse(
        &mut two,
        0,
        Press::Next,
        "Even for an experienced smith",
        211,
    )
    .await;
    two.until_pinging(Duration::from_secs(10), "the shard 11686", |c| {
        count(c, 11686) == 1 && count(c, 11710) == 0 && count(c, 11712) == 0
    })
    .await;
    // Stage 1: end(), once `player.lock(5)` is over (a locked player's
    // use-with is dropped).
    tokio::time::sleep(Duration::from_millis(3500)).await;
    two.send(continue_after(&two, "it is done.")).await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let slot = two.slot_of(93, 11686).unwrap();
    let from = two.texts.len();
    two.send(use_with_scenery(11686, slot, 2783, 3188, 3424))
        .await;
    two.until_pinging(Duration::from_secs(20), "the second opening", |c| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(opening))
    })
    .await;
    converse(
        &mut two,
        0,
        Press::Next,
        "Even for an experienced smith",
        211,
    )
    .await;
    two.until_pinging(Duration::from_secs(10), "the blade", |c| {
        count(c, 11690) == 1 && count(c, 11686) == 0 && count(c, 11714) == 0
    })
    .await;
    // The blade's branch returns without a stage: Continue runs stage 0
    // again, which finds no pieces.
    let from = two.messages.len();
    two.send(continue_after(&two, "it is done.")).await;
    two.until_pinging(Duration::from_secs(10), "the missing items", |c| {
        said(c, from, "You didn't have all the required items.")
    })
    .await;
    eprintln!("anvil dialogues: dragon square shield and godsword blade smithed");
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The amount held in the inventory, by id.
fn amount(c: &Client, id: i32) -> i32 {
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

/// AmmoMouldOnFurnace (world::skill_items::ammo) at the Al Kharid furnace
/// 11666: refused before Dwarf Cannon (quest index 49) is complete; with it
/// complete, Smithing 35 and an ammo mould, the one-option dialogue's
/// "Make 1" runs the pulse once: four cannonballs for one steel bar.
async fn ammo_mould_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let start = [3274, 3187, 0];
    let items = [(0, 4, 1), (1, 2353, 1), (2, 2353, 1)];
    write_save_with(&players, "traceone", "cannonno", start, &items, |save| {
        save["skills"][13]["static"] = Value::String("35".into());
        save["skills"][13]["dynamic"] = Value::String("35".into());
    });
    let mut one = enter(address, "cannonno").await;
    let from = one.texts.len();
    one.send(use_with_scenery(2353, 1, 11666, 3272, 3185)).await;
    // ContentAPI sendDialogue splits the line.
    let refusal = "You need to complete the Dwarf Cannon quest";
    one.until_pinging(Duration::from_secs(20), "the quest refusal", |c| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(refusal))
    })
    .await;
    assert_eq!(amount(&one, 2353), 2, "cannonno keeps the bars");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    write_save_with(&players, "traceone", "cannonyes", start, &items, |save| {
        save["skills"][13]["static"] = Value::String("35".into());
        save["skills"][13]["dynamic"] = Value::String("35".into());
        save["quests"]["questStages"]
            .as_array_mut()
            .expect("the save's quest stages")
            .push(serde_json::json!({"questId": "49", "questStage": "100"}));
    });
    let mut two = enter(address, "cannonyes").await;
    let from = two.texts.len();
    two.send(use_with_scenery(2353, 1, 11666, 3272, 3185)).await;
    two.until_pinging(Duration::from_secs(20), "the cannonball dialogue", |c| {
        c.texts[from..].iter().any(|(_, p, _)| *p >> 16 == 309)
    })
    .await;
    let from = two.messages.len();
    two.send(continue_option(309, 6)).await;
    two.until_pinging(Duration::from_secs(30), "four cannonballs", |c| {
        amount(c, 2) == 4 && amount(c, 2353) == 1
    })
    .await;
    for line in [
        "You heat the steel bar into a liquid state.",
        "You pour the molten metal into your cannonball mould.",
        "The molten metal cools slowly to form 4 cannonballs.",
    ] {
        assert!(
            said(&two, from, line),
            "cannonyes: {:?}",
            &two.messages[from..]
        );
    }
    // Make 1: the pulse ends at tick 10, the second bar is kept.
    two.pump(Duration::from_secs(8)).await;
    assert_eq!(
        (amount(&two, 2), amount(&two, 2353)),
        (4, 1),
        "one bar made"
    );
    eprintln!("ammo mould: refused without Dwarf Cannon, four cannonballs with it");
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A save for BarbSpearListener at the Barbarian Village anvil 25349
/// (3082, 3411): Smithing 5, a hammer, two bronze bars and two logs, and
/// Otto's spear stage when given.
fn spear_save(players: &std::path::Path, name: &str, stage: Option<i32>) {
    let items = [
        (0, 2347, 1),
        (1, 2349, 1),
        (2, 2349, 1),
        (3, 1511, 1),
        (4, 1511, 1),
    ];
    write_save_with(players, "traceone", name, [3080, 3411, 0], &items, |save| {
        save["skills"][13]["static"] = Value::String("5".into());
        save["skills"][13]["dynamic"] = Value::String("5".into());
        if let Some(stage) = stage {
            // traceone's save has no attribute list of its own.
            if !save["attributes"].is_array() {
                save["attributes"] = serde_json::json!([]);
            }
            save["attributes"]
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!(
                    {"key": "barbtraining:spear", "type": "int", "value": stage.to_string()}
                ));
        }
    });
}

/// BarbSpearListener and BarbSpearPulse (world::skill_items::barb_spear):
/// refused before Otto's spear training begins; with its stage 1 the
/// one-option dialogue names "a Bronze Spear", "Make 1" makes one bronze
/// spear from a bar and a log, and the stage moves to 2 with the
/// original's dialogue.
async fn barb_spear_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    spear_save(&players, "spearnone", None);
    let mut one = enter(address, "spearnone").await;
    let from = one.texts.len();
    one.send(use_with_scenery(2349, 1, 25349, 3082, 3411)).await;
    let refusal = "You must begin the relevant section";
    one.until_pinging(Duration::from_secs(20), "the training refusal", |c| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(refusal))
    })
    .await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    spear_save(&players, "spearsmith", Some(1));
    let mut two = enter(address, "spearsmith").await;
    let from = two.texts.len();
    two.send(use_with_scenery(2349, 1, 25349, 3082, 3411)).await;
    two.until_pinging(Duration::from_secs(20), "the spear dialogue", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, p, t)| *p == (309 << 16 | 6) && t.contains("a Bronze Spear"))
    })
    .await;
    let from = two.messages.len();
    let texts = two.texts.len();
    two.send(continue_option(309, 6)).await;
    two.until_pinging(Duration::from_secs(30), "the bronze spear", |c| {
        count(c, 1237) == 1 && count(c, 2349) == 1 && count(c, 1511) == 1
    })
    .await;
    assert!(
        said(&two, from, "You make a Bronze spear."),
        "spearsmith: {:?}",
        &two.messages[from..]
    );
    let learned = "You feel you have learned more";
    two.until_pinging(Duration::from_secs(10), "Otto's next stage", |c| {
        c.texts[texts..].iter().any(|(_, _, t)| t.contains(learned))
    })
    .await;
    eprintln!("barb spear: refused before Otto's training, a bronze spear made at stage 1");
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The Ectofuntus (world::skill_items::ecto): BoneGrinderListener's "fill"
/// on the loader with bones and a pot held runs the whole cycle (the
/// hopper filled, the handle wound, the bin emptied into the pot) and the
/// grinder's "status" then finds the machine empty; EctoplasmFillPlugin
/// fills two buckets at the basement slime; PhasmatysZone's worship takes
/// a pot of bonemeal and a bucket of ectoplasm for 4x the bones' Prayer
/// experience, and refuses without ectoplasm.
async fn ectofuntus_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "ectogrind",
        [3659, 3524, 1],
        &[(0, 526, 1), (1, 1931, 1)],
    );
    let mut one = enter(address, "ectogrind").await;
    let from = one.messages.len();
    one.send(scenery_option1(LOADER, LOADER_AT[0], LOADER_AT[1]))
        .await;
    one.until_pinging(Duration::from_secs(40), "the bonemeal", |c| {
        count(c, 4255) == 1 && count(c, 526) == 0 && count(c, 1931) == 0
    })
    .await;
    for line in [
        "You fill the hopper with bones.",
        "You wind the handle.",
        "The bonemeal falls into the bin.",
    ] {
        assert!(
            said(&one, from, line),
            "ectogrind: {:?}",
            &one.messages[from..]
        );
    }
    one.until_pinging(Duration::from_secs(15), "the refill", |c| {
        said(c, from, "You have no bones to grind.")
    })
    .await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let from = one.messages.len();
    one.send(scenery_option2(GRINDER, GRINDER_AT[0], GRINDER_AT[1]))
        .await;
    one.until_pinging(Duration::from_secs(15), "the status", |c| {
        said(c, from, "There is nothing loaded into the machine.")
    })
    .await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    write_save(
        &players,
        "traceone",
        "ectoslime",
        SLIME_STAND,
        &[(0, 1925, 1), (1, 1925, 1)],
    );
    let mut two = enter(address, "ectoslime").await;
    let from = two.messages.len();
    two.send(use_with_scenery(1925, 0, SLIME, SLIME_AT[0], SLIME_AT[1]))
        .await;
    two.until_pinging(Duration::from_secs(30), "two buckets of ectoplasm", |c| {
        count(c, 4286) == 2 && count(c, 1925) == 0
    })
    .await;
    assert!(
        said(&two, from, "You fill the bucket with ectoplasm."),
        "ectoslime: {:?}",
        &two.messages[from..]
    );
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    write_save(
        &players,
        "traceone",
        "ectoworship",
        WORSHIP_STAND,
        &[(0, 4255, 1), (1, 4255, 1), (2, 4286, 1)],
    );
    let mut three = enter(address, "ectoworship").await;
    let from = three.messages.len();
    three
        .send(scenery_option1(
            ECTOFUNTUS,
            ECTOFUNTUS_AT[0],
            ECTOFUNTUS_AT[1],
        ))
        .await;
    three
        .until_pinging(Duration::from_secs(20), "the worship", |c| {
            count(c, 1925) == 1 && count(c, 1931) == 1 && count(c, 4255) == 1
        })
        .await;
    assert!(
        said(
            &three,
            from,
            "You put some ectoplasm and bonemeal into the Ectofuntus, and worship it."
        ),
        "ectoworship: {:?}",
        &three.messages[from..]
    );
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let texts = three.texts.len();
    three
        .send(scenery_option1(
            ECTOFUNTUS,
            ECTOFUNTUS_AT[0],
            ECTOFUNTUS_AT[1],
        ))
        .await;
    three
        .until_pinging(Duration::from_secs(20), "the refusal", |c| {
            c.texts[texts..]
                .iter()
                .any(|(_, _, t)| t.contains("You need ectoplasm to put into the Ectofuntus."))
        })
        .await;
    assert_eq!(count(&three, 4255), 1, "ectoworship keeps the bonemeal");
    eprintln!(
        "ectofuntus: bones ground, two buckets filled, one worship, refused without ectoplasm"
    );
    three.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

const LOADER: i32 = 11162;
const GRINDER: i32 = 11163;
const SLIME: i32 = 17116;
const ECTOFUNTUS: i32 = 5282;
const LOADER_AT: [i32; 2] = [3660, 3525];
const GRINDER_AT: [i32; 2] = [3659, 3525];
const SLIME_AT: [i32; 2] = [3676, 9885];
const SLIME_STAND: [i32; 3] = [3675, 9885, 0];
const ECTOFUNTUS_AT: [i32; 2] = [3658, 3518];
const WORSHIP_STAND: [i32; 3] = [3659, 3517, 0];

/// A save with the Prayer and Smithing levels set by hand.
fn shield_save(
    players: &std::path::Path,
    name: &str,
    at: [i32; 3],
    levels: (i32, i32),
    items: &[(i32, i32, i32)],
) {
    write_save_with(players, "traceone", name, at, items, |save| {
        for (skill, level) in [(5, levels.0), (13, levels.1)] {
            save["skills"][skill]["static"] = Value::String(level.to_string());
            save["skills"][skill]["dynamic"] = Value::String(level.to_string());
        }
    });
}

/// SpiritShieldBlessListener (world::skill_items::spirit_shield): a holy
/// elixir used on the Lumbridge church altar 36972 blesses the spirit shield
/// at Prayer 85; an arcane sigil used on the Varrock anvil 2783 is refused
/// without the levels, and with Prayer 90 and Smithing 85 "Yes" on the
/// options attaches it: the arcane spirit shield and its item dialogue.
async fn spirit_shield_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    shield_save(
        &players,
        "shieldbless",
        ALTAR_STAND,
        (85, 1),
        &[(0, 13754, 1), (1, 13734, 1)],
    );
    let mut one = enter(address, "shieldbless").await;
    let from = one.messages.len();
    one.send(use_with_scenery(13754, 0, 36972, ALTAR_AT[0], ALTAR_AT[1]))
        .await;
    one.until_pinging(Duration::from_secs(20), "the blessed shield", |c| {
        count(c, 13736) == 1 && count(c, 13754) == 0 && count(c, 13734) == 0
    })
    .await;
    assert!(
        said(
            &one,
            from,
            "You successfully bless the shield using the holy elixir."
        ),
        "shieldbless: {:?}",
        &one.messages[from..]
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    let items = [(0, 2347, 1), (1, 13746, 1), (2, 13736, 1)];
    shield_save(&players, "sigilweak", [3186, 3424, 0], (89, 85), &items);
    let mut two = enter(address, "sigilweak").await;
    let from = two.messages.len();
    two.send(use_with_scenery(13746, 1, 2783, 3188, 3424)).await;
    two.until_pinging(Duration::from_secs(20), "the level refusal", |c| {
        said(
            c,
            from,
            "You need a Prayer level of 90 and a Smithing level of 85 in order to attach the sigil.",
        )
    })
    .await;
    assert_eq!(count(&two, 13746), 1, "sigilweak keeps the sigil");
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    shield_save(&players, "sigilsmith", [3186, 3424, 0], (90, 85), &items);
    let mut three = enter(address, "sigilsmith").await;
    let texts = three.texts.len();
    three
        .send(use_with_scenery(13746, 1, 2783, 3188, 3424))
        .await;
    three
        .until_pinging(Duration::from_secs(20), "the options", |c| {
            c.texts[texts..]
                .iter()
                .any(|(_, _, t)| t.contains("Combine the two?"))
        })
        .await;
    let texts = three.texts.len();
    three.send(continue_option(228, 2)).await;
    three
        .until_pinging(Duration::from_secs(20), "the arcane spirit shield", |c| {
            count(c, 13738) == 1 && count(c, 13746) == 0 && count(c, 13736) == 0
        })
        .await;
    let line = "You successfully attach the arcane sigil to the blessed spirit shield.";
    three
        .until_pinging(Duration::from_secs(10), "the item dialogue", |c| {
            let joined: String = c.texts[texts..]
                .iter()
                .map(|(_, _, t)| t.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            joined.contains(line)
        })
        .await;
    eprintln!(
        "spirit shield: blessed at the altar, sigil refused without the levels, attached with them"
    );
    three.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

const ALTAR_AT: [i32; 2] = [3243, 3206];
const ALTAR_STAND: [i32; 3] = [3243, 3208, 0];

/// GhostDiscipleDialogue and TokenCollectOption
/// (world::skill_items::ghost): wearing the amulet of ghostspeak, with
/// three ecto charges in the save,
/// Talk-to on a ghost disciple (1686) by the Ectofuntus asks for the tokens
/// and Continue gives 15 ectotokens; then "Collect" (option 3) with none
/// left answers that none were earned. Without the amulet, Talk-to reaches
/// the dialogue through PhasmatysZone's ghost branch: the fountain and its
/// options, and "Collect" opens the same dialogue (the legacy NPC arrival's
/// zone check).
async fn ghost_disciple_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let (mut one, npc) = near_npc(
        address,
        saves,
        "ghosttokens",
        WORSHIP_STAND,
        &[],
        |save| {
            save["globalData"]["ectoCharges"] = Value::String("3".into());
            // The amulet of ghostspeak: without it PhasmatysZone takes
            // every option on a ghost (its branch is not ported).
            save["core_data"]["equipment"] = serde_json::json!([
                {"slot": "2", "id": "552", "amount": "1", "charge": "1000"}
            ]);
        },
        1686,
    )
    .await;
    converse(
        &mut one,
        npc,
        Press::Talk,
        "Can I have the tokens I have earned?",
        64,
    )
    .await;
    converse(
        &mut one,
        npc,
        Press::Next,
        "Certainly, mortal. Here's 15 ectotokens.",
        241,
    )
    .await;
    assert_eq!(amount(&one, 4278), 15, "ghosttokens: the ectotokens");
    let from = one.texts.len();
    one.send(continue_option(241, 5)).await;
    let line = "I'm sorry, but you haven't earned any.";
    npc_action_until(
        &mut one,
        "Collect's answer",
        |_| Some(npc),
        |index| npc_option(3, index),
        |c| c.texts[from..].iter().any(|(_, _, t)| t.contains(line)),
    )
    .await;
    assert_eq!(amount(&one, 4278), 15, "ghosttokens: no more tokens");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Without the amulet PhasmatysZone opens the disciple's dialogue itself.
    let (mut two, npc) = near_npc(
        address,
        saves,
        "ghostfount",
        WORSHIP_STAND,
        &[],
        |_| {},
        1686,
    )
    .await;
    converse(
        &mut two,
        npc,
        Press::Talk,
        "What is this strange fountain?",
        64,
    )
    .await;
    converse(
        &mut two,
        npc,
        Press::Next,
        "This is the Ectofuntus, the most marvellous creation",
        242,
    )
    .await;
    converse(
        &mut two,
        npc,
        Press::Next,
        "Where do I get ectoplasm from?",
        234,
    )
    .await;
    converse(
        &mut two,
        npc,
        Press::Pick("Thanks for your time."),
        "Thanks for your time.",
        64,
    )
    .await;
    // "Collect" without the amulet: the legacy NPC arrival's zone check
    // takes PhasmatysZone's ghost branch too (the dialogue, not the option).
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let from = two.texts.len();
    npc_action_until(
        &mut two,
        "Collect without the amulet",
        |_| Some(npc),
        |index| npc_option(3, index),
        |c| {
            c.texts[from..]
                .iter()
                .any(|(_, _, t)| t.contains("What is this strange fountain?"))
        },
    )
    .await;
    eprintln!(
        "ghost disciple: 15 tokens for three charges, none on Collect after, the fountain without the amulet (Talk-to and Collect)"
    );
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// CalquatKeg, HaySackOnSpear, WatermelonOnSack and OilFishingRodListener
/// (world::skill_items::withitem): a calquat fruit on a knife makes the
/// keg, a hay sack on a bronze spear the stabbed sack, which with a
/// watermelon (Farming 23) is the scarecrow and 25 Farming xp; blamish oil on
/// a fishing rod gives the oily rod and a vial on the pulse's second tick,
/// a thin snail ground with a sample bottle the slime on its fourth.
async fn withitem_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let items = [
        (0, 5980, 1),
        (1, 946, 1),
        (2, 6057, 1),
        (3, 1237, 1),
        (4, 5982, 1),
        (5, 1582, 1),
        (6, 307, 1),
        (7, 3363, 1),
        (8, 233, 1),
        (9, 3377, 1),
    ];
    write_save_with(
        &saves.join("players"),
        "traceone",
        "withitems",
        [3222, 3218, 0],
        &items,
        |save| {
            save["skills"][19]["static"] = Value::String("23".into());
            save["skills"][19]["dynamic"] = Value::String("23".into());
        },
    );
    let mut one = enter(address, "withitems").await;
    let slot = |c: &Client, id: i32| c.slot_of(93, id).unwrap_or_else(|| panic!("no item {id}"));
    let from = one.messages.len();
    let (a, b) = (slot(&one, 5980), slot(&one, 946));
    one.send(use_item_on_item(5980, a, 946, b)).await;
    one.until_pinging(Duration::from_secs(10), "the calquat keg", |c| {
        count(c, 5769) == 1 && count(c, 5980) == 0
    })
    .await;
    let (a, b) = (slot(&one, 6057), slot(&one, 1237));
    one.send(use_item_on_item(6057, a, 1237, b)).await;
    one.until_pinging(Duration::from_secs(10), "the stabbed hay sack", |c| {
        count(c, 6058) == 1 && count(c, 6057) == 0 && count(c, 1237) == 0
    })
    .await;
    let (a, b) = (slot(&one, 6058), slot(&one, 5982));
    one.send(use_item_on_item(6058, a, 5982, b)).await;
    one.until_pinging(Duration::from_secs(10), "the scarecrow", |c| {
        count(c, 6059) == 1 && count(c, 6058) == 0 && count(c, 5982) == 0
    })
    .await;
    let (a, b) = (slot(&one, 1582), slot(&one, 307));
    one.send(use_item_on_item(1582, a, 307, b)).await;
    one.until_pinging(Duration::from_secs(10), "the oily fishing rod", |c| {
        count(c, 1585) == 1 && count(c, 229) == 1 && count(c, 307) == 0
    })
    .await;
    let (a, b) = (slot(&one, 3363), slot(&one, 233));
    one.send(use_item_on_item(3363, a, 233, b)).await;
    one.until_pinging(Duration::from_secs(10), "the snail slime", |c| {
        count(c, 1581) == 1 && count(c, 3363) == 0 && count(c, 3377) == 0
    })
    .await;
    for line in [
        "You stab the hay sack with a bronze spear",
        "You stab the watermelon on top of the spear, finishing your scarecrow",
        "You rub the oil into the fishing rod.",
    ] {
        assert!(said(&one, from, line), "withitems: {line:?}");
    }
    eprintln!("withitem: calquat keg, stabbed sack, scarecrow, oily rod, snail slime");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// GodswordHiltAttachPlugin and GodswordDismantlePlugin
/// (world::skill_items::godsword): `hiltman` uses the Armadyl hilt on the
/// blade and gets the Armadyl godsword, dismantles it (its third option)
/// into the blade and hilt, then uses the blade on the hilt (the plugin is
/// keyed by the blade) for the godsword again.
async fn godsword_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    write_save(
        &saves.join("players"),
        "traceone",
        "hiltman",
        [3222, 3218, 0],
        &[(0, 11702, 1), (1, 11690, 1)],
    );
    let mut one = enter(address, "hiltman").await;
    one.until_pinging(Duration::from_secs(10), "the hilt", |c| {
        count(c, 11702) == 1
    })
    .await;
    let from = one.messages.len();
    one.send(use_item_on_item(11702, 0, 11690, 1)).await;
    one.until_pinging(Duration::from_secs(10), "the godsword", |c| {
        count(c, 11694) == 1 && count(c, 11702) == 0 && count(c, 11690) == 0
    })
    .await;
    let slot = one.slot_of(93, 11694).unwrap();
    one.send(item_option3(11694, slot)).await;
    one.until_pinging(Duration::from_secs(10), "the dismantled godsword", |c| {
        count(c, 11694) == 0 && count(c, 11702) == 1 && count(c, 11690) == 1
    })
    .await;
    let (blade, hilt) = (
        one.slot_of(93, 11690).unwrap(),
        one.slot_of(93, 11702).unwrap(),
    );
    one.send(use_item_on_item(11690, blade, 11702, hilt)).await;
    one.until_pinging(Duration::from_secs(10), "the godsword again", |c| {
        count(c, 11694) == 1 && count(c, 11702) == 0 && count(c, 11690) == 0
    })
    .await;
    for line in [
        "You attach the hilt to the blade and make an Armadyl godsword.",
        "You detach the hilt from the blade.",
    ] {
        assert!(said(&one, from, line), "hiltman: {line:?}");
    }
    eprintln!("hiltman: attached, dismantled and reattached the Armadyl godsword");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// FirelighterPlugin (world::skill_items::usewith): `lavaman` uses the red
/// firelighter on logs (red logs), then logs on the green firelighter
/// (green logs). LavaScalePlugin and AntifireMakePlugin are bound but not
/// played: the scale 14695, the shards 14768 and the extended antifires are
/// past this cache's item definitions, so `Container.parse` drops them from
/// a save (checked here: the scale in the save is not held) and nothing
/// gives them.
async fn lava_firelighter_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    write_save(
        &saves.join("players"),
        "traceone",
        "lavaman",
        [3222, 3218, 0],
        &[
            (0, 7329, 1),
            (1, 1511, 1),
            (2, 14695, 1),
            (3, 7330, 1),
            (4, 1511, 1),
        ],
    );
    let mut one = enter(address, "lavaman").await;
    one.until_pinging(Duration::from_secs(10), "the lighters", |c| {
        count(c, 7329) == 1 && count(c, 7330) == 1
    })
    .await;
    assert_eq!(
        count(&one, 14695),
        0,
        "lavaman: the lava scale is past the cache"
    );
    one.send(use_item_on_item(7329, 0, 1511, 1)).await;
    one.until_pinging(Duration::from_secs(10), "the red logs", |c| {
        count(c, 7404) == 1 && count(c, 7329) == 0 && count(c, 1511) == 1
    })
    .await;
    one.send(use_item_on_item(1511, 4, 7330, 3)).await;
    one.until_pinging(Duration::from_secs(10), "the green logs", |c| {
        count(c, 7405) == 1 && count(c, 7330) == 0 && count(c, 1511) == 0
    })
    .await;
    eprintln!("lavaman: red logs and green logs");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// PoisonedWeaponListeners (world::skill_items::withitem): `poisoner`
/// uses weapon poison on ten bronze arrows (five poisoned, the vial back,
/// "You poison the bronze arrow."), then the cleaning cloth on the
/// poisoned arrows (the five bronze arrows back).
async fn poison_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    write_save(
        &saves.join("players"),
        "traceone",
        "poisoner",
        [3222, 3218, 0],
        &[(0, 187, 1), (1, 882, 10), (2, 3188, 1)],
    );
    let mut one = enter(address, "poisoner").await;
    one.until_pinging(Duration::from_secs(10), "the poison", |c| {
        count(c, 187) == 1
    })
    .await;
    let from = one.messages.len();
    one.send(use_item_on_item(187, 0, 882, 1)).await;
    one.until_pinging(Duration::from_secs(10), "the poisoned arrows", |c| {
        amount(c, 883) == 5 && amount(c, 882) == 5 && count(c, 187) == 0 && count(c, 229) == 1
    })
    .await;
    assert!(
        said(&one, from, "You poison the bronze arrow."),
        "poisoner: the message"
    );
    let slot = one.slot_of(93, 883).unwrap();
    one.send(use_item_on_item(3188, 2, 883, slot)).await;
    one.until_pinging(Duration::from_secs(10), "the cleaned arrows", |c| {
        amount(c, 883) == 0 && amount(c, 882) == 10 && count(c, 3188) == 1
    })
    .await;
    eprintln!("poisoner: poisoned five bronze arrows and cleaned them");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// ImpJarCreatePlugin (world::skill_items::impjar): `impjarman` uses eight
/// anchovy paste on the sieve with a vial (anchovy oil), then the oil on
/// flowers (imp repellent in the oil's slot).
async fn imp_jar_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    write_save(
        &saves.join("players"),
        "traceone",
        "impjarman",
        [3222, 3218, 0],
        &[(0, 11266, 8), (1, 6097, 1), (2, 229, 1), (3, 2460, 1)],
    );
    let mut one = enter(address, "impjarman").await;
    one.until_pinging(Duration::from_secs(10), "the paste", |c| {
        amount(c, 11266) == 8
    })
    .await;
    let from = one.messages.len();
    one.send(use_item_on_item(11266, 0, 6097, 1)).await;
    one.until_pinging(Duration::from_secs(10), "the anchovy oil", |c| {
        count(c, 11264) == 1 && amount(c, 11266) == 0 && count(c, 229) == 0
    })
    .await;
    let oil = one.slot_of(93, 11264).unwrap();
    one.send(use_item_on_item(11264, oil, 2460, 3)).await;
    one.until_pinging(Duration::from_secs(10), "the imp repellent", |c| {
        c.containers.get(&93).and_then(|s| s.get(&oil)).map(|i| i.0) == Some(11262)
            && count(c, 2460) == 0
    })
    .await;
    assert!(
        said(
            &one,
            from,
            "You mix the flower petals with the anchovy oil to make a very strange-smelling concoction."
        ),
        "impjarman: the message"
    );
    eprintln!("impjarman: anchovy oil, then imp repellent");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// EctophialListener (world::global_items::items, bound by
/// world::live::ectophial): `ectorefill` uses the empty ectophial on the
/// Ectofuntus (the full ectophial and the message); `ectoempty` empties
/// the full one and is refused: Ghosts Ahoy has no quest class in the
/// original, so `hasRequirement(GHOSTS_AHOY)` never passes and the
/// ectophial stays held (the teleport script is the corpus's only).
async fn ectophial_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "ectorefill",
        WORSHIP_STAND,
        &[(0, 4252, 1)],
    );
    let mut one = enter(address, "ectorefill").await;
    one.until_pinging(Duration::from_secs(10), "the empty ectophial", |c| {
        count(c, 4252) == 1
    })
    .await;
    let from = one.messages.len();
    one.send(use_with_scenery(
        4252,
        0,
        ECTOFUNTUS,
        ECTOFUNTUS_AT[0],
        ECTOFUNTUS_AT[1],
    ))
    .await;
    one.until_pinging(Duration::from_secs(20), "the refilled ectophial", |c| {
        count(c, 4251) == 1 && count(c, 4252) == 0
    })
    .await;
    one.until_pinging(Duration::from_secs(10), "the refill message", |c| {
        said(c, from, "You refill the ectophial from the Ectofuntus.")
    })
    .await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    write_save(
        &players,
        "traceone",
        "ectoempty",
        [3222, 3218, 0],
        &[(0, 4251, 1)],
    );
    let mut two = enter(address, "ectoempty").await;
    two.until_pinging(Duration::from_secs(10), "the ectophial", |c| {
        count(c, 4251) == 1
    })
    .await;
    let from = two.messages.len();
    two.send(item_option1(4251, 0)).await;
    two.until_pinging(Duration::from_secs(10), "the Ghosts Ahoy refusal", |c| {
        said(
            c,
            from,
            "You need the pre-reqs for Ghosts Ahoy to access this.",
        )
    })
    .await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(count(&two, 4251), 1, "ectoempty keeps the ectophial");
    assert!(
        !said(
            &two,
            from,
            "You empty the ectoplasm onto the ground around your feet..."
        ),
        "ectoempty: not emptied"
    );
    eprintln!("ectophial: refilled at the Ectofuntus; emptying refused without Ghosts Ahoy");
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// DecantListener (world::creatures::decant, bound by
/// world::live::items::decant): `decanthand` uses an attack potion(2) on
/// another (an attack potion(4) and a vial, "four doses"); `decantbob` asks
/// Bob Barter (6524, the Grand Exchange; "Decant" is his fourth option) to
/// "decant" three attack
/// potion(1)s: one attack potion(3), two vials and his "There you go!";
/// `decantkeg` pours an ale keg into a beer glass and combines two kegs.
async fn decant_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "decanthand",
        [3222, 3218, 0],
        &[(0, 123, 1), (1, 123, 1)],
    );
    let mut one = enter(address, "decanthand").await;
    one.until_pinging(Duration::from_secs(10), "the potions", |c| {
        count(c, 123) == 2
    })
    .await;
    let from = one.messages.len();
    one.send(use_item_on_item(123, 0, 123, 1)).await;
    one.until_pinging(Duration::from_secs(10), "the combined potion", |c| {
        count(c, 2428) == 1 && count(c, 229) == 1 && count(c, 123) == 0
    })
    .await;
    one.until_pinging(Duration::from_secs(10), "the message", |c| {
        said(c, from, "You have combined the liquid into four doses.")
    })
    .await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    let (mut two, npc) = near_npc(
        address,
        saves,
        "decantbob",
        [3157, 3483, 0],
        &[(0, 125, 1), (1, 125, 1), (2, 125, 1)],
        |_| {},
        6524,
    )
    .await;
    let from = two.texts.len();
    npc_action_until(
        &mut two,
        "Bob's decant",
        |_| Some(npc),
        |index| npc_option(4, index),
        |c| {
            c.texts[from..]
                .iter()
                .any(|(_, _, t)| t.contains("There you go!"))
        },
    )
    .await;
    assert_eq!(count(&two, 121), 1, "decantbob: the attack potion(3)");
    assert_eq!(count(&two, 229), 2, "decantbob: the vials");
    assert_eq!(count(&two, 125), 0, "decantbob: the doses taken");
    eprintln!("decant: combined by hand, decanted by Bob Barter");
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // CalquatDecant through DecantListener: `decantkeg` pours an Asgarnian
    // ale keg(4) into a beer glass (an Asgarnian ale, the keg(3)), then
    // combines the keg(3) with a keg(1) (a keg(4), an empty calquat keg and
    // "You have combined the kegs into four pints.").
    write_save(
        &players,
        "traceone",
        "decantkeg",
        [3222, 3218, 0],
        &[(0, 5785, 1), (1, 1919, 1), (2, 5779, 1)],
    );
    let mut three = enter(address, "decantkeg").await;
    three
        .until_pinging(Duration::from_secs(10), "the kegs", |c| {
            count(c, 5785) == 1 && count(c, 1919) == 1 && count(c, 5779) == 1
        })
        .await;
    three.send(use_item_on_item(5785, 0, 1919, 1)).await;
    three
        .until_pinging(Duration::from_secs(10), "the poured ale", |c| {
            count(c, 1905) == 1 && count(c, 5783) == 1 && count(c, 1919) == 0 && count(c, 5785) == 0
        })
        .await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let from = three.messages.len();
    three.send(use_item_on_item(5783, 0, 5779, 2)).await;
    three
        .until_pinging(Duration::from_secs(10), "the combined kegs", |c| {
            count(c, 5785) == 1
                && count(c, 5769) == 1
                && count(c, 5783) == 0
                && count(c, 5779) == 0
                && said(c, from, "You have combined the kegs into four pints.")
        })
        .await;
    eprintln!("decant: poured a keg into a beer glass and combined two kegs");
    three.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// FruitCutting (world::skill_items::fruit): `fruitman` uses a pineapple on
/// the knife (interface 140 opens with "Slice the pineapple"), clicks its
/// slice line (child 2: the file's button 1) for four pineapple rings, uses
/// the knife on a lemon and dices it (child 3) into lemon chunks, then
/// chops the banana at once (no interface).
async fn fruit_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    write_save(
        &saves.join("players"),
        "traceone",
        "fruitman",
        [3222, 3218, 0],
        &[(0, 2114, 1), (1, 946, 1), (2, 2102, 1), (3, 1963, 1)],
    );
    let mut one = enter(address, "fruitman").await;
    one.until_pinging(Duration::from_secs(10), "the fruit", |c| {
        count(c, 2114) == 1
    })
    .await;
    let from = one.messages.len();
    let opened = one.opened.len();
    one.send(use_item_on_item(2114, 0, 946, 1)).await;
    one.until_pinging(Duration::from_secs(10), "interface 140", |c| {
        c.opened[opened..].iter().any(|(_, i)| *i == 140)
            && c.texts.iter().any(|(_, _, t)| t == "Slice the pineapple")
    })
    .await;
    one.send(continue_option(140, 2)).await;
    one.until_pinging(Duration::from_secs(10), "the pineapple rings", |c| {
        count(c, 2118) == 4 && count(c, 2114) == 0
    })
    .await;
    let opened = one.opened.len();
    let lemon = one.slot_of(93, 2102).unwrap();
    one.send(use_item_on_item(946, 1, 2102, lemon)).await;
    one.until_pinging(Duration::from_secs(10), "interface 140 again", |c| {
        c.opened[opened..].iter().any(|(_, i)| *i == 140)
            && c.texts.iter().any(|(_, _, t)| t == "Dice the lemon")
    })
    .await;
    one.send(continue_option(140, 3)).await;
    one.until_pinging(Duration::from_secs(10), "the lemon chunks", |c| {
        count(c, 2104) == 1 && count(c, 2102) == 0
    })
    .await;
    let banana = one.slot_of(93, 1963).unwrap();
    one.send(use_item_on_item(1963, banana, 946, 1)).await;
    one.until_pinging(Duration::from_secs(10), "the sliced banana", |c| {
        count(c, 3162) == 1 && count(c, 1963) == 0
    })
    .await;
    for line in [
        "You cut the pineapple into slices.",
        "You cut the lemon into chunks.",
        "You deftly chop the banana into slices.",
    ] {
        assert!(said(&one, from, line), "fruitman: {line:?}");
    }
    eprintln!("fruitman: pineapple rings, lemon chunks, sliced banana");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// BoltPouchListener and BoltPouchInterface (world::skill_items::bolt_pouch):
/// `pouchman` stores bronze bolts (bolts on the pouch) and iron bolts (the
/// pouch on the bolts) in the pouch's first two slots, opens it (interface
/// 433 with "Bronze bolts" and "Iron bolts"), wields the first slot (the
/// ammo slot holds the 20 bronze bolts), removes the second (the iron bolts
/// back), unwields the ammo, stores the bronze bolts again and destroys the
/// pouch: "Yes" on the destroy dialogue removes it and drops the stored
/// bolts on the ground.
async fn bolt_pouch_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    write_save(
        &saves.join("players"),
        "traceone",
        "pouchman",
        [3222, 3218, 0],
        &[(0, 9433, 1), (1, 877, 20), (2, 9140, 10)],
    );
    let mut one = enter(address, "pouchman").await;
    one.until_pinging(Duration::from_secs(10), "the bolts", |c| {
        amount(c, 877) == 20 && amount(c, 9140) == 10
    })
    .await;
    let from = one.messages.len();
    one.send(use_item_on_item(877, 1, 9433, 0)).await;
    one.until_pinging(Duration::from_secs(10), "the bronze bolts stored", |c| {
        amount(c, 877) == 0
    })
    .await;
    one.send(use_item_on_item(9433, 0, 9140, 2)).await;
    one.until_pinging(Duration::from_secs(10), "the iron bolts stored", |c| {
        amount(c, 9140) == 0
    })
    .await;
    let opened = one.opened.len();
    one.send(item_option1(9433, 0)).await;
    one.until_pinging(Duration::from_secs(10), "interface 433", |c| {
        c.opened[opened..].iter().any(|(_, i)| *i == 433)
            && c.texts.iter().any(|(_, _, t)| t == "Bronze bolts")
            && c.texts.iter().any(|(_, _, t)| t == "Iron bolts")
    })
    .await;
    one.send(if_button(155, 433, 3, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the bronze bolts wielded", |c| {
        c.containers.get(&94).and_then(|s| s.get(&13)) == Some(&(877, 20))
    })
    .await;
    one.send(if_button(155, 433, 8, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the iron bolts removed", |c| {
        amount(c, 9140) == 10
    })
    .await;
    one.send(if_button(155, 433, 19, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the ammo unwielded", |c| {
        amount(c, 877) == 20 && c.containers.get(&94).and_then(|s| s.get(&13)).is_none()
    })
    .await;
    for line in [
        "You store some bolts in your pouch.",
        "You wield some bolts from your bolt pouch.",
        "You remove all the bolts from the second slot of your bolt pouch.",
    ] {
        assert!(said(&one, from, line), "pouchman: {line:?}");
    }
    one.send(close_interface()).await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let bronze = one.slot_of(93, 877).unwrap();
    one.send(use_item_on_item(877, bronze, 9433, 0)).await;
    one.until_pinging(
        Duration::from_secs(10),
        "the bronze bolts stored again",
        |c| amount(c, 877) == 0,
    )
    .await;
    let opened = one.opened.len();
    one.send(item_option5(9433, 0)).await;
    one.until_pinging(Duration::from_secs(10), "the destroy dialogue", |c| {
        c.opened[opened..].iter().any(|(_, i)| *i == 94)
    })
    .await;
    one.send(continue_option(94, 3)).await;
    one.until_pinging(Duration::from_secs(10), "the pouch destroyed", |c| {
        count(c, 9433) == 0
    })
    .await;
    eprintln!("pouchman: stored, opened, wielded, removed, unwielded, destroyed");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// FurClothingInterface (world::skill_items::fur), opened by AsyffDialogue
/// (world::content::varrock::asyff_dialogue): `furman` asks Asyff for
/// hunting clothing (interface 477 opens with "Polar kebbit" and "Dashing
/// kebbit" green), buys a polar camo top (two furs and 20 coins), values
/// the spottier cape, fails to buy five tops for want of fur, and buys the
/// spottier cape (the Varrock diary's task 2, 2).
async fn fur_clothing_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    write_save(
        &saves.join("players"),
        "traceone",
        "furman",
        [3280, 3397, 0],
        &[
            (0, 995, 10000),
            (1, 10117, 1),
            (2, 10117, 1),
            (3, 10117, 1),
            (4, 10117, 1),
            (5, 10127, 1),
            (6, 10127, 1),
        ],
    );
    let mut one = enter(address, "furman").await;
    one.until_pinging(Duration::from_secs(10), "the furs", |c| {
        count(c, 10117) == 4 && count(c, 10127) == 2
    })
    .await;
    let from = one.messages.len();
    talk_to_any(&mut one, &[554], "Now you look like someone", 242).await;
    for (expect, chatbox) in [
        ("Err...what are you saying exactly?", 64),
        ("like to peruse my selection of garments.", 242),
        ("for interesting or unusual new materials.", 243),
        ("Can you make clothing suitable for hunting in?", 232),
    ] {
        converse(&mut one, 554, Press::Next, expect, chatbox).await;
    }
    let hunting = "Can you make clothing suitable for hunting in?";
    converse(
        &mut one,
        554,
        Press::Pick(hunting),
        "suitable for hunting?",
        64,
    )
    .await;
    let opened = one.opened.len();
    converse(
        &mut one,
        554,
        Press::Next,
        "<col=66ff33>Polar kebbit</col> ",
        477,
    )
    .await;
    one.until_pinging(Duration::from_secs(10), "interface 477", |c| {
        c.opened[opened..].iter().any(|(_, i)| *i == 477)
            && c.texts
                .iter()
                .any(|(_, _, t)| t == "<col=66ff33>Dashing kebbit</col> ")
    })
    .await;
    // Buy 1 (196) of slot 34, the polar camo top.
    one.send(if_button(196, 477, 26, 34)).await;
    one.until_pinging(Duration::from_secs(10), "the polar camo top bought", |c| {
        count(c, 10065) == 1
    })
    .await;
    assert_eq!(
        (count(&one, 10117), amount(&one, 995)),
        (2, 9980),
        "furman: the furs and coins after the top ({:?})",
        one.containers.get(&93)
    );
    // Value (155) of slot 357, the spottier cape.
    one.send(if_button(155, 477, 26, 357)).await;
    let value = "Spottier cape requires 2 dashing kebbit fur and costs 800 coins.";
    one.until_pinging(Duration::from_secs(10), "the cape's value", |c| {
        said(c, from, value)
    })
    .await;
    // Buy 5 (124) tops: ten furs needed, two held.
    let texts = one.texts.len();
    one.send(if_button(124, 477, 26, 34)).await;
    one.until_pinging(Duration::from_secs(10), "not enough fur", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, _, t)| t == "You don't have enough fur for that.")
    })
    .await;
    assert_eq!(count(&one, 10065), 1, "furman: no second top");
    one.send(close_interface()).await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    // The chatbox closed: open the interface again through Asyff and buy the cape.
    talk_to_any(&mut one, &[554], "Now you look like someone", 242).await;
    for (expect, chatbox) in [
        ("Err...what are you saying exactly?", 64),
        ("like to peruse my selection of garments.", 242),
        ("for interesting or unusual new materials.", 243),
        ("Can you make clothing suitable for hunting in?", 232),
    ] {
        converse(&mut one, 554, Press::Next, expect, chatbox).await;
    }
    converse(
        &mut one,
        554,
        Press::Pick(hunting),
        "suitable for hunting?",
        64,
    )
    .await;
    converse(
        &mut one,
        554,
        Press::Next,
        "<col=66ff33>Dashing kebbit</col> ",
        477,
    )
    .await;
    one.send(if_button(196, 477, 26, 357)).await;
    one.until_pinging(Duration::from_secs(10), "the spottier cape bought", |c| {
        count(c, 10071) == 1
    })
    .await;
    assert_eq!(
        (count(&one, 10127), amount(&one, 995)),
        (0, 9180),
        "furman: the furs and coins after the cape ({:?})",
        one.containers.get(&93)
    );
    eprintln!("furman: talked, opened 477, bought a top, valued, refused, bought the cape");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// ImpJarCreatePlugin's lamp oil still (world::skill_items::impjar), the
/// still's wrapper 5908 in Rimmington's chemist's house: `stillman` refines
/// swamp tar into lamp oil (varp 425 to 32), fills an oil lamp, refines imp
/// repellent (the vial back, varp 64) and turns a butterfly jar into an
/// impling jar (varp 0).
async fn imp_still_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    const STILL: (i32, i32, i32) = (5908, 2937, 3210);
    write_save(
        &saves.join("players"),
        "traceone",
        "stillman",
        [2937, 3209, 0],
        &[(0, 1939, 2), (1, 4525, 1), (2, 11262, 1), (3, 10012, 1)],
    );
    let mut one = enter(address, "stillman").await;
    one.until_pinging(Duration::from_secs(10), "the tar", |c| amount(c, 1939) == 2)
        .await;
    let from = one.messages.len();
    let (id, x, y) = STILL;
    one.send(use_with_scenery(1939, 0, id, x, y)).await;
    one.until_pinging(Duration::from_secs(30), "the lamp oil refined", |c| {
        amount(c, 1939) == 1 && said(c, from, "You refine some swamp tar into lamp oil.")
    })
    .await;
    one.send(use_with_scenery(4525, 1, id, x, y)).await;
    one.until_pinging(Duration::from_secs(20), "the lamp filled", |c| {
        c.containers.get(&93).and_then(|s| s.get(&1)).map(|i| i.0) == Some(4522)
    })
    .await;
    one.send(use_with_scenery(11262, 2, id, x, y)).await;
    one.until_pinging(Duration::from_secs(20), "the repellent refined", |c| {
        c.containers.get(&93).and_then(|s| s.get(&2)).map(|i| i.0) == Some(229)
    })
    .await;
    one.send(use_with_scenery(10012, 3, id, x, y)).await;
    one.until_pinging(Duration::from_secs(20), "the impling jar", |c| {
        c.containers.get(&93).and_then(|s| s.get(&3)).map(|i| i.0) == Some(11260)
    })
    .await;
    for line in [
        "You fill the item with oil.",
        "You refine some imp repellent.",
        "You turn the butterfly jar into an impling jar.",
    ] {
        assert!(said(&one, from, line), "stillman: {line:?}");
    }
    eprintln!("stillman: lamp oil, a filled lamp, refined repellent, an impling jar");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
