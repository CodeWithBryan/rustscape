//! Ported listener content in the live world (the listener kit,
//! `world::content::listener`): the live world as a [`ListenerHost`] and
//! ClassScanner's InteractionListener branch for the live
//! `content::LISTENERS`.
//!
//! Registration: `scan.contentInterfaces` is walked in the original's order;
//! a class of a `content::LISTENERS` entry marked `live` runs its
//! `defineListeners()` then `defineDestinationOverrides()`, each registration
//! going into the world's InteractionListeners registry
//! (`world::interaction_listeners`, the one every other live listener uses:
//! the original's keys, lowercasing and duplicate checks) as a function
//! whose value is the port's handler ([`PortedOn`], [`PortedUse`],
//! [`PortedDest`]) and whose class is the Kotlin lambda's
//! (`<class>$defineListeners$1`). As in ClassScanner, a failing class is
//! logged ("Error loading content") and the scan goes on.
//!
//! Running: the registry's run paths (movement, arrival, zones, locks,
//! events) are the ported ones; at arrival `invoke_on`/`invoke_use`
//! (super::super::items) and the destination lookup (super::super::talk)
//! hand a ported function to [`Live::ported_on`], [`Live::ported_use`] or
//! [`Live::ported_dest`], which run the handler with the whole world and
//! then send the frames it queued.
use super::super::{P, host::Live};
use crate::world::{
    component_objects::NativeObject,
    content::{
        self,
        listener::{Dest, ListenerHost, Node, On, Registration, Use},
    },
    dialogue::{self as d, NodeHandle},
    interaction_listeners::{self as listeners, Function, FunctionKind},
    live::items::Node as LiveNode,
    zones,
};

/// A ported `on` (or equip) handler in the world's registry.
pub struct PortedOn(pub On<Live>);
impl NativeObject for PortedOn {}
/// A ported use-with handler in the world's registry.
pub struct PortedUse(pub Use<Live>);
impl NativeObject for PortedUse {}
/// A ported destination override in the world's registry.
pub struct PortedDest(pub Dest<Live>);
impl NativeObject for PortedDest {}

fn utf16(texts: &[String]) -> Vec<Vec<u16>> {
    texts.iter().map(|t| t.encode_utf16().collect()).collect()
}

/// A registry error as the content's exception.
fn registry_error(e: listeners::Error) -> d::Error {
    match e {
        listeners::Error::State(text) => d::Error::Binding(format!(
            "IllegalStateException: {}",
            String::from_utf16_lossy(&text)
        )),
        other => d::Error::Binding(format!("InteractionListeners: {other:?}")),
    }
}

/// A content error as the registry's (a named refusal keeps its text).
fn listener_error(e: d::Error) -> listeners::Error {
    match e {
        d::Error::Binding(text) => listeners::Error::Binding(text),
        other => listeners::Error::Binding(format!("{other:?}")),
    }
}

impl ListenerHost for Live {
    type Scenery = crate::world::doors::Handle;
    fn listen(&mut self, class: &'static str, registration: Registration<Self>) -> d::Result<()> {
        let casing = super::super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let lambda = |name: &str| format!("{class}${name}");
        let on = |h: On<Live>| Function::new(FunctionKind::On, lambda(h.name), PortedOn(h));
        let uses =
            |h: Use<Live>| Function::new(FunctionKind::UseWith, lambda(h.name), PortedUse(h));
        let dest =
            |h: Dest<Live>| Function::new(FunctionKind::Destination, lambda(h.name), PortedDest(h));
        match registration {
            Registration::Add {
                id,
                kind,
                options,
                handler,
            } => registry.add(&casing, id, kind, &utf16(&options), on(handler)),
            Registration::AddIds {
                ids,
                kind,
                options,
                handler,
            } => registry.add_ids(&casing, &ids, kind, &utf16(&options), on(handler)),
            Registration::AddOptions {
                options,
                kind,
                handler,
            } => registry.add_generics(&casing, &utf16(&options), kind, on(handler)),
            Registration::AddUse {
                kind,
                used,
                with,
                handler,
            } => registry.add_use_ids(kind, used, &with, uses(handler)),
            Registration::AddUses {
                kind,
                used,
                with,
                handler,
            } => registry.add_use_arrays(kind, &used, &with, uses(handler)),
            Registration::AddUseAny {
                kind,
                with,
                handler,
            } => registry.add_any(kind, &with, uses(handler)),
            Registration::AddEquip { id, handler } => registry.add_equip(id, on(handler), true),
            Registration::AddUnequip { id, handler } => registry.add_equip(id, on(handler), false),
            Registration::Dest { kind, id, handler } => {
                registry.add_destination(kind, id, dest(handler))
            }
            Registration::DestOptions {
                kind,
                options,
                handler,
            } => registry.add_destinations(&casing, kind, None, &utf16(&options), dest(handler)),
            Registration::DestIds {
                kind,
                ids,
                options,
                handler,
            } => registry.add_destinations(
                &casing,
                kind,
                Some(&ids),
                &utf16(&options),
                dest(handler),
            ),
        }
        .map_err(registry_error)
    }
    fn scenery_id(&mut self, scenery: &Self::Scenery) -> d::Result<i32> {
        Ok(scenery.read().id)
    }
    fn scenery_location(&mut self, scenery: &Self::Scenery) -> d::Result<[i32; 3]> {
        Ok(scenery.read().location.coordinates())
    }
    fn replace_scenery(
        &mut self,
        scenery: &Self::Scenery,
        with: i32,
        ticks: i32,
        location: Option<[i32; 3]>,
    ) -> d::Result<()> {
        // ContentAPI replaceScenery(toReplace, with, forTicks, loc):
        // SceneryBuilder.replace(toReplace, toReplace.transform(with,
        // toReplace.rotation, newLoc)[, forTicks]) over the scene, then
        // `toReplace.isActive = false` (as the everyday handlers' binding,
        // super::super::items::everyday).
        use crate::world::scenery::{self as builder, ReplaceMode};
        let bind = |e: &dyn std::fmt::Debug| d::Error::Binding(format!("replaceScenery: {e:?}"));
        let (current, shape, rotation) = {
            let object = scenery.read();
            (object.location.clone(), object.shape, object.rotation)
        };
        let at = location.map_or(current, |[x, y, z]| {
            crate::world::doors::Location::new(x, y, z)
        });
        let walk = &mut self.walk;
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            with,
            at,
            shape,
            rotation,
            false,
        )
        .map_err(|e| bind(&e))?;
        let mode = if ticks == -1 {
            ReplaceMode::default()
        } else {
            ReplaceMode::Temporary { clip: true, ticks }
        };
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(&mut world, Some(scenery), Some(&construct), mode)
            .map_err(|e| bind(&e))?;
        builder::set_active(&mut world, scenery, false).map_err(|e| bind(&e))
    }
    fn open_dialogue(
        &mut self,
        player: &NodeHandle,
        key: i32,
        args: &[d::Arg<Live>],
    ) -> d::Result<bool> {
        // player.dialogueInterpreter.open(key, args): the live registry holds
        // only the ported plugins, so a key the original's content would open
        // and this world cannot is a dead end, refused by name (and counted
        // for the refusal census), not an answer of false shown as nothing.
        let interpreter = self.interpreter_of(&P(player.clone()));
        if interpreter.open(self, key, args)? {
            return Ok(true);
        }
        self.inner.not_ported.skip(
            "DialogueInterpreter.open of a key with no ported dialogue plugin, from a ported listener",
        );
        Err(content::refused(&format!(
            "DialogueInterpreter.open({key}) from a ported listener (its dialogue plugin is not ported)"
        )))
    }
    fn handle_autowalk_door(
        &mut self,
        player: &NodeHandle,
        door: Option<&Self::Scenery>,
    ) -> d::Result<bool> {
        // A null door: DoorActionHandler.getEndLocation's NullPointerException.
        let door = door.ok_or(d::Error::Null)?;
        // ContentAPI handleAutowalkDoor: DoorActionHandler.getEndLocation,
        // then handleAutowalkDoorWithLocation (as the thieving doors'
        // binding, super::super::items::pick_doors).
        let bind =
            |e: &dyn std::fmt::Debug| d::Error::Binding(format!("handleAutowalkDoor: {e:?}"));
        let mut opener = super::super::items::doors::Opener { live: self };
        let end = crate::world::doors::end_location(&mut opener, player.node, door)
            .map_err(|e| bind(&e))?;
        crate::world::doors::autowalk(&mut opener, player.node, door, end).map_err(|e| bind(&e))
    }
    fn open_interface(&mut self, player: &NodeHandle, id: i32) -> d::Result<()> {
        // player.interfaceManager.open(Component(id)), with the world's
        // interface context (its open closes what is open).
        let p = P(player.clone());
        self.with_world_ui(&p, |ui, m| {
            crate::world::interfaces::open_id(ui, m, id).map(|_| ())
        })
        .map_err(|e| d::Error::Binding(format!("InterfaceManager.open: {e:?}")))
    }
    fn player_location(&mut self, player: &NodeHandle) -> d::Result<Option<[i32; 3]>> {
        let at = self
            .inner
            .state
            .node_location(player.node)
            .map_err(|e| d::Error::Binding(format!("player.location: {e:?}")))?;
        Ok(at.map(|l| l.coordinates()))
    }
    fn get_scenery(&mut self, [x, y, z]: [i32; 3]) -> d::Result<Option<Self::Scenery>> {
        // RegionManager.getObject(x, y, z).
        let walk = &mut self.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(crate::world::doors::Location::new(x, y, z), -1, -1)
            .map_err(|e| d::Error::Binding(format!("RegionManager.getObject: {e:?}")))
    }
    fn ground_create(
        &mut self,
        owner: Option<&NodeHandle>,
        item: &Self::Item,
        [x, y, z]: [i32; 3],
    ) -> d::Result<()> {
        let location = crate::world::doors::Location::new(x, y, z);
        Live::ground_create(self, item.clone(), Some(location), owner.cloned())
            .map(|_| ())
            .map_err(|e| d::Error::Binding(format!("GroundItemManager.create: {e:?}")))
    }
    fn ground_item_exists(
        &mut self,
        id: i32,
        [x, y, z]: [i32; 3],
        player: Option<&NodeHandle>,
    ) -> d::Result<bool> {
        let player = player.cloned();
        let location = crate::world::doors::Location::new(x, y, z);
        super::super::ground_items::World::with(self, |w| {
            crate::world::ground_manager::get(w, id, Some(location), player)
        })
        .map(|g| g.is_some())
        .map_err(|e| d::Error::Binding(format!("GroundItemManager.get: {e:?}")))
    }
    fn run_item_listener(
        &mut self,
        id: i32,
        option: &str,
        player: &NodeHandle,
        item: &Self::Item,
    ) -> d::Result<bool> {
        let option: Vec<u16> = option.encode_utf16().collect();
        self.item_listener_run(player.clone(), id, &option, item.clone())
            .map_err(|e| d::Error::Binding(format!("InteractionListeners.run: {e:?}")))
    }
}

impl Live {
    /// ClassScanner's InteractionListener branch for the live
    /// [`content::live_listeners`], walking `scan.contentInterfaces` so
    /// those classes keep the original's order. Called once at boot with
    /// the other ported content (`install_ported`). A failing class is
    /// logged as ClassScanner's catch does and the scan goes on.
    pub fn install_ported_listeners(&mut self) -> Result<(), String> {
        for name in crate::startup::scan::section("scan.contentInterfaces") {
            if name == crate::world::content::tutisland::magic_tutor::CLASS {
                // TutorialMagicTutorDialogue (super::super::tutorial: its
                // corpus is tests/tutorial.rs, not a content LISTENER).
                let listener = crate::world::content::tutisland::magic_tutor::listener::<Live>();
                if let Err(e) = (listener.define_listeners)(self) {
                    self.inner.log_line(format!(
                        "Error loading content: TutorialMagicTutorDialogue, {e:?}"
                    ));
                }
                continue;
            }
            if let Some(area) = content::listener::map_area::<Live>(name) {
                // ClassScanner's MapArea branch: the zone
                // `<simple name>MapArea` (overlappable, no restrictions) over
                // `defineAreaBorders()`, its uid the name's hash.
                let simple = name.rsplit('.').next().unwrap_or(name);
                let zone_name = format!("{simple}MapArea");
                let borders = (area.borders)();
                let zone = zones::Zone::new(Some(&zone_name), true, &[], PortedArea(area));
                for [a, b, c, d] in borders {
                    zone.register(self, &zones::Borders::new(a, b, c, d))
                        .map_err(|e| format!("{simple}: {e:?}"))?;
                }
                zone.set_uid(zones::string_hash(&zone_name));
                continue;
            }
            if !content::live_listeners().any(|class| class == name) {
                continue;
            }
            let Some(listener) = content::interaction_listener::<Live>(name) else {
                return Err(format!(
                    "{name} is a live content::LISTENERS class without an interaction_listener"
                ));
            };
            let defined = (listener.define_listeners)(self)
                .and_then(|()| (listener.define_destination_overrides)(self));
            if let Err(e) = defined {
                let simple = name.rsplit('.').next().unwrap_or(name);
                self.inner
                    .log_line(format!("Error loading content: {simple}, {e:?}"));
            }
        }
        Ok(())
    }

    /// The listener node of a live interaction node.
    fn listener_node(&self, n: &LiveNode) -> listeners::Result<Node<Live>> {
        Ok(match n {
            LiveNode::Player(h) => Node::Player(h.clone()),
            LiveNode::Npc(h) => Node::Npc(P(h.clone())),
            LiveNode::Item(item) => Node::Item(item.clone()),
            LiveNode::Scenery(object) => Node::Scenery(object.clone()),
            LiveNode::Ground(_) => {
                return Err(listener_error(content::refused(
                    "a ground item node for a ported listener (the listener kit has no ground item node)",
                )));
            }
        })
    }

    /// The player a handler runs for.
    fn listener_player(n: &LiveNode) -> listeners::Result<NodeHandle> {
        match n {
            LiveNode::Player(h) => Ok(h.clone()),
            _ => Err(listeners::Error::Type),
        }
    }

    /// A ported `on` handler at its arrival: `handler(player, node)`, then
    /// the frames it queued.
    pub fn ported_on(
        &mut self,
        on: &PortedOn,
        player: &LiveNode,
        node: &LiveNode,
    ) -> listeners::Result<bool> {
        let p = Self::listener_player(player)?;
        let target = self.listener_node(node)?;
        let result = (on.0.run)(self, &p, &target);
        self.inner.drain(&P(p));
        result.map_err(listener_error)
    }

    /// A ported use-with handler: `handler(player, used, with)`, then the
    /// frames it queued.
    pub fn ported_use(
        &mut self,
        on: &PortedUse,
        player: &LiveNode,
        used: &LiveNode,
        with: &LiveNode,
    ) -> listeners::Result<bool> {
        let p = Self::listener_player(player)?;
        let (used, with) = (self.listener_node(used)?, self.listener_node(with)?);
        let result = (on.0.run)(self, &p, &used, &with);
        self.inner.drain(&P(p));
        result.map_err(listener_error)
    }

    /// A ported destination override: `handler(entity, node)`.
    pub fn ported_dest(
        &mut self,
        dest: &PortedDest,
        player: &NodeHandle,
        node: &LiveNode,
    ) -> listeners::Result<[i32; 3]> {
        let target = self.listener_node(node)?;
        (dest.0.run)(self, player, &target).map_err(listener_error)
    }
}

/// A ported MapArea's zone (`content::listener::map_area`): `areaEnter`
/// then MapZone's enter, `areaLeave` then MapZone's leave.
struct PortedArea(content::listener::MapArea<Live>);
impl zones::Behavior<Live> for PortedArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(
        &self,
        zone: &zones::Zone<Live>,
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
    ) -> zones::Result<bool> {
        let player = host.inner.players.contains_key(&entity.node);
        let p = player.then(|| entity.clone());
        let result = (self.0.enter)(host, p.as_ref());
        if let Some(p) = p {
            host.inner.drain(&P(p));
        }
        result.map_err(|e| zones::Error::Binding(format!("{}.areaEnter: {e:?}", self.0.class)))?;
        zones::base_enter(zone, host, entity)
    }
    fn leave(
        &self,
        _: &zones::Zone<Live>,
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
        logout: bool,
    ) -> zones::Result<bool> {
        let player = host.inner.players.contains_key(&entity.node);
        let p = player.then(|| entity.clone());
        let result = (self.0.leave)(host, p.as_ref(), logout);
        if let Some(p) = p {
            host.inner.drain(&P(p));
        }
        result.map_err(|e| zones::Error::Binding(format!("{}.areaLeave: {e:?}", self.0.class)))?;
        Ok(true)
    }
}

impl content::asgarnia::crafting_guild_listeners::Host for Live {
    fn location_equals(&mut self, location: &Self::Location, at: [i32; 3]) -> d::Result<bool> {
        // Location.equals: the same x, y and z.
        Ok(location.coordinates() == at)
    }
}
