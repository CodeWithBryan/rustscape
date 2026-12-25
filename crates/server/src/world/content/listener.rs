//! The listener kit: ported content written as an `InteractionListener`
//! (docs/content-porting.md, "The listener kit").
//!
//! A port of a listener class declares, at the start of a line,
//! `pub const LISTENER: content::listener::Port` and a
//! `pub fn listener<H: ListenerHost>() -> Listener<H>` whose
//! `define_listeners` makes the class's registrations in the original's order
//! with the calls below, one per member of `InteractionListener` (`on`,
//! `onUseWith`, `setDest`, ...). crates/server/build.rs generates
//! `content::LISTENERS`, `content::interaction_listener` and one replay test
//! per port (`suite::content_listeners::<area>::<module>`) from those
//! declarations, as it does for a dialogue port's `PORT`.
//!
//! Each registration goes through [`ListenerHost::listen`] as it is made: the
//! recording host records it as the oracle's recording InteractionListeners
//! does (oracle/content-kit/listener.rs) and keeps the handler so a case can
//! fire it; the live world registers it in its InteractionListeners registry
//! (`world::interaction_listeners`, with the original's keys, lowercasing and
//! duplicate checks) and runs the handler at the listener's arrival
//! (world/live/ported/listeners.rs).
//!
//! A handler is a plain `fn` over the host with a name: the suffix of the
//! Kotlin lambda's class (`defineListeners$1`), which is its identity (one
//! function object registered under several keys records one label) and,
//! with the class, its live class name. Every call it makes outside its
//! library is a host method, as for any port: the shared content services,
//! the dialogue host and the members below.
use super::Host;
use crate::world::{
    dialogue::{self as d, NodeHandle},
    dialogue_dsl::banker::BankHost,
};

/// `IntType.ITEM.ordinal`.
pub const ITEM: i32 = 0;
/// `IntType.SCENERY.ordinal`.
pub const SCENERY: i32 = 1;
/// `IntType.NPC.ordinal`.
pub const NPC: i32 = 2;
/// `IntType.GROUNDITEM.ordinal`.
pub const GROUND_ITEM: i32 = 3;
/// `IntType.PLAYER.ordinal`.
pub const PLAYER: i32 = 4;

/// One ported InteractionListener class: what a module declares as
/// `pub const LISTENER: content::listener::Port`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Port {
    /// The scanned class name (`scan.contentInterfaces`).
    pub class: &'static str,
    /// Its corpus: `oracle/<topic>` and `fixtures/<topic>` (CI:
    /// `oracle/ci.d/<topic>.toml`).
    pub topic: &'static str,
    /// Registered by the live world (`Live::install_ported_listeners`). Set
    /// by hand once the handlers are ported, the corpus replays and the live
    /// answers are written; the scaffold writes `false`.
    pub live: bool,
}

/// A ported listener class: ClassScanner's InteractionListener branch calls
/// `define_listeners` then `define_destination_overrides`.
pub struct Listener<H: ListenerHost> {
    pub define_listeners: fn(&mut H) -> d::Result<()>,
    /// `defineDestinationOverrides()`: [`no_overrides`] when the class does
    /// not override it (the interface's default is empty).
    pub define_destination_overrides: fn(&mut H) -> d::Result<()>,
}

/// The interface's default `defineDestinationOverrides()`: nothing.
pub fn no_overrides<H: ListenerHost>(_: &mut H) -> d::Result<()> {
    Ok(())
}

/// The node a handler receives (`node: Node`), by kind.
pub enum Node<H: ListenerHost> {
    Npc(H::Npc),
    Scenery(H::Scenery),
    Item(H::Item),
    Player(NodeHandle),
}

impl<H: ListenerHost> Clone for Node<H> {
    fn clone(&self) -> Self {
        match self {
            Self::Npc(n) => Self::Npc(n.clone()),
            Self::Scenery(s) => Self::Scenery(s.clone()),
            Self::Item(i) => Self::Item(i.clone()),
            Self::Player(p) => Self::Player(p.clone()),
        }
    }
}

impl<H: ListenerHost> Node<H> {
    /// `node.asNpc()`: a ClassCastException for another kind.
    pub fn as_npc(&self) -> d::Result<&H::Npc> {
        match self {
            Self::Npc(n) => Ok(n),
            _ => Err(d::Error::Cast),
        }
    }
    /// `node.asScenery()`: a ClassCastException for another kind.
    pub fn as_scenery(&self) -> d::Result<&H::Scenery> {
        match self {
            Self::Scenery(s) => Ok(s),
            _ => Err(d::Error::Cast),
        }
    }
    /// The node passed on as an `Object` (a dialogue argument, uncast): an
    /// NPC as itself, any other kind by its class's simple name (all a
    /// dialogue reads of it).
    pub fn arg(&self) -> d::Arg<H> {
        match self {
            Self::Npc(n) => d::Arg::Npc(n.clone()),
            Self::Scenery(_) => d::Arg::Other("Scenery"),
            Self::Item(_) => d::Arg::Other("Item"),
            Self::Player(_) => d::Arg::Other("Player"),
        }
    }
    /// `node.asItem()`: a ClassCastException for another kind.
    pub fn as_item(&self) -> d::Result<&H::Item> {
        match self {
            Self::Item(i) => Ok(i),
            _ => Err(d::Error::Cast),
        }
    }
}

/// An `on` handler, `(player, node) -> Boolean`: see [`Handler`].
pub type On<H> = Handler<fn(&mut H, &NodeHandle, &Node<H>) -> d::Result<bool>>;
/// A use-with handler, `(player, used, with) -> Boolean`: see [`Handler`].
pub type Use<H> = Handler<fn(&mut H, &NodeHandle, &Node<H>, &Node<H>) -> d::Result<bool>>;
/// A destination override, `(entity, node) -> Location` (`[x, y, z]`): see
/// [`Handler`].
pub type Dest<H> = Handler<fn(&mut H, &NodeHandle, &Node<H>) -> d::Result<[i32; 3]>>;

/// A listener lambda: its body (`run`), its name (the suffix of the Kotlin
/// lambda's class, `defineListeners$1`) and whether it captures the listener
/// instance (`this`: a lambda that reads one of the class's properties, such
/// as FredChestListener's `OPEN`). The name is the function object's
/// identity: Kotlin makes a lambda that captures nothing once (every
/// instance of the class registers the same object), and one that captures
/// `this` again for every instance; the recording host labels them so.
#[derive(Clone, Copy)]
pub struct Handler<F> {
    pub name: &'static str,
    pub this: bool,
    pub run: F,
}

impl<F> Handler<F> {
    /// A lambda that captures nothing (or only constants).
    pub const fn new(name: &'static str, run: F) -> Self {
        Self {
            name,
            this: false,
            run,
        }
    }
    /// A lambda that captures the listener instance.
    pub const fn capturing(name: &'static str, run: F) -> Self {
        Self {
            name,
            this: true,
            run,
        }
    }
}

/// One registration, as the class makes it: the member of
/// InteractionListeners its `InteractionListener` call reaches, with the
/// arguments as given (the registry lowercases the options itself).
pub enum Registration<H: ListenerHost> {
    /// `on(id, type, *options)`: `add(id, type, options, handler)`.
    Add {
        id: i32,
        kind: i32,
        options: Vec<String>,
        handler: On<H>,
    },
    /// `on(ids, type, *options)`: `add(ids, type, options, handler)`.
    AddIds {
        ids: Vec<i32>,
        kind: i32,
        options: Vec<String>,
        handler: On<H>,
    },
    /// `on(type, *options)`: `add(options, type, handler)`.
    AddOptions {
        options: Vec<String>,
        kind: i32,
        handler: On<H>,
    },
    /// `onUseWith(type, used, *with)`: `add(type, used, with, handler)`.
    AddUse {
        kind: i32,
        used: i32,
        with: Vec<i32>,
        handler: Use<H>,
    },
    /// `onUseWith(type, usedIds, *with)`: `add(type, used, with, handler)`.
    AddUses {
        kind: i32,
        used: Vec<i32>,
        with: Vec<i32>,
        handler: Use<H>,
    },
    /// `onUseAnyWith(type, *with)` and `onUseWithPlayer(*used)` (type
    /// PLAYER): `add(type, with, handler)`.
    AddUseAny {
        kind: i32,
        with: Vec<i32>,
        handler: Use<H>,
    },
    /// `onEquip(id)` (and each id of `onEquip(ids)`): `addEquip(id, handler)`.
    AddEquip { id: i32, handler: On<H> },
    /// `onUnequip(id)`: `addUnequip(id, handler)`.
    AddUnequip { id: i32, handler: On<H> },
    /// `setDest(type, id)`: `addDestOverride(type, id, handler)`.
    Dest {
        kind: i32,
        id: i32,
        handler: Dest<H>,
    },
    /// `setDest(type, *options)`: `addDestOverrides(type, options, handler)`.
    DestOptions {
        kind: i32,
        options: Vec<String>,
        handler: Dest<H>,
    },
    /// `setDest(type, ids, *options)`: `addDestOverrides(type, ids,
    /// options, handler)`.
    DestIds {
        kind: i32,
        ids: Vec<i32>,
        options: Vec<String>,
        handler: Dest<H>,
    },
}

/// What a listener port calls beyond the shared content services and the
/// dialogue host: the registry and the ContentAPI members listener content
/// reaches. The recording host (oracle/content-kit/listener.rs) records each
/// as the oracle's stand-ins do; the live world answers each
/// (world/live/ported/listeners.rs) or refuses it by name.
pub trait ListenerHost: Host + BankHost {
    /// A scenery node.
    type Scenery: Clone;
    /// One InteractionListeners registration of the listener class `class`.
    fn listen(&mut self, class: &'static str, registration: Registration<Self>) -> d::Result<()>;
    /// `scenery.getId()`.
    fn scenery_id(&mut self, scenery: &Self::Scenery) -> d::Result<i32>;
    /// `scenery.getLocation()`.
    fn scenery_location(&mut self, scenery: &Self::Scenery) -> d::Result<[i32; 3]>;
    /// ContentAPI `replaceScenery(toReplace, with, forTicks, loc)`.
    fn replace_scenery(
        &mut self,
        scenery: &Self::Scenery,
        with: i32,
        ticks: i32,
        location: Option<[i32; 3]>,
    ) -> d::Result<()>;
    /// ContentAPI `handleAutowalkDoor(player, door)`: DoorActionHandler's
    /// end location, then the walk through the door; its answer.
    /// `door` None: a null door (ContentAPI `getScenery` found none).
    fn handle_autowalk_door(
        &mut self,
        player: &NodeHandle,
        door: Option<&Self::Scenery>,
    ) -> d::Result<bool>;
    /// `player.getDialogueInterpreter().open(key, args...)` from a listener:
    /// the interpreter read, then the open (its answer: whether a plugin
    /// opened). The live world refuses by name a key with no ported dialogue
    /// plugin (a dead end, docs/content-porting.md), where the original's
    /// plugin would have opened.
    fn open_dialogue(
        &mut self,
        player: &NodeHandle,
        key: i32,
        args: &[d::Arg<Self>],
    ) -> d::Result<bool>;
    /// `player.getInterfaceManager().open(Component(id))`: the manager read,
    /// the new Component, then the open (Kotlin evaluates the receiver
    /// before the argument).
    fn open_interface(&mut self, player: &NodeHandle, id: i32) -> d::Result<()>;
    /// `player.getLocation()` as [x, y, z] (None: no location).
    fn player_location(&mut self, player: &NodeHandle) -> d::Result<Option<[i32; 3]>>;
    /// ContentAPI `getScenery(x, y, z)`: `RegionManager.getObject(x, y, z)`.
    fn get_scenery(&mut self, at: [i32; 3]) -> d::Result<Option<Self::Scenery>>;
    /// `GroundItemManager.create(item, location, owner)` (ContentAPI
    /// `produceGroundItem` after its `Item(id, amount)`); its answer is not
    /// read.
    fn ground_create(
        &mut self,
        owner: Option<&NodeHandle>,
        item: &Self::Item,
        at: [i32; 3],
    ) -> d::Result<()>;
    /// `GroundItemManager.get(id, location, player) != null`.
    fn ground_item_exists(
        &mut self,
        id: i32,
        at: [i32; 3],
        player: Option<&NodeHandle>,
    ) -> d::Result<bool>;
    /// `InteractionListeners.run(id, ITEM, option, player, item)` called by
    /// content (the lookup, then the lambda at once: an item listener does
    /// not walk); its answer.
    fn run_item_listener(
        &mut self,
        id: i32,
        option: &str,
        player: &NodeHandle,
        item: &Self::Item,
    ) -> d::Result<bool>;
}

/// A ported MapArea class (`core.api.MapArea`): ClassScanner's MapArea
/// branch reads `defineAreaBorders()` once and makes the zone; the zone's
/// enter and leave call `areaEnter` and `areaLeave`. The listener kit's
/// `mapArea` action runs each (oracle/content-kit/listener-ops/mapArea.java).
pub struct MapArea<H: ListenerHost> {
    pub class: &'static str,
    /// `defineAreaBorders()`: each `ZoneBorders(x1, y1, x2, y2)` as
    /// [south-west x, south-west y, north-east x, north-east y].
    pub borders: fn() -> Vec<[i32; 4]>,
    /// `areaEnter(entity)`: `Some(player)` for a player, None for an NPC.
    pub enter: fn(&mut H, Option<&NodeHandle>) -> d::Result<()>,
    /// `areaLeave(entity, logout)`.
    pub leave: fn(&mut H, Option<&NodeHandle>, bool) -> d::Result<()>,
}

/// MapArea's default `areaLeave`: nothing.
pub fn no_leave<H: ListenerHost>(_: &mut H, _: Option<&NodeHandle>, _: bool) -> d::Result<()> {
    Ok(())
}

/// The ported MapArea classes, by class name.
pub fn map_area<H: ListenerHost>(class: &str) -> Option<MapArea<H>> {
    let ported = [super::burthorpe::secret_way_location::map_area::<H>()];
    ported.into_iter().find(|m| m.class == class)
}

/// A ported InterfaceListener (`defineInterfaceListeners()`: one
/// component's `onOpen`, `on(component)` for every button and `onClose`).
pub struct InterfaceListener<H> {
    pub class: &'static str,
    pub component: i32,
    pub open: fn(&mut H, &NodeHandle) -> d::Result<bool>,
    pub button: fn(&mut H, &NodeHandle, i32) -> d::Result<bool>,
    pub close: fn(&mut H, &NodeHandle) -> d::Result<bool>,
}

/// The ported InterfaceListener classes, by class name.
pub fn interface_listener<H: Host>(class: &str) -> Option<InterfaceListener<H>> {
    use super::burthorpe::dice_game_interface_listener as dice;
    let ported = [InterfaceListener {
        class: dice::CLASS,
        component: super::burthorpe::harold_dialogue::DICE,
        open: dice::on_open::<H>,
        button: dice::on_button::<H>,
        close: dice::on_close::<H>,
    }];
    ported.into_iter().find(|l| l.class == class)
}

fn texts(options: &[&str]) -> Vec<String> {
    options.iter().map(|o| (*o).to_owned()).collect()
}

/// `on(id, type, *options) { player, node -> ... }`.
pub fn on<H: ListenerHost>(
    host: &mut H,
    class: &'static str,
    id: i32,
    kind: i32,
    options: &[&str],
    handler: On<H>,
) -> d::Result<()> {
    let options = texts(options);
    host.listen(
        class,
        Registration::Add {
            id,
            kind,
            options,
            handler,
        },
    )
}

/// `on(ids, type, *options) { player, node -> ... }`.
pub fn on_ids<H: ListenerHost>(
    host: &mut H,
    class: &'static str,
    ids: &[i32],
    kind: i32,
    options: &[&str],
    handler: On<H>,
) -> d::Result<()> {
    let options = texts(options);
    host.listen(
        class,
        Registration::AddIds {
            ids: ids.to_vec(),
            kind,
            options,
            handler,
        },
    )
}

/// `on(type, *options) { player, node -> ... }`: every node of the type.
pub fn on_generic<H: ListenerHost>(
    host: &mut H,
    class: &'static str,
    kind: i32,
    options: &[&str],
    handler: On<H>,
) -> d::Result<()> {
    let options = texts(options);
    host.listen(
        class,
        Registration::AddOptions {
            options,
            kind,
            handler,
        },
    )
}

/// `onUseWith(type, used, *with) { player, used, with -> ... }`.
pub fn on_use_with<H: ListenerHost>(
    host: &mut H,
    class: &'static str,
    kind: i32,
    used: i32,
    with: &[i32],
    handler: Use<H>,
) -> d::Result<()> {
    host.listen(
        class,
        Registration::AddUse {
            kind,
            used,
            with: with.to_vec(),
            handler,
        },
    )
}

/// `onUseWith(type, usedIds, *with) { player, used, with -> ... }`.
pub fn on_use_with_ids<H: ListenerHost>(
    host: &mut H,
    class: &'static str,
    kind: i32,
    used: &[i32],
    with: &[i32],
    handler: Use<H>,
) -> d::Result<()> {
    host.listen(
        class,
        Registration::AddUses {
            kind,
            used: used.to_vec(),
            with: with.to_vec(),
            handler,
        },
    )
}

/// `onUseAnyWith(type, *with) { player, used, with -> ... }`.
pub fn on_use_any_with<H: ListenerHost>(
    host: &mut H,
    class: &'static str,
    kind: i32,
    with: &[i32],
    handler: Use<H>,
) -> d::Result<()> {
    host.listen(
        class,
        Registration::AddUseAny {
            kind,
            with: with.to_vec(),
            handler,
        },
    )
}

/// `onUseWithPlayer(*used) { player, used, with -> ... }`: the use-any
/// registration of type PLAYER.
pub fn on_use_with_player<H: ListenerHost>(
    host: &mut H,
    class: &'static str,
    used: &[i32],
    handler: Use<H>,
) -> d::Result<()> {
    on_use_any_with(host, class, PLAYER, used, handler)
}

/// `onEquip(id)` (`equip`) or `onUnequip(id)`.
pub fn on_equip<H: ListenerHost>(
    host: &mut H,
    class: &'static str,
    id: i32,
    equip: bool,
    handler: On<H>,
) -> d::Result<()> {
    let registration = if equip {
        Registration::AddEquip { id, handler }
    } else {
        Registration::AddUnequip { id, handler }
    };
    host.listen(class, registration)
}

/// `setDest(type, id) { entity, node -> ... }`.
pub fn set_dest<H: ListenerHost>(
    host: &mut H,
    class: &'static str,
    kind: i32,
    id: i32,
    handler: Dest<H>,
) -> d::Result<()> {
    host.listen(class, Registration::Dest { kind, id, handler })
}

/// `setDest(type, *options) { entity, node -> ... }`.
pub fn set_dest_options<H: ListenerHost>(
    host: &mut H,
    class: &'static str,
    kind: i32,
    options: &[&str],
    handler: Dest<H>,
) -> d::Result<()> {
    let options = texts(options);
    host.listen(
        class,
        Registration::DestOptions {
            kind,
            options,
            handler,
        },
    )
}

/// `setDest(type, ids, *options) { entity, node -> ... }`.
pub fn set_dest_ids<H: ListenerHost>(
    host: &mut H,
    class: &'static str,
    kind: i32,
    ids: &[i32],
    options: &[&str],
    handler: Dest<H>,
) -> d::Result<()> {
    let options = texts(options);
    host.listen(
        class,
        Registration::DestIds {
            kind,
            ids: ids.to_vec(),
            options,
            handler,
        },
    )
}
