//! Gnome Restaurant (`gnomecooking`, docs/gnome-restaurant.md): Aluft
//! Gianne Snr's easy job, the Aluft Aloft box's check, the delivery to the
//! job's gnome (NPCTalkListener's GCCompletionDialogue) with its tip and the
//! food delivery token at twelve points, the token's check, and its
//! activation with RewardTokenActivationDialogue's DeliveryPulse; a fruit
//! blast mixed on the cocktail interface (436).
use super::*;

const ALUFT_SNR: i32 = 850;
const BOX: i32 = 9477;
const TOKEN: i32 = 9474;
const COINS: i32 = 995;
/// AluftGianneSnrDialogue.kt's `gnomeItems` (a job's needed item).
const JOB_ITEMS: [i32; 20] = [
    2277, 2255, 2259, 2253, 2281, 2185, 2195, 2187, 2191, 2217, 2205, 2209, 2213, 9514, 2092, 2074,
    9510, 9520, 9512, 9508,
];
/// GCRewardTokenHandler.kt's `gnomeItems` (the delivered food).
const DELIVERY_ITEMS: [i32; 13] = [
    2277, 2255, 2259, 2253, 2281, 2185, 2195, 2187, 2191, 2217, 2205, 2209, 2213,
];
/// The easy jobs' gnomes: a part of the name the dialogue gives, the NPC
/// and its spawn (the template world's npc_spawns.json).
const EASY: [(&str, i32, [i32; 3]); 8] = [
    ("errdo", 3811, [2465, 3501, 3]),
    // GnomeCookingJob.DALILAH; the NPC (4588) is named "Dalila", and the
    // order names the NPC.
    ("dalila", 4588, [2448, 3500, 1]),
    ("gulluck", 602, [2469, 3488, 2]),
    ("rometti", 601, [2482, 3510, 1]),
    ("narnode", 670, [2465, 3496, 0]),
    ("meegle", 4597, [2375, 3433, 0]),
    ("perrdur", 4587, [2449, 3503, 1]),
    ("sarble", 4599, [2417, 3513, 0]),
];
const SHAKER: i32 = 2025;
const PINEAPPLE: i32 = 2114;
const LEMON: i32 = 2102;
const ORANGE: i32 = 2108;
/// The fruit blast's mix (CocktailCooker's FRUIT_BLAST on button 23).
const FRUIT_BLAST_MIX: i32 = 9568;
const COOKING: i32 = 7;
const TUT_FIN: &str = "gnome_cooking:gnome-cooking:tutorial:complete";
const POINTS: &str = "gnome_cooking:job:points";
const REDEEMABLE: &str = "gnome_cooking:job:redeemable_food";

fn shown(c: &Client, from: usize, what: &str) -> bool {
    c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
}

fn told(c: &Client, from: usize, what: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m.contains(what))
}

fn held(c: &Client, id: i32) -> i32 {
    c.containers.get(&93).map_or(0, |slots| {
        slots
            .values()
            .filter(|(item, _)| *item == id)
            .map(|(_, n)| *n)
            .sum()
    })
}

fn slot(c: &Client, id: i32) -> i32 {
    c.containers
        .get(&93)
        .and_then(|slots| slots.iter().find(|(_, (item, _))| *item == id))
        .map(|(s, _)| *s)
        .unwrap_or_else(|| panic!("no {id} held"))
}

fn attribute<'a>(save: &'a Value, key: &str) -> Option<&'a Value> {
    save["attributes"]
        .as_array()?
        .iter()
        .find(|a| a["key"] == key)
        .map(|a| &a["value"])
}

/// Continue on the chatbox the last line went to, then waits for `what`.
async fn next(one: &mut Client, what: &str) {
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    let from = one.texts.len();
    one.send(continue_option(last >> 16, 5)).await;
    one.until_pinging(Duration::from_secs(15), what, |c| shown(c, from, what))
        .await;
}

async fn logout(players: &std::path::Path, mut one: Client, name: &str, what: &str) -> Value {
    let before = save_stamp(players, name);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(players, name, before, what, None, |_| true).await
}

pub(super) async fn gnome_restaurant_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
) {
    let players = saves.join("players");
    // `gcdeliver`: the tutorial done, nine points (three deliveries); every
    // job item held, so whichever the job needs is there.
    let inventory: Vec<(i32, i32, i32)> = JOB_ITEMS
        .iter()
        .enumerate()
        .map(|(slot, id)| (slot as i32, *id, 1))
        .collect();
    write_save_with(
        &players,
        "traceone",
        "gcdeliver",
        [2440, 3503, 1],
        &inventory,
        |save| {
            save["attributes"] = serde_json::json!([
                {"key": TUT_FIN, "type": "bool", "value": true},
                {"key": POINTS, "type": "int", "value": "9"},
            ]);
        },
    );
    let mut one = enter(address, "gcdeliver").await;
    one.until(Duration::from_secs(15), "Aluft Gianne Snr in view", |c| {
        !nearest_npcs(c, &[ALUFT_SNR]).is_empty()
    })
    .await;
    let (index, _) = nearest_npcs(&one, &[ALUFT_SNR])[0];
    let from = one.texts.len();
    one.send(npc_option(1, index as i32)).await;
    one.until_pinging(Duration::from_secs(20), "Snr's greeting", |c| {
        shown(c, from, "Hello, adventurer. How can I help you?")
    })
    .await;
    next(&mut one, "I'd like an easy job please.").await;
    let from = one.texts.len();
    choose_option(&mut one, "I'd like an easy job please.").await;
    one.until_pinging(Duration::from_secs(15), "the job", |c| {
        shown(c, from, "I need to deliver a ") && held(c, BOX) == 1
    })
    .await;
    let line = from
        + one.texts[from..]
            .iter()
            .position(|(_, _, t)| t.contains("I need to deliver a "))
            .unwrap();
    let order = one.texts[line].2.clone();
    // The live line wrap (the owner's difference) can split a long order
    // before the gnome's name ("... tangled toads' legs to king" / "Narnode
    // ..."): the gnome is looked for in the order and the lines after it.
    let lines: Vec<&str> = one.texts[line..]
        .iter()
        .take(3)
        .map(|(_, _, t)| t.as_str())
        .collect();
    let whole = lines.join(" ").to_lowercase();
    let (_, npc, at) = *EASY
        .iter()
        .find(|(name, _, _)| whole.contains(name))
        .unwrap_or_else(|| panic!("an easy job's gnome in {whole:?}"));
    eprintln!("gcdeliver took an easy job: {order}");

    // The Aluft Aloft box's check repeats the order.
    let from = one.texts.len();
    one.send(item_option1(BOX, slot(&one, BOX))).await;
    one.until_pinging(Duration::from_secs(15), "the box's check", |c| {
        shown(c, from, &order)
    })
    .await;
    one.send(continue_option(
        one.texts.last().map_or(0, |(_, p, _)| *p) >> 16,
        5,
    ))
    .await;
    tokio::time::sleep(Duration::from_secs(1)).await;

    // To the gnome, and the delivery.
    let (messages, coins) = (one.messages.len(), held(&one, COINS));
    let food: i32 = JOB_ITEMS.iter().map(|id| held(&one, *id)).sum();
    one.send(command(&format!("tele {} {} {}", at[0], at[1], at[2])))
        .await;
    one.until_pinging(Duration::from_secs(15), "the job's gnome in view", |c| {
        c.players.plane == at[2] && !nearest_npcs(c, &[npc]).is_empty()
    })
    .await;
    let (index, _) = nearest_npcs(&one, &[npc])[0];
    let from = one.texts.len();
    one.send(npc_option(1, index as i32)).await;
    one.until_pinging(Duration::from_secs(30), "the delivery", |c| {
        shown(c, from, "Thank you!")
            && held(c, TOKEN) == 1
            && told(c, messages, "You have been granted a food delivery token.")
    })
    .await;
    let after: i32 = JOB_ITEMS.iter().map(|id| held(&one, *id)).sum();
    assert_eq!(after, food - 1, "the needed item was taken");
    assert!(held(&one, COINS) > coins, "an easy job's coin tip");
    eprintln!(
        "gcdeliver delivered to {npc}: {} coins tipped and the food delivery token",
        held(&one, COINS) - coins
    );

    // The token's check: no charges at twelve points.
    tokio::time::sleep(Duration::from_secs(1)).await;
    let from = one.texts.len();
    one.send(item_option1(TOKEN, slot(&one, TOKEN))).await;
    one.until_pinging(Duration::from_secs(15), "the token's check", |c| {
        shown(c, from, "You have 0 redeemable charges.")
    })
    .await;
    let save = logout(&players, one, "gcdeliver", "the points").await;
    assert_eq!(
        attribute(&save, POINTS).and_then(|v| v.as_str()),
        Some("12"),
        "twelve points saved"
    );
    eprintln!("gcdeliver logged out with twelve points saved");

    // `gctoken`: one redeemable charge; the activation's "1" takes it, and
    // the DeliveryPulse brings one of the deliveries' food.
    write_save_with(
        &players,
        "traceone",
        "gctoken",
        [2440, 3503, 1],
        &[(0, TOKEN, 1)],
        |save| {
            save["attributes"] =
                serde_json::json!([{"key": REDEEMABLE, "type": "int", "value": "1"}]);
        },
    );
    let mut two = enter(address, "gctoken").await;
    two.until(Duration::from_secs(15), "the token held", |c| {
        held(c, TOKEN) == 1
    })
    .await;
    let from = two.texts.len();
    two.send(item_option3(TOKEN, 0)).await;
    two.until_pinging(Duration::from_secs(15), "the charges' options", |c| {
        shown(c, from, "How many charges?")
    })
    .await;
    let from = two.texts.len();
    choose_option(&mut two, "1").await;
    two.until_pinging(Duration::from_secs(15), "the order", |c| {
        shown(c, from, "You put in for delivery of 1 items. Wait a bit...")
    })
    .await;
    two.until_pinging(Duration::from_secs(40), "the delivery", |c| {
        shown(c, from, "Your food delivery has arrived!")
            && DELIVERY_ITEMS.iter().map(|id| held(c, *id)).sum::<i32>() == 1
    })
    .await;
    eprintln!("gctoken activated one charge and the food was delivered");
    let save = logout(&players, two, "gctoken", "the charge spent").await;
    assert_eq!(
        attribute(&save, REDEEMABLE).and_then(|v| v.as_str()),
        Some("0"),
        "the charge spent"
    );

    // `gccocktail` (Cooking 10): the shaker's "Mix-cocktail" opens 436;
    // the fruit blast's button takes the fruit and the shaker for the mix
    // and 50 Cooking experience.
    write_save_with(
        &players,
        "traceone",
        "gccocktail",
        [2440, 3503, 1],
        &[
            (0, SHAKER, 1),
            (1, PINEAPPLE, 1),
            (2, LEMON, 1),
            (3, ORANGE, 1),
        ],
        |save| {
            save["skills"][COOKING as usize]["static"] = Value::String("10".into());
            save["skills"][COOKING as usize]["dynamic"] = Value::String("10".into());
        },
    );
    let mut three = enter(address, "gccocktail").await;
    three
        .until(Duration::from_secs(15), "the shaker held", |c| {
            held(c, SHAKER) == 1
        })
        .await;
    let before = three.skills.get(&COOKING).map_or(0, |(_, e)| *e);
    three.send(item_option1(SHAKER, 0)).await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    three.send(button(436, 23)).await;
    three
        .until_pinging(Duration::from_secs(15), "the fruit blast mixed", |c| {
            held(c, FRUIT_BLAST_MIX) == 1
                && held(c, SHAKER) == 0
                && held(c, PINEAPPLE) + held(c, LEMON) + held(c, ORANGE) == 0
                && c.skills.get(&COOKING).map_or(0, |(_, e)| *e) > before
        })
        .await;
    eprintln!("gccocktail mixed a fruit blast on the cocktail interface");
    logout(&players, three, "gccocktail", "the mix").await;
}
