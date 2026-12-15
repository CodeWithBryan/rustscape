//! The jobs system (`jobs`, docs/jobs.md).
//!
//! - `jobber` (Runecrafting 1, 26 ashes) clicks "Work-for" on Aggie (922):
//!   StartJobDialogueFile asks for a job, offers a task list ("Yes,
//!   please." gives 13464), and gives the only job Aggie has at these
//!   levels, 26 ashes. The task list's "read" names the job. "Work-for"
//!   again opens CheckJobDialogueFile: "I have the items you wanted.", the
//!   count, "Yes, I'll give you what I have." takes the 26 ashes and pays
//!   250 coins each (6500). The task list then says there is no job.
//! - `jobkiller` (combat 99, a task list, a shortbow and arrows) takes the
//!   Ranged tutor's (1861) only job, killing chickens, walks to the
//!   Lumbridge chicken pen and shoots one: JobManager's
//!   NPCKilled hook counts it, as the task list shows.
use super::*;

const AGGIE: i32 = 922;
const RANGED_TUTOR: i32 = 1861;
const ASHES: i32 = 592;
const TASK_LIST: i32 = 13464;
const COINS: i32 = 995;

/// The interface texts shown since `from`, joined (a wrapped line is
/// several texts).
fn said(c: &Client, from: usize) -> String {
    c.texts[from..]
        .iter()
        .map(|(_, _, t)| t.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

async fn wait_said(c: &mut Client, from: usize, what: &str) {
    let what = what.to_owned();
    c.until_pinging(Duration::from_secs(20), &what.clone(), move |c| {
        said(c, from).contains(&what)
    })
    .await;
}

/// Continue the chatbox shown last (`shown` is in it), then wait for the
/// next line.
async fn next(c: &mut Client, shown: &str, then: &str) {
    let from = c.texts.len();
    let frame = super::skill_items::continue_after(c, shown);
    c.send(frame).await;
    wait_said(c, from, then).await;
}

/// Continue the chatbox shown last, and let the dialogue end.
async fn finish(c: &mut Client, shown: &str) {
    let frame = super::skill_items::continue_after(c, shown);
    c.send(frame).await;
    c.pump(Duration::from_secs(1)).await;
}

/// The option `button` of the options interface `iface`, then the line.
async fn choose(c: &mut Client, iface: i32, button: i32, then: &str) {
    let from = c.texts.len();
    c.send(continue_option(iface, button)).await;
    wait_said(c, from, then).await;
}

async fn read_task_list(c: &mut Client, then: &str) {
    let slot = c.slot_of(93, TASK_LIST).expect("the task list");
    let from = c.texts.len();
    c.send(item_option1(TASK_LIST, slot)).await;
    wait_said(c, from, then).await;
    c.send(close_interface()).await;
    c.pump(Duration::from_millis(600)).await;
}

async fn work_for(c: &mut Client, npc: i32, then: &str) {
    let found = nearest_npcs(c, &[npc]);
    let (index, _) = *found.first().unwrap_or_else(|| panic!("NPC {npc} in view"));
    let from = c.texts.len();
    // Work-for is the fourth option of both (Make-dyes or Claim the third).
    c.send(npc_option(4, index as i32)).await;
    wait_said(c, from, then).await;
}

fn level_save(save: &mut Value, levels: &[(usize, i32)]) {
    if !save["attributes"].is_array() {
        save["attributes"] = serde_json::json!([]);
    }
    let attributes = save["attributes"].as_array_mut().unwrap();
    if !attributes.iter().any(|e| e["key"] == "tutorial:complete") {
        attributes
            .push(serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}));
    }
    for (skill, level) in levels {
        save["skills"][*skill]["static"] = Value::String(level.to_string());
        save["skills"][*skill]["dynamic"] = Value::String(level.to_string());
        if *skill == 3 {
            save["skills"][3]["lifepoints"] = Value::String(level.to_string());
        }
    }
}

pub(super) async fn jobs_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let ashes: Vec<(i32, i32, i32)> = (0..26).map(|s| (s, ASHES, 1)).collect();
    write_save_with(
        &players,
        "traceone",
        "jobber",
        [3088, 3258, 0],
        &ashes,
        |save| level_save(save, &[(20, 1)]),
    );
    let mut one = enter_welcomed(address, "jobber", 26).await;
    one.until_pinging(Duration::from_secs(10), "Aggie", |c| {
        !nearest_npcs(c, &[AGGIE]).is_empty()
    })
    .await;

    // StartJobDialogueFile.
    work_for(&mut one, AGGIE, "Do you have any jobs for me?").await;
    next(&mut one, "jobs for me?", "a task list now?").await;
    next(&mut one, "list now?", "Yes, please.").await;
    choose(&mut one, 228, 2, "Yes, please.").await;
    next(&mut one, "Yes, please.", "Here you go then.").await;
    assert_eq!(inventory_amount(&one, TASK_LIST), 1, "the task list given");
    next(
        &mut one,
        "Here you go",
        "Let me see if I've got any work for you.",
    )
    .await;
    next(&mut one, "work for you.", "bring me 26 ashes.").await;
    next(&mut one, "ashes.", "Okay, off I go!").await;
    next(&mut one, "off I go!", "Best of luck!").await;
    next(&mut one, "of luck!", "Thanks.").await;
    finish(&mut one, "Thanks.").await;
    eprintln!("jobber: Aggie gives a task list and the job of 26 ashes");
    read_task_list(&mut one, "My job is to gather 26 more ashes.").await;

    // CheckJobDialogueFile: hand the ashes in.
    work_for(&mut one, AGGIE, "I have the items you wanted.").await;
    choose(&mut one, 232, 2, "I have the items you wanted.").await;
    next(&mut one, "items you wanted.", "I needed 26 ashes.").await;
    next(&mut one, "26 ashes.", "so I'm waiting for 26.").await;
    next(&mut one, "waiting for", "you have plenty").await;
    next(
        &mut one,
        "complete your job?",
        "Yes, I'll give you what I have.",
    )
    .await;
    choose(&mut one, 228, 2, "quite a skilled worker!").await;
    one.until_pinging(Duration::from_secs(5), "the pay", |c| {
        inventory_amount(c, COINS) == 6500
    })
    .await;
    assert_eq!(inventory_amount(&one, ASHES), 0, "the ashes handed in");
    eprintln!("jobber hands in 26 ashes for 6500 coins");
    finish(&mut one, "skilled").await;
    read_task_list(&mut one, "I have not been assigned a job!").await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The NPCKilled hook: the Ranged tutor's chickens.
    write_save_with(
        &players,
        "traceone",
        "jobkiller",
        [3209, 3254, 0],
        &[(0, TASK_LIST, 1)],
        |save| {
            level_save(save, &[(0, 99), (1, 99), (2, 99), (3, 99), (4, 99)]);
            // A shortbow and bronze arrows: the pen's fence keeps a melee
            // attacker out, arrows fly over it.
            save["core_data"]["equipment"] = serde_json::json!([
                {"slot": "3", "id": "841", "amount": "1", "charge": "1000"},
                {"slot": "13", "id": "882", "amount": "100", "charge": "1000"}
            ]);
        },
    );
    let mut two = enter_welcomed(address, "jobkiller", 1).await;
    two.until_pinging(Duration::from_secs(10), "the Ranged tutor", |c| {
        !nearest_npcs(c, &[RANGED_TUTOR]).is_empty()
    })
    .await;
    work_for(&mut two, RANGED_TUTOR, "Do you have any jobs for me?").await;
    next(&mut two, "jobs for me?", "got any work for you.").await;
    next(&mut two, "work for you.", "your job is to kill").await;
    let from = two
        .texts
        .iter()
        .rposition(|(_, _, t)| t.contains("your job is to kill"))
        .unwrap();
    let assignment = said(&two, from);
    let amount: i32 = assignment
        .split("kill ")
        .nth(1)
        .and_then(|r| r.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("an amount in {assignment:?}"));
    assert!(
        (22..=28).contains(&amount) && assignment.contains("chickens."),
        "{assignment:?}"
    );
    next(&mut two, "chickens.", "Okay, off I go!").await;
    next(&mut two, "off I go!", "Best of luck!").await;
    next(&mut two, "of luck!", "Thanks.").await;
    finish(&mut two, "Thanks.").await;
    eprintln!("jobkiller: the Ranged tutor's job of {amount} chickens");
    read_task_list(
        &mut two,
        &format!("My job is to kill {amount} more chickens."),
    )
    .await;

    // Toward the pen's west fence, in hops (a long walk stops short), until
    // the walk ends where it can (the attack paths the rest).
    let mut ping = Instant::now();
    let mut previous = None;
    while previous != Some(two.position()) {
        previous = Some(two.position());
        two.send(actions::worldspace_walk(3224, 3292, false)).await;
        let mut last = two.position();
        loop {
            two.pump_pinging(&mut ping, Duration::from_millis(1800))
                .await;
            let now = two.position();
            if now == last {
                break;
            }
            last = now;
        }
    }
    let left = format!("My job is to kill {} more chickens.", amount - 1);
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut killed = false;
    while !killed {
        assert!(Instant::now() < deadline, "a chicken killed in two minutes");
        let found = nearest_npcs(&two, &[41, 1017]);
        let Some((index, _)) = found.first().copied() else {
            two.pump(Duration::from_secs(1)).await;
            continue;
        };
        two.send(npc_option(2, index as i32)).await;
        let mut ping = Instant::now();
        let end = Instant::now() + Duration::from_secs(20);
        while Instant::now() < end && two.npcs.actors.contains_key(&index) {
            two.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        two.pump(Duration::from_secs(2)).await;
        let from = two.texts.len();
        let slot = two.slot_of(93, TASK_LIST).expect("the task list");
        two.send(item_option1(TASK_LIST, slot)).await;
        two.until_pinging(Duration::from_secs(10), "the task list", |c| {
            said(c, from).contains("My job is to kill")
        })
        .await;
        killed = said(&two, from).contains(&left);
        two.send(close_interface()).await;
        two.pump(Duration::from_millis(600)).await;
    }
    eprintln!("jobkiller kills a chicken: {} left", amount - 1);
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
