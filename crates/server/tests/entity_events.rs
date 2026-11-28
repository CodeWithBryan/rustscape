//! Replays entity-events-oracle: the original Entity.hook, unhook and
//! dispatch with scripted hooks, through `world::entity_events`.
use rs09_server::world::entity_events::{self as ev, EventClass, Hook, Hooks};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const FIXTURE: &str = include_str!("../../../fixtures/entity-events/oracle.jsonl");
const PROVENANCE: &str = include_str!("../../../fixtures/entity-events/provenance.json");

/// A scripted hook: its name is its identity (each name is one object).
#[derive(Clone, Debug)]
struct Named(String);
impl Hook for Named {
    fn same(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

/// An event instance: its class key and the id the oracle gave it.
struct Instance {
    id: String,
    class: String,
}

#[derive(Debug)]
enum Failure {
    Injected,
    Scripted,
}

struct World {
    hooks: Vec<Hooks<String, Named>>,
    scripts: BTreeMap<String, Vec<Value>>,
    hook_calls: BTreeMap<String, usize>,
    calls: i64,
    fail_at: i64,
    events: Vec<Value>,
    made: usize,
}

/// `core.api.Event`'s constants this corpus names, as the generator's table.
fn api(name: &str) -> &'static str {
    match name {
        "Interacted" => "InteractionEvent",
        "ButtonClicked" => "ButtonClickEvent",
        "ItemEquipped" => "ItemEquipEvent",
        "ItemUnequipped" => "ItemUnequipEvent",
        "InterfaceOpened" => "InterfaceOpenEvent",
        "InterfaceClosed" => "InterfaceCloseEvent",
        "DialogueOptionSelected" => "DialogueOptionSelectionEvent",
        "DialogueClosed" => "DialogueCloseEvent",
        "PickedUp" => "PickUpEvent",
        "Tick" => "TickEvent",
        "XpGained" => "XPGainEvent",
        "PrayerActivated" => "PrayerActivatedEvent",
        "SelfDeath" => "SelfDeathEvent",
        "NPCKilled" => "NPCKillEvent",
        "UsedWith" => "UseWithEvent",
        other => panic!("api constant {other}"),
    }
}

/// A class key as the oracle names it: an event class's simple name, or the
/// `Event` interface or `Object` (never a dispatched event's class).
fn key(name: &str) -> String {
    if name != "Event" && name != "Object" {
        assert!(EventClass::from_simple_name(name).is_some(), "{name}");
    }
    name.to_string()
}

impl World {
    fn new(case: &Value) -> Self {
        let scripts = case["hooks"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), v.as_array().unwrap().clone()))
            .collect();
        Self {
            hooks: (0..case["entities"].as_u64().unwrap())
                .map(|_| Hooks::default())
                .collect(),
            scripts,
            hook_calls: BTreeMap::new(),
            calls: 0,
            fail_at: case.get("failAt").and_then(Value::as_i64).unwrap_or(0),
            events: Vec::new(),
            made: 0,
        }
    }

    fn event(&mut self, spec: &Value) -> Instance {
        let class = key(spec[0].as_str().unwrap());
        let id = format!("v{}", self.made);
        self.made += 1;
        Instance { id, class }
    }

    fn run(&mut self, op: &[Value]) -> Result<(), Failure> {
        let entity = || op[1].as_u64().unwrap() as usize;
        let named = |v: &Value| Named(v.as_str().unwrap().to_string());
        match op[0].as_str().unwrap() {
            "hook" => {
                self.events
                    .push(json!(["hook", op[1], op[2], op[3]]));
                ev::hook(self, &entity(), key(op[2].as_str().unwrap()), named(&op[3]))
            }
            "hookApi" => {
                self.events
                    .push(json!(["hookApi", op[1], op[2], op[3]]));
                let class = api(op[2].as_str().unwrap());
                self.events.push(json!(["class", class]));
                ev::hook(self, &entity(), key(class), named(&op[3]))
            }
            "hookEvent" => {
                let e = self.event(&op[2]);
                self.events
                    .push(json!(["hookEvent", op[1], e.id, op[3]]));
                ev::hook_event(self, &entity(), &e, named(&op[3]))
            }
            "unhook" => {
                self.events.push(json!(["unhook", op[1], op[2]]));
                ev::unhook(self, &entity(), &named(&op[2]))
            }
            "dispatch" => {
                let e = self.event(&op[2]);
                self.events
                    .push(json!(["dispatch", op[1], e.id, e.class]));
                ev::dispatch(self, &entity(), &e)?;
                self.events.push(json!(["dispatched", op[1], e.id]));
                Ok(())
            }
            "throw" => {
                self.events.push(json!(["throw"]));
                Err(Failure::Scripted)
            }
            other => panic!("operation {other}"),
        }
    }

    fn snapshot(&self) -> Value {
        let mut out = serde_json::Map::new();
        for (i, hooks) in self.hooks.iter().enumerate() {
            let sorted: BTreeMap<&String, Vec<&str>> = hooks
                .lists()
                .map(|(k, list)| (k, list.iter().map(|h| h.0.as_str()).collect()))
                .collect();
            let rows: Vec<Value> = sorted.into_iter().map(|(k, v)| json!([k, v])).collect();
            out.insert(format!("e{i}"), Value::Array(rows));
        }
        Value::Object(out)
    }
}

impl ev::Host for World {
    type Entity = usize;
    type Key = String;
    type Hook = Named;
    type Event = Instance;
    type Error = Failure;

    fn key(&self, event: &Instance) -> String {
        event.class.clone()
    }
    fn hooks(&mut self, entity: &usize) -> Result<&mut Hooks<String, Named>, Failure> {
        Ok(&mut self.hooks[*entity])
    }
    fn process(&mut self, hook: &Named, entity: &usize, event: &Instance) -> Result<(), Failure> {
        let count = self.hook_calls.entry(hook.0.clone()).or_default();
        let call = *count;
        *count += 1;
        self.events.push(json!([
            "process",
            hook.0,
            format!("e{entity}"),
            event.id,
            event.class
        ]));
        self.calls += 1;
        if self.calls == self.fail_at {
            return Err(Failure::Injected);
        }
        let actions = self.scripts[&hook.0]
            .get(call)
            .map(|a| a.as_array().unwrap().clone())
            .unwrap_or_default();
        for action in actions {
            self.run(action.as_array().unwrap())?;
        }
        Ok(())
    }
}

fn replay(case: &Value) -> Value {
    let mut world = World::new(case);
    let mut steps = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.events.clear();
        let error = match world.run(op.as_array().unwrap()) {
            Ok(()) => Value::Null,
            Err(Failure::Injected) => json!("Injected"),
            Err(Failure::Scripted) => json!("Scripted"),
        };
        steps.push(json!({
            "error": error,
            "events": world.events.clone(),
            "hooks": world.snapshot(),
        }));
    }
    json!({"calls": world.calls, "steps": steps})
}

#[test]
fn fixture_matches_provenance() {
    let provenance: Value = serde_json::from_str(PROVENANCE).unwrap();
    let digest = format!("{:x}", Sha256::digest(FIXTURE.as_bytes()));
    assert_eq!(provenance["fixtureSha256"], json!(digest));
    assert_eq!(
        provenance["caseCount"].as_u64().unwrap() as usize,
        FIXTURE.lines().count()
    );
}

#[test]
fn event_classes_are_the_originals_in_order() {
    let provenance: Value = serde_json::from_str(PROVENANCE).unwrap();
    let names: Vec<&str> = EventClass::ALL.iter().map(|c| c.simple_name()).collect();
    let original: Vec<&str> = provenance["eventClasses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(names, original);
    for c in EventClass::ALL {
        assert_eq!(EventClass::from_simple_name(c.simple_name()), Some(c));
    }
}

#[test]
fn replays_every_case() {
    let mut failures = Vec::new();
    let mut cases = 0;
    for line in FIXTURE.lines() {
        let row: Value = serde_json::from_str(line).unwrap();
        cases += 1;
        let got = replay(&row);
        if got != row["expected"] {
            failures.push(row["name"].as_str().unwrap().to_string());
        }
    }
    assert_eq!(cases, 520);
    assert!(failures.is_empty(), "{} of {cases} differ: {:?}", failures.len(), &failures[..failures.len().min(10)]);
}
