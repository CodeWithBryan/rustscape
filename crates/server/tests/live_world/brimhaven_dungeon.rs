//! The Brimhaven Dungeon (`brimdungeon`, docs/agility.md):
//! BrimhavenDungeonListeners and BrimhavenUtils played through the live
//! binding.
use super::*;

/// The messages since `from` include `text`.
fn said(c: &Client, from: usize, text: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == text)
}

async fn logout(mut c: Client) {
    c.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(1)).await;
}

/// `brimfee` (1000 coins) uses Saniboch's "Pay" (BrimhavenDungeonListeners'
/// own "pay": his dialogue at stage 10), pays the 875 coins, enters the
/// dungeon 5083 (to 2713, 9564), leaves by the exit 5084 (to 2745, 3152) and,
/// the fee used up, is refused at the entrance ("You can't go in there
/// without paying!"). Inside, `brimvines` (woodcutting 10, a bronze axe)
/// chops the vine 5103 and walks through it; `brimstones` (agility 12)
/// jumps the stepping stones 5110 to the far side; `brimstairs` walks up
/// the stairs 5094 to (2643, 9594, 2); `brimlogs` (agility 29) is refused
/// the log 5088, then (agility 30) walks across it to (2687, 9506).
pub(super) async fn brimhaven_dungeon_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    write_spell_save(
        &players,
        "brimfee",
        [2745, 3152, 0],
        &[(0, 995, 1000)],
        &[],
        |_| {},
    );
    let mut c = enter_welcomed(address, "brimfee", 1).await;
    let index = nearest_npcs(&c, &[1595])
        .first()
        .map(|n| n.0 as i32)
        .expect("Saniboch in view");
    let from = c.texts.len();
    c.send(npc_option3(index)).await;
    tutor_says(&mut c, from, "875").await;
    tutor_continue(&mut c, "Ok, here's 875 coins.").await;
    tutor_choose(&mut c, "Ok, here's 875 coins.", "Ok, here's 875 coins.").await;
    tutor_continue(&mut c, "You give Saniboch 875 coins.").await;
    tutor_continue(&mut c, "Many thanks.").await;
    assert_eq!(inventory_amount(&c, 995), 125, "the fee paid");
    eprintln!("brimfee paid Saniboch");
    c.send(continue_option(c.texts.last().unwrap().1 >> 16, 5))
        .await;
    c.pump(Duration::from_millis(1200)).await;
    c.send(scenery_option(1, 5083, 2743, 3153)).await;
    c.until_pinging(Duration::from_secs(20), "into the dungeon", |c| {
        c.position() == [2713, 9564, 0]
    })
    .await;
    eprintln!("brimfee entered the dungeon");
    c.pump(Duration::from_millis(1500)).await;
    c.send(scenery_option(1, 5084, 2714, 9564)).await;
    c.until_pinging(Duration::from_secs(20), "out of the dungeon", |c| {
        c.position() == [2745, 3152, 0]
    })
    .await;
    eprintln!("brimfee left the dungeon");
    c.pump(Duration::from_millis(1500)).await;
    let from = c.texts.len();
    c.send(scenery_option(1, 5083, 2743, 3153)).await;
    tutor_says(&mut c, from, "You can't go in there without paying!").await;
    assert!(c.position()[1] < 4000, "refused without the fee");
    eprintln!("brimfee was refused without a second fee");
    logout(c).await;

    write_spell_save(
        &players,
        "brimvines",
        [2691, 9564, 0],
        &[(0, 1351, 1)],
        &[(8, 10)],
        |_| {},
    );
    let mut c = enter_welcomed(address, "brimvines", 1).await;
    c.send(scenery_option(1, 5103, 2690, 9564)).await;
    c.until_pinging(Duration::from_secs(20), "through the vine", |c| {
        c.position() == [2689, 9564, 0]
    })
    .await;
    eprintln!("brimvines chopped through the vine");
    logout(c).await;

    write_spell_save(
        &players,
        "brimstones",
        [2649, 9562, 0],
        &[],
        &[(16, 12)],
        |_| {},
    );
    let mut c = enter_welcomed(address, "brimstones", 0).await;
    c.send(scenery_option(1, 5110, 2649, 9561)).await;
    c.until_pinging(Duration::from_secs(40), "across the stones", |c| {
        c.position() == [2647, 9557, 0]
    })
    .await;
    eprintln!("brimstones jumped the stepping stones");
    logout(c).await;

    write_spell_save(&players, "brimstairs", [2648, 9591, 0], &[], &[], |_| {});
    let mut c = enter_welcomed(address, "brimstairs", 0).await;
    c.send(scenery_option(1, 5094, 2648, 9592)).await;
    c.until_pinging(Duration::from_secs(20), "up the stairs", |c| {
        let at = c.position();
        [at[0], at[1], c.players.plane] == [2643, 9594, 2]
    })
    .await;
    eprintln!("brimstairs walked up the stairs");
    logout(c).await;

    write_spell_save(
        &players,
        "brimlogs",
        [2682, 9506, 0],
        &[],
        &[(16, 29)],
        |_| {},
    );
    let mut c = enter_welcomed(address, "brimlogs", 0).await;
    let m = c.messages.len();
    c.send(scenery_option(1, 5088, 2683, 9506)).await;
    c.until_pinging(Duration::from_secs(20), "the log refused", |c| {
        said(c, m, "You need an agility level of 30 to cross this.")
    })
    .await;
    logout(c).await;
    write_spell_save(
        &players,
        "brimlogs2",
        [2682, 9506, 0],
        &[],
        &[(16, 30)],
        |_| {},
    );
    let mut c = enter_welcomed(address, "brimlogs2", 0).await;
    c.send(scenery_option(1, 5088, 2683, 9506)).await;
    c.until_pinging(Duration::from_secs(20), "across the log", |c| {
        c.position() == [2687, 9506, 0]
    })
    .await;
    eprintln!("brimlogs walked across the log");
    logout(c).await;
}
