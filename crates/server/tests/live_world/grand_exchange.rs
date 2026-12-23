//! The Grand Exchange (`grandexchange`, docs/grand-exchange.md): two players
//! trade nature runes through the exchange at the Varrock clerks.
//!
//! `geseller` opens the exchange with a clerk's "Exchange" option, puts its
//! runes up for sale at the guide price and confirms; `gebuyer` opens it
//! too, searches for the runes (the GESetOfferItem packet), adds ten to the
//! default quantity of one (eleven), raises the price 5% over the guide price
//! and confirms. The worker matches the two offers: the buyer collects
//! eleven runes, the seller collects the coins.
use super::*;

/// Nature rune.
const RUNE: i32 = 561;
/// The buyer's quantity: the offer's default one plus "+10" (164).
const BOUGHT: i32 = 11;
/// The clerk north of the desk (6528, at 3165,3491 facing north).
const CLERK: i32 = 6528;

fn clerk(c: &Client) -> Option<i32> {
    c.npcs
        .actors
        .iter()
        .find(|(_, n)| n.type_id == CLERK)
        .map(|(i, _)| *i as i32)
}

/// The clerk's "Exchange" (its third option slot: 2 is empty), until 105 opens.
async fn open_exchange(c: &mut Client) {
    c.until(Duration::from_secs(15), "the clerk", |c| clerk(c).is_some())
        .await;
    let opened = c.opened.len();
    npc_action_until(
        c,
        "the exchange interface",
        clerk,
        |index| npc_option(3, index),
        |c| c.opened[opened..].iter().any(|(_, id)| *id == 105),
    )
    .await;
}

/// A button of the exchange (105) with the first menu option.
fn market(child: i32) -> Frame {
    if_button(155, 105, child, -1)
}

pub(super) async fn grand_exchange_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "geseller",
        [3165, 3493, 0],
        &[(0, RUNE, 100)],
    );
    write_save(
        &players,
        "traceone",
        "gebuyer",
        [3166, 3493, 0],
        &[(0, 995, 100_000)],
    );
    let (code, seller) = Client::login(address, "geseller").await;
    assert_eq!(code, 2, "geseller's login");
    let mut seller = seller.unwrap();
    seller
        .until(Duration::from_secs(10), "geseller's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;

    // The seller: Exchange, sell slot 0, offer the runes, confirm.
    open_exchange(&mut seller).await;
    let opened = seller.opened.len();
    seller.send(market(31)).await;
    seller
        .until(Duration::from_secs(10), "the sell side (107)", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 107)
        })
        .await;
    seller.send(if_button(155, 107, 18, 0)).await;
    seller.pump(Duration::from_millis(1300)).await;
    seller.send(market(190)).await;
    seller
        .until(Duration::from_secs(10), "the runes on offer", |c| {
            inventory_amount(c, RUNE) == 0
        })
        .await;
    eprintln!("geseller: 100 nature runes on offer");

    // The buyer: Exchange, buy slot 0, the item search, +10 (eleven), +5%, confirm.
    let (code, buyer) = Client::login(address, "gebuyer").await;
    assert_eq!(code, 2, "gebuyer's login");
    let mut buyer = buyer.unwrap();
    buyer
        .until(Duration::from_secs(10), "gebuyer's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    open_exchange(&mut buyer).await;
    let opened = buyer.opened.len();
    buyer.send(market(30)).await;
    buyer
        .until(Duration::from_secs(10), "the item search (389)", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 389)
        })
        .await;
    buyer.send(frame(111, &[&be16(RUNE)])).await;
    buyer.pump(Duration::from_millis(1300)).await;
    buyer.send(market(164)).await;
    buyer.pump(Duration::from_millis(700)).await;
    buyer.send(market(183)).await;
    buyer.pump(Duration::from_millis(700)).await;
    let coins = inventory_amount(&buyer, 995);
    buyer.send(market(190)).await;
    buyer
        .until(Duration::from_secs(10), "the coins on offer", |c| {
            inventory_amount(c, 995) < coins
        })
        .await;
    let offered = coins - inventory_amount(&buyer, 995);
    eprintln!("gebuyer: {offered} coins offered for eleven nature runes");

    // The buyer collects the runes and the change (slot 0's view, then the
    // two withdraw boxes).
    buyer.send(market(18)).await;
    buyer.pump(Duration::from_millis(1300)).await;
    buyer.send(market(209)).await;
    buyer.pump(Duration::from_millis(1300)).await;
    buyer.send(market(211)).await;
    buyer
        .until(Duration::from_secs(10), "eleven runes collected", |c| {
            inventory_amount(c, RUNE) == BOUGHT
        })
        .await;
    buyer.pump(Duration::from_millis(1300)).await;
    let paid = coins - inventory_amount(&buyer, 995);
    assert!(paid > 0 && paid <= offered, "paid {paid} of {offered}");

    // The seller collects the coins for eleven runes.
    seller.send(market(18)).await;
    seller.pump(Duration::from_millis(1300)).await;
    seller.send(market(209)).await;
    seller.pump(Duration::from_millis(1300)).await;
    seller.send(market(211)).await;
    seller
        .until(Duration::from_secs(10), "the seller's coins", |c| {
            inventory_amount(c, 995) > 0
        })
        .await;
    let earned = inventory_amount(&seller, 995);
    eprintln!(
        "grand exchange: gebuyer paid {paid} coins for eleven nature runes, geseller collected {earned}"
    );
    assert_eq!(earned, paid, "the seller is paid what the buyer paid");
    seller.send(close_interface()).await;
    buyer.send(close_interface()).await;
    seller.pump(Duration::from_secs(1)).await;
    seller.writer.close(1000, "logout").await.unwrap();
    buyer.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
