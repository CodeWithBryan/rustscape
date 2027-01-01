//! Replay of a listener content corpus (oracle/content-kit/listener.py) over
//! the dialogue-dsl recording host (oracle/dialogue-dsl/native.rs): the
//! recording host's [`ListenerHost`] (each registration recorded as the
//! oracle's recording InteractionListeners records it, its handler kept under
//! the original's key) and the kit's actions `define`, `interact`, `use`,
//! `equip` and `dest` (oracle/content-kit/ListenerOps.java). A listener test
//! includes it beside the dialogue kit's files:
//!
//! ```ignore
//! #[path = "../../../oracle/dialogue-dsl/native.rs"]
//! mod native;
//! #[path = "../../../oracle/content-kit/dialogue.rs"]
//! mod kit;
//! #[path = "../../../oracle/content-kit/hosts.rs"]
//! mod hosts;
//! #[path = "../../../oracle/content-kit/listener.rs"]
//! mod listener;
//! ```
use super::{
    kit,
    native::{self, Model},
};
use rs09_server::world::{
    content::{
        self,
        listener::{Dest, Handler, ListenerHost, Node, On, Registration, Use},
    },
    dialogue::{Arg, Host as _, NodeHandle, Result},
};
use serde_json::{Value as J, json};
use std::{cell::RefCell, collections::HashMap};

/// The handlers registered in the current case, by the original's keys, and
/// the labels of the function objects ("L<n>" by first registration).
#[derive(Default)]
struct Registered {
    on: HashMap<String, On<Model>>,
    uses: HashMap<String, Use<Model>>,
    dest: HashMap<String, Dest<Model>>,
    labels: Vec<String>,
    /// The listener instances made so far (`define`): a lambda that
    /// captures `this` is a new function object for each.
    instances: usize,
    /// The InterfaceListener classes defined in the case (`iface` define).
    interfaces: Vec<String>,
}

thread_local! {
    static REGISTERED: RefCell<Registered> = RefCell::new(Registered::default());
}

/// The label of a handler of `class`: assigned at the first registration of
/// its function object, as `Listen.label` does (before the registration is
/// recorded, so a failing record still assigns it). A lambda that captures
/// `this` is a new object for each listener instance.
fn label<F>(class: &str, handler: &Handler<F>) -> String {
    REGISTERED.with(|r| {
        let mut r = r.borrow_mut();
        let identity = if handler.this {
            format!("{class}${}#{}", handler.name, r.instances)
        } else {
            format!("{class}${}", handler.name)
        };
        let n = match r.labels.iter().position(|l| *l == identity) {
            Some(n) => n,
            None => {
                r.labels.push(identity);
                r.labels.len() - 1
            }
        };
        format!("L{n}")
    })
}

/// The original's lowercasing of an option (`String.toLowerCase()` in the
/// oracle's en-US locale: the JDK's ROOT casing, ported in
/// `rs09_game_core::java_lower`).
fn lower(option: &str) -> String {
    rs09_game_core::java_lower::lowercase_root(option)
}

fn store_on(keys: Vec<String>, handler: On<Model>) {
    REGISTERED.with(|r| {
        r.borrow_mut()
            .on
            .extend(keys.into_iter().map(|k| (k, handler)))
    });
}

fn store_use(keys: Vec<String>, handler: Use<Model>) {
    REGISTERED.with(|r| {
        r.borrow_mut()
            .uses
            .extend(keys.into_iter().map(|k| (k, handler)))
    });
}

fn store_dest(keys: Vec<String>, handler: Dest<Model>) {
    REGISTERED.with(|r| {
        r.borrow_mut()
            .dest
            .extend(keys.into_iter().map(|k| (k, handler)))
    });
}

impl ListenerHost for Model {
    type Scenery = usize;
    fn listen(&mut self, class: &'static str, registration: Registration<Self>) -> Result<()> {
        // Recorded as called, then stored (a failing record stores nothing).
        match registration {
            Registration::Add {
                id,
                kind,
                options,
                handler,
            } => {
                let l = label(class, &handler);
                self.emit(
                    "listen.add",
                    vec![json!(id), json!(kind), json!(options), json!(l)],
                )?;
                let keys = options
                    .iter()
                    .map(|o| format!("{id}:{kind}:{}", lower(o)))
                    .collect();
                store_on(keys, handler);
            }
            Registration::AddIds {
                ids,
                kind,
                options,
                handler,
            } => {
                let l = label(class, &handler);
                self.emit(
                    "listen.addIds",
                    vec![json!(ids), json!(kind), json!(options), json!(l)],
                )?;
                let keys = ids
                    .iter()
                    .flat_map(|id| {
                        options
                            .iter()
                            .map(move |o| format!("{id}:{kind}:{}", lower(o)))
                    })
                    .collect();
                store_on(keys, handler);
            }
            Registration::AddOptions {
                options,
                kind,
                handler,
            } => {
                let l = label(class, &handler);
                self.emit(
                    "listen.addOptions",
                    vec![json!(options), json!(kind), json!(l)],
                )?;
                let keys = options
                    .iter()
                    .map(|o| format!("{kind}:{}", lower(o)))
                    .collect();
                store_on(keys, handler);
            }
            Registration::AddUse {
                kind,
                used,
                with,
                handler,
            } => {
                let l = label(class, &handler);
                self.emit(
                    "listen.addUse",
                    vec![json!(kind), json!(used), json!(with), json!(l)],
                )?;
                let keys = with.iter().map(|w| format!("{used}:{w}:{kind}")).collect();
                store_use(keys, handler);
            }
            Registration::AddUses {
                kind,
                used,
                with,
                handler,
            } => {
                let l = label(class, &handler);
                self.emit(
                    "listen.addUses",
                    vec![json!(kind), json!(used), json!(with), json!(l)],
                )?;
                let keys = used
                    .iter()
                    .flat_map(|u| with.iter().map(move |w| format!("{u}:{w}:{kind}")))
                    .collect();
                store_use(keys, handler);
            }
            Registration::AddUseAny {
                kind,
                with,
                handler,
            } => {
                let l = label(class, &handler);
                self.emit("listen.addUseAny", vec![json!(kind), json!(with), json!(l)])?;
                let keys = with.iter().map(|w| format!("{w}:{kind}")).collect();
                store_use(keys, handler);
            }
            Registration::AddEquip { id, handler } => {
                let l = label(class, &handler);
                self.emit("listen.addEquip", vec![json!(id), json!(l)])?;
                store_on(vec![format!("equip:{id}")], handler);
            }
            Registration::AddUnequip { id, handler } => {
                let l = label(class, &handler);
                self.emit("listen.addUnequip", vec![json!(id), json!(l)])?;
                store_on(vec![format!("unequip:{id}")], handler);
            }
            Registration::Dest { kind, id, handler } => {
                let l = label(class, &handler);
                self.emit("listen.dest", vec![json!(kind), json!(id), json!(l)])?;
                store_dest(vec![format!("{kind}:{id}")], handler);
            }
            Registration::DestOptions {
                kind,
                options,
                handler,
            } => {
                let l = label(class, &handler);
                self.emit(
                    "listen.destOptions",
                    vec![json!(kind), json!(options), json!(l)],
                )?;
                let keys = options
                    .iter()
                    .map(|o| format!("{kind}:{}", lower(o)))
                    .collect();
                store_dest(keys, handler);
            }
            Registration::DestIds {
                kind,
                ids,
                options,
                handler,
            } => {
                let l = label(class, &handler);
                self.emit(
                    "listen.destIds",
                    vec![json!(kind), json!(ids), json!(options), json!(l)],
                )?;
                let keys = ids
                    .iter()
                    .flat_map(|id| {
                        options
                            .iter()
                            .map(move |o| format!("{kind}:{id}:{}", lower(o)))
                    })
                    .collect();
                store_dest(keys, handler);
            }
        }
        Ok(())
    }
    fn scenery_id(&mut self, scenery: &usize) -> Result<i32> {
        self.emit("sceneryId", vec![json!(scenery)])?;
        Ok(scenery_entry(self, *scenery)[0])
    }
    fn scenery_location(&mut self, scenery: &usize) -> Result<[i32; 3]> {
        self.emit("sceneryLocation", vec![json!(scenery)])?;
        let [_, x, y, z] = scenery_entry(self, *scenery);
        Ok([x, y, z])
    }
    fn replace_scenery(
        &mut self,
        scenery: &usize,
        with: i32,
        ticks: i32,
        location: Option<[i32; 3]>,
    ) -> Result<()> {
        self.emit(
            "replaceScenery",
            vec![json!(scenery), json!(with), json!(ticks), json!(location)],
        )
    }
    fn open_dialogue(
        &mut self,
        player: &NodeHandle,
        key: i32,
        args: &[Arg<Model>],
    ) -> Result<bool> {
        // player.dialogueInterpreter (recorded "interpreter"), then the open.
        let interpreter = self
            .interpreter(player)?
            .ok_or(rs09_server::world::dialogue::Error::Null)?;
        interpreter.open(self, key, args)
    }
    fn handle_autowalk_door(&mut self, _: &NodeHandle, door: Option<&usize>) -> Result<bool> {
        // The listener stand-in ContentAPIDoors.kt: recorded with the
        // player's and the scenery's oids (null for none), answering true.
        self.emit("handleAutowalkDoor", vec![json!(0), json!(door)])?;
        Ok(true)
    }
    fn open_interface(&mut self, _: &NodeHandle, id: i32) -> Result<()> {
        // player.interfaceManager (recorded "manager"), Component(id) (not
        // recorded), then open (recorded "openInterface" with its ref).
        self.emit("manager", vec![json!(0)])?;
        let component = self.new_component(id);
        self.emit("openInterface", vec![json!(0), json!(component)])
    }
    fn player_location(&mut self, player: &NodeHandle) -> Result<Option<[i32; 3]>> {
        // The kit Player's getLocation (recorded "location").
        let at = rs09_server::world::dialogue_dsl::Host::location(self, player)?;
        Ok(at.map(|(x, y, z)| [x, y, z]))
    }
    fn get_scenery(&mut self, [x, y, z]: [i32; 3]) -> Result<Option<usize>> {
        // The listener stand-in ContentAPIScenery.kt: recorded with the
        // coordinates, answering the case world's scenery node there.
        self.emit("getScenery", vec![json!(x), json!(y), json!(z)])?;
        let count = self.source["scenery"].as_array().map_or(0, Vec::len);
        Ok((0..count).find(|&i| scenery_entry(self, i)[1..] == [x, y, z]))
    }
    fn ground_create(
        &mut self,
        owner: Option<&NodeHandle>,
        item: &usize,
        [x, y, z]: [i32; 3],
    ) -> Result<()> {
        // The quest kit's GroundItemManager.create: "groundCreate" with the
        // item's id and amount, the location and the owner's oid.
        let id = self.item_id(item)?;
        let amount = self.item_amount(item)?;
        let who = owner.map_or(J::Null, |_| json!(0));
        self.emit(
            "groundCreate",
            vec![json!(id), json!(amount), json!([x, y, z]), who],
        )
    }
    fn ground_item_exists(
        &mut self,
        id: i32,
        at: [i32; 3],
        player: Option<&NodeHandle>,
    ) -> Result<bool> {
        let found = rs09_server::world::content::lumbridge::tutors::Host::ground_item(
            self,
            id,
            &(at[0], at[1], at[2]),
            player,
        )?;
        Ok(found.is_some())
    }
    fn run_item_listener(
        &mut self,
        id: i32,
        option: &str,
        player: &NodeHandle,
        item: &usize,
    ) -> Result<bool> {
        // The listener stand-in InteractionListeners.run: recorded
        // "listen.run" (id, ITEM, option), then the lambda `interact`'s
        // lookup finds, invoked with the item node; false when none.
        let kind = content::listener::ITEM;
        self.emit("listen.run", vec![json!(id), json!(kind), json!(option)])?;
        let Some(handler) = find_on(kind, id, option) else {
            return Ok(false);
        };
        (handler.run)(self, player, &Node::Item(*item))?;
        Ok(true)
    }
}

/// `get(id, type, option) ?: get(option, type)` over the case's handlers.
fn find_on(kind: i32, id: i32, option: &str) -> Option<On<Model>> {
    let option = lower(option);
    REGISTERED.with(|r| {
        let r = r.borrow();
        r.on.get(&format!("{id}:{kind}:{option}"))
            .or_else(|| r.on.get(&format!("{kind}:{option}")))
            .copied()
    })
}

/// The case world's "scenery" entry `i`: [id, x, y, z].
fn scenery_entry(model: &Model, i: usize) -> [i32; 4] {
    let entry = &model.source["scenery"][i];
    std::array::from_fn(|k| entry[k].as_i64().unwrap() as i32)
}

/// A case node: ["npc", i], ["scenery", i], ["item", i] or ["player"].
fn node(model: &Model, spec: &J) -> Node<Model> {
    let index = || spec[1].as_u64().unwrap() as usize;
    match spec[0].as_str().unwrap() {
        "npc" => Node::Npc(index()),
        "scenery" => Node::Scenery(index()),
        "item" => Node::Item(index()),
        "player" => Node::Player(model.node.clone()),
        other => panic!("node kind {other}"),
    }
}

fn int(a: &J, key: &str) -> i32 {
    a[key].as_i64().unwrap() as i32
}

/// ClassScanner's InteractionListener branch: the port's `defineListeners()`
/// then `defineDestinationOverrides()`.
fn define(model: &mut Model, a: &J) -> Result<J> {
    let class = a["class"].as_str().unwrap();
    let listener = content::interaction_listener::<Model>(class)
        .unwrap_or_else(|| panic!("no native port of {class}"));
    // The no-argument constructor: a new instance.
    REGISTERED.with(|r| r.borrow_mut().instances += 1);
    (listener.define_listeners)(model)?;
    (listener.define_destination_overrides)(model)?;
    Ok(J::Null)
}

/// The handler `get(id, type, option) ?: get(option, type)` finds, invoked.
fn interact(model: &mut Model, a: &J) -> Result<J> {
    let (kind, id) = (int(a, "type"), int(a, "id"));
    let Some(handler) = find_on(kind, id, a["option"].as_str().unwrap()) else {
        return Ok(json!("none"));
    };
    let (player, target) = (model.node.clone(), node(model, &a["node"]));
    Ok(json!((handler.run)(model, &player, &target)?))
}

/// The `openFile` action (listener-ops/openFile.java): the file of the class (content::dialogue_files) built from
/// the arguments, opened with `DialogueLabeller.open(player, file, npc)` for a labeller, otherwise
/// `openDialogue(player, file, npc)` (or without the NPC).
fn open_file(model: &mut Model, a: &J) -> Result<J> {
    use rs09_server::world::dialogue_dsl::{Arg, Dialogue, api, labeller};
    let class = a["class"].as_str().unwrap();
    let args: Vec<Option<String>> = a["args"]
        .as_array()
        .map(|l| {
            l.iter()
                .map(|v| match v {
                    // openFileArgs: an integer argument, as its decimal text (content::dialogue_files::Args).
                    J::Number(n) => Some(n.to_string()),
                    _ => v.as_str().map(str::to_owned),
                })
                .collect()
        })
        .unwrap_or_default();
    let (file, is_labeller) = content::dialogue_files::file::<Model>(class, &args)
        .unwrap_or_else(|| panic!("no native file {class}"));
    let player = model.node.clone();
    let npc = a["npc"].as_u64().map(|n| n as usize);
    let dialogue = Dialogue::File(file);
    if is_labeller {
        labeller::open(model, &player, &dialogue, &npc.unwrap())?;
    } else {
        let args: Vec<Arg<Model>> = npc.map(Arg::Npc).into_iter().collect();
        api::open_dialogue(model, &player, &dialogue, &args)?;
    }
    Ok(J::Null)
}

/// The handler `get(used, with, type)` finds (for ITEM, the flipped lookup
/// next, the nodes swapped), invoked.
fn use_with(model: &mut Model, a: &J) -> Result<J> {
    let (kind, used, with) = (int(a, "type"), int(a, "usedId"), int(a, "withId"));
    let find = |u: i32, w: i32| {
        REGISTERED.with(|r| {
            let r = r.borrow();
            r.uses
                .get(&format!("{u}:{w}:{kind}"))
                .or_else(|| r.uses.get(&format!("{w}:{kind}")))
                .copied()
        })
    };
    let (mut first, mut second) = (node(model, &a["used"]), node(model, &a["with"]));
    let mut handler = find(used, with);
    if handler.is_none() && kind == content::listener::ITEM {
        handler = find(with, used);
        std::mem::swap(&mut first, &mut second);
    }
    let Some(handler) = handler else {
        return Ok(json!("none"));
    };
    let player = model.node.clone();
    Ok(json!((handler.run)(model, &player, &first, &second)?))
}

/// The equip or unequip handler of the id, invoked.
fn equip(model: &mut Model, a: &J) -> Result<J> {
    let id = int(a, "id");
    let which = if a["equip"] == J::Bool(true) {
        "equip"
    } else {
        "unequip"
    };
    let key = format!("{which}:{id}");
    let Some(handler) = REGISTERED.with(|r| r.borrow().on.get(&key).copied()) else {
        return Ok(json!("none"));
    };
    let (player, target) = (model.node.clone(), node(model, &a["node"]));
    Ok(json!((handler.run)(model, &player, &target)?))
}

/// The override `getOverride(type, id, option) ?: (type, id) ?: (type,
/// option lowercased)` finds, as `InteractionListeners.run` asks, invoked:
/// [x, y, z].
fn dest(model: &mut Model, a: &J) -> Result<J> {
    let (kind, id) = (int(a, "type"), int(a, "id"));
    let option = a["option"].as_str().unwrap();
    let found = REGISTERED.with(|r| {
        let r = r.borrow();
        r.dest
            .get(&format!("{kind}:{id}:{}", lower(option)))
            .or_else(|| r.dest.get(&format!("{kind}:{id}")))
            .or_else(|| r.dest.get(&format!("{kind}:{}", lower(option))))
            .copied()
    });
    let Some(handler) = found else {
        return Ok(json!("none"));
    };
    let (player, target) = (model.node.clone(), node(model, &a["node"]));
    Ok(json!((handler.run)(model, &player, &target)?))
}

/// `mapArea` (class, call): a new instance of the MapArea class, then
/// `defineAreaBorders()` (answering each border's corners), `areaEnter(node)`
/// or `areaLeave(node, logout)`.
fn map_area(model: &mut Model, a: &J) -> Result<J> {
    let class = a["class"].as_str().unwrap();
    let area = content::listener::map_area::<Model>(class)
        .unwrap_or_else(|| panic!("no native port of the MapArea {class}"));
    let call = a["call"].as_str().unwrap();
    if call == "borders" {
        return Ok(json!((area.borders)()));
    }
    let player = match node(model, &a["node"]) {
        Node::Player(p) => Some(p),
        Node::Npc(_) => None,
        _ => panic!("mapArea of a node that is not an entity"),
    };
    match call {
        "enter" => (area.enter)(model, player.as_ref())?,
        "leave" => (area.leave)(model, player.as_ref(), a["logout"] == J::Bool(true))?,
        other => panic!("mapArea call {other}"),
    }
    Ok(J::Null)
}

/// `iface`: an InterfaceListener's `defineInterfaceListeners()`, or
/// InterfaceListeners' runOpen, runClose or run on a new Component (its id
/// read once by the lookup, again by run's second lookup) for the listener
/// defined in the case.
fn iface(model: &mut Model, a: &J) -> Result<J> {
    let call = a["call"].as_str().unwrap();
    if call == "define" {
        let class = a["class"].as_str().unwrap().to_owned();
        content::listener::interface_listener::<Model>(&class)
            .unwrap_or_else(|| panic!("no native port of the InterfaceListener {class}"));
        REGISTERED.with(|r| r.borrow_mut().interfaces.push(class));
        return Ok(J::Null);
    }
    let id = int(a, "component");
    let listener = REGISTERED
        .with(|r| r.borrow().interfaces.clone())
        .into_iter()
        .filter_map(|c| content::listener::interface_listener::<Model>(&c))
        .find(|l| l.component == id)
        .unwrap_or_else(|| panic!("no InterfaceListener of {id} defined in the case"));
    let component = model.new_component(id);
    let player = model.node.clone();
    let id_read =
        |model: &mut Model| rs09_server::world::dialogue::Host::component_id(model, &component);
    Ok(json!(match call {
        "open" => {
            id_read(model)?;
            (listener.open)(model, &player)?
        }
        "close" => {
            id_read(model)?;
            (listener.close)(model, &player)?
        }
        "button" => {
            // get(component.id, buttonID) misses (`on(99)` has no button), then get(component.id).
            id_read(model)?;
            id_read(model)?;
            (listener.button)(model, &player, int(a, "button"))?
        }
        other => panic!("iface call {other}"),
    }))
}

/// `at`: the player's location (`player.rawLocation`, the kit Player's
/// field) set to [x, y, z], or null; `dsl::Host::location` answers it.
fn at(model: &mut Model, a: &J) -> Result<J> {
    if a["at"].is_null() {
        model.source["noLocation"] = json!(true);
    } else {
        model.source["at"] = a["at"].clone();
        model.source["noLocation"] = json!(false);
    }
    Ok(J::Null)
}

/// For a test that replays the listener kit's actions beside its own
/// (`kit::replay_extended`'s `extra`) for a listener with no
/// `content::interaction_listener` entry: the `define` action over
/// `define_listeners` (the case's registrations start over, as
/// [`evaluate`] starts them: such a corpus defines first in each case).
#[allow(dead_code)] // only such tests call it
pub fn define_with(model: &mut Model, define_listeners: fn(&mut Model) -> Result<()>) -> Result<J> {
    REGISTERED.with(|r| *r.borrow_mut() = Registered::default());
    REGISTERED.with(|r| r.borrow_mut().instances += 1);
    define_listeners(model)?;
    Ok(J::Null)
}

/// The `interact` action, for such a test.
#[allow(dead_code)] // only such tests call it
pub fn interact_action(model: &mut Model, a: &J) -> Result<J> {
    interact(model, a)
}

/// Replays one case.
pub fn evaluate(row: &J) -> J {
    REGISTERED.with(|r| *r.borrow_mut() = Registered::default());
    native::evaluate_with(row, &mut |model, action| match action["op"].as_str()? {
        "define" => Some(define(model, action)),
        "interact" => Some(interact(model, action)),
        "openFile" | "openFileArgs" => Some(open_file(model, action)),
        "use" => Some(use_with(model, action)),
        "equip" => Some(equip(model, action)),
        "dest" => Some(dest(model, action)),
        "at" => Some(at(model, action)),
        "mapArea" => Some(map_area(model, action)),
        "iface" => Some(iface(model, action)),
        "pulse" => Some(super::hosts::run_kept_pulse(
            model,
            action["i"].as_u64().unwrap() as usize,
        )),
        _ => None,
    })
}

/// Replays every case of a listener corpus (on a thread with a large
/// stack) and checks the case counts against its provenance, as the
/// dialogue kit's replay does. Panics with the first difference, and
/// refuses a corpus that is not a port yet: no designed cases, or a scope
/// that still says TODO.
pub fn replay(topic: &'static str, corpus: &'static str, provenance: &str) {
    let p: J = serde_json::from_str(provenance).unwrap();
    assert_eq!(p["kit"], "listener", "{topic}: not a listener kit corpus");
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
                let actual = evaluate(&row);
                if let Some(diff) = kit::difference(&actual, &row["expected"], String::new()) {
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
    use sha2::{Digest, Sha256};
    let hash: String = Sha256::digest(corpus.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(p["fixtureSha256"], hash, "{topic}: the fixture's hash");
}
