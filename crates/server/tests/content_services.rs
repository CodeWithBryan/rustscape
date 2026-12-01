//! The everyday shared content services (`content::Services`) over the kit's
//! recording host (oracle/content-kit/hosts.rs on the dialogue-dsl Model):
//! each member's recorded call and its answer from the case's state (adds
//! need room, removes need the amount, the bank falls through to the
//! secondary bank, a missing case value fails), and the probe dialogue's
//! passes (world/content/probe.rs, which live_world's `everyday` scenario
//! runs live). The ContentAPI bodies themselves are content-api-oracle's;
//! the live binding that runs them is checked by the `everyday` scenario.
#[path = "../../../oracle/content-kit/hosts.rs"]
mod hosts;
#[path = "../../../oracle/content-kit/dialogue.rs"]
#[allow(dead_code)]
mod kit;
#[path = "../../../oracle/dialogue-dsl/native.rs"]
mod native;
use native::Model;
use rs09_server::world::{
    content::{self, Actor, Anim, ApiContainer, Attr, Container, Gfx, ItemArg, Services as _},
    dialogue::{Arg, Result},
    dialogue_dsl::Host as _,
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

/// A case whose inventory (28 slots) holds coins (a stack) and 25 other
/// items: two slots free.
fn world() -> J {
    let mut inventory = serde_json::Map::new();
    inventory.insert("995".into(), json!(100));
    for id in 2000..2025 {
        inventory.insert(id.to_string(), json!(1));
    }
    let mut unstackable = vec![1925, 1931];
    unstackable.extend(2000..2025);
    json!({ "stackable": [995], "unstackable": unstackable, "inventory": inventory })
}

#[test]
fn adds_need_room_and_free_slots_fall() {
    let s = call(world(), |m| {
        let p = m.node.clone();
        let before = m.api_free_slots(&p)?;
        let pot = m.api_add_item(&p, 1931, 1, ApiContainer::Inventory)?;
        let coins = m.api_add_item(&p, 995, 5, ApiContainer::Inventory)?;
        let after = m.api_free_slots(&p)?;
        let too_many = m.api_add_item(&p, 1925, 2, ApiContainer::Inventory)?;
        Ok(json!([before, pot, coins, after, too_many]))
    });
    // Two free: the pot takes one; more coins add no slot; two buckets need
    // two of the one left.
    assert_eq!(s["result"], json!([2, true, true, 1, false]));
    assert_eq!(
        s["events"][1],
        json!(["ContentAPI.addItem", 0, 1931, 1, "INVENTORY"])
    );
}

#[test]
fn a_missing_case_value_fails() {
    let s = call(json!({}), |m| {
        let p = m.node.clone();
        Ok(json!(m.api_get_stat_level(&p, 7)?))
    });
    assert_eq!(s["result"], J::Null);
    assert!(s["error"].is_string(), "{s}");
}

#[test]
fn remove_item_falls_through_to_the_secondary_bank() {
    let mut w = world();
    w["bankItems"] = json!({ "995": 1 });
    w["bankSecondary"] = json!({ "1931": 1 });
    let s = call(w, |m| {
        let p = m.node.clone();
        Ok(json!([
            m.api_remove_item(&p, ItemArg::Id(1931), ApiContainer::Bank)?,
            m.api_remove_item(&p, ItemArg::Id(1931), ApiContainer::Bank)?,
            m.api_remove_item(&p, ItemArg::Id(995), ApiContainer::Bank)?,
            m.api_amount_in_bank(&p, 995, true)?,
        ]))
    });
    assert_eq!(s["result"], json!([true, false, true, 0]));
    assert_eq!(
        s["events"][0],
        json!(["ContentAPI.removeItem", 0, 1931, "BANK"])
    );
}

#[test]
fn add_item_or_drop_drops_what_does_not_fit() {
    let s = call(world(), |m| {
        let p = m.node.clone();
        m.api_add_item_or_drop(&p, 1925, 4)?;
        Ok(json!([
            m.api_free_slots(&p)?,
            m.api_amount_in_inventory(&p, 1925)?,
        ]))
    });
    // Two of the four fit; two drop.
    assert_eq!(s["result"], json!([0, 2]));
}

#[test]
fn bank_and_equipment_reads() {
    let mut w = world();
    w["bankItems"] = json!({ "995": 5 });
    w["bankSecondary"] = json!({ "995": 7 });
    w["equipSlots"] = json!({ "1205": 3, "1277": 3 });
    w["worn"] = json!({ "3": [1205, 1] });
    let s = call(w, |m| {
        let p = m.node.clone();
        Ok(json!([
            m.api_in_bank(&p, 995, 12)?,
            m.api_in_bank(&p, 995, 13)?,
            m.api_amount_in_bank(&p, 995, false)?,
            m.api_in_equipment(&p, 1205, 1)?,
            m.api_in_equipment(&p, 1277, 1)?,
            // An item without an equipment slot fails, as the original's
            // equipment[-1] does.
            m.api_amount_in_equipment(&p, 995).is_err(),
        ]))
    });
    assert_eq!(s["result"], json!([true, false, 5, true, false, true]));
}

#[test]
fn container_members_take_the_container() {
    let mut w = world();
    w["equipment"] = json!({ "1205": 1 });
    w["worn"] = json!({ "3": [1205, 1] });
    let s = call(w, |m| {
        let p = m.node.clone();
        let dagger = m.new_item_amount(1205, 1)?;
        let three = m.new_item_amount(1925, 3)?;
        Ok(json!([
            m.container_contains(&p, Container::Equipment, 1205, 1)?,
            m.container_contains(&p, Container::Inventory, 1205, 1)?,
            m.container_contains_item(&p, Container::Equipment, &dagger)?,
            m.container_has_space_for(&p, Container::Inventory, &three)?,
            m.api_has_space_for(&p, &three)?,
            m.container_remove(&p, Container::Equipment, &dagger)?,
            m.container_remove(&p, Container::Equipment, &dagger)?,
            m.container_amount(&p, Container::Inventory, 995)?,
            m.container_get(&p, Container::Equipment, 3)?.is_some(),
        ]))
    });
    assert_eq!(
        s["result"],
        json!([true, false, true, false, false, true, false, 100, true])
    );
    assert!(
        s["events"]
            .as_array()
            .unwrap()
            .contains(&json!(["remove", "equipment", 1205, 1]))
    );
}

#[test]
fn attributes_default_round_trip_and_cast() {
    let s = call(world(), |m| {
        let p = m.node.clone();
        let int = content::everyday::get_attribute_int;
        let before = int(m, &p, "/save:probe", 9)?;
        m.api_set_attribute(&p, "/save:probe", Attr::Int(3))?;
        let after = int(m, &p, "/save:probe", 9)?;
        m.api_set_attribute(&p, "flag", Attr::Bool(true))?;
        let cast = int(m, &p, "flag", 0).is_err();
        m.api_remove_attribute(&p, "/save:flag")?;
        let gone = m.api_get_attribute(&p, "flag", None)?;
        m.put_attribute(&p, "name", Attr::Text("Bob".into()))?;
        let name = m.attribute(&p, "name")?;
        Ok(json!([
            before,
            after,
            cast,
            gone.is_none(),
            name == Some(Attr::Text("Bob".into()))
        ]))
    });
    assert_eq!(s["result"], json!([9, 3, true, true, true]));
}

#[test]
fn varps_and_varbits_read_back_what_was_set() {
    let mut w = world();
    w["varps"] = json!({ "5": 2 });
    w["varbits"] = json!({ "100": 1 });
    let s = call(w, |m| {
        let p = m.node.clone();
        let varp = m.get_varp(&p, 5)?;
        m.set_varp(&p, 5, 9, true)?;
        let varbit = m.get_varbit(&p, 100)?;
        m.set_varbit(&p, 100, 3, false)?;
        Ok(json!([
            varp,
            m.get_varp(&p, 5)?,
            varbit,
            m.get_varbit(&p, 100)?
        ]))
    });
    assert_eq!(s["result"], json!([2, 9, 1, 3]));
    assert_eq!(s["events"][1], json!(["setVarp", 0, 5, 9, true]));
}

#[test]
fn interfaces_messages_experience_levels_shops() {
    let mut w = world();
    w["levels"] = json!({ "7": 10 });
    w["skills"] = json!({ "7": 12 });
    w["npcShops"] = json!([520]);
    let s = call(w, |m| {
        let p = m.node.clone();
        m.api_open_interface(&p, 300)?;
        m.api_close_interface(&p)?;
        m.api_send_message(&p, "Hello.")?;
        m.api_reward_xp(&p, 7, 25.0)?;
        m.add_experience(&p, 7, 1.5)?;
        Ok(json!([
            m.api_get_stat_level(&p, 7)?,
            m.api_get_dyn_level(&p, 7)?,
            m.api_open_npc_shop(&p, 520)?,
            m.api_open_npc_shop(&p, 1)?,
        ]))
    });
    assert_eq!(s["result"], json!([10, 12, true, false]));
    assert_eq!(
        names(&s)[..5],
        [
            "ContentAPI.openInterface",
            "ContentAPI.closeInterface",
            "apiMessage",
            "ContentAPI.rewardXP",
            "addExperience"
        ]
    );
}

#[test]
fn chat_animations_and_graphics_name_the_entity() {
    let s = call(world(), |m| {
        let p = m.node.clone();
        m.api_animate(Actor::Player(&p), Anim::new(855), false)?;
        m.force_animation(Actor::Npc(&0), Anim::new(863))?;
        m.graphics(Actor::Npc(&0), Gfx::new(86))?;
        m.visualize(Actor::Player(&p), Some(Anim::new(1)), None)?;
        m.api_visualize(Actor::Npc(&0), Anim::new(2), Gfx::new(3))?;
        m.send_chat(Actor::Npc(&0), "Hi.")?;
        m.api_send_chat(Actor::Npc(&0), "Bye.", -1)?;
        Ok(J::Null)
    });
    assert_eq!(
        s["events"],
        json!([
            ["ContentAPI.animate", 0, [855, "MID"], false],
            ["forceAnimation", ["npc", 0], [863, "MID"]],
            ["graphics", ["npc", 0], [86, 0, 0]],
            ["visualize", 0, [1, "MID"], null],
            ["ContentAPI.visualize", ["npc", 0], [2, "MID"], [3, 0, 0]],
            ["sendChat", ["npc", 0], "Hi."],
            ["ContentAPI.sendChat", ["npc", 0], "Bye.", -1],
        ])
    );
}

#[test]
fn roll_is_free_for_one_and_wins_on_a_draw_of_one() {
    let s = call(json!({ "draws": [1, 0] }), |m| {
        use content::everyday::roll;
        Ok(json!([roll(m, 1)?, roll(m, 4)?, roll(m, 4)?]))
    });
    assert_eq!(s["result"], json!([true, true, false]));
    assert_eq!(names(&s), ["RANDOM.nextInt", "RANDOM.nextInt"]);
}

#[test]
fn the_probe_records_its_passes_in_order() {
    let mut row = json!({
        "stackable": [995],
        "unstackable": [1925, 1931],
        "inventory": { "995": 100 },
    });
    row["npcs"] = json!([2342]);
    row["equipSlots"] = json!({ "1205": 3 });
    row["worn"] = json!({});
    row["npcShops"] = json!([520]);
    row["varps"] = json!({});
    row["varbits"] = json!({});
    row["actions"] = json!([
        { "op": "openProbe" },
        { "op": "handle", "c": 241, "b": 3 },
        { "op": "handle", "c": 241, "b": 3 },
        { "op": "handle", "c": 241, "b": 3 },
    ]);
    let out = native::evaluate_with(&row, &mut |model, action| {
        (action["op"] == "openProbe").then(|| {
            let registry = model.interp.registry();
            content::probe::prototype::<Model>(2342).init(model, &registry)?;
            let interp = model.interp.clone();
            Ok(json!(interp.open(model, 2342, &[Arg::Npc(0)])?))
        })
    });
    for (i, step) in out.as_array().unwrap().iter().enumerate() {
        assert_eq!(step["error"], J::Null, "step {i}: {step}");
    }
    let first = names(&out[1]);
    let expected = [
        "ContentAPI.addItem",
        "removeItem",
        "ContentAPI.addItemOrDrop",
        "ContentAPI.inInventory",
        "ContentAPI.setAttribute",
        "ContentAPI.getAttribute",
        "setVarp",
        "ContentAPI.getVarp",
        "setVarbit",
        "ContentAPI.getVarbit",
        "ContentAPI.sendChat",
        "ContentAPI.animate",
        "ContentAPI.visualize",
        "ContentAPI.animate",
        "ContentAPI.rewardXP",
        "ContentAPI.freeSlots",
        "apiMessage",
    ];
    // ContentAPI's calls: its recording stand-ins and the dialogue-dsl
    // adapter's removeItem(player, Item) and sendMessage, and the varp
    // setters under the quest kit's names.
    let api = |n: &&String| {
        n.starts_with("ContentAPI.")
            || ["removeItem", "apiMessage", "setVarp", "setVarbit"].contains(&n.as_str())
    };
    assert_eq!(
        first.iter().filter(api).collect::<Vec<_>>(),
        expected,
        "the first pass's calls"
    );
    // Coins, the pot and a bucket: 25 of 28 slots free.
    let message = content::probe::summary(true, 3, 77, 1, 25);
    assert!(
        out[1]["events"]
            .as_array()
            .unwrap()
            .contains(&json!(["apiMessage", 0, message])),
        "{}",
        out[1]["events"]
    );
    // The second pass fills the 25 slots and drops one; the bank holds 5
    // coins, then 4; nothing is worn.
    let second = content::probe::second_summary(0, 0, 4, true, false);
    assert!(
        out[2]["events"]
            .as_array()
            .unwrap()
            .contains(&json!(["apiMessage", 0, second])),
        "{}",
        out[2]["events"]
    );
    assert_eq!(
        names(&out[3])
            .iter()
            .filter(|n| n.starts_with("ContentAPI."))
            .collect::<Vec<_>>(),
        [
            "ContentAPI.openInterface",
            "ContentAPI.closeInterface",
            "ContentAPI.openNpcShop"
        ]
    );
}
