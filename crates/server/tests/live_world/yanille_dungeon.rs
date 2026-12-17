//! The Yanille Agility Dungeon (`yanilledungeon`, docs/agility.md):
//! YanilleAgilityDungeonListeners played through the live binding.
use super::*;

/// The messages since `from` include `text`.
fn said(c: &Client, from: usize, text: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == text)
}

async fn logout(mut c: Client) {
    c.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(1)).await;
}

/// `yanladder` climbs down the ladder 1728 to (2620, 9565). `yanrubble`
/// (agility 66) is refused the rubble 2318 ("at least 67"); `yanrubble2`
/// (agility 67) climbs down it to (2617, 9572) ("You climb down the pile
/// of rubble..."). `yanledge` (agility 99) walks across the ledge 2303 to
/// (2580, 9520), or, on the rare failure, lands at (2572, 9570).
/// `yanchest` (a sinister key) opens the chest 377: the key is used up,
/// the six herb stacks arrive one by one ("You unlock the chest with your
/// key...") and the opened chest 378 says "The chest is empty." when
/// searched.
pub(super) async fn yanille_dungeon_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    write_spell_save(&players, "yanladder", [2620, 9496, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "yanladder", 0).await;
    c.send(scenery_option(1, 1728, 2620, 9497)).await;
    c.until_pinging(Duration::from_secs(20), "down the ladder", |c| {
        c.position() == [2620, 9565, 0]
    })
    .await;
    eprintln!("yanladder climbed down the ladder");
    logout(c).await;

    write_spell_save(
        &players,
        "yanrubble",
        [2615, 9503, 0],
        &[],
        &[(16, 66)],
        |_| {},
    );
    let mut c = enter_welcomed(address, "yanrubble", 0).await;
    let from = c.texts.len();
    c.send(scenery_option(1, 2318, 2615, 9504)).await;
    tutor_says(&mut c, from, "at least 67").await;
    assert_eq!(c.position(), [2615, 9503, 0], "refused below 67");
    logout(c).await;
    write_spell_save(
        &players,
        "yanrubble2",
        [2615, 9503, 0],
        &[],
        &[(16, 67)],
        |_| {},
    );
    let mut c = enter_welcomed(address, "yanrubble2", 0).await;
    let m = c.messages.len();
    c.send(scenery_option(1, 2318, 2615, 9504)).await;
    c.until_pinging(Duration::from_secs(20), "down the rubble", |c| {
        c.position() == [2617, 9572, 0]
    })
    .await;
    assert!(said(&c, m, "You climb down the pile of rubble..."));
    eprintln!("yanrubble2 climbed down the rubble");
    logout(c).await;

    write_spell_save(
        &players,
        "yanledge",
        [2580, 9512, 0],
        &[],
        &[(16, 99)],
        |_| {},
    );
    let mut c = enter_welcomed(address, "yanledge", 0).await;
    c.send(scenery_option(1, 2303, 2580, 9513)).await;
    c.until_pinging(Duration::from_secs(40), "across the ledge", |c| {
        [[2580, 9520, 0], [2572, 9570, 0]].contains(&c.position())
    })
    .await;
    eprintln!("yanledge crossed the ledge to {:?}", c.position());
    logout(c).await;

    write_spell_save(
        &players,
        "yanchest",
        [2562, 9507, 0],
        &[(0, 993, 1)],
        &[],
        |_| {},
    );
    let mut c = enter_welcomed(address, "yanchest", 1).await;
    let m = c.messages.len();
    c.send(scenery_option(1, 377, 2561, 9507)).await;
    c.until_pinging(Duration::from_secs(20), "the herbs", |c| {
        inventory_amount(c, 219) == 1
    })
    .await;
    assert!(said(&c, m, "You unlock the chest with your key..."));
    assert_eq!(inventory_amount(&c, 993), 0, "the key used up");
    assert_eq!(inventory_amount(&c, 205), 2, "two of the first herb");
    assert_eq!(inventory_amount(&c, 207), 3, "three of the second herb");
    let m = c.messages.len();
    c.send(scenery_option(2, 378, 2561, 9507)).await;
    c.until_pinging(Duration::from_secs(10), "the empty chest", |c| {
        said(c, m, "The chest is empty.")
    })
    .await;
    eprintln!("yanchest opened the sinister chest");
    logout(c).await;
}
