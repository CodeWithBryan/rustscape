//! The canoes along the River Lum (`canoe`, docs/canoe.md): CanoeListener
//! played through the live binding.
use super::*;

/// The messages since `from` include `text`.
fn said(c: &Client, from: usize, text: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == text)
}

/// The interfaces opened since `from` include `id`.
fn opened(c: &Client, from: usize, id: i32) -> bool {
    c.opened.iter().any(|&(n, i)| n >= from && i == id)
}

async fn logout(mut c: Client) {
    c.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(1)).await;
}

/// The Lumbridge canoe station (the wrapper scenery the client clicks).
const LUMBRIDGE_STATION: (i32, i32, i32) = (12163, 3241, 3235);

/// `canoenoaxe` (no axe) is refused the Lumbridge station's chop-down
/// ("You do not have an axe..."). `canoeone` (Woodcutting 99, a bronze
/// axe) builds and rides a log canoe: chop-down (the station's varbit
/// changes and the tree falls), shape-canoe opens the shaping interface 52,
/// its log button rolls the shaping pulse until it succeeds (30 Woodcutting
/// experience), float log pushes it in, paddle log opens the station map
/// 53, and its Champions' Guild button runs the ride: the travel
/// interface 758, then the player stands at (3199, 3344) with "You arrive
/// at the Champion's Guild." and "Your canoe sinks from the long journey.".
pub(super) async fn canoe_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let (station, sx, sy) = LUMBRIDGE_STATION;
    write_spell_save(
        &players,
        "canoenoaxe",
        [3243, 3235, 0],
        &[],
        &[(8, 99)],
        |_| {},
    );
    let mut c = enter_welcomed(address, "canoenoaxe", 0).await;
    let m = c.messages.len();
    c.send(scenery_option(1, station, sx, sy)).await;
    c.until_pinging(Duration::from_secs(20), "the axe refusal", |c| {
        said(
            c,
            m,
            "You do not have an axe which you have the woodcutting level to use.",
        )
    })
    .await;
    eprintln!("canoenoaxe was refused without an axe");
    logout(c).await;

    write_spell_save(
        &players,
        "canoeone",
        [3243, 3235, 0],
        &[(0, 1351, 1)],
        &[(8, 99)],
        |_| {},
    );
    let mut c = enter_welcomed(address, "canoeone", 1).await;
    let xp = |c: &Client| c.skills.get(&8).map_or(0, |s| s.1);
    let start = xp(&c);
    // Chop-down: the tree falls (the station's varbit, twice).
    let v = varps(&c).len();
    c.send(scenery_option(1, station, sx, sy)).await;
    c.until_pinging(Duration::from_secs(30), "the tree to fall", |c| {
        varps(c).len() >= v + 2
    })
    .await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    eprintln!("canoeone chopped the tree: {:?}", &varps(&c)[v..]);
    // Shape-canoe: the shaping interface.
    let f = c.frames.len();
    c.send(scenery_option(1, station, sx, sy)).await;
    c.until_pinging(Duration::from_secs(20), "the shaping interface", |c| {
        opened(c, f, 52)
    })
    .await;
    // The log: the shaping pulse until it succeeds.
    c.send(button(52, 30)).await;
    c.until_pinging(Duration::from_secs(90), "the log canoe", |c| xp(c) > start)
        .await;
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert_eq!(xp(&c), start + 30, "30 Woodcutting experience");
    tokio::time::sleep(Duration::from_millis(1500)).await;
    eprintln!("canoeone shaped a log canoe");
    // Float log.
    let v = varps(&c).len();
    c.send(scenery_option(1, station, sx, sy)).await;
    c.until_pinging(Duration::from_secs(20), "the canoe to float", |c| {
        varps(c).len() >= v + 2
    })
    .await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    eprintln!("canoeone floated the canoe");
    // Paddle log: the station map, then the Champions' Guild.
    let f = c.frames.len();
    c.send(scenery_option(1, station, sx, sy)).await;
    c.until_pinging(Duration::from_secs(20), "the station map", |c| {
        opened(c, f, 53)
    })
    .await;
    let m = c.messages.len();
    let f = c.frames.len();
    c.send(button(53, 48)).await;
    c.until_pinging(Duration::from_secs(60), "the ride", |c| {
        said(c, m, "Your canoe sinks from the long journey.")
    })
    .await;
    assert!(opened(&c, f, 758), "the travel interface");
    assert!(said(&c, m, "You arrive at the Champion's Guild."));
    assert_eq!(c.position(), [3199, 3344, 0], "at the Champions' Guild");
    eprintln!("canoeone rode to the Champions' Guild");
    logout(c).await;
}
