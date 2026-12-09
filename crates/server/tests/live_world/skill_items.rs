//! The skill-side item content (`skillitems`): each part plays one ported
//! handler as a player would, from a saved character.
use super::*;

/// Every part, in order (`RS09_LIVE_SCENARIOS=skillitems`).
pub(super) async fn skill_items_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    bird_nest_part(address, saves).await;
    pickaxe_granite_part(address, saves).await;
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
