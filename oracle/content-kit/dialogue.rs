//! Replay of a dialogue content corpus (oracle/content-kit/dialogue.py) over
//! the dialogue-dsl recording host (oracle/dialogue-dsl/native.rs): the kit's
//! actions `register` (the ported plugin's prototype, then `init`), `openId`
//! (`DialogueInterpreter.open(id, npc)`), `openArgs`
//! (`DialogueInterpreter.open(id, args...)`), `registerOption`, `option`,
//! `sceneryOption`, `itemOption`, `dig`,
//! `defineComponent`, `component`, `runTask` (a task runTask kept) and
//! `attrCall` (a function object stored as an attribute) and `pulse` (one
//! `pulse()` of a kept pulse) (oracle/content-kit/ops)
//! on top of the corpus's own.
//! A content test includes both files as sibling modules:
//!
//! ```ignore
//! #[path = "../../../oracle/dialogue-dsl/native.rs"]
//! mod native;
//! #[path = "../../../oracle/content-kit/dialogue.rs"]
//! mod kit;
//! ```
use super::native::{self, Model};
use rs09_server::world::dialogue::{Arg, Plugin, Result};
use serde_json::{Value as J, json};

/// The native prototype of a scanned class name (`content::dialogue_plugin`).
pub type Prototype = fn(&str) -> Option<Plugin<Model>>;

/// Actions a replay adds to the kit's (oracle/barcrawl's own ops): `Some`
/// when it handled the action.
pub type Extra = fn(&mut Model, &J) -> Option<Result<J>>;

/// Replays one case.
#[allow(dead_code)] // the barcrawl replay uses evaluate_extended
pub fn evaluate(row: &J, prototype: Prototype) -> J {
    evaluate_extended(row, prototype, |_, _| None)
}

/// [`evaluate`] with `extra`'s actions tried first.
pub fn evaluate_extended(row: &J, prototype: Prototype, extra: Extra) -> J {
    native::evaluate_with(row, &mut |model, action| {
        if let Some(done) = extra(model, action) {
            return Some(done);
        }
        kit_action(model, action, prototype)
    })
}

fn kit_action(model: &mut Model, action: &J, prototype: Prototype) -> Option<Result<J>> {
    match action["op"].as_str()? {
        "register" => Some(register(model, action, prototype)),
        // An inner dialogue class (ops/registerInner.java: built on a new
        // instance of its declaring class, then `init()`): the same
        // registration of the port.
        "registerInner" => Some(register(model, action, prototype)),
        "openId" => Some(open_id(model, action)),
        "openArgs" => Some(open_args(model, action)),
        "registerOption" => Some(register_option(model, action)),
        "option" => Some(option(model, action)),
        "sceneryOption" => Some(scenery_option(model, action)),
        "itemOption" => Some(item_option(model, action)),
        "dig" => Some(dig(model, action)),
        "useWith" => Some(use_with(model, action)),
        "useItem" => Some(use_item(model, action)),
        "zone" => Some(zone(model, action)),
        // A content class's static field cleared (ops/resetStatic.java): the
        // model keeps no static state across cases.
        "resetStatic" => Some(Ok(J::Null)),
        "defineComponent" => Some(define_component(model, action)),
        "component" => Some(component(model, action)),
        "runTask" => Some(super::hosts::run_kept_task(
            model,
            action["i"].as_u64().unwrap() as usize,
        )),
        "attrCall" => Some(super::hosts::call_attribute(
            model,
            action["key"].as_str().unwrap(),
        )),
        "pulse" => Some(super::hosts::run_kept_pulse(
            model,
            action["i"].as_u64().unwrap() as usize,
        )),
        _ => None,
    }
}

/// ClassScanner's DIALOGUE branch: the prototype, then `init()`.
fn register(model: &mut Model, a: &J, prototype: Prototype) -> Result<J> {
    let class = a["class"].as_str().unwrap();
    let plugin = prototype(class).unwrap_or_else(|| panic!("no native port of {class}"));
    let registry = model.interp.registry();
    plugin.init(model, &registry)?;
    Ok(J::Null)
}

/// ClassScanner's OPTION_HANDLER branch: the handler's `newInstance(null)`.
fn register_option(model: &mut Model, a: &J) -> Result<J> {
    let class = a["class"].as_str().unwrap();
    let handler = rs09_server::world::content::npc_option_handler::<Model>(class)
        .unwrap_or_else(|| panic!("no native port of {class}"));
    (handler.new_instance)(model)?;
    Ok(J::Null)
}

/// The NPC option handler stored under "option:<name>" in the NPC's
/// definition (an unrecorded harness lookup, as DialogueOps.java's), then its
/// `handle(player, npc, name)`; "none" when nothing is stored.
fn option(model: &mut Model, a: &J) -> Result<J> {
    let npc = a["npc"].as_u64().unwrap() as usize;
    let id = model.source["npcs"]
        .as_array()
        .map_or(494, |l| l[npc].as_i64().unwrap());
    let name = a["option"].as_str().unwrap();
    let Some(class) = model.kit.get(&format!("npcHandler:{id}:option:{name}")) else {
        return Ok(json!("none"));
    };
    let class = class.as_str().unwrap().to_owned();
    let handler = rs09_server::world::content::npc_option_handler::<Model>(&class).unwrap();
    let player = model.node.clone();
    Ok(json!((handler.handle)(model, &player, &npc, name)?))
}

/// The scenery option handler stored under "option:<name>" in the
/// scenery's definition (an unrecorded harness lookup, as
/// ops/sceneryOption.java's), then its `handle(player, new Scenery(id,
/// at), name)`; "none" when nothing is stored.
fn scenery_option(model: &mut Model, a: &J) -> Result<J> {
    let id = a["id"].as_i64().unwrap() as i32;
    let name = a["option"].as_str().unwrap();
    let at: Vec<i32> = a["at"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_i64().unwrap() as i32)
        .collect();
    let Some(class) = model.kit.get(&format!("sceneryHandler:{id}:option:{name}")) else {
        return Ok(json!("none"));
    };
    let class = class.as_str().unwrap().to_owned();
    let handler = rs09_server::world::content::scenery_option_handler::<Model>(&class)
        .unwrap_or_else(|| panic!("no native scenery side of {class}"));
    let player = model.node.clone();
    let scenery = rs09_server::world::content::SceneryRef {
        id,
        at: [at[0], at[1], at[2]],
    };
    Ok(json!((handler.handle)(model, &player, &scenery, name)?))
}

/// The item option handler stored under "option:<name>" in the item's
/// definition (an unrecorded harness lookup, as ops/itemOption.java's), then
/// its `handle(player, new Item(id, amount), name)`; "none" when nothing is
/// stored.
fn item_option(model: &mut Model, a: &J) -> Result<J> {
    let id = a["id"].as_i64().unwrap() as i32;
    let name = a["option"].as_str().unwrap();
    let Some(class) = model.kit.get(&format!("itemHandler:{id}:option:{name}")) else {
        return Ok(json!("none"));
    };
    let class = class.as_str().unwrap().to_owned();
    let amount = a.get("amount").map_or(1, |v| v.as_i64().unwrap() as i32);
    rs09_server::world::dialogue_dsl::Host::new_item_amount(model, id, amount)?;
    let handler = rs09_server::world::content::item_option_handler::<Model>(&class)
        .unwrap_or_else(|| panic!("no native item side of {class}"));
    let player = model.node.clone();
    Ok(json!((handler.handle)(model, &player, id, name)?))
}

/// The first UseWithHandler at the scenery (OBJECT_TYPE) that allows the
/// used item (an unrecorded harness lookup, as ops/useWith.java's): the item
/// made, then its `handle(event)`; "none" when there is none.
fn use_with(model: &mut Model, a: &J) -> Result<J> {
    let item = a["item"].as_i64().unwrap() as i32;
    let id = a["with"].as_i64().unwrap() as i32;
    let at: Vec<i32> = a["at"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_i64().unwrap() as i32)
        .collect();
    let Some(entry) = model.kit.get(&format!("useHandler:{id}")).cloned() else {
        return Ok(json!("none"));
    };
    // One allowed item, or a list of them (BKCabbagePlugin's two cabbages).
    let allowed = match &entry[1] {
        J::Array(items) => items.iter().any(|v| v.as_i64() == Some(item as i64)),
        v => v.as_i64() == Some(item as i64),
    };
    if !allowed {
        return Ok(json!("none"));
    }
    let class = entry[0].as_str().unwrap().to_owned();
    rs09_server::world::dialogue_dsl::Host::new_item_amount(model, item, 1)?;
    let handle = rs09_server::world::content::use_with_handler::<Model>(&class)
        .unwrap_or_else(|| panic!("no native use handler of {class}"));
    let player = model.node.clone();
    let scenery = rs09_server::world::content::SceneryRef {
        id,
        at: [at[0], at[1], at[2]],
    };
    Ok(json!(handle(model, &player, item, &scenery)?))
}

/// The first UseWithHandler at the base item (ITEM_TYPE) that allows the
/// used item (an unrecorded harness lookup, as ops/useItem.java's): both
/// items made, then its `handle(event)`; "none" when there is none.
fn use_item(model: &mut Model, a: &J) -> Result<J> {
    let item = a["item"].as_i64().unwrap() as i32;
    let with = a["with"].as_i64().unwrap() as i32;
    let entries = model
        .kit
        .get(&format!("useItemHandler:{with}"))
        .cloned()
        .unwrap_or(json!([]));
    for entry in entries.as_array().unwrap() {
        let allows = entry[1]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_i64() == Some(item as i64));
        if !allows {
            continue;
        }
        let class = entry[0].as_str().unwrap().to_owned();
        rs09_server::world::dialogue_dsl::Host::new_item_amount(model, item, 1)?;
        rs09_server::world::dialogue_dsl::Host::new_item_amount(model, with, 1)?;
        let handle = rs09_server::world::content::use_item_handler::<Model>(&class)
            .unwrap_or_else(|| panic!("no native item use handler of {class}"));
        let player = model.node.clone();
        return Ok(json!(handle(model, &player, item, with)?));
    }
    Ok(json!("none"))
}

/// The zone ZoneBuilder.configure was last given in the case world (an
/// unrecorded harness lookup, as ops/zone.java's): its `enter(player)`, or
/// its `leave(player, logout)` for "do": "leave"; "none" without one.
fn zone(model: &mut Model, a: &J) -> Result<J> {
    use rs09_server::world::content::draynor::draynor_manor_plugin as dm;
    let Some(class) = model.kit.get("zone").and_then(J::as_str).map(str::to_owned) else {
        return Ok(json!("none"));
    };
    assert_eq!(class, dm::LEVER_CLASS, "no native zone of {class}");
    let player = model.node.clone();
    let done = if a["do"] == json!("leave") {
        dm::zone_leave(model, &player)?
    } else {
        dm::zone_enter(model, &player)?
    };
    Ok(json!(done))
}

/// The DigAction DigSpadeHandler holds at a location (an unrecorded harness
/// lookup, as ops/dig.java's), run for the player; "none" when nothing is
/// registered there.
fn dig(model: &mut Model, a: &J) -> Result<J> {
    let at: Vec<i64> = a["at"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_i64().unwrap())
        .collect();
    let Some(class) = model.kit.get(&format!("dig:{}:{}:{}", at[0], at[1], at[2])) else {
        return Ok(json!("none"));
    };
    let class = class.as_str().unwrap().to_owned();
    let run = rs09_server::world::content::dig_action::<Model>(&class)
        .unwrap_or_else(|| panic!("no native dig action of {class}"));
    let player = model.node.clone();
    run(model, &player)?;
    Ok(J::Null)
}

/// A ComponentPlugin class's `newInstance(null)` (ops/defineComponent.java).
fn define_component(model: &mut Model, a: &J) -> Result<J> {
    let class = a["class"].as_str().unwrap();
    let plugin = rs09_server::world::content::component_plugin::<Model>(class)
        .unwrap_or_else(|| panic!("no native port of {class}"));
    (plugin.new_instance)(model)?;
    Ok(J::Null)
}

/// The ComponentPlugin set on the component's definition (an unrecorded
/// harness lookup, as ops/component.java's), then its `handle(player, new
/// Component(iface), opcode, button, slot, item)`; "none" when none is set.
fn component(model: &mut Model, a: &J) -> Result<J> {
    let n = |k: &str| a[k].as_i64().unwrap() as i32;
    let iface = n("iface");
    let Some(class) = model.kit.get(&format!("componentPlugin:{iface}")) else {
        return Ok(json!("none"));
    };
    let class = class.as_str().unwrap().to_owned();
    let plugin = rs09_server::world::content::component_plugin::<Model>(&class).unwrap();
    let player = model.node.clone();
    // `new Component(iface)` (unrecorded, but it takes the next ref).
    model.new_component(iface);
    let args = [iface, n("opcode"), n("button"), n("slot"), n("item")];
    Ok(json!((plugin.handle)(model, &player, args)?))
}

/// `player.getDialogueInterpreter().open(id, npc)`, or `open(id)`.
fn open_id(model: &mut Model, a: &J) -> Result<J> {
    let key = a["key"].as_i64().unwrap() as i32;
    let args: Vec<Arg<Model>> = a["npc"]
        .as_u64()
        .map(|n| Arg::Npc(n as usize))
        .into_iter()
        .collect();
    let interp = model.interp.clone();
    Ok(json!(interp.open(model, key, &args)?))
}

/// `player.getDialogueInterpreter().open(id, args...)` (ops/openArgs.java):
/// each argument as helpers/openArg.java builds it, in order, before the
/// open.
fn open_args(model: &mut Model, a: &J) -> Result<J> {
    let key = a["key"].as_i64().unwrap() as i32;
    let mut args = Vec::new();
    for v in a["args"].as_array().unwrap() {
        args.push(open_arg(model, v)?);
    }
    let interp = model.interp.clone();
    Ok(json!(interp.open(model, key, &args)?))
}

/// One `openArgs` argument: a JSON boolean, integer, string or null as
/// itself, `{"npc": i}` the case's NPC i (out of range: Index, as
/// `npcs.get` throws before the open), `{"item": [id, amount]}` a new Item
/// (recorded "newItem"), passed as
/// `rs09_server::world::content::java_plugin::item_value`. The generator
/// refuses a fraction, so a corpus never holds one.
fn open_arg(model: &mut Model, v: &J) -> Result<Arg<Model>> {
    Ok(match v {
        J::Null => Arg::Null,
        J::Bool(b) => Arg::Bool(*b),
        J::Number(n) => Arg::Int(n.as_i64().expect("openArgs: integers only") as i32),
        J::String(s) => Arg::Text(s.encode_utf16().collect()),
        J::Object(o) if o.contains_key("npc") => {
            let index = o["npc"].as_i64().expect("openArgs: an integer npc index");
            if index < 0 || index as usize >= model.npc_count() {
                return Err(rs09_server::world::dialogue::Error::Index);
            }
            Arg::Npc(index as usize)
        }
        J::Object(o) if o.contains_key("item") => {
            let (id, amount) = (
                o["item"][0].as_i64().unwrap(),
                o["item"][1].as_i64().unwrap(),
            );
            let item = rs09_server::world::dialogue_dsl::Host::new_item_amount(
                model,
                id as i32,
                amount as i32,
            )?;
            rs09_server::world::content::java_plugin::item_value(item)
        }
        other => panic!("openArgs argument {other}"),
    })
}

/// The world's `GameWorld.settings?.name` (DialogueOps.java's `settings()`),
/// read by content: the kit's GameWorld stand-in records a read from a
/// `content.` class as "GameWorld.settings" (the dialogue core's own read,
/// native.rs `server_name`, stays "settings").
pub fn settings_name(model: &mut Model) -> Result<Option<Vec<u16>>> {
    model.emit("GameWorld.settings", vec![])?;
    let source = &model.source;
    if source.get("settings") == Some(&J::Null) {
        return Ok(None);
    }
    let name = source["serverName"].as_str().unwrap_or("2009scape");
    Ok(Some(name.encode_utf16().collect()))
}

/// The first difference between a native and an original snapshot.
pub fn difference(a: &J, b: &J, path: String) -> Option<String> {
    if a == b {
        return None;
    }
    if let (Some(a), Some(b)) = (a.as_array(), b.as_array())
        && a.len() == b.len()
    {
        for (i, (a, b)) in a.iter().zip(b).enumerate() {
            if let Some(d) = difference(a, b, format!("{path}/{i}")) {
                return Some(d);
            }
        }
    }
    if let (Some(a), Some(b)) = (a.as_object(), b.as_object()) {
        for key in a.keys().chain(b.keys()) {
            if let Some(d) = difference(
                a.get(key).unwrap_or(&J::Null),
                b.get(key).unwrap_or(&J::Null),
                format!("{path}/{key}"),
            ) {
                return Some(d);
            }
        }
    }
    Some(format!("{path}: native={a}, original={b}"))
}

/// Replays every case of a corpus (on a thread with a large stack, as the
/// dialogue-dsl replay does) and checks the case counts against its
/// provenance. Panics with the first difference, and refuses a corpus that
/// is not a port yet: no designed cases, or a scope that still says TODO
/// (what the scaffold writes).
#[allow(dead_code)] // the barcrawl replay uses replay_extended
pub fn replay(topic: &'static str, corpus: &'static str, provenance: &str, prototype: Prototype) {
    replay_extended(topic, corpus, provenance, prototype, |_, _| None)
}

/// [`replay`] with `extra`'s actions (see [`evaluate_extended`]).
pub fn replay_extended(
    topic: &'static str,
    corpus: &'static str,
    provenance: &str,
    prototype: Prototype,
    extra: Extra,
) {
    let p: J = serde_json::from_str(provenance).unwrap();
    assert!(
        p["coverage"]["designedCases"].as_u64().unwrap_or(0) > 0,
        "{topic}: the corpus has no designed cases (fill oracle/{topic}/cases.py)"
    );
    assert!(
        !p["scope"].as_str().unwrap_or("TODO").contains("TODO"),
        "{topic}: the provenance scope still says TODO"
    );
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .stack_size(32 << 20)
        .spawn(move || {
            let (mut cases, mut failures) = (0usize, 0usize);
            for (i, line) in corpus.lines().enumerate() {
                let row: J = serde_json::from_str(line).unwrap();
                let actual = evaluate_extended(&row, prototype, extra);
                if let Some(diff) = difference(&actual, &row["expected"], String::new()) {
                    tx.send(Err(format!("{topic} case {i} ({}): {diff}", row["name"])))
                        .unwrap();
                    return;
                }
                cases += 1;
                failures += usize::from(row["onlyLast"] == J::Bool(true));
            }
            tx.send(Ok((cases, failures))).unwrap();
        })
        .unwrap();
    let (cases, failures) = rx
        .recv_timeout(std::time::Duration::from_secs(300))
        .expect("the replay deadlocked")
        .unwrap();
    assert_eq!(p["caseCount"], cases, "{topic}: provenance caseCount");
    assert_eq!(
        p["coverage"]["failureCases"], failures,
        "{topic}: failure cases"
    );
    assert_eq!(corpus.lines().count(), cases);
    use sha2::{Digest, Sha256};
    let hash: String = Sha256::digest(corpus.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(p["fixtureSha256"], hash, "{topic}: the fixture's hash");
}
