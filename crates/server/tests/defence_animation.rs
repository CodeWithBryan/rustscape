//! Replays `fixtures/defence-animation` (the unchanged original
//! `Properties.updateDefenceAnimation` over 264 cases, `cargo xtask
//! defence-animation-oracle`) against
//! `player::properties::Properties::update_defence_animation`: the field
//! afterwards (id, delay, priority and which object it is) and the exception.
use rs09_server::{
    definitions::{
        item::{ItemDefinition, Registry, Shared},
        property::Property,
    },
    inventory::{
        container::{ContainerType, Factory, SortType},
        item::Item,
    },
    player::properties::{DefenceError, DefenceSource, Properties},
    world::animation::{Animation, Priority},
};
use serde_json::{Value, json};

const FIXTURE: &str = include_str!("../../../fixtures/defence-animation/oracle.jsonl");

fn priority(name: &str) -> Priority {
    match name {
        "LOW" => Priority::Low,
        "MID" => Priority::Mid,
        "HIGH" => Priority::High,
        "VERY_HIGH" => Priority::VeryHigh,
        other => panic!("priority {other}"),
    }
}
fn animation(v: &Value) -> Animation {
    Animation::with(
        v["id"].as_i64().unwrap() as i32,
        v["delay"].as_i64().unwrap() as i32,
        Some(priority(v["priority"].as_str().unwrap())),
    )
}
/// A configuration value and the configured object, if it is an Animation.
fn config(v: &Value) -> (Option<Property>, Option<Animation>) {
    match v {
        Value::Null => (None, None),
        Value::String(s) => (Some(Property::Text(s.clone())), None),
        Value::Object(_) => {
            let a = animation(v);
            (Some(Property::Animation(a.shared())), Some(a))
        }
        other => panic!("config {other}"),
    }
}

#[test]
fn update_defence_animation_matches_the_original_over_every_case() {
    let registry = Registry::default();
    let factory = Factory::new(&registry);
    let mut cases = 0;
    for line in FIXTURE.lines().filter(|l| !l.is_empty()) {
        let row: Value = serde_json::from_str(line).unwrap();
        let mut properties = Properties::default();
        match &row["initial"] {
            Value::Null => properties.defence_animation = None,
            Value::String(s) => assert_eq!(s, "default"),
            v => properties.defence_animation = Some(animation(v)),
        }
        let before = properties.defence_animation.clone();
        let mut configured: Vec<(&str, Animation)> = Vec::new();
        let result = if row["kind"] == "npc" {
            let (p, a) = config(&row["npc"]);
            if let Some(a) = a {
                configured.push(("npc", a));
            }
            properties.update_defence_animation(DefenceSource::Npc(p.as_ref()))
        } else {
            let equipment = factory
                .create(14, ContainerType::Default, SortType::Id)
                .unwrap();
            for (name, slot) in [("shield", 5usize), ("weapon", 3)] {
                let s = &row[name];
                if !s["item"].as_bool().unwrap() {
                    continue;
                }
                let mut item = Item::default();
                if s["definition"].as_bool().unwrap() {
                    let mut definition = ItemDefinition::default();
                    let (p, a) = config(&s["config"]);
                    if let Some(p) = p {
                        definition.handlers.insert("defence_anim".into(), p);
                    }
                    if let Some(a) = a {
                        configured.push((name, a));
                    }
                    item.definition = Some(Shared::new(definition));
                }
                equipment.items().write()[slot] = Some(Shared::new(item));
            }
            properties.update_defence_animation(DefenceSource::Player(&equipment))
        };
        let expected = &row["expected"];
        let error = match result {
            Ok(()) => Value::Null,
            Err(DefenceError::Null) => json!("NullPointerException"),
            Err(DefenceError::Cast) => json!("ClassCastException"),
        };
        assert_eq!(error, expected["error"], "{line}");
        let after = match &properties.defence_animation {
            None => Value::Null,
            Some(a) => {
                let same = if before.as_ref().is_some_and(|b| b.same(a)) {
                    "initial"
                } else {
                    configured
                        .iter()
                        .find(|(_, c)| c.same(a))
                        .map_or("new", |(n, _)| n)
                };
                json!({
                    "id": a.id(),
                    "delay": a.delay(),
                    "priority": a.priority().map(Priority::name),
                    "same": same,
                })
            }
        };
        assert_eq!(after, expected["animation"], "{line}");
        cases += 1;
    }
    assert_eq!(cases, 264);
}
