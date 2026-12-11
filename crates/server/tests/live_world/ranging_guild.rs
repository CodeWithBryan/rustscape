//! The Ranging Guild (`rangingguild`, docs/ranging-guild.md): the archery
//! competition from the judge's entry fee through ten shots at the targets
//! to the tickets, the ticket exchange, the tower ladder's warning and the
//! armour salesman's and leather worker's dialogues.
use super::*;

/// The competition judge (693) and the ticket merchant (694).
const JUDGE: i32 = 693;
const MERCHANT: i32 = 694;
/// A target (2513) of the competition.
const TARGET: [i32; 2] = [2681, 3425];

fn ranger(save: &mut Value) {
    // Ranged 99; a shortbow (841) worn and 20 bronze arrows (882) in the
    // ammunition slot.
    save["skills"][4]["static"] = Value::String("99".into());
    save["skills"][4]["dynamic"] = Value::String("99".into());
    save["core_data"]["equipment"] = serde_json::json!([
        {"slot": "3", "id": "841", "amount": "1", "charge": "1000"},
        {"slot": "13", "id": "882", "amount": "20", "charge": "1000"}
    ]);
    // The experience stays low: an unfinished tutorial caps it at 175.
    save["skills"][4]["experience"] = Value::String("0".into());
}

/// The judge's text since `from`, joined over a wrapped chatbox.
fn judge_said(c: &Client, from: usize, what: &str) -> bool {
    c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
}

pub(super) async fn ranging_guild_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    // The entry fee: 200 coins for 10 bronze arrows and ten targets.
    let (mut one, judge) = near_npc_of(
        address,
        saves,
        "rgarcher",
        [2673, 3418, 0],
        &[(0, 995, 1000)],
        ranger,
        &[JUDGE],
    )
    .await;
    let from = one.texts.len();
    npc_action_until(
        &mut one,
        "the judge's invitation",
        |_| Some(judge),
        npc_option1,
        |c| judge_said(c, from, "would you like to take part"),
    )
    .await;
    tutor_continue(&mut one, "What are the rules?").await;
    tutor_choose(
        &mut one,
        "Sure, I'll give it a go.",
        "Sure, I'll give it a go.",
    )
    .await;
    tutor_continue(&mut one, "Great! That will be 200 coins").await;
    let messages = one.messages.len();
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    one.send(continue_option(last >> 16, 5)).await;
    one.until(Duration::from_secs(15), "the fee paid", |c| {
        c.messages[messages..]
            .iter()
            .any(|(_, m)| m == "You pay the judge and he gives you 10 bronze arrows.")
            && tutor_held(c, 995) == 800
            && tutor_held(c, 882) == 10
    })
    .await;
    eprintln!("rgarcher paid the judge");

    // Ten shots: each opens the score interface (325) with its line.
    let lines = [
        "Bulls-Eye!",
        "Hit Yellow!",
        "Hit Red!",
        "Hit Blue!",
        "Hit Black!",
        "Missed!",
    ];
    let shots = |c: &Client| {
        c.texts
            .iter()
            .filter(|(_, p, t)| *p == ((325 << 16) | 32) && lines.contains(&t.as_str()))
            .count()
    };
    let xp = |c: &Client| c.skills.get(&4).map_or(0, |(_, e)| *e);
    let before = xp(&one);
    for shot in 1..=10 {
        one.send(scenery_option(1, 2513, TARGET[0], TARGET[1]))
            .await;
        one.until(Duration::from_secs(20), "a shot at the target", |c| {
            shots(c) >= shot
        })
        .await;
        one.pump(Duration::from_millis(1800)).await;
    }
    assert!(one.opened.iter().any(|(_, id)| *id == 325), "the score");
    assert!(xp(&one) > before, "Ranged experience from the shots");
    // An eleventh is refused: the competition is over.
    let from = one.texts.len();
    one.send(scenery_option(1, 2513, TARGET[0], TARGET[1]))
        .await;
    one.until(Duration::from_secs(15), "the judge's refusal", |c| {
        judge_said(c, from, "you may only use the targets for the")
    })
    .await;
    eprintln!("rgarcher shot ten arrows");

    // The reward: a ticket for every ten points.
    let from = one.texts.len();
    npc_action_until(
        &mut one,
        "the judge's score",
        |c| nearest_npcs(c, &[JUDGE]).first().map(|(i, _)| *i as i32),
        npc_option1,
        |c| judge_said(c, from, "Well done. Your score is:"),
    )
    .await;
    let score: i32 = one.texts[from..]
        .iter()
        .find_map(|(_, _, t)| {
            t.split("Your score is: ")
                .nth(1)
                .and_then(|s| s.split('.').next())
                .and_then(|s| s.parse().ok())
        })
        .expect("the score");
    one.until(Duration::from_secs(10), "the tickets", |c| {
        tutor_held(c, 1464) == score / 10
    })
    .await;
    assert!(score >= 300, "Ranged 99 scores at least 30 a shot: {score}");
    eprintln!("rgarcher scored {score}: {} tickets", score / 10);
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The ticket exchange (694's Trade): a shop that takes tickets.
    let (mut trader, merchant) = near_npc_of(
        address,
        saves,
        "rgtickets",
        [2660, 3430, 0],
        &[(0, 1464, 500)],
        |_| {},
        &[MERCHANT],
    )
    .await;
    let opened = trader.opened.len();
    npc_action_until(
        &mut trader,
        "the ticket exchange",
        |_| Some(merchant),
        // The Ticket Merchant's only option, "Trade", is its first.
        npc_option1,
        |c| c.opened[opened..].iter().any(|(_, id)| *id == 620),
    )
    .await;
    trader.send(if_button(196, 620, 23, 0)).await;
    trader
        .until(Duration::from_secs(10), "a bought item", |c| {
            tutor_held(c, 1464) < 500 && c.slot_of(93, 47).is_some()
        })
        .await;
    eprintln!(
        "rgtickets bought from the exchange for {} tickets",
        500 - tutor_held(&trader, 1464)
    );
    trader.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The tower ladder: its warning (564), then the climb to the top.
    write_save_with(
        &saves.join("players"),
        "traceone",
        "rgtower",
        [2669, 3428, 0],
        &[],
        |_| {},
    );
    let mut tower = enter(address, "rgtower").await;
    let opened = tower.opened.len();
    tower.send(scenery_option(1, 2511, 2668, 3428)).await;
    tower
        .until(Duration::from_secs(15), "the warning", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 564)
        })
        .await;
    tower.send(button(564, 17)).await;
    tower
        .until(Duration::from_secs(15), "the tower's top", |c| {
            // The client's plane comes from the player update (a teleport
            // within the region sends no rebuild).
            c.position()[..2] == [2668, 3427] && c.players.plane == 2
        })
        .await;
    eprintln!("rgtower climbed the tower");
    tower.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The armour salesman's shop and the leather worker's tanning.
    let (mut buyer, aaron) = near_npc_of(
        address,
        saves,
        "rgbuyer",
        [2671, 3432, 0],
        &[],
        |_| {},
        &[682],
    )
    .await;
    let from = buyer.texts.len();
    npc_action_until(
        &mut buyer,
        "Aaron's greeting",
        |_| Some(aaron),
        npc_option1,
        |c| judge_said(c, from, "Good day to you."),
    )
    .await;
    tutor_continue(&mut buyer, "And to you. Can I help you?").await;
    tutor_continue(&mut buyer, "I'd like to see what you sell.").await;
    tutor_choose(
        &mut buyer,
        "I'd like to see what you sell.",
        "I'd like to see what you sell.",
    )
    .await;
    tutor_continue(&mut buyer, "Indeed, cast your eyes on my wares").await;
    let opened = buyer.opened.len();
    let last = buyer.texts.last().map_or(0, |(_, p, _)| *p);
    buyer.send(continue_option(last >> 16, 5)).await;
    buyer
        .until(Duration::from_secs(10), "Aaron's shop", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 620)
        })
        .await;
    eprintln!("rgbuyer opened Aaron's Archery Appendages");
    buyer.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    let (mut tanner, worker) = near_npc_of(
        address,
        saves,
        "rgtanner",
        [2678, 3432, 0],
        &[],
        |_| {},
        &[680],
    )
    .await;
    let from = tanner.texts.len();
    npc_action_until(
        &mut tanner,
        "the leather worker",
        |_| Some(worker),
        npc_option1,
        |c| judge_said(c, from, "Hello."),
    )
    .await;
    tutor_continue(&mut tanner, "Can I help you?").await;
    tutor_continue(&mut tanner, "What do you do here?").await;
    tutor_choose(&mut tanner, "What do you do here?", "What do you do here?").await;
    tutor_continue(&mut tanner, "Well, I can cure plain cowhides").await;
    tutor_continue(&mut tanner, "I work with ordinary, hard or dragonhide").await;
    let opened = tanner.opened.len();
    let last = tanner.texts.last().map_or(0, |(_, p, _)| *p);
    tanner.send(continue_option(last >> 16, 5)).await;
    tanner
        .until(Duration::from_secs(10), "the tanning interface", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 324)
        })
        .await;
    eprintln!("rgtanner opened the tanning interface");
    tanner.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
