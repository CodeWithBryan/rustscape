//! Fist of Guthix's ladders and Reggie's rewards shop (`fistofguthix`,
//! docs/fist-of-guthix.md).
//!
//! A player with 400 Fist of Guthix tokens (12852) climbs down the ladder
//! north of Varrock (30204 at 3240,3575: SpecialLadders.FOG_ENTER to
//! 1675,5599), walks east and talks to Reggie (7601): "Can I see your shop?",
//! "Certainly!", and the rewards interface (732) opens. They value the
//! bronze gauntlets (155 on 732:75), buy one (196) and five (124) for 15
//! tokens each, then climb back up (30203 at 1673,5598: FOG_LEAVE to
//! 3242,3574).
use super::*;

const TOKENS: i32 = 12852;
const BRONZE_GAUNTLETS: i32 = 12985;

pub(super) async fn fist_of_guthix_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "fogone",
        [3242, 3574, 0],
        &[(0, TOKENS, 400)],
        |_| {},
    );
    let mut one = enter(address, "fogone").await;

    // Down the ladder: FogInteractionHandler's ClimbPulse, then
    // ClimbActionHandler.climbLadder("climb-down").
    one.send(scenery_option(1, 30204, 3240, 3575)).await;
    one.until_pinging(Duration::from_secs(20), "the climb down", |c| {
        c.position() == [1675, 5599, 0]
    })
    .await;
    eprintln!("fogone climbed down to the Fist of Guthix cave");

    // Reggie stands at 1697,5605, out of view from the ladder: walk east
    // until he is in view.
    one.send(actions::worldspace_walk(1694, 5604, false)).await;
    one.until_pinging(Duration::from_secs(30), "Reggie", |c| {
        !nearest_npcs(c, &[7601]).is_empty()
    })
    .await;
    let reggie = nearest_npcs(&one, &[7601])[0].0;
    let from = one.texts.len();
    one.send(npc_option1(reggie as i32)).await;
    one.until_pinging(Duration::from_secs(20), "Reggie's options", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, _, t)| t == "Can I see your shop?")
    })
    .await;
    let from = one.texts.len();
    let opened = one.opened.len();
    one.send(continue_option(228, 2)).await;
    one.until_pinging(Duration::from_secs(15), "Certainly!", |c| {
        c.texts[from..].iter().any(|(_, _, t)| t == "Certainly!")
    })
    .await;
    let frame = super::skill_items::continue_after(&one, "Certainly!");
    one.send(frame).await;
    one.until_pinging(Duration::from_secs(15), "the rewards interface", |c| {
        c.opened[opened..].iter().any(|(_, i)| *i == 732)
    })
    .await;
    eprintln!("fogone opened Reggie's rewards");

    let from = one.messages.len();
    one.send(if_button(155, 732, 75, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the value", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m.ends_with(": costs 15 tokens."))
    })
    .await;
    one.send(if_button(196, 732, 75, -1)).await;
    one.until_pinging(Duration::from_secs(10), "one pair bought", |c| {
        inventory_amount(c, BRONZE_GAUNTLETS) == 1 && inventory_amount(c, TOKENS) == 385
    })
    .await;
    one.send(if_button(124, 732, 75, -1)).await;
    one.until_pinging(Duration::from_secs(10), "five pairs bought", |c| {
        inventory_amount(c, BRONZE_GAUNTLETS) == 6 && inventory_amount(c, TOKENS) == 310
    })
    .await;
    eprintln!("fogone bought six bronze gauntlets for 90 tokens");
    one.send(close_interface()).await;
    one.pump(Duration::from_secs(1)).await;

    // Back up: FOG_LEAVE.
    one.send(scenery_option(1, 30203, 1673, 5598)).await;
    one.until_pinging(Duration::from_secs(20), "the climb up", |c| {
        c.position() == [3242, 3574, 0]
    })
    .await;
    eprintln!("fogone climbed back up");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

const IRIT_GLOVES: i32 = 12856;
const AIR_GLOVES: i32 = 12863;
const RUNE_ESSENCE: i32 = 1436;
const PURE_ESSENCE: i32 = 7936;
const AIR_RUNE: i32 = 556;

/// The Fist of Guthix gloves (`foggloves`, docs/fist-of-guthix.md): a player
/// in the air altar (2841,4829) wears air runecrafting gloves (12863) with 7
/// charges (Runecrafting 10, which wearing them needs) and carries irit gloves (12856, charge 1000), five rune essence
/// and five pure essence.
///
/// - Inspect on the irit gloves: FOGGlovesListener caps the charge at the
///   glove's maximum ("Irit gloves: 100 charge left.").
/// - Craft-rune: RuneCraftPulse binds the five rune essence and
///   `FOGGlovesManager.updateCharges(player, 5)` doubles the 25 experience
///   (50); the gloves keep 2 charges, which Inspect shows once they are
///   removed. Worn again, the second craft binds the pure essence: 2 - 5 <= 0
///   crumbles the gloves ("The charges in your gloves have been used up and
///   they crumble to dust.") and only 2 of the 5 charges add experience
///   (25 + 25 * 2 / 5 = 35).
pub(super) async fn fog_gloves_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let mut inventory = vec![(0, IRIT_GLOVES, 1)];
    inventory.extend((1..=5).map(|s| (s, RUNE_ESSENCE, 1)));
    inventory.extend((6..=10).map(|s| (s, PURE_ESSENCE, 1)));
    write_save_with(
        &players,
        "traceone",
        "foggloves",
        [2841, 4829, 0],
        &inventory,
        |save| {
            save["core_data"]["equipment"] = serde_json::json!([
                {"slot": "9", "id": AIR_GLOVES.to_string(), "amount": "1", "charge": "7"}
            ]);
            // Wearing the gloves needs Runecrafting 10 (one air rune per
            // essence below 11).
            save["skills"][20]["static"] = Value::String("10".into());
            save["skills"][20]["dynamic"] = Value::String("10".into());
        },
    );
    let mut one = enter(address, "foggloves").await;
    let runecrafting = |c: &Client| c.skills.get(&20).map(|s| s.1).unwrap_or(0);
    let worn = |c: &Client| c.containers.get(&94).and_then(|e| e.get(&9)).map(|i| i.0);
    assert_eq!(worn(&one), Some(AIR_GLOVES), "the air gloves are worn");
    let base = runecrafting(&one);
    one.pump(Duration::from_secs(2)).await;

    // Inspect (the gloves' third option) on the irit gloves.
    let inspect = |one: &Client, id: i32| {
        let slot = one.slot_of(93, id).expect("the gloves in the inventory");
        item_option3(id, slot)
    };
    let from = one.messages.len();
    let op = inspect(&one, IRIT_GLOVES);
    one.send(op).await;
    one.until_pinging(Duration::from_secs(10), "the irit gloves' charge", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "Irit gloves: 100 charge left.")
    })
    .await;
    eprintln!("foggloves: irit gloves inspected (100 charges)");

    // The first craft: five rune essence, five charges.
    one.send(scenery_option(1, 2478, 2843, 4833)).await;
    one.until_pinging(Duration::from_secs(30), "five air runes", |c| {
        inventory_amount(c, AIR_RUNE) == 5
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    assert_eq!(
        runecrafting(&one) - base,
        50,
        "the gloves double the experience"
    );
    assert_eq!(worn(&one), Some(AIR_GLOVES), "two charges left: still worn");
    one.pump(Duration::from_secs(3)).await;

    // Remove (IF_ACTION 81 on 387:28, the hands slot 9), inspect, wear.
    one.send(frame(
        81,
        &[&sa16(9), &be16(AIR_GLOVES), &be16(28), &be16(387)],
    ))
    .await;
    one.until_pinging(Duration::from_secs(10), "the gloves removed", |c| {
        c.slot_of(93, AIR_GLOVES).is_some()
    })
    .await;
    let from = one.messages.len();
    let op = inspect(&one, AIR_GLOVES);
    one.send(op).await;
    one.until_pinging(Duration::from_secs(10), "the air gloves' charge", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "Air runecrafting gloves: 2 charge left.")
    })
    .await;
    let slot = one.slot_of(93, AIR_GLOVES).unwrap();
    one.send(item_option2(AIR_GLOVES, slot)).await;
    one.until_pinging(Duration::from_secs(10), "the gloves worn again", |c| {
        worn(c) == Some(AIR_GLOVES)
    })
    .await;
    eprintln!("foggloves: 5 runes for 50 xp, the air gloves keep 2 charges");
    one.pump(Duration::from_secs(1)).await;

    // The second craft: the pure essence; the gloves crumble.
    let from = one.messages.len();
    one.send(scenery_option(1, 2478, 2843, 4833)).await;
    one.until_pinging(Duration::from_secs(30), "ten air runes", |c| {
        inventory_amount(c, AIR_RUNE) == 10
    })
    .await;
    one.until_pinging(Duration::from_secs(10), "the crumble", |c| {
        c.messages[from..].iter().any(|(_, m)| {
            m.contains("The charges in your gloves have been used up and they crumble to dust.")
        })
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    assert_eq!(worn(&one), None, "the gloves crumbled");
    assert_eq!(
        one.slot_of(93, AIR_GLOVES),
        None,
        "and are not in the inventory"
    );
    assert_eq!(
        runecrafting(&one) - base,
        85,
        "only the last 2 charges add experience (25 + 10)"
    );
    eprintln!("foggloves: the air gloves crumbled on the second craft (35 xp)");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
