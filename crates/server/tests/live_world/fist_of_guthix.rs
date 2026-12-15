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
