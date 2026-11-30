//! The everyday shared content services (world/content/everyday.rs) over the
//! kit's recording host (oracle/content-kit/hosts.rs on the dialogue-dsl
//! Model): the ContentAPI bodies' call order, their branches, and the probe
//! dialogue's whole pass (world/content/probe.rs, which live_world's
//! `everyday` scenario runs live). These record what the native side calls;
//! the kit's stand-ins for the new members (a later step, after the kit's
//! provenance change) let a corpus check them against the original.
#[path = "../../../oracle/content-kit/hosts.rs"]
mod hosts;
#[path = "../../../oracle/content-kit/dialogue.rs"]
#[allow(dead_code)]
mod kit;
#[path = "../../../oracle/dialogue-dsl/native.rs"]
mod native;
use native::Model;
use rs09_server::world::{
    content::{
        self, Actor, Anim, Attr,
        everyday::{self as e, ApiContainer, ItemArg},
    },
    dialogue::{Arg, Result},
};
use serde_json::{Value as J, json};

/// Runs `f` as the one action of a case over `world`; the action's snapshot.
fn call(world: J, f: impl Fn(&mut Model) -> Result<J>) -> J {
    let mut row = world;
    row["actions"] = json!([{ "op": "call" }]);
    let out = native::evaluate_with(&row, &mut |model, action| {
        (action["op"] == "call").then(|| f(model))
    });
    out[0].clone()
}

/// The recorded call names of a snapshot, in order.
fn names(snapshot: &J) -> Vec<String> {
    snapshot["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e[0].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn add_item_builds_the_item_then_adds_it() {
    let s = call(json!({}), |m| {
        let player = m.node.clone();
        Ok(json!(e::add_item(m, &player, 995, 5, ApiContainer::Bank)?))
    });
    assert_eq!(s["result"], json!(true));
    assert_eq!(s["events"][1], json!(["add", "bank", 995, 5]));
    assert_eq!(names(&s), ["newItem", "add"]);
}

#[test]
fn remove_item_by_id_is_one_of_the_id() {
    let s = call(json!({}), |m| {
        let player = m.node.clone();
        let removed = e::remove_item(m, &player, ItemArg::Id(1931), ApiContainer::Inventory)?;
        Ok(json!(removed))
    });
    assert_eq!(names(&s), ["newItem", "invRemove"]);
    assert_eq!(
        s["events"][0].as_array().unwrap()[2..],
        [json!(1931), json!(1)]
    );
}

#[test]
fn add_item_or_drop_adds_one_at_a_time_and_drops_what_does_not_fit() {
    // Three of an unstackable item with room for one add: one fits, two drop.
    let s = call(json!({ "room": 1 }), |m| {
        let player = m.node.clone();
        e::add_item_or_drop(m, &player, 1925, 3)?;
        Ok(J::Null)
    });
    assert_eq!(
        names(&s),
        [
            "newItem",
            "stackable",
            "newItem",
            "add",
            "add",
            "groundCreate",
            "add",
            "groundCreate"
        ]
    );
    // A stackable amount is one add; a single item reads no definition.
    let s = call(json!({ "stackable": [995] }), |m| {
        let player = m.node.clone();
        e::add_item_or_drop(m, &player, 995, 30)?;
        e::add_item_or_drop(m, &player, 1925, 1)?;
        Ok(J::Null)
    });
    assert_eq!(names(&s), ["newItem", "stackable", "add", "newItem", "add"]);
}

#[test]
fn bank_amounts_add_the_secondary_bank() {
    let world = json!({ "bankPrimary": { "995": 5 }, "bankSecondary": { "995": 7 } });
    let s = call(world, |m| {
        let player = m.node.clone();
        Ok(json!([
            e::in_bank(m, &player, 995, 12)?,
            e::in_bank(m, &player, 995, 13)?,
            e::amount_in_bank(m, &player, 995, false)?,
        ]))
    });
    assert_eq!(s["result"], json!([true, false, 5]));
    assert_eq!(s["events"][0], json!(["bankAmount", "bankPrimary", 995]));
    assert_eq!(s["events"][1], json!(["bankAmount", "bankSecondary", 995]));
    assert_eq!(names(&s).len(), 5);
}

#[test]
fn equipment_counts_only_the_id_in_its_slot() {
    let world = json!({
        "equipSlots": { "1205": 3, "1277": 3 },
        "worn": { "3": [1205, 1] },
    });
    let s = call(world, |m| {
        let player = m.node.clone();
        Ok(json!([
            e::in_equipment(m, &player, 1205, 1)?,
            e::in_equipment(m, &player, 1277, 1)?,
            e::in_equipment(m, &player, 995, 1)?,
        ]))
    });
    assert_eq!(s["result"], json!([true, false, false]));
    // No slot (-1): the get is still made, and holds nothing.
    let events = s["events"].as_array().unwrap();
    assert!(events.contains(&json!(["get", "equipment", -1])));
}

#[test]
fn attributes_default_round_trip_and_cast() {
    let s = call(json!({}), |m| {
        let player = m.node.clone();
        let before = e::get_attribute_int(m, &player, "/save:probe", 9)?;
        e::set_attribute(m, &player, "/save:probe", Attr::Int(3))?;
        let after = e::get_attribute_int(m, &player, "/save:probe", 9)?;
        e::set_attribute(m, &player, "flag", Attr::Bool(true))?;
        let cast = e::get_attribute_int(m, &player, "flag", 0).is_err();
        e::remove_attribute(m, &player, "/save:flag")?;
        Ok(json!([before, after, cast]))
    });
    assert_eq!(s["result"], json!([9, 3, true]));
    assert_eq!(
        s["events"].as_array().unwrap().last().unwrap(),
        &json!(["removeAttribute", 0, "flag"])
    );
}

#[test]
fn varps_read_back_what_was_set() {
    let s = call(json!({ "varps": { "5": 2 } }), |m| {
        let player = m.node.clone();
        let before = content::Services::get_varp(m, &player, 5)?;
        content::Services::set_varp(m, &player, 5, 9, true)?;
        let after = content::Services::get_varp(m, &player, 5)?;
        Ok(json!([before, after]))
    });
    assert_eq!(s["result"], json!([2, 9]));
    assert_eq!(s["events"][1], json!(["setVarp", 0, 5, 9, true]));
}

#[test]
fn send_message_splits_long_lines() {
    let long = "word ".repeat(30);
    let s = call(json!({}), |m| {
        let player = m.node.clone();
        e::send_message(m, &player, long.trim_end())?;
        Ok(J::Null)
    });
    let names = names(&s);
    assert!(names.len() > 1, "{names:?}");
    assert!(names.iter().all(|n| n == "message"));
}

#[test]
fn animate_chooses_force_and_the_entity() {
    let s = call(json!({}), |m| {
        let player = m.node.clone();
        e::animate(m, Actor::Player(&player), Anim::new(855), false)?;
        e::animate(m, Actor::Npc(&0), Anim::new(863), true)?;
        e::send_chat(m, Actor::Npc(&0), "Hi.")?;
        Ok(J::Null)
    });
    assert_eq!(
        s["events"],
        json!([
            ["animate", 0, [855, 0, "MID"]],
            ["forceAnimation", ["npc", 0], [863, 0, "MID"]],
            ["sendChat", ["npc", 0], "Hi."],
        ])
    );
}

#[test]
fn roll_is_free_for_one_and_wins_on_a_draw_of_one() {
    let s = call(json!({ "draws": [1, 0] }), |m| {
        Ok(json!([e::roll(m, 1)?, e::roll(m, 4)?, e::roll(m, 4)?]))
    });
    assert_eq!(s["result"], json!([true, true, false]));
    assert_eq!(names(&s), ["RANDOM.nextInt", "RANDOM.nextInt"]);
}

#[test]
fn open_npc_shop_answers_from_the_shops() {
    let s = call(json!({ "npcShops": [520] }), |m| {
        let player = m.node.clone();
        Ok(json!([
            content::Services::open_npc_shop(m, &player, 520)?,
            content::Services::open_npc_shop(m, &player, 1)?,
        ]))
    });
    assert_eq!(s["result"], json!([true, false]));
    assert_eq!(s["events"][0], json!(["openNpcShop", 0, 520]));
}

#[test]
fn the_probe_records_its_pass_in_order() {
    let row = json!({
        "npcs": [5423],
        "inventory": { "995": 100 },
        "actions": [{ "op": "openProbe" }, { "op": "handle", "c": 241, "b": 3 }],
    });
    let out = native::evaluate_with(&row, &mut |model, action| {
        (action["op"] == "openProbe").then(|| {
            let registry = model.interp.registry();
            content::probe::prototype::<Model>(5423).init(model, &registry)?;
            let interp = model.interp.clone();
            Ok(json!(interp.open(model, 5423, &[Arg::Npc(0)])?))
        })
    });
    assert_eq!(out[0]["error"], J::Null, "{}", out[0]);
    assert_eq!(out[1]["error"], J::Null, "{}", out[1]);
    let names = names(&out[1]);
    let expected = [
        "add",
        "invRemove",
        "add",
        "invContains",
        "setAttribute",
        "getAttribute",
        "setVarp",
        "getVarp",
        "sendChat",
        "animate",
        "animate",
        "addExperience",
        "freeSlots",
        "message",
    ];
    let mut at = 0;
    for name in &names {
        if at < expected.len() && name == expected[at] {
            at += 1;
        }
    }
    assert_eq!(at, expected.len(), "the probe's calls in order: {names:?}");
    let message = content::probe::summary(true, 3, 77, 28);
    assert!(
        out[1]["events"]
            .as_array()
            .unwrap()
            .contains(&json!(["message", 0, message])),
        "{}",
        out[1]["events"]
    );
}
