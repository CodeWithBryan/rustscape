//! Ground items in the live world: `GroundItemManager` (create, destroy,
//! get, increase, `pulse`), the start-up's `GroundSpawn`s with their respawn
//! pulses on `GameWorld.Pulser`, `PacketProcessor.processGroundItemAction`
//! (`world::ground_runtime` over the canonical legacy scheduler) and
//! `PickupPlugin`/`PickupHandler.take` (`world::pickup`) at arrival.
//!
//! The libraries are unchanged; [`World`] is their owning world over the
//! live state: the canonical actors, the scene's chunks and dirty tracker,
//! the start-up's manager list, spawn registry and option-handler table, the
//! players' canonical inventories and attributes, and the per-node frame
//! queues the live world drains into each session. It is built either from
//! [`Live`] (the driver's ground pulse, drops, respawn pulses) or from the
//! walk host (arrival inside a movement pulse).
//!
//! Answers without a port are named ([`NotPorted`]) and listed in
//! docs/live-world.md: item plugins (`ItemDefinition.getItemPlugin`, none
//! ported: null), ground-item interaction listeners and
//! `PluginInteractionManager` (content: none answers), the drop-trade audit
//! log, guild-item dialogue and `PickUpEvent` dispatch.
use super::{
    host::Live,
    inner::Slot,
    not_ported::NotPorted,
    walk::{Map, Maps, WalkHost},
};
use crate::{
    definitions::{
        animation::CacheSource,
        item::{Handle as Definition, Registry, Shared},
    },
    inventory::{self, container::Container, item},
    player::{ironman, owned::Player},
    pulses,
    world::{
        animation::Animation,
        chunk::HandleChunk,
        chunk_sync::{self, Buffer, Items as ItemList},
        doors::{Handle as Scenery, Location},
        ground_action::{self, Listener},
        ground_item::{self as ground, Handle as Ground},
        ground_manager::{self as manager, Error, Manager, Packet, Result},
        ground_options, ground_runtime,
        ground_spawn::{self as spawn, Registry as Spawns},
        interaction::{Approach, OptionHandle},
        legacy_interaction as legacy, legacy_runtime, pickup, pickup_types,
        player_walk::{self, Node, NodeHandle, State},
        prepared_animation, repository,
        scenery_node::{self, Layer},
    },
};
use rs09_game_core::java_lower::lowercase_root;
use rs09_protocol::{
    buffer::Writer,
    game::{Frame, updates},
};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

/// `GroundItemManager.GROUND_ITEMS`, the `GroundSpawn` registry and
/// `ItemDefinition.OPTION_HANDLERS` from the start-up, joined to the live
/// world.
pub struct Grounds {
    pub manager: Manager,
    pub spawns: Spawns,
    pub options: ground_options::Registry,
    pub definitions: Arc<Registry>,
    pub types: pickup_types::Types,
    /// `GameWorld.Pulser` (the driver's runner), where respawns are submitted.
    pub runner: pulses::Runner,
    /// The uid and name of every player that logged in, by node: a ground
    /// item keeps its dropper's node after the player left, and the
    /// original reads the dropper's details from it.
    pub accounts: HashMap<Node, (i32, String)>,
    /// EnchantingZone's dragonstones (super::items::mta): their anonymous
    /// GroundItem overrides (`isAutoSpawn`, `isActive`: true; `respawn`:
    /// queued in `mta_respawned` for the arena's tick).
    pub mta_stones: Vec<Ground>,
    pub mta_respawned: Vec<Ground>,
    /// TelekineticZone's statues: their anonymous GroundItem's `isActive`
    /// is `!isRemoved()`.
    pub mta_statues: Vec<Ground>,
}

impl Grounds {
    pub fn new(
        manager: Manager,
        spawns: Spawns,
        options: ground_options::Registry,
        definitions: Arc<Registry>,
        runner: pulses::Runner,
    ) -> Self {
        let types = pickup_types::Types::new(&definitions);
        Self {
            manager,
            spawns,
            options,
            definitions,
            types,
            runner,
            accounts: HashMap::new(),
            mta_stones: Vec::new(),
            mta_respawned: Vec::new(),
            mta_statues: Vec::new(),
        }
    }
    /// The native option handler bound to an option's handler id, if it is
    /// `PickupPlugin` (the one natively registered item option handler).
    /// One of EnchantingZone's dragonstones.
    pub fn is_mta_stone(&self, item: &Ground) -> bool {
        self.mta_stones.iter().any(|g| g.same(item))
    }
    /// A Telekinetic Theatre statue's `isActive()` (`!isRemoved()`), or
    /// `None` for another item.
    pub fn mta_statue_active(&self, item: &Ground) -> Option<bool> {
        self.mta_statues
            .iter()
            .any(|g| g.same(item))
            .then(|| !item.read().removed)
    }
    pub fn program(&self, id: usize) -> Option<pickup::Program> {
        let handler = self.options.handler(id).ok()?;

        handler.read().value::<pickup::Program>().copied()
    }
}

/// The owning world of the ground-item libraries over disjoint parts of the
/// live world.
pub struct World<'a> {
    pub state: &'a mut State,
    pub scene: &'a mut Map,
    pub maps: &'a mut Maps,
    pub ground: &'a mut Grounds,
    pub players: &'a BTreeMap<Node, Slot>,
    pub frames: &'a mut BTreeMap<Node, Vec<Frame>>,
    pub animations: &'a mut prepared_animation::World<CacheSource>,
    pub not_ported: &'a mut NotPorted,
    pub log: &'a mut Vec<String>,
    /// `Entity.hooks` of every entity ([`super::events`]).
    pub entity_hooks: &'a mut super::events::EntityHooks,
}

fn binding(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn gbinding(e: impl std::fmt::Debug) -> ground::Error {
    ground::Error::Binding(format!("{e:?}"))
}
fn sbinding(e: impl std::fmt::Debug) -> chunk_sync::Error {
    chunk_sync::Error::Binding(format!("{e:?}"))
}
fn inventory_error(e: inventory::Error) -> Error {
    match e {
        inventory::Error::Null => Error::Null,
        inventory::Error::Type => Error::Type,
        inventory::Error::Bounds | inventory::Error::ListBounds => Error::Index,
        e => binding(e),
    }
}

/// `Player.sendMessage` / `PacketDispatch.sendMessage` as GameMessage (70).
pub fn message_frame(text: &str) -> Frame {
    let mut w = Writer::new();
    // A message the writer cannot encode is truncated by the original;
    // nothing here sends one.
    let _ = w.pjstr(text.as_bytes());
    Frame {
        opcode: 70,
        payload: w.into_vec(),
    }
}

impl World<'_> {
    /// Runs `f` over the live world's ground parts, then moves what they
    /// queued into the sessions and logs what they logged.
    pub fn with<T>(live: &mut Live, f: impl FnOnce(&mut World<'_>) -> T) -> T {
        let mut lines = Vec::new();
        let result = {
            let super::inner::Inner {
                state,
                frames,
                players,
                not_ported,
                entity_hooks,
                ..
            } = &mut live.inner;
            let super::walk::Walk {
                scene,
                maps,
                animations,
                ground,
                ..
            } = &mut live.walk;
            let mut world = World {
                state,
                scene,
                maps,
                ground,
                players,
                frames,
                animations,
                not_ported,
                log: &mut lines,
                entity_hooks,
            };
            f(&mut world)
        };
        for line in lines {
            live.inner.log_line(line);
        }
        for node in live.inner.frames.keys().copied().collect::<Vec<_>>() {
            if let Some(p) = live.player_of(node) {
                live.inner.drain(&p);
            }
        }
        result
    }
    /// The same over the walk host's parts (arrival inside a movement pulse).
    pub fn with_walk<T>(
        state: &mut State,
        host: &mut WalkHost<'_>,
        f: impl FnOnce(&mut World<'_>) -> T,
    ) -> T {
        let super::walk::Walk {
            scene,
            maps,
            animations,
            ground,
            ..
        } = &mut *host.walk;
        let mut world = World {
            state,
            scene,
            maps,
            ground,
            players: host.players,
            frames: &mut *host.frames,
            animations,
            not_ported: &mut *host.not_ported,
            log: &mut *host.log,
            entity_hooks: &mut *host.entity_hooks,
        };
        f(&mut world)
    }
    fn account(&self, player: &NodeHandle) -> Option<(i32, String)> {
        match self.players.get(&player.node) {
            Some(slot) => Some((slot.uid, slot.name.clone())),
            None => self.ground.accounts.get(&player.node).cloned(),
        }
    }
    fn player(&self, owner: &NodeHandle) -> Result<Player> {
        self.state.player_fields(owner).map_err(binding)
    }
    fn send(&mut self, node: Node, frame: Frame) {
        self.frames.entry(node).or_default().push(frame);
    }
}

impl ground::Context for World<'_> {
    fn copy_item(&mut self, id: i32, amount: i32, charge: i32) -> ground::Result<item::Handle> {
        // `new Item(id, amount, charge)`.
        Ok(Shared::new(item::Item::new(
            id,
            amount,
            charge,
            &self.ground.definitions,
        )))
    }
    fn default_interaction(&mut self, item: &Ground) -> ground::Result<()> {
        // `interactPlugin.setDefault()` over ItemDefinition.OPTION_HANDLERS
        // (the start-up's table: `take` is PickupPlugin).
        let options = self.ground.options.clone();
        options
            .initialize(
                self.state,
                &self.ground.spawns,
                &self.ground.definitions,
                item,
                |text| Ok(lowercase_root(text)),
            )
            .map_err(gbinding)
    }
    fn uid(&mut self, player: &NodeHandle) -> ground::Result<i32> {
        self.account(player)
            .map(|(uid, _)| uid)
            .ok_or(ground::Error::Null)
    }
    fn username(&mut self, player: &NodeHandle) -> ground::Result<Option<String>> {
        Ok(self.account(player).map(|(_, name)| name))
    }
    fn ticks(&mut self) -> ground::Result<i32> {
        Ok(self.state.ticks)
    }
    fn virtual_private(&mut self, item: &Ground) -> ground::Result<Option<bool>> {
        // GroundSpawn.isPrivate() is false.
        Ok(self.ground.spawns.get(item).map(|_| false))
    }
    fn virtual_active(&mut self, item: &Ground) -> ground::Result<Option<bool>> {
        // GroundSpawn.isActive() is true; so is a dragonstone's.
        if self.ground.is_mta_stone(item) {
            return Ok(Some(true));
        }
        if let Some(active) = self.ground.mta_statue_active(item) {
            return Ok(Some(active));
        }
        Ok(self.ground.spawns.get(item).map(|_| true))
    }
}

impl manager::Context for World<'_> {
    type Plugin = ();
    fn plugin(&mut self, _: &Definition) -> Result<Option<()>> {
        // ItemDefinition.getItemPlugin: item plugins are content, none is
        // ported or registered.
        self.not_ported
            .default_answer("ItemDefinition.getItemPlugin (no item plugins ported: null)");
        Ok(None)
    }
    fn plugin_remove(&mut self, _: (), _: Option<NodeHandle>, _: &Ground, _: i32) -> Result<()> {
        Err(Error::Binding(
            "not ported in the live world: ItemPlugin.remove (no item plugin is registered)".into(),
        ))
    }
    fn chunk(&mut self, location: Location) -> Result<HandleChunk> {
        self.scene.chunk(&location).map_err(binding)
    }
    fn flagged(&mut self, chunk: &HandleChunk) -> Result<()> {
        // RegionChunk.dirtyListener: ChunkUpdateTracker, reset at the end of
        // the tick by the driver.
        self.scene.dirty_chunks.on_flagged(chunk);
        Ok(())
    }
    fn player_location(&mut self, player: &NodeHandle) -> Result<Option<Location>> {
        self.state.node_location(player.node).map_err(binding)
    }
    fn playing(&mut self, player: &NodeHandle) -> Result<bool> {
        Ok(self.players.get(&player.node).is_some_and(|s| s.playing))
    }
    fn artificial(&mut self, _: &NodeHandle) -> Result<bool> {
        // Bots are not spawned in this world.
        Ok(false)
    }
    fn ai_items(&mut self, _: &NodeHandle) -> Result<Option<ItemList>> {
        Err(Error::Binding(
            "not ported in the live world: AIPlayer ground items (no artificial players)".into(),
        ))
    }
    fn packet(
        &mut self,
        kind: Packet,
        player: Option<NodeHandle>,
        item: &Ground,
        old_amount: i32,
    ) -> Result<()> {
        let player = player.ok_or(Error::Null)?;
        if !self.players.contains_key(&player.node) {
            // A departed dropper (a dragonstone's respawn after its owner
            // logged out, super::items::mta): the original writes the
            // packet to the player's closed session, which sends nothing.
            return Ok(());
        }
        let frames = manager::direct_frames(self, kind, Some(player.clone()), item, old_amount)
            .map_err(|e| Error::Binding(e.to_string()))?;
        for frame in frames {
            self.send(player.node, frame);
        }
        Ok(())
    }
    fn auto_spawn(&mut self, item: &Ground) -> Result<bool> {
        Ok(self.ground.spawns.get(item).is_some()
            || self.ground.is_mta_stone(item)
            || ground::is_auto_spawn(item))
    }
    fn respawn(&mut self, item: &Ground) -> Result<()> {
        if self.ground.is_mta_stone(item) {
            // EnchantingZone's respawn(): its pulse is submitted by the
            // arena's tick (super::items::mta).
            self.ground.mta_respawned.push(item.clone());
            return Ok(());
        }
        if let Some(spawn) = self.ground.spawns.get(item) {
            let registry = self.ground.spawns.clone();
            registry.respawn(self, &spawn)?;
        } else {
            ground::respawn(item);
        }
        Ok(())
    }
}

impl spawn::Context for World<'_> {
    fn max_players(&mut self) -> Result<i32> {
        // ServerConstants.MAX_PLAYERS.
        Ok(repository::MAX_PLAYERS)
    }
    fn player_count(&mut self) -> Result<i32> {
        // Repository.getPlayers().size().
        Ok(self.players.values().filter(|s| s.active).count() as i32)
    }
    fn pulser(&mut self) -> Result<pulses::Runner> {
        Ok(self.ground.runner.clone())
    }
}

impl chunk_sync::Context for World<'_> {
    fn last_scene(&mut self, player: &NodeHandle) -> chunk_sync::Result<Location> {
        self.players
            .get(&player.node)
            .and_then(|s| s.canonical.render.read().last_scene.clone())
            .ok_or(chunk_sync::Error::Null)
    }
    fn send(&mut self, player: &NodeHandle, buffer: &Buffer) -> chunk_sync::Result<()> {
        let frame = buffer.read().clone();
        World::send(self, player.node, frame);
        Ok(())
    }
    fn attribute(&mut self, player: &NodeHandle, name: &str) -> chunk_sync::Result<bool> {
        self.player(player)
            .map_err(sbinding)?
            .attributes()
            .boolean(name, false)
            .map_err(sbinding)
    }
    fn clipping(&mut self, z: i32, x: i32, y: i32) -> chunk_sync::Result<i32> {
        self.scene
            .context(self.maps)
            .clipping(Location::new(x, y, z), false)
            .map_err(|e| chunk_sync::Error::Binding(e.0))
    }
    fn layer(&mut self, object: &Scenery) -> chunk_sync::Result<Option<Layer>> {
        let mut lines = Vec::new();
        let layer =
            scenery_node::layer(&mut super::ground::Layers(&mut lines), object).map_err(sbinding);
        self.log.extend(lines);
        layer
    }
    fn foreign_flag(&mut self, _: usize, _: &Buffer, _: &NodeHandle) -> chunk_sync::Result<()> {
        Err(chunk_sync::Error::Binding(
            "not ported in the live world: foreign chunk flags".into(),
        ))
    }
}

/// The canonical inventory receiver evaluated before each operation.
pub struct Inventory {
    player: Player,
    container: Container,
}

struct Ironman<'a, 'b>(&'a mut World<'b>);
impl ironman::Context for Ironman<'_, '_> {
    fn message(&mut self, p: Option<&NodeHandle>, text: &str) -> ironman::Result<()> {
        let p = p.ok_or(ironman::Error::Null)?;
        self.0.send(p.node, message_frame(text));
        Ok(())
    }
}

impl pickup::Context for World<'_> {
    type Inventory = Inventory;
    fn inventory(&mut self, p: &NodeHandle) -> Result<Inventory> {
        let player = self.player(p)?;
        let container = player.inventory();
        Ok(Inventory { player, container })
    }
    fn has_space(&mut self, i: Inventory, item: &item::Handle) -> Result<bool> {
        i.container
            .has_space_for(Some(item))
            .map_err(inventory_error)
    }
    fn add(&mut self, i: Inventory, item: &item::Handle) -> Result<bool> {
        let mut container = i.container;
        i.player
            .apply(
                self.state,
                self.frames,
                super::now_millis,
                |_, defs, ctx| container.add_two(Some(item), true, defs, ctx),
            )
            .map_err(inventory_error)
    }
    fn drop_deadline(&mut self, p: &NodeHandle, key: &str) -> Result<i32> {
        self.player(p)?
            .attributes()
            .integer(key, 0)
            .map_err(|e| match e {
                crate::player::attributes::Error::Null => Error::Null,
                crate::player::attributes::Error::Type => Error::Type,
                e => binding(e),
            })
    }
    fn is_spawn(&mut self, h: &Ground) -> Result<bool> {
        Ok(self.ground.spawns.get(h).is_some())
    }
    fn ironman_restriction(&mut self, p: &NodeHandle) -> Result<bool> {
        let manager = self.player(p)?.ironman();
        manager
            .check_restriction(&mut Ironman(self))
            .map_err(|e| match e {
                ironman::Error::Null => Error::Null,
                e => binding(e),
            })
    }
    fn god_cape(&mut self, h: &Ground) -> Result<bool> {
        Ok(self.ground.types.cape(&ground::as_item(h)).is_some())
    }
    fn has_god_cape(&mut self, p: &NodeHandle) -> Result<bool> {
        let types = self.ground.types.clone();
        let player = self.player(p)?;
        types.has_cape(|item| player.has_item(Some(item)).map_err(inventory_error))
    }
    fn rune_pouch(&mut self, h: &Ground) -> Result<bool> {
        Ok(self.ground.types.pouch(&ground::as_item(h)).is_some())
    }
    fn has_item(&mut self, p: &NodeHandle, h: &Ground) -> Result<bool> {
        self.player(p)?
            .has_item(Some(&ground::as_item(h)))
            .map_err(inventory_error)
    }
    fn plugin_pickup(&mut self, _: (), _: &NodeHandle, _: &Ground, _: i32) -> Result<bool> {
        Err(Error::Binding(
            "not ported in the live world: ItemPlugin.canPickUp (no item plugin is registered)"
                .into(),
        ))
    }
    fn packet_message(&mut self, p: &NodeHandle, text: &str) -> Result<()> {
        self.send(p.node, message_frame(text));
        Ok(())
    }
    fn message(&mut self, p: &NodeHandle, text: &str) -> Result<()> {
        self.send(p.node, message_frame(text));
        Ok(())
    }
    fn messages(&mut self, p: &NodeHandle, text: &[&str]) -> Result<()> {
        for line in text {
            self.send(p.node, message_frame(line));
        }
        Ok(())
    }
    fn guild_dialogue(&mut self, _: &NodeHandle) -> Result<()> {
        Err(Error::Binding(
            "not ported in the live world: the guild items' dialogue (content)".into(),
        ))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Ok(self
            .ground
            .definitions
            .for_id(id)
            .read()
            .name
            .clone()
            .unwrap_or_else(|| "null".into()))
    }
    fn player_name(&mut self, p: &NodeHandle) -> Result<Option<String>> {
        Ok(self.account(p).map(|(_, name)| name))
    }
    fn drop_trade_log(&mut self, _: Option<NodeHandle>, _: &str) -> Result<()> {
        self.not_ported
            .skip("PlayerMonitor drop-trade log (player monitor not ported)");
        Ok(())
    }
    fn teleport_permitted(&mut self, l: Option<Location>) -> Result<bool> {
        self.scene
            .context(self.maps)
            .teleport_permitted(l.as_ref())
            .map_err(|e| Error::Binding(e.0))
    }
    fn animate(&mut self, p: &NodeHandle, id: i32) -> Result<()> {
        let animator = self
            .players
            .get(&p.node)
            .map(|s| s.canonical.animator.clone())
            .ok_or(Error::Null)?;
        animator
            .animate(self.animations, Some(Animation::new(id)), None)
            .map_err(binding)?;
        Ok(())
    }
    fn audio(&mut self, p: &NodeHandle, id: i32) -> Result<()> {
        // playAudio(player, id): the sound effect packet.
        self.send(p.node, updates::synth_sound(id, 1, 0));
        Ok(())
    }
    fn dispatch(&mut self, p: &NodeHandle, item: i32) -> Result<()> {
        // player.dispatch(PickUpEvent(item.id)).
        super::events::dispatch_hooks(
            self.entity_hooks,
            self.frames,
            p.node,
            crate::world::entity_events::EventClass::PickUp,
            || super::events::LiveEvent::PickUp { item },
        )
        .map_err(binding)
    }
    fn pickup_attribute(&mut self, p: &NodeHandle) -> Result<bool> {
        Ok(self.player(p)?.attributes().contains_key("pickup"))
    }
    fn remove_pickup_attribute(&mut self, p: &NodeHandle) -> Result<()> {
        self.player(p)?.attributes().remove("pickup");
        Ok(())
    }
}

// ---------------------------------------------------- the live world's calls

impl Live {
    /// `GroundItemManager.pulse()`, from the driver's update sequence.
    pub fn ground_pulse(&mut self) -> Result<()> {
        World::with(self, |w| {
            let manager = w.ground.manager.clone();
            manager::pulse(w, &manager)
        })
    }
    /// `GroundItemManager.create(item, location, player)`.
    pub fn ground_create(
        &mut self,
        item: item::Handle,
        location: Option<Location>,
        player: Option<NodeHandle>,
    ) -> Result<Ground> {
        World::with(self, |w| {
            let manager = w.ground.manager.clone();
            manager::create_at(w, &manager, Some(item), location, player)
        })
    }
    /// A `GroundSpawn` respawn pulse's body, if this world submitted it.
    pub fn ground_respawn_pulse(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        if !self.walk.ground.spawns.owns_pulse(pulse) {
            return None;
        }
        Some(World::with(self, |w| {
            let registry = w.ground.spawns.clone();
            let manager = w.ground.manager.clone();
            registry.pulse(w, &manager, pulse)
        }))
    }
    /// `PacketProcessor.processGroundItemAction`.
    pub fn ground_action(
        &mut self,
        node: Node,
        action: &rs09_protocol::game::ClientAction,
    ) -> Result<()> {
        self.with_walk_host(|state, host| {
            let player = state.retain_node(node).map_err(binding)?;
            let request = ground_action::Request::from_action(player, action).ok_or(Error::Null)?;
            ground_runtime::process(state, host, &request)
        })
    }
}

/// The start-up's ground items in the scene's chunks: the start-up ran the
/// loader against its own chunk store; each item joins the scene chunk of
/// its location in the manager's order (each chunk's list keeps its order).
pub fn join(live: &mut Live) -> std::result::Result<usize, String> {
    let items = live.walk.ground.manager.get_items().read().snapshot();
    let mut joined = 0;
    for item in items.into_iter().flatten() {
        let Some(location) = item.read().location.clone() else {
            continue;
        };
        let chunk = crate::world::entity_regions::Context::chunk(live, location)
            .map_err(|e| format!("{e:?}"))?;
        chunk_sync::get_items(&chunk).write().push(Some(item));
        joined += 1;
    }
    Ok(joined)
}

// ---------------------------------------------------- the walk host's bindings

fn lerror(e: impl std::fmt::Debug) -> legacy::Error {
    legacy::Error::Binding(Some(format!("{e:?}")))
}

impl WalkHost<'_> {
    /// The NPC option handlers installed, FamiliarNPCOptionPlugin
    /// (super::familiars) and the ported content handlers (super::ported):
    /// OptionHandlers without overrides of isWalk, isWalk(player, node) or
    /// isDelayed.
    /// The handler of an NPC option: `None` for FamiliarNPCOptionPlugin, a
    /// ported content handler's scanned class (super::ported), or refused.
    fn npc_handler(&self, id: usize) -> legacy::Result<Option<&'static str>> {
        let handler = self.walk.ground.options.handler(id).map_err(lerror)?;
        if Live::is_familiar_npc_plugin(&handler) {
            return Ok(None);
        }
        if let Some(class) = Live::content_npc_handler_class(&handler) {
            return Ok(Some(class));
        }
        if Live::is_runecrafting_plugin(&handler) {
            return Ok(Some(crate::world::runecrafting::PLUGIN_CLASS));
        }
        Err(legacy::Error::Binding(Some(format!(
            "not ported in the live world: NPC option handler {id}"
        ))))
    }
    /// Whether a ground item's option handler is HunterPlugin (a trap's
    /// "lay", super::items::hunter).
    fn ground_hunter(&self, id: usize) -> bool {
        self.walk
            .ground
            .options
            .handler(id)
            .is_ok_and(|h| Live::is_hunter_plugin(&h))
    }
    /// Whether a ground item's option handler is MageArenaPlugin (a god
    /// cape's "take", super::items::mage_arena).
    fn ground_mage_arena(&self, id: usize) -> bool {
        self.walk
            .ground
            .options
            .handler(id)
            .is_ok_and(|h| Live::is_mage_arena_plugin(&h))
    }
    /// Whether a ground item's option handler is MageTrainingArenaPlugin
    /// (the theatre statue's "observe"/"reset", super::items::mta).
    fn ground_mta(&self, id: usize) -> bool {
        self.walk
            .ground
            .options
            .handler(id)
            .is_ok_and(|h| Live::is_mta_plugin(&h))
    }
    /// Whether a ground item's option handler is ShieldArravPlugin (a
    /// Phoenix crossbow's "take", super::shield_of_arrav).
    fn ground_arrav(&self, id: usize) -> bool {
        let content = self.walk.ground.options.handler(id).ok().and_then(|h| {
            h.read()
                .value::<super::pirates_treasure::ContentItemOption>()
                .copied()
        });
        content
            == Some(super::pirates_treasure::ContentItemOption(
                crate::world::content::varrock::shield_arrav_plugin::CLASS,
            ))
    }
    fn pickup_program(&self, id: usize) -> legacy::Result<pickup::Program> {
        self.walk.ground.program(id).ok_or_else(|| {
            legacy::Error::Binding(Some(format!(
                "not ported in the live world: option handler {id} (only PickupPlugin is installed)"
            )))
        })
    }
}

impl WalkHost<'_> {
    /// The player option handler a handler id of the player arena holds.
    fn player_handler(
        &self,
        id: usize,
    ) -> legacy::Result<crate::world::global_handlers::registry::OptionPlugin> {
        self.walk.player_handlers.get(id).copied().ok_or_else(|| {
            legacy::Error::Binding(Some(format!(
                "a player option handler {id} this world did not bind"
            )))
        })
    }
}

impl legacy_runtime::Bindings for WalkHost<'_> {
    fn interaction_locked(&mut self, state: &mut State, p: Option<Node>) -> legacy::Result<bool> {
        let owner = state
            .retain_node(p.ok_or(legacy::Error::Null)?)
            .map_err(lerror)?;
        state
            .locks(&owner)
            .map_err(lerror)?
            .is_kind_locked(
                crate::world::action_locks::Kind::Interaction,
                state,
                &mut crate::world::action_locks::Clock,
            )
            .map_err(lerror)
    }
    fn handler_walk(&mut self, _: &mut State, id: usize) -> legacy::Result<bool> {
        if self.walk.player_dispatch {
            return self.player_handler(id).map(|h| h.is_walk());
        }
        if self.walk.npc_dispatch {
            // FalconryPlugin.isWalk(): false.
            return self
                .npc_handler(id)
                .map(|class| class != Some(crate::world::hunter::falconry::PLUGIN_CLASS));
        }
        if self.walk.scenery_dispatch {
            // A global handler's OptionHandler (super::scenery).
            return self.scenery_handler(id).map(|h| h.is_walk());
        }
        // HunterPlugin.isWalk() and MageArenaPlugin.isWalk(): false; so is
        // MageTrainingArenaPlugin's.
        // ShieldArravPlugin.isWalk(): false.
        if self.ground_hunter(id)
            || self.ground_mage_arena(id)
            || self.ground_mta(id)
            || self.ground_arrav(id)
        {
            return Ok(false);
        }
        // PickupPlugin is an OptionHandler: isWalk() is true.
        self.pickup_program(id).map(|_| true)
    }
    fn handler_walk_for(
        &mut self,
        state: &mut State,
        id: usize,
        _: Option<Node>,
        node: Option<Node>,
    ) -> legacy::Result<bool> {
        if self.walk.player_dispatch {
            return self.player_handler(id).map(|h| h.is_walk_for());
        }
        if self.walk.npc_dispatch {
            let class = self.npc_handler(id)?;
            if class == Some(crate::world::hunter::falconry::PLUGIN_CLASS) {
                // FalconryPlugin.isWalk(player, node): Matthias and the falcon.
                let npc = node.and_then(|n| self.npcs.rows.get(&n)).map(|row| row.id);
                return Ok(crate::world::hunter::falconry::is_walk(npc).1);
            }
            return Ok(false);
        }
        if self.walk.scenery_dispatch {
            return self.scenery_handler(id).map(|h| h.is_walk_for());
        }
        // HunterPlugin.isWalk(player, node) and MageArenaPlugin.isWalk(player,
        // node): a GroundItem walks.
        // ShieldArravPlugin.isWalk(player, node): a GroundItem walks.
        if self.ground_hunter(id) || self.ground_mage_arena(id) || self.ground_arrav(id) {
            return Ok(true);
        }
        // MageTrainingArenaPlugin.isWalk(player, node): not to the statue.
        if self.ground_mta(id) {
            let item = node
                .and_then(|n| state.ground(n).ok())
                .map(|g| g.read().item.read().id());
            return Ok(item != Some(crate::world::mta::telekinetic::STATUE));
        }
        self.pickup_program(id).map(|_| false)
    }
    fn handler_delayed(
        &mut self,
        _: &mut State,
        id: usize,
        _: Option<Node>,
    ) -> legacy::Result<bool> {
        if self.walk.player_dispatch {
            return self.player_handler(id).map(|h| h.is_delayed());
        }
        if self.walk.npc_dispatch {
            return self.npc_handler(id).map(|_| true);
        }
        if self.walk.scenery_dispatch {
            return self.scenery_handler(id).map(|h| h.is_delayed());
        }
        // ShieldArravPlugin: OptionHandler's isDelayed(), true.
        if self.ground_hunter(id)
            || self.ground_mage_arena(id)
            || self.ground_mta(id)
            || self.ground_arrav(id)
        {
            return Ok(true);
        }
        self.pickup_program(id).map(|_| true)
    }
    fn handler_name(&mut self, _: &mut State, id: usize) -> legacy::Result<String> {
        if self.walk.player_dispatch {
            return self.player_handler(id).map(|h| h.class().into());
        }
        if self.walk.npc_dispatch {
            // An OptionHandler without overrides: FamiliarNPCOptionPlugin or
            // a ported content handler (super::ported), by its simple name.
            return self.npc_handler(id).map(|class| {
                class.map_or("FamiliarNPCOptionPlugin".into(), |c| {
                    c.rsplit('.').next().unwrap_or(c).into()
                })
            });
        }
        if self.walk.scenery_dispatch {
            return self.scenery_handler(id).map(|h| h.class().into());
        }
        if self.ground_hunter(id) {
            return Ok("HunterPlugin".into());
        }
        if self.ground_mage_arena(id) {
            return Ok("MageArenaPlugin".into());
        }
        if self.ground_mta(id) {
            return Ok("MageTrainingArenaPlugin".into());
        }
        if self.ground_arrav(id) {
            return Ok("ShieldArravPlugin".into());
        }
        self.pickup_program(id).map(|_| "PickupPlugin".into())
    }
    fn handler_handle(
        &mut self,
        state: &mut State,
        id: usize,
        p: Option<Node>,
        target: Option<Node>,
        option: &str,
    ) -> legacy::Result<bool> {
        let target_node = target.ok_or(legacy::Error::Null)?;
        if self.players.contains_key(&target_node) {
            // A player option handler (Attack, Follow), run with the whole
            // world right after this walking call returns (super::follow).
            let plugin = self.player_handler(id)?;
            let player = state
                .retain_node(p.ok_or(legacy::Error::Null)?)
                .map_err(lerror)?;
            let target = state.retain_node(target_node).map_err(lerror)?;
            self.deferred.push(super::walk::Deferred::PlayerHandler(
                super::follow::PlayerHandlerCall {
                    plugin,
                    player,
                    target,
                    option: option.to_owned(),
                },
            ));
            return Ok(true);
        }
        if self.npcs.rows.contains_key(&target_node) {
            // An NPC option handler (FamiliarNPCOptionPlugin), run with the
            // whole world right after this walking call returns
            // (super::familiars).
            let content = self.npc_handler(id)?;
            let player = state
                .retain_node(p.ok_or(legacy::Error::Null)?)
                .map_err(lerror)?;
            let npc = state.retain_node(target_node).map_err(lerror)?;
            let call = super::familiars::NpcHandlerCall {
                player,
                npc,
                option: option.to_owned(),
            };
            self.deferred.push(match content {
                None => super::walk::Deferred::NpcHandler(call),
                Some(class) => super::walk::Deferred::ContentNpcHandler(call, class),
            });
            return Ok(true);
        }
        if state.ground(target_node).is_err() {
            // Scenery: a global handler's OptionHandler, run with the whole
            // world right after this walking call returns (super::global).
            let plugin = self.scenery_handler(id)?;
            let player = state
                .retain_node(p.ok_or(legacy::Error::Null)?)
                .map_err(lerror)?;
            let object = state.scenery(target_node).map_err(lerror)?;
            self.deferred
                .push(super::walk::Deferred::Handler(super::global::HandlerCall {
                    plugin,
                    player,
                    target: Some(object),
                    option: option.to_owned(),
                }));
            return Ok(true);
        }
        if self.ground_hunter(id) {
            // HunterPlugin.handle(player, node, option) of a ground trap,
            // run with the whole world right after this walking call
            // returns (super::items::hunter).
            let player = p.ok_or(legacy::Error::Null)?;
            let item = state.ground(target_node).map_err(lerror)?;
            self.deferred.push(super::walk::Deferred::HunterGround {
                player,
                item,
                option: option.to_owned(),
            });
            return Ok(true);
        }
        if self.ground_mage_arena(id) {
            // MageArenaPlugin.handle(player, node, option) of a cape on the
            // ground, run with the whole world right after this walking call
            // returns (super::items::mage_arena).
            let player = p.ok_or(legacy::Error::Null)?;
            let item = state.ground(target_node).map_err(lerror)?;
            self.deferred.push(super::walk::Deferred::MageArenaGround {
                player,
                item,
                option: option.to_owned(),
            });
            return Ok(true);
        }
        if self.ground_mta(id) {
            // MageTrainingArenaPlugin.handle(player, node, option) of the
            // statue, run with the whole world right after this walking
            // call returns (super::items::mta).
            let player = p.ok_or(legacy::Error::Null)?;
            let item = state.ground(target_node).map_err(lerror)?;
            self.deferred.push(super::walk::Deferred::MtaGround {
                player,
                item,
                option: option.to_owned(),
            });
            return Ok(true);
        }
        if self.ground_arrav(id) {
            // ShieldArravPlugin.handle(player, node, option) of a Phoenix
            // crossbow, run with the whole world right after this walking
            // call returns (super::shield_of_arrav).
            let player = p.ok_or(legacy::Error::Null)?;
            let item = state.ground(target_node).map_err(lerror)?;
            self.deferred.push(super::walk::Deferred::ArravCrossbow {
                player,
                item,
                option: option.to_owned(),
            });
            return Ok(true);
        }
        let program = self.pickup_program(id)?;
        let player = state
            .retain_node(p.ok_or(legacy::Error::Null)?)
            .map_err(lerror)?;
        let item = state
            .ground(target.ok_or(legacy::Error::Null)?)
            .map_err(lerror)?;
        World::with_walk(state, self, |w| {
            let manager = w.ground.manager.clone();
            program.handle(w, &manager, Some(&player), Some(&item))
        })
        .map_err(lerror)
    }
    fn lowercase(&self, text: &str) -> String {
        lowercase_root(text)
    }
    fn zone(
        &mut self,
        state: &mut State,
        p: Option<Node>,
        target: Option<Node>,
        option: Option<&OptionHandle>,
    ) -> legacy::Result<bool> {
        // A scenery target (the arrival runs after the packet, when
        // `scenery_dispatch` is off again).
        if let Some(target) = target
            && !self.players.contains_key(&target)
            && let Ok(object) = state.scenery(target)
        {
            // ZoneMonitor.interact for a scenery option: the installed
            // zones (WildernessZone, DarkZone) answer false for scenery;
            // the recorded content zones are super::content_zones.
            let player = state
                .node_location(p.ok_or(legacy::Error::Null)?)
                .map_err(lerror)?
                .ok_or(legacy::Error::Null)?;
            let name = option
                .ok_or(legacy::Error::Null)?
                .read()
                .name()
                .ok_or(legacy::Error::Null)?;
            // BrimhavenArena's take runs right after this call.
            let owner = state
                .retain_node(p.ok_or(legacy::Error::Null)?)
                .map_err(lerror)?;
            return super::content_zones::scenery_interact(
                self.walk,
                self.not_ported,
                &player,
                &object,
                &name,
                Some((&mut *self.deferred, owner)),
            )
            .map_err(|e| legacy::Error::Binding(Some(e)));
        }
        // A player target (the player option handlers) or a ground item
        // (PickupPlugin): ZoneMonitor.interact over the recorded zones at
        // the player's location, the installed ones (WildernessZone,
        // DarkZone) read there too since this path asks no monitor.
        use super::content_zones::{self as cz, Facts, Kind};
        let p = p.ok_or(legacy::Error::Null)?;
        let target = target.ok_or(legacy::Error::Null)?;
        let player = state
            .node_location(p)
            .map_err(lerror)?
            .ok_or(legacy::Error::Null)?;
        let option = option
            .ok_or(legacy::Error::Null)?
            .read()
            .name()
            .ok_or(legacy::Error::Null)?;
        let (kind, id, name) = if let Some(slot) = self.players.get(&target) {
            // Node.getId() of a player is -1; getName() its username.
            (Kind::Player, -1, Some(slot.name.clone()))
        } else if let Some(row) = self.npcs.rows.get(&target) {
            (Kind::Npc, row.id, row.definition.read().name.clone())
        } else if let Ok(ground) = state.ground(target) {
            let item = ground.read().item.clone();
            let item = item.read();
            (Kind::Ground, item.id(), item.name.clone())
        } else if cz::any_override(&player) {
            return Err(legacy::Error::Binding(Some(
                "not ported in the live world: ZoneMonitor.interact inside an overriding zone for a legacy target that is not scenery, a player, an NPC row or a ground item".into(),
            )));
        } else {
            // No recorded zone overrides interact here: ZoneMonitor.interact
            // answers false whatever the target.
            return Ok(false);
        };
        // PhasmatysZone.hasAmulet and GnomeCopterActivity's "gc:flying".
        let slot = self.players.get(&p).ok_or(legacy::Error::Null)?;
        let facts = Facts {
            ghostspeak: slot.canonical.player.equipment().contains(552, 1),
            gc_flying: matches!(
                slot.canonical.player.attributes().get("gc:flying"),
                Some(crate::player::attributes::AttributeValue::Bool(true))
            ),
            // No legacy target here is dropped: BountyHunterActivity's value
            // branch ("drop") is not reached from this path.
            item_value: None,
            // The arena rooms take no NPC, player or ground target here
            // (super::items::mta): left refused if one would.
            mta: false,
        };
        let node = target;
        let target = cz::Target {
            id,
            wrapper: None,
            name: name.as_deref(),
        };
        if kind == Kind::Npc {
            // PhasmatysZone's ghost branch opens the NPC's dialogue and
            // answers true; the dialogue runs with the whole world.
            let [x, y, z] = player.coordinates();
            if let cz::Decision::Ghost(refusal) =
                cz::decide_for(x, y, z, kind, &target, &option, &facts, false)
            {
                let npc = state.retain_node(node).map_err(lerror)?;
                self.deferred.push(super::walk::Deferred::PhasmatysGhost {
                    player: p,
                    npc,
                    id,
                    refusal,
                });
                return Ok(true);
            }
        }
        cz::entity_interact(
            self.not_ported,
            &player,
            kind,
            &target,
            &option,
            &facts,
            false,
        )
        .map_err(|e| legacy::Error::Binding(Some(e)))
    }
    fn combat_stop(&mut self, _: &mut State, _: Option<Node>) -> legacy::Result<()> {
        self.not_ported
            .skip("CombatPulse.stop before an interaction (combat pulse not installed)");
        Ok(())
    }
    fn face_player(
        &mut self,
        _: &mut State,
        p: Option<Node>,
        l: Option<Location>,
    ) -> legacy::Result<()> {
        let p = p.ok_or(legacy::Error::Null)?;
        let masks = self
            .players
            .get(&p)
            .map(|s| s.canonical.player.masks())
            .ok_or(legacy::Error::Null)?;
        masks.face_location(l).map_err(lerror)?;
        Ok(())
    }
    fn dispatch(
        &mut self,
        state: &mut State,
        player: Option<Node>,
        node: Option<Node>,
        option: &str,
    ) -> legacy::Result<()> {
        // player.dispatch(InteractionEvent(node, option.getName().toLowerCase())).
        let player = player.ok_or(legacy::Error::Null)?;
        // The target's Node.getId(): a player's -1, an NPC's id, a ground
        // item's id; None for another node.
        let target = node.and_then(|n| {
            if self.players.contains_key(&n) {
                Some(-1)
            } else if let Some(row) = self.npcs.rows.get(&n) {
                Some(row.id)
            } else {
                state.ground(n).ok().map(|g| g.read().item.read().id())
            }
        });
        super::events::dispatch_hooks(
            self.entity_hooks,
            self.frames,
            player,
            crate::world::entity_events::EventClass::Interaction,
            || super::events::LiveEvent::Interaction {
                target,
                option: option.to_string(),
            },
        )
        .map_err(lerror)
    }
    fn exception(&mut self, _: &mut State, e: &legacy::Error) -> legacy::Result<()> {
        self.log.push(format!("interaction exception: {e:?}"));
        Ok(())
    }
    fn log(&mut self, _: &mut State, class: &str, message: &str) -> legacy::Result<()> {
        self.log.push(format!("{class} {message}"));
        Ok(())
    }
}

impl ground_runtime::Bindings for WalkHost<'_> {
    fn ground_lookup(
        &mut self,
        state: &mut State,
        id: i32,
        location: Option<Location>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Ground>> {
        World::with_walk(state, self, |w| manager::get(w, id, location, player))
    }
    fn ground_interaction(
        &mut self,
        state: &mut State,
        item: &Ground,
    ) -> Result<ground_options::Captured> {
        self.walk
            .ground
            .options
            .capture(state, &self.walk.ground.spawns, item)
            .map_err(binding)
    }
    fn ground_plugin(
        &mut self,
        state: &mut State,
        player: &NodeHandle,
        item: &Ground,
        option: &OptionHandle,
    ) -> Result<bool> {
        // BallInteraction (super::witchs_house), the one ground item plugin
        // ported: its answer here, its effects with the whole world after
        // the packet's kernel.
        let id = crate::world::ground_item::as_item(item).read().id();
        if id == crate::world::content::taverley::witchs_house::BALL
            && option
                .read()
                .name()
                .is_some_and(|n| n.to_lowercase() == "take")
            && let Some(mut handled) = self.walk.witchs_ball
            && let Some(slot) = self.players.get(&player.node)
        {
            let p = &slot.canonical.player;
            let flag = |key: &str| {
                matches!(
                    p.attributes().get(key),
                    Some(crate::player::attributes::AttributeValue::Bool(true))
                )
            };
            let killed = flag("witchs_house:experiment_killed");
            let spawned = flag("witchs-experiment:npc_spawned");
            let held = p.inventory().contains(id, 1);
            let branch = super::witchs_house::ball_answer(&mut handled, killed, held, spawned);
            self.walk.witchs_ball = Some(handled);
            let owner = state.retain_node(player.node).map_err(binding)?;
            self.deferred.push(super::walk::Deferred::WitchsBall {
                player: owner,
                item: item.clone(),
                branch,
            });
            return Ok(handled);
        }
        self.not_ported.default_answer(
            "PluginInteractionManager for ground items (content plugins not ported: false)",
        );
        Ok(false)
    }
    fn ground_listeners(
        &mut self,
        state: &mut State,
        id: i32,
        kind: Listener,
        option: Option<String>,
        player: &NodeHandle,
        item: &Ground,
    ) -> Result<bool> {
        // InteractionListeners.run(id, GROUNDITEM, option, player, node) of
        // an `on` listener: as for scenery (super::scenery), the run needs
        // the whole world and is deferred to right after this packet's
        // kernel (`Live::ground_listener_run`); its answer, false only for
        // an interaction-locked player, is computed here.
        if kind == Listener::GroundItem
            && let Some(registry) = self.walk.interactions.clone()
        {
            let text: Vec<u16> = option.as_deref().unwrap_or("null").encode_utf16().collect();
            let ground = crate::world::interaction_listeners::Kind::GroundItem.ordinal();
            let casing = super::global::RootCasing;
            let listener = registry.get(&casing, id, ground, &text).is_some()
                || registry.get_generic(&casing, &text, ground).is_some();
            if listener {
                let owner = state.retain_node(player.node).map_err(binding)?;
                let locks = state.locks(&owner).map_err(binding)?;
                let locked = locks
                    .is_kind_locked(
                        crate::world::action_locks::Kind::Interaction,
                        state,
                        &mut crate::world::action_locks::Clock,
                    )
                    .map_err(binding)?;
                self.deferred.push(super::walk::Deferred::GroundListener {
                    player: owner,
                    id,
                    option: text,
                    item: item.clone(),
                });
                return Ok(!locked);
            }
        }
        self.not_ported.default_answer(
            "InteractionListeners for ground items (no GROUNDITEM listener for the option, ITEM listeners not asked: false)",
        );
        Ok(false)
    }
}

/// `player_walk::Services::interaction_arrival` of the walk host.
pub fn arrival(
    state: &mut State,
    host: &mut WalkHost<'_>,
    approach: &Approach,
) -> player_walk::Result<bool> {
    ground_runtime::arrival(state, host, approach)
}
