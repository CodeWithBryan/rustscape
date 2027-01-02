//! The packet handlers the driver routes (`world::packet_handlers`) bound to
//! the live world: `processItemAction` with `InteractPlugin.handleItemOption`
//! and its pulse, `processNpcAction`, `processPlayerAction`, the three
//! examine branches and `TrackFinished`, with `DropListener` and
//! `EquipHandler` registered in the world's native `InteractionListeners`
//! registry (`world::interaction_listeners`).
//!
//! [`Ctx`] is the libraries' world over [`Live`]: nodes are the canonical
//! players and NPCs, the canonical containers' item handles and the ground
//! items; an item's `InteractPlugin` is an option table made the first time
//! it is asked for (`setDefault` over the item definition's inventory
//! actions and `ItemDefinition.OPTION_HANDLERS`), an NPC's over its
//! definition's options, a player's is the one login set up.
//!
//! Every call into a system without a port is a named answer
//! ([`super::not_ported`]) or a refusal, listed in docs/live-world.md.
use super::{P, host::Live, tabs::Tabs};
use crate::{
    definitions::{
        item::{Handle as Definition, Shared, WeakShared},
        npc, option_handler as handlers, scenery,
    },
    inventory::{self, item::Handle as ItemHandle},
    pulses,
    world::{
        action_locks,
        component_objects::NativeObject,
        ground_item::{self as ground, Handle as Ground},
        interaction::OptionHandle,
        interaction_listeners::{self as listeners, Function, FunctionKind, Kind, Text},
        interaction_options::{self as options, Names, NamesKind},
        legacy_runtime,
        packet_handlers::{
            Base, Container, Error, Listener, NodeKind, Result, actions, drop, equip, examine,
            item_option,
        },
        player_walk::{self, Event, NodeHandle, Scripts},
    },
};
use rs09_game_core::java_lower::lowercase_root;
use rs09_protocol::game::{ClientAction, Frame, updates};
use std::collections::HashMap;

pub mod agility;
pub mod all_fired_up;
pub mod altar;
pub mod barbarian;
pub mod blast_furnace;
pub mod bogrog;
pub mod bones;
pub mod brewing;
pub mod brimhaven_dialogues;
pub mod chests;
mod component_use;
pub mod cooking;
pub mod cooking_recipes;
pub mod crafting_armour;
pub mod crafting_jewellery;
pub mod crafting_leather;
pub mod crafting_lights;
pub mod crafting_pottery;
pub mod crafting_stations;
pub mod crafting_tanning;
pub mod crafting_tools;
pub mod crafting_wares;
pub mod crafting_weaving;
pub mod decant;
pub mod desert_zone;
pub mod dig;
pub mod digsite_pickpocket;
pub mod doors;
pub mod dragon_slayer;
pub mod dungeon_entrances;
pub mod everyday;
pub mod falconry;
pub mod farmers;
pub mod farming;
pub mod firemaking;
pub mod fishing;
pub mod fishing_trawler;
pub mod fist_of_guthix;
pub mod fletching;
pub mod fletching_ammo;
pub mod fletching_assembly;
pub mod fletching_zogre;
pub mod gertrudes_cat;
pub mod gnome_restaurant;
pub mod guild_doors;
pub mod herblore;
pub mod herblore_tools;
pub mod hunter;
pub mod imp_box;
pub mod implings;
pub mod incubator;
pub mod ingredients;
pub mod jobs;
pub mod leprechaun;
pub mod mage_arena;
pub mod milking;
pub mod mining;
pub mod mta;
pub mod otto;
pub mod patch_zone;
pub mod pest_control;
pub mod pest_control_game;
pub mod pick_doors;
pub mod pickpocket;
pub mod pitfall;
pub mod plunder_npc;
pub mod prince_ali_rescue;
pub mod puro;
pub mod pyramid_plunder;
pub mod pyre_site;
pub mod ranging_guild;
pub mod rc_guild;
pub mod region_access;
pub mod rogues_den;
pub mod runecrafting;
pub mod sacks;
pub mod seedlings;
pub mod sheep;
pub mod ships;
pub mod shooting_star;
pub mod skill_items;
pub mod slayer_entrances;
mod slots;
pub mod smelting;
pub mod smithing;
pub mod smoke_dungeon;
pub mod sorceress_garden;
pub mod stalls;
pub mod summoning;
pub mod tracking;
pub mod use_with;
pub mod vinesweeper;
pub mod warriors_guild;
pub mod wilderness_levers;
pub mod withnpc;
pub mod withobject;
pub mod woodcutting;

/// A node the handlers see: `==` is identity.
#[derive(Clone)]
pub enum Node {
    Player(NodeHandle),
    Npc(NodeHandle),
    Item(ItemHandle),
    Ground(Ground),
    /// A scene object (`RegionManager.getObject`, or its child for the
    /// player): only use-with reaches one here (super::items::use_with).
    Scenery(crate::world::doors::Handle),
}
impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Player(a), Self::Player(b)) | (Self::Npc(a), Self::Npc(b)) => a.node == b.node,
            (Self::Item(a), Self::Item(b)) => a.same(b),
            (Self::Ground(a), Self::Ground(b)) => a.same(b),
            (Self::Scenery(a), Self::Scenery(b)) => a.same(b),
            _ => false,
        }
    }
}

/// A node's `InteractPlugin`: its option table and the node it belongs to.
#[derive(Clone)]
pub struct Interaction {
    table: options::Handle,
    owner: Node,
}

/// The listener objects `DropListener` and `EquipHandler` register.
struct Registered(Listener);
impl NativeObject for Registered {}

/// `content.global.skill.AttackListener`'s `on(IntType.NPC, "attack")`
/// function (`flagInstant()`).
struct AttackListener;
impl NativeObject for AttackListener {}
const ATTACK_LISTENER: &str = "content.global.skill.AttackListener";

/// GraveController's `on(GraveType.ids, IntType.NPC, option)` listeners
/// (super::graves).
struct GraveListener(super::graves::GraveOption);
impl NativeObject for GraveListener {}
const GRAVE_CONTROLLER: &str = "core.game.node.entity.combat.graves.GraveController";

/// `AttackListener`'s body: the Lumbridge dummies' style checks, the
/// killerwatt's aggression (content, refused), then `player.attack(npc)`.
/// Ported from the pinned AttackListener.kt; it has no differential corpus.
fn attack_listener(ctx: &mut Ctx<'_>, player: &Node, npc: &Node) -> Result<bool> {
    use crate::world::combat_pulse::Host as _;
    let p = ctx.player_of(player)?;
    let Node::Npc(handle) = npc else {
        return Err(Error::Cast);
    };
    let target = P(handle.clone());
    let id = ctx
        .0
        .inner
        .npcs
        .rows
        .get(&handle.node)
        .map(|r| r.id)
        .ok_or(Error::Null)?;
    let style = |ctx: &mut Ctx<'_>| -> Result<Option<crate::world::combat_swing::CombatStyle>> {
        let handler = ctx.0.swing_handler(&p, false).map_err(err)?;
        Ok(ctx.0.handler(&handler).style)
    };
    use crate::world::combat_swing::CombatStyle;
    if id == 4474 && style(ctx)? != Some(CombatStyle::Magic) {
        ctx.0
            .inner
            .message(&p, "You can only attack this with magic.")
            .map_err(err)?;
        return Ok(true);
    }
    if id == 7891 && style(ctx)? != Some(CombatStyle::Melee) {
        ctx.0
            .inner
            .message(&p, "You must use the training sword to attack this.")
            .map_err(err)?;
        return Ok(true);
    }
    if id == 3201 || id == 3202 {
        return refused("KillerwattBehavior.aggressUponKillerwatt (content)");
    }
    ctx.0.combat_attack(&p, &target).map_err(err)?;
    Ok(true)
}

/// The packet handlers' state in the live world.
#[derive(Default)]
pub struct ItemActions {
    /// `InteractionListeners`' registries.
    pub listeners: listeners::Registry,
    /// Inventory and equipment items' option tables, by item identity.
    tables: HashMap<usize, (WeakShared<inventory::item::Item>, options::Handle)>,
    /// NPCs' option tables, by node.
    pub(in crate::world::live) npc_tables: HashMap<usize, options::Handle>,
    /// `InteractPlugin$1` pulses submitted to `GameWorld.Pulser`.
    pub pulses: Vec<(pulses::Handle, item_option::Task<Node>)>,
    /// `DropListener`'s soft queued scripts: due tick and captures.
    pub drops: Vec<(i32, drop::DropScript<Node>)>,
    /// `runUnhandledAction` pulses of use-with ([`use_with`]).
    pub use_pulses: Vec<(pulses::Handle, Node)>,
    /// `UseWithHandler$2` pulses of item-on-item uses ([`use_with`]).
    pub use_item_pulses: Vec<(
        pulses::Handle,
        crate::world::packet_handlers::use_with::Body<Node>,
    )>,
    /// `UseWithHandler.HANDLERS`.
    pub use_handlers: crate::world::packet_handlers::use_with::Registry,
}

/// The handlers' world over the live world.
pub struct Ctx<'a>(pub &'a mut Live);

fn err(e: impl std::fmt::Debug) -> Error {
    Error::Binding(Some(format!("{e:?}")))
}
fn refused<T>(what: &str) -> Result<T> {
    Err(Error::Binding(Some(format!(
        "not ported in the live world: {what}"
    ))))
}
fn lerr(e: impl std::fmt::Debug) -> listeners::Error {
    listeners::Error::Binding(format!("{e:?}"))
}
fn lrefused<T>(what: &str) -> listeners::Result<T> {
    Err(listeners::Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}
/// `Location.toString`: `[x, y, z]`.
fn location_text([x, y, z]: [i32; 3]) -> String {
    format!("[{x}, {y}, {z}]")
}
fn text(s: &str) -> Text {
    s.encode_utf16().collect()
}
fn string(t: &[u16]) -> String {
    String::from_utf16_lossy(t)
}

impl Ctx<'_> {
    /// PhasmatysZone's ghost branch for an NPC target (a ghost, and no
    /// amulet of ghostspeak): `player.getDialogueInterpreter().open(
    /// target.getId(), target)` and true, when the key has a dialogue plugin
    /// (world::skill_items::ghost's disciple). `None` leaves the zones to
    /// [`Self::content_zones`], which refuses a ghost without one by name.
    fn phasmatys_ghost(
        &mut self,
        p: &P,
        npc: &crate::world::player_walk::NodeHandle,
        target: &super::content_zones::Target,
        option: &Text,
    ) -> listeners::Result<Option<bool>> {
        let location = self
            .0
            .inner
            .state
            .node_location(p.node())
            .map_err(lerr)?
            .ok_or(listeners::Error::Null)?;
        let [x, y, z] = location.coordinates();
        let option = String::from_utf16_lossy(option);
        let facts = super::content_zones::Facts {
            ghostspeak: self
                .0
                .inner
                .canonical(p)
                .player
                .equipment()
                .contains(552, 1),
            ..Default::default()
        };
        let decision = super::content_zones::decide_for(
            x,
            y,
            z,
            super::content_zones::Kind::Npc,
            target,
            &option,
            &facts,
            true,
        );
        if !matches!(decision, super::content_zones::Decision::Ghost(_)) {
            return Ok(None);
        }
        let interpreter = self.0.interpreter_of(p);
        if interpreter.registry().get(target.id).is_none() {
            return Ok(None);
        }
        let opened = interpreter.open(
            self.0,
            target.id,
            &[crate::world::dialogue::Arg::Npc(P(npc.clone()))],
        );
        self.0.inner.drain(p);
        opened.map_err(|e| listeners::Error::Binding(format!("{e:?}")))?;
        Ok(Some(true))
    }
    /// `ZoneMonitor.interact(target, option)` over the recorded zones at
    /// the player's location (super::content_zones) for an NPC, player or
    /// ground item target.
    fn content_zones(
        &mut self,
        p: &P,
        kind: super::content_zones::Kind,
        target: &super::content_zones::Target,
        option: &Text,
        installed_asked: bool,
    ) -> listeners::Result<bool> {
        let location = self
            .0
            .inner
            .state
            .node_location(p.node())
            .map_err(lerr)?
            .ok_or(listeners::Error::Null)?;
        let option = String::from_utf16_lossy(option);
        self.zone_ask(p, &location, kind, target, &option, None, installed_asked)
    }
    /// [`Self::content_zones`] with the option as a string and the item's
    /// value when the caller read it.
    #[allow(clippy::too_many_arguments)]
    fn zone_ask(
        &mut self,
        p: &P,
        location: &crate::world::doors::Location,
        kind: super::content_zones::Kind,
        target: &super::content_zones::Target,
        option: &str,
        item_value: Option<i64>,
        installed_asked: bool,
    ) -> listeners::Result<bool> {
        let player = self.0.inner.canonical(p).player.clone();
        // PhasmatysZone.hasAmulet and GnomeCopterActivity's "gc:flying".
        let facts = super::content_zones::Facts {
            ghostspeak: player.equipment().contains(552, 1),
            gc_flying: matches!(
                player.attributes().get("gc:flying"),
                Some(crate::player::attributes::AttributeValue::Bool(true))
            ),
            item_value,
            mta: self.0.round.mta.installed,
        };
        // An arena room's `interact` (super::items::mta) runs here, with the
        // whole world.
        if facts.mta {
            let [x, y, z] = location.coordinates();
            let decision = super::content_zones::decide_for(
                x,
                y,
                z,
                kind,
                target,
                option,
                &facts,
                installed_asked,
            );
            if let super::content_zones::Decision::Mta(room) = decision {
                return self
                    .0
                    .mta_interact(p, room, target.id, target.name, option, None)
                    .map_err(|e| listeners::Error::Binding(format!("{e:?}")));
            }
        }
        super::content_zones::entity_interact(
            &mut self.0.inner.not_ported,
            location,
            kind,
            target,
            option,
            &facts,
            installed_asked,
        )
        .map_err(listeners::Error::Binding)
    }
    fn player_of(&self, node: &Node) -> Result<P> {
        match node {
            Node::Player(h) if self.0.inner.players.contains_key(&h.node) => Ok(P(h.clone())),
            _ => Err(Error::Cast),
        }
    }
    fn canonical(&self, node: &Node) -> Result<crate::player::owned::Player> {
        let p = self.player_of(node)?;
        Ok(self.0.inner.canonical(&p).player.clone())
    }
    fn container(
        &self,
        player: &Node,
        container: Container,
    ) -> Result<inventory::container::Container> {
        let player = self.canonical(player)?;
        match container {
            Container::Inventory => Ok(player.inventory()),
            Container::Equipment => Ok(player.equipment()),
            Container::Bank => Ok(player.bank().container()),
        }
    }
    fn locked(&mut self, player: &Node, kind: action_locks::Kind) -> Result<bool> {
        let p = self.player_of(player)?;
        let owner = p.0.clone();
        let state = &mut self.0.inner.state;
        state
            .locks(&owner)
            .map_err(err)?
            .is_kind_locked(kind, state, &mut action_locks::Clock)
            .map_err(err)
    }
    fn item(node: &Node) -> Result<ItemHandle> {
        match node {
            Node::Item(item) => Ok(item.clone()),
            Node::Ground(g) => Ok(ground::as_item(g)),
            _ => Err(Error::Cast),
        }
    }
    /// An item's InteractPlugin, set up once (`getInteraction()`).
    fn item_table(&mut self, item: &ItemHandle) -> Result<options::Handle> {
        let key = item.identity();
        if let Some((weak, table)) = self.0.item_actions.tables.get(&key)
            && weak.upgrade().is_some_and(|i| i.same(item))
        {
            return Ok(table.clone());
        }
        let table = options::Table::new(Some(key));
        let defaults = self.0.walk.ground.options.defaults();
        let registry = self.0.walk.ground.options.clone();
        let definitions = self.0.inner.items.clone();
        options::set_default(
            &mut ItemOptions {
                item,
                node: key,
                defaults: &defaults,
                registry: &registry,
                definitions: &definitions,
                constants: &self.0.inner.options,
            },
            &table,
        )
        .map_err(err)?;
        let tables = &mut self.0.item_actions.tables;
        tables.retain(|_, (weak, _)| weak.upgrade().is_some());
        tables.insert(key, (item.downgrade(), table.clone()));
        Ok(table)
    }
    /// An NPC's InteractPlugin, set up once.
    fn npc_table(&mut self, npc: &NodeHandle) -> Result<options::Handle> {
        if let Some(table) = self.0.item_actions.npc_tables.get(&npc.node) {
            return Ok(table.clone());
        }
        let row = self.0.inner.npcs.rows.get(&npc.node).ok_or(Error::Null)?;
        let (id, definition) = (row.id, row.definition.clone());
        let table = options::Table::new(Some(npc.node));
        options::set_default(
            &mut NpcOptions {
                node: npc.node,
                id,
                definition,
                not_ported: &mut self.0.inner.not_ported,
                constants: &self.0.inner.options,
                handlers: &self.0.walk.npc_option_handlers,
                definition_handlers: &self.0.walk.npc_definition_handlers,
                registry: &self.0.walk.ground.options,
            },
            &table,
        )
        .map_err(err)?;
        self.0
            .item_actions
            .npc_tables
            .insert(npc.node, table.clone());
        Ok(table)
    }
    pub(in crate::world::live) fn with_container<T>(
        &mut self,
        player: &Node,
        container: Container,
        f: impl FnOnce(
            &mut inventory::container::Container,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> inventory::Result<T>,
    ) -> Result<T> {
        let p = self.player_of(player)?;
        let canonical = self.0.inner.canonical(&p).player.clone();
        let mut target = self.container(player, container)?;
        let inner = &mut self.0.inner;
        let result = canonical
            .apply(
                &mut inner.state,
                &mut inner.frames,
                super::now_millis,
                |_, defs, ctx| f(&mut target, defs, ctx),
            )
            .map_err(err);
        inner.drain(&p);
        result
    }
    fn walk_event(&mut self, event: Event<'_>) -> Result<()> {
        use player_walk::Services;
        self.0
            .with_walk_host(|state, host| host.event(state, event))
            .map_err(err)
    }
}

/// `InteractPlugin.setDefault` over an inventory item.
struct ItemOptions<'a> {
    item: &'a ItemHandle,
    node: usize,
    defaults: &'a handlers::DefaultHandle,
    registry: &'a crate::world::ground_options::Registry,
    definitions: &'a crate::definitions::item::Registry,
    constants: &'a options::Constants,
}
struct Lookup<'a>(&'a crate::definitions::item::Registry);
impl handlers::Context for Lookup<'_> {
    fn definition(&mut self, id: i32) -> handlers::Result<Option<Definition>> {
        Ok(Some(self.0.for_id(id)))
    }
    fn missing_definition(&mut self, _: i32) -> handlers::Result<()> {
        Err(handlers::Error::Binding(
            "nonnull forId fallback became null".into(),
        ))
    }
}
impl options::Context for ItemOptions<'_> {
    type Definition = Definition;
    fn kind(&self, node: Option<usize>) -> options::Kind {
        if node == Some(self.node) {
            options::Kind::Item
        } else {
            options::Kind::Other
        }
    }
    fn node_id(&mut self, _: usize) -> options::Result<i32> {
        Ok(self.item.read().id())
    }
    fn item_has_location(&mut self, _: usize) -> options::Result<bool> {
        // An inventory or equipment Item has no location.
        Ok(false)
    }
    fn definition(&mut self, _: usize) -> options::Result<Option<Definition>> {
        Ok(self.item.read().definition.clone())
    }
    fn names(
        &mut self,
        definition: &Definition,
        kind: NamesKind,
    ) -> options::Result<Option<Names>> {
        let d = definition.read();
        Ok(match kind {
            NamesKind::Ground => d.ground_actions.clone(),
            NamesKind::Inventory => d.options.clone(),
            NamesKind::Options => {
                return Err(options::Error::Binding("non-item action array".into()));
            }
        })
    }
    fn lowercase(&mut self, name: &str) -> options::Result<String> {
        Ok(lowercase_root(name))
    }
    fn option_handler(
        &mut self,
        _: options::Kind,
        id: i32,
        name: &str,
    ) -> options::Result<Option<usize>> {
        let handler =
            handlers::item_handler(&mut Lookup(self.definitions), self.defaults, id, Some(name))
                .map_err(|e| options::Error::Binding(e.to_string()))?;
        handler.map(|h| self.registry.bind(h)).transpose()
    }
    fn send_option(&mut self, _: usize, _: i32, _: Option<String>) -> options::Result<()> {
        Err(options::Error::Binding(
            "an item table sent a player option".into(),
        ))
    }
    fn node_string(&mut self, _: Option<usize>) -> options::Result<String> {
        Ok(self.item.read().text())
    }
    fn constants(&self) -> &options::Constants {
        self.constants
    }
}

/// `InteractPlugin.setDefault` over an NPC.
struct NpcOptions<'a> {
    node: usize,
    id: i32,
    definition: npc::Handle,
    not_ported: &'a mut super::not_ported::NotPorted,
    constants: &'a options::Constants,
    /// `NPCDefinition.OPTION_HANDLERS` (super::familiars).
    handlers: &'a std::collections::BTreeMap<String, handlers::Handle>,
    /// The definitions' own "option:" handlers by NPC id (super::ported).
    definition_handlers: &'a std::collections::BTreeMap<(i32, String), handlers::Handle>,
    registry: &'a crate::world::ground_options::Registry,
}
impl options::Context for NpcOptions<'_> {
    type Definition = npc::Handle;
    fn kind(&self, node: Option<usize>) -> options::Kind {
        if node == Some(self.node) {
            options::Kind::Npc
        } else {
            options::Kind::Other
        }
    }
    fn node_id(&mut self, _: usize) -> options::Result<i32> {
        Ok(self.id)
    }
    fn item_has_location(&mut self, _: usize) -> options::Result<bool> {
        Err(options::Error::Binding("an NPC is not an item".into()))
    }
    fn definition(&mut self, _: usize) -> options::Result<Option<npc::Handle>> {
        Ok(Some(self.definition.clone()))
    }
    fn names(&mut self, definition: &npc::Handle, _: NamesKind) -> options::Result<Option<Names>> {
        Ok(definition.read().options.clone())
    }
    fn lowercase(&mut self, name: &str) -> options::Result<String> {
        Ok(lowercase_root(name))
    }
    fn option_handler(
        &mut self,
        _: options::Kind,
        _: i32,
        name: &str,
    ) -> options::Result<Option<usize>> {
        // NPCDefinition.getOptionHandler(id, name): the definition's own
        // "option:" configuration (set by content plugins: the ported ones
        // of super::ported), then OPTION_HANDLERS (FamiliarNPCOptionPlugin's
        // five options, super::familiars).
        if let Some(handler) = self
            .definition_handlers
            .get(&(self.id, format!("option:{name}")))
        {
            return self
                .registry
                .bind(handler.clone())
                .map(Some)
                .map_err(|e| options::Error::Binding(format!("{e:?}")));
        }
        if let Some(handler) = self.handlers.get(name) {
            return self
                .registry
                .bind(handler.clone())
                .map(Some)
                .map_err(|e| options::Error::Binding(format!("{e:?}")));
        }
        self.not_ported.default_answer(
            "NPCDefinition.getOptionHandler (NPC option handlers are content: null)",
        );
        Ok(None)
    }
    fn send_option(&mut self, _: usize, _: i32, _: Option<String>) -> options::Result<()> {
        Err(options::Error::Binding(
            "an NPC table sent a player option".into(),
        ))
    }
    fn node_string(&mut self, _: Option<usize>) -> options::Result<String> {
        Ok(format!("NPC {}", self.id))
    }
    fn constants(&self) -> &options::Constants {
        self.constants
    }
}

impl Base for Ctx<'_> {
    type Node = Node;
    type Interaction = Interaction;
    fn id(&mut self, node: &Node) -> Result<i32> {
        match node {
            Node::Item(i) => Ok(i.read().id()),
            Node::Ground(g) => Ok(ground::as_item(g).read().id()),
            Node::Npc(n) => self
                .0
                .inner
                .npcs
                .rows
                .get(&n.node)
                .map(|r| r.id)
                .ok_or(Error::Null),
            // Node.id of a player is never set: 0.
            Node::Player(_) => Ok(0),
            Node::Scenery(s) => Ok(s.read().id),
        }
    }
    fn node_kind(&mut self, node: &Node) -> NodeKind {
        match node {
            Node::Player(_) => NodeKind::Player,
            Node::Npc(_) => NodeKind::Npc,
            Node::Item(_) => NodeKind::Item,
            Node::Ground(_) => NodeKind::GroundItem,
            Node::Scenery(_) => NodeKind::Scenery,
        }
    }
    fn index(&mut self, node: &Node) -> Result<i32> {
        match node {
            Node::Item(i) => Ok(i.read().index),
            Node::Ground(g) => Ok(g.read().item.read().index),
            Node::Player(h) => Ok(self.0.inner.players.get(&h.node).ok_or(Error::Null)?.index),
            Node::Npc(h) => Ok(self.0.inner.state.actor(h.node).map_err(err)?.wire_index),
            Node::Scenery(_) => refused("Node.getIndex of scenery"),
        }
    }
    fn set_index(&mut self, node: &Node, index: i32) -> Result<()> {
        match node {
            Node::Item(i) => {
                i.write().index = index;
                Ok(())
            }
            _ => refused("Node.setIndex of a non-item"),
        }
    }
    fn active(&mut self, node: &Node) -> Result<bool> {
        Ok(match node {
            Node::Player(h) => self.0.inner.players.get(&h.node).is_some_and(|s| s.active),
            Node::Npc(h) => self
                .0
                .inner
                .npcs
                .rows
                .get(&h.node)
                .is_some_and(|r| r.active),
            Node::Item(_) | Node::Ground(_) => true,
            Node::Scenery(s) => s.read().active,
        })
    }
    fn text(&mut self, node: Option<&Node>) -> Result<String> {
        Ok(match node {
            None => "null".into(),
            Some(Node::Item(i)) => i.read().text(),
            Some(Node::Ground(g)) => ground::as_item(g).read().text(),
            // NPC.toString: "NPC " + id + ", " + getLocation() + ", " + getIndex().
            Some(Node::Npc(h)) => {
                let id = self.id(&Node::Npc(h.clone()))?;
                let at = self
                    .0
                    .inner
                    .state
                    .node_location(h.node)
                    .map_err(err)?
                    .map_or_else(|| "null".into(), |l| location_text(l.coordinates()));
                let index = self.0.inner.state.actor(h.node).map_err(err)?.wire_index;
                format!("NPC {id}, {at}, {index}")
            }
            // Scenery.toString.
            Some(Node::Scenery(s)) => {
                let s = s.read();
                format!(
                    "[Scenery {}, {}, type={}, rot={}]",
                    s.id,
                    location_text(s.location.coordinates()),
                    s.shape,
                    s.rotation
                )
            }
            // Player.toString: "Player [name=" + name + ", getRights()=" +
            // getRights() + "]" (the name is the details' username; the
            // rights are the enum constant's name).
            Some(Node::Player(h)) => {
                let p = self.player_of(&Node::Player(h.clone()))?;
                let rights = self
                    .0
                    .inner
                    .with_profile(&p, |profile| profile.details.rights())
                    .map_err(err)?
                    .map_err(err)?;
                let rights = match rights {
                    crate::player::details::Rights::RegularPlayer => "REGULAR_PLAYER",
                    crate::player::details::Rights::PlayerModerator => "PLAYER_MODERATOR",
                    crate::player::details::Rights::Administrator => "ADMINISTRATOR",
                };
                let name = &self.0.inner.slot(&p).name;
                format!("Player [name={name}, getRights()={rights}]")
            }
        })
    }
    fn lowercase_default(&self, text: &str) -> String {
        lowercase_root(text)
    }
    fn debug(&mut self, player: &Node, text: &str) -> Result<()> {
        // Player.debug: a message only when the debug attribute is set.
        let canonical = self.canonical(player)?;
        if canonical
            .attributes()
            .boolean("debug", false)
            .map_err(err)?
        {
            let p = self.player_of(player)?;
            self.0.inner.message(&p, text).map_err(err)?;
        }
        Ok(())
    }
    fn message(&mut self, player: &Node, text: Option<&str>) -> Result<()> {
        let p = self.player_of(player)?;
        self.0
            .inner
            .message(&p, text.unwrap_or("null"))
            .map_err(err)
    }
    fn packet_message(&mut self, player: &Node, text: &str) -> Result<()> {
        let p = self.player_of(player)?;
        self.0.inner.message(&p, text).map_err(err)
    }
    fn api_message(&mut self, player: &Node, text: &str) -> Result<()> {
        let p = self.player_of(player)?;
        self.0.inner.message(&p, text).map_err(err)
    }
    fn clear_minimap(&mut self, player: &Node) -> Result<()> {
        let p = self.player_of(player)?;
        self.0.inner.queue_native(
            &p,
            Frame {
                opcode: 153,
                payload: vec![],
            },
        );
        Ok(())
    }
    fn reset_scripts(&mut self, player: &Node) -> Result<()> {
        let p = self.player_of(player)?;
        self.walk_event(Event::Scripts(p.node(), Scripts::Reset))
    }
    fn interaction_locked(&mut self, player: &Node) -> Result<bool> {
        self.locked(player, action_locks::Kind::Interaction)
    }
    fn movement_locked(&mut self, player: &Node) -> Result<bool> {
        self.locked(player, action_locks::Kind::Movement)
    }
    fn has_equipment_lock(&mut self, player: &Node) -> Result<bool> {
        let p = self.player_of(player)?;
        Ok(self
            .0
            .inner
            .state
            .locks(&p.0)
            .map_err(err)?
            .get(action_locks::Kind::Equipment)
            .is_some())
    }
    fn equipment_locked(&mut self, player: &Node) -> Result<bool> {
        self.locked(player, action_locks::Kind::Equipment)
    }
    fn equipment_lock_message(&mut self, player: &Node) -> Result<Option<String>> {
        // `getEquipmentLock().getMessage()` (BarrelRoom's lock, the only
        // one this world sets).
        let p = self.player_of(player)?;
        let lock = self
            .0
            .inner
            .state
            .locks(&p.0)
            .map_err(err)?
            .get(action_locks::Kind::Equipment);
        Ok(lock
            .and_then(|l| l.message())
            .map(|m| String::from_utf16_lossy(&m)))
    }
    fn location(&mut self, player: &Node) -> Result<Option<[i32; 3]>> {
        let node = match player {
            Node::Player(h) | Node::Npc(h) => h.node,
            _ => return refused("the location of a non-entity"),
        };
        Ok(self
            .0
            .inner
            .state
            .node_location(node)
            .map_err(err)?
            .map(|l| l.coordinates()))
    }
    fn interaction(&mut self, node: &Node) -> Result<Option<Interaction>> {
        let table = match node {
            Node::Item(item) => self.item_table(item)?,
            Node::Npc(npc) => self.npc_table(npc)?,
            Node::Player(h) => {
                let p = self.player_of(&Node::Player(h.clone()))?;
                self.0.inner.canonical(&p).options.clone()
            }
            Node::Ground(_) => {
                return refused("a ground item's interaction from the item handlers");
            }
            Node::Scenery(_) => {
                return refused("a scenery's interaction from the item handlers");
            }
        };
        Ok(Some(Interaction {
            table,
            owner: node.clone(),
        }))
    }
    fn option(&mut self, interaction: &Interaction, index: i32) -> Result<Option<OptionHandle>> {
        options::get(&interaction.table, index).map_err(|e| match e {
            options::Error::Null => Error::Null,
            options::Error::Index => Error::Index(Some(format!(
                "Index {index} out of bounds for length {}",
                interaction.table.read().options().read().len()
            ))),
            e => err(e),
        })
    }
    fn handle(
        &mut self,
        interaction: &Interaction,
        player: &Node,
        option: &OptionHandle,
    ) -> Result<()> {
        let target = match &interaction.owner {
            Node::Player(h) | Node::Npc(h) => h.node,
            _ => return refused("InteractPlugin.handle for an item"),
        };
        let p = self.player_of(player)?;
        let option = option.clone();
        // A player's InteractPlugin: its option handlers are the player
        // handler arena's (super::follow).
        let of_player = matches!(&interaction.owner, Node::Player(_));
        // An NPC's InteractPlugin: its option handlers are the NPC
        // definitions' (super::familiars).
        let of_npc = matches!(&interaction.owner, Node::Npc(_));
        self.0
            .with_walk_host(|state, host| {
                host.walk.player_dispatch = of_player;
                host.walk.npc_dispatch = of_npc;
                let result =
                    legacy_runtime::handle(state, host, Some(target), Some(p.node()), Some(option));
                host.walk.player_dispatch = false;
                host.walk.npc_dispatch = false;
                result
            })
            .map_err(err)
    }
    fn invalid(&mut self, player: &Node, node: &Node) -> Result<()> {
        let target = match node {
            Node::Player(h) | Node::Npc(h) => h.node,
            _ => return refused("handleInvalidInteraction for an item"),
        };
        let p = self.player_of(player)?;
        let null = self.0.inner.options.null.clone();
        self.0
            .with_walk_host(|state, host| {
                legacy_runtime::invalid(state, host, Some(target), Some(p.node()), Some(null))
            })
            .map_err(err)
    }
    fn listeners(
        &mut self,
        id: i32,
        kind: Kind,
        option: Option<&str>,
        player: &Node,
        node: &Node,
    ) -> Result<bool> {
        // InteractionListeners.run(id, type, option, player, node): Kotlin's
        // non-null parameter check first.
        let option = option.ok_or(Error::Null)?;
        let registry = self.0.item_actions.listeners.clone();
        registry
            .run(self, id, kind, &text(option), player.clone(), node.clone())
            .map_err(|e| match e {
                listeners::Error::Null => Error::Null,
                e => err(e),
            })
    }
    fn capacity(&mut self, player: &Node, container: Container) -> Result<i32> {
        Ok(self.container(player, container)?.capacity())
    }
    fn get(&mut self, player: &Node, container: Container, slot: i32) -> Result<Option<Node>> {
        Ok(self.container(player, container)?.get(slot).map(Node::Item))
    }
    fn replace(
        &mut self,
        player: &Node,
        container: Container,
        item: Option<&Node>,
        slot: i32,
        fire: bool,
    ) -> Result<Option<Node>> {
        let item = item.map(Self::item).transpose()?;
        self.with_container(player, container, |c, defs, ctx| {
            c.replace(item.as_ref(), slot, fire, defs, ctx)
        })
        .map(|old| old.map(Node::Item))
    }
    fn npc(&mut self, index: i32) -> Result<Option<Node>> {
        let npcs = self.0.repository.npcs();
        let found = npcs.get(index).map_err(|_| {
            Error::Index(Some(format!(
                "Index {index} out of bounds for length {}",
                crate::world::repository::MAX_NPCS
            )))
        })?;
        Ok(found.map(|p| Node::Npc(p.0)))
    }
    fn other_player(&mut self, index: i32) -> Result<Option<Node>> {
        let players = self.0.repository.players();
        let found = players.get(index).map_err(|_| {
            Error::Index(Some(format!(
                "Index {index} out of bounds for length {}",
                crate::world::repository::MAX_PLAYERS
            )))
        })?;
        Ok(found.map(|p| Node::Player(p.0)))
    }
    fn shown_npc(&mut self, npc: &Node, player: &Node) -> Result<Node> {
        // NPC.getShownNPC: the child a morphing NPC shows the player
        // (super::runtime_npcs).
        let (Node::Npc(h), Node::Player(p)) = (npc, player) else {
            return Err(Error::Cast);
        };
        if !self.0.inner.npcs.rows.contains_key(&h.node) {
            return Err(Error::Null);
        }
        let shown = self
            .0
            .shown_npc_node(h.node, &P(p.clone()))
            .map_err(|e| Error::Binding(Some(e)))?;
        if shown == h.node {
            return Ok(npc.clone());
        }
        let handle = self
            .0
            .inner
            .state
            .retain_node(shown)
            .map_err(|e| Error::Binding(Some(format!("{e:?}"))))?;
        Ok(Node::Npc(handle))
    }
    fn ground(&mut self, id: i32, location: [i32; 3], player: &Node) -> Result<Option<Node>> {
        let p = self.player_of(player)?;
        let [x, y, z] = location;
        super::ground_items::World::with(self.0, |w| {
            crate::world::ground_manager::get(
                w,
                id,
                Some(crate::world::doors::Location::new(x, y, z)),
                Some(p.0.clone()),
            )
        })
        .map(|g| g.map(Node::Ground))
        .map_err(err)
    }
    fn max_players(&mut self) -> i32 {
        crate::world::repository::MAX_PLAYERS
    }
    fn max_npcs(&mut self) -> i32 {
        crate::world::repository::MAX_NPCS
    }
    fn item_definition_of(&mut self, item: &Node) -> Result<Definition> {
        Self::item(item)?
            .read()
            .definition
            .clone()
            .ok_or(Error::Null)
    }
    fn audio(&mut self, player: &Node, id: i32) -> Result<()> {
        let p = self.player_of(player)?;
        self.0
            .inner
            .queue_native(&p, updates::synth_sound(id, 1, 0));
        Ok(())
    }
    fn on(&mut self, kind: Kind, options: &[&str], listener: Listener) -> Result<()> {
        let class = match listener {
            Listener::Drop => "core.game.global.action.DropListener",
            Listener::Equip => "core.game.global.action.EquipHandler",
        };
        let function = Function::new(FunctionKind::On, class, Registered(listener));
        let options: Vec<Text> = options.iter().map(|o| text(o)).collect();
        let registry = self.0.item_actions.listeners.clone();
        registry
            .add_generics(self, &options, kind.ordinal(), function)
            .map_err(err)
    }
}

// ---------------------------------------------------- InteractPlugin$1

impl item_option::Context for Ctx<'_> {
    fn owner(&mut self, interaction: &Interaction) -> Result<Node> {
        Ok(interaction.owner.clone())
    }
    fn clear_pulses(&mut self, player: &Node) -> Result<()> {
        // player.getPulseManager().clear(PulseType.STANDARD).
        let p = self.player_of(player)?;
        let node = p.node();
        self.0
            .with_walk(|world| {
                let manager = world.state.actor(node)?.manager.clone();
                world.clear_standard(node, manager)
            })
            .map_err(err)
    }
    fn submit(&mut self, task: item_option::Task<Node>) -> Result<()> {
        let p = self.player_of(&task.player)?;
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(vec![Some(p.node())])),
            pulses::Class::Other,
            item_option::CLASS.into(),
        ));
        self.0
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(err)?;
        self.0.item_actions.pulses.push((handle, task));
        Ok(())
    }
    fn zone_interact(&mut self, player: &Node, node: &Node, option: &OptionHandle) -> Result<bool> {
        // ZoneMonitor.interact(item, option) before the ITEM listeners: the
        // recorded zones at the player's location (super::content_zones),
        // the installed ones (DarkZone's light source) read there too.
        let p = self.player_of(player)?;
        let Node::Item(item) = node else {
            return refused("InteractPlugin.handleItemOption's zone check for a non-item");
        };
        let option = option.read().name().ok_or(Error::Null)?;
        let (id, name, value) = {
            let item = item.read();
            // `getValue()`, read only for BountyHunterActivity's "drop".
            let value = if option == "drop" {
                item.value(&self.0.inner.items).ok()
            } else {
                None
            };
            (item.id(), item.name.clone(), value)
        };
        let location = self
            .0
            .inner
            .state
            .node_location(p.node())
            .map_err(err)?
            .ok_or(Error::Null)?;
        let target = super::content_zones::Target {
            id,
            wrapper: None,
            name: name.as_deref(),
        };
        self.zone_ask(
            &p,
            &location,
            super::content_zones::Kind::Item,
            &target,
            &option,
            value,
            false,
        )
        .map_err(err)
    }
    fn handler_handle(
        &mut self,
        handler: usize,
        player: &Node,
        node: &Node,
        option: &str,
    ) -> Result<bool> {
        // SummonFamiliarPlugin ("summon", super::familiars),
        // LightSourceExtinguisher ("extinguish", crafting_lights) and
        // SackBasketOptionHandler (super::sacks) are the item option
        // handlers installed.
        let h = self.0.walk.ground.options.handler(handler).map_err(err)?;
        if Live::is_sack_plugin(&h) {
            let p = self.player_of(player)?;
            let item = Self::item(node)?;
            let value = {
                let i = item.read();
                (i.id(), i.amount())
            };
            return self
                .0
                .sack_option(&p, value, option)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if Live::is_hunter_plugin(&h) {
            // HunterPlugin.handle(player, node, option) (super::items::hunter).
            let p = self.player_of(player)?;
            let target = match node {
                Node::Item(item) => crate::world::hunter::Target::Item(item.read().id()),
                Node::Ground(g) => {
                    let id = g.read().item.read().id();
                    let at = g.read().location.clone().ok_or(Error::Null)?;
                    crate::world::hunter::Target::Ground(g.clone(), id, at.coordinates())
                }
                _ => return Err(Error::Cast),
            };
            return self
                .0
                .hunter_item_option(&p, target, option)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if Live::is_mage_arena_plugin(&h) {
            // MageArenaPlugin.handle(player, cape, option) (super::mage_arena).
            let p = self.player_of(player)?;
            let target = match node {
                Node::Item(item) => crate::world::mage_arena::Target::Item {
                    id: item.read().id(),
                },
                Node::Ground(g) => {
                    let id = g.read().item.read().id();
                    crate::world::mage_arena::Target::Ground {
                        item: g.clone(),
                        id,
                    }
                }
                _ => return Err(Error::Cast),
            };
            return self
                .0
                .mage_arena_item_option(&p, target, option)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if Live::is_puro_option(&h) {
            // PuroOptionHandler.handle(player, item, option) (super::items::puro).
            let p = self.player_of(player)?;
            let item = Self::item(node)?;
            return self
                .0
                .puro_item_option(&p, item, option)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if Live::is_hunter_item_plugin(&h) {
            // HunterItemPlugin.handle(player, item, option) (super::items::hunter).
            let p = self.player_of(player)?;
            let (id, amount) = {
                let item = Self::item(node)?;
                let item = item.read();
                (item.id(), item.amount())
            };
            return self
                .0
                .hunter_item_plugin(&p, id, amount, option)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if Live::is_runecrafting_plugin(&h) {
            // RunecraftingPlugin's "locate" (super::runecrafting).
            let p = self.player_of(player)?;
            let id = Self::item(node)?.read().id();
            let node = crate::world::runecrafting::Node {
                kind: crate::world::runecrafting::Kind::Item,
                id,
                location: None,
            };
            return self
                .0
                .runecrafting_handle(&p, &node, None, option)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if Live::is_mta_plugin(&h) {
            // MageTrainingArenaPlugin.handle(player, node, option)
            // (super::items::mta): the progress hat, the theatre's statue.
            let p = self.player_of(player)?;
            let (id, at, ground, item) = match node {
                Node::Item(item) => (item.read().id(), [0; 3], false, Some(item.clone())),
                Node::Ground(g) => {
                    let g = g.read();
                    let at = g.location.as_ref().ok_or(Error::Null)?.coordinates();
                    (g.item.read().id(), at, true, None)
                }
                _ => return Err(Error::Cast),
            };
            return self
                .0
                .mta_handle_node(&p, id, at, ground, option, item.map(mta::OptionNode::Item))
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if Live::is_swamp_toad_plugin(&h) {
            // SwampToadPlugin's "remove-legs" (super::herblore_tools):
            // `((Item) node).getSlot()`.
            let p = self.player_of(player)?;
            let slot = match node {
                Node::Item(item) => Some(item.read().index),
                Node::Ground(g) => Some(g.read().item.read().index),
                _ => None,
            };
            return self
                .0
                .swamp_toad_handle(&p, slot)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        let gnome = h.read().value::<gnome_restaurant::GnomeOption>().copied();
        if let Some(gnome_restaurant::GnomeOption(class)) = gnome {
            // The gnome cooking item OptionHandlers (super::gnome_restaurant):
            // `node.asItem()` and the option.
            let p = self.player_of(player)?;
            let item = {
                let i = Self::item(node)?;
                let i = i.read();
                (i.id(), i.amount())
            };
            return self
                .0
                .gnome_option(class, &p, item, option)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if super::gd_cutscene::is_gd_plugin(&h) {
            // GoblinDiplomacyPlugin's "wear" of the goblin mails
            // (super::gd_cutscene).
            let p = self.player_of(player)?;
            let id = Self::item(node)?.read().id();
            return self
                .0
                .gd_item_option(&p, id, option)
                .map_err(|e| Error::Binding(Some(e)));
        }
        if super::items::dragon_slayer::is_ds_plugin(&h) {
            // DragonSlayerPlugin's "study" of the map pieces and the map
            // (super::dragon_slayer).
            let p = self.player_of(player)?;
            let id = Self::item(node)?.read().id();
            return self
                .0
                .ds_item_option(&p, id, option)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if h.read().value::<super::barcrawl::CardOption>().is_some() {
            // BarbarianOutpostCourse.handle(player, card, "read")
            // (super::barcrawl): the course's handle with the item.
            let p = self.player_of(player)?;
            let id = Self::item(node)?.read().id();
            return self
                .0
                .agility_item_handle(&p, id)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        let content_item = h
            .read()
            .value::<super::pirates_treasure::ContentItemOption>()
            .copied();
        if let Some(super::pirates_treasure::ContentItemOption(class)) = content_item {
            // A ported content OptionHandler's item side
            // (`content::item_option_handler`: PiratesTreasurePlugin).
            let p = self.player_of(player)?;
            let id = Self::item(node)?.read().id();
            return self
                .0
                .content_item_option(class, &p, id, option)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if h.read()
            .value::<super::items::everyday::SpadeDigOption>()
            .is_some()
        {
            // SpadeDigOptionPlugin.handle (super::items::everyday).
            let p = self.player_of(player)?;
            return self
                .0
                .spade_dig(&p)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if Live::is_activate_enchanted_gem(&h) {
            // ActivateEnchantedGem (super::talk; EnchantedGemListener's
            // "activate" answers first).
            let p = self.player_of(player)?;
            return self
                .0
                .activate_enchanted_gem(&p)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if Live::is_godsword_dismantle(&h) {
            // GodswordDismantlePlugin.handle (super::skill_items): `(Item)
            // node`.
            let p = self.player_of(player)?;
            let item = Self::item(node)?;
            return self
                .0
                .godsword_dismantle(&p, item)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if h.read().value::<super::lost_tribe::TltPlugin>().is_some() {
            // LostTribeOptionHandler's "look-at" and "read" (super::lost_tribe).
            let p = self.player_of(player)?;
            let id = Self::item(node)?.read().id();
            return self
                .0
                .tlt_item_option(&p, id, option)
                .map_err(|e| Error::Binding(Some(e)));
        }
        if Live::is_lantern_extinguish(&h) {
            // BuglanternPlugin's anonymous "extinguish" (super::slayer).
            let p = self.player_of(player)?;
            return self
                .0
                .lantern_extinguish(&p)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if Live::is_slayer_helm_disassemble(&h) {
            // SlayerHelmCraftPlugin's anonymous "disassemble" (super::slayer):
            // `node.asItem()`.
            let p = self.player_of(player)?;
            let item = Self::item(node)?;
            return self
                .0
                .slayer_helm_disassemble(&p, item)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if Live::is_rune_pouch_plugin(&h) {
            // RunePouchPlugin's "fill", "empty", "check" and "drop".
            let p = self.player_of(player)?;
            let id = Self::item(node)?.read().id();
            return self
                .0
                .rune_pouch_handle(&p, id, option)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        if Live::is_pet_item_plugin(&h) {
            // FamiliarItemOptionPlugin.handle (super::familiars::pets).
            let p = self.player_of(player)?;
            let item = {
                let i = Self::item(node)?;
                let i = i.read();
                crate::world::summoning::pets::Item {
                    id: i.id(),
                    amount: i.amount(),
                    slot: i.index,
                }
            };
            return self
                .0
                .pet_item_option(&p, item, option)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        let extinguish = Live::is_extinguish_plugin(&h);
        if !Live::is_summon_plugin(&h) && !extinguish {
            return refused(&format!(
                "the item option handler {handler} (item option handlers are content)"
            ));
        }
        let p = self.player_of(player)?;
        let item = Self::item(node)?;
        if extinguish {
            let value = {
                let i = item.read();
                crate::world::crafting_lights::Item {
                    id: i.id(),
                    amount: i.amount(),
                    slot: i.index,
                }
            };
            return self
                .0
                .extinguish_option(&p, value)
                .map_err(|e| Error::Binding(Some(format!("{e:?}"))));
        }
        let value = {
            let i = item.read();
            crate::world::familiars::Item {
                id: i.id(),
                amount: i.amount(),
                slot: i.index,
            }
        };
        self.0
            .summon_option(&p, value)
            .map_err(|e| Error::Binding(Some(format!("{e:?}"))))
    }
    fn handler_name(&mut self, handler: usize) -> Result<String> {
        let h = self.0.walk.ground.options.handler(handler).map_err(err)?;
        let label = h.read().label().to_owned();
        Ok(label.rsplit('.').next().unwrap_or_default().to_owned())
    }
    fn log(&mut self, origin: &str, level: &str, message: &str) -> Result<()> {
        self.0.inner.log_line(format!("{origin} {level} {message}"));
        Ok(())
    }
}

// ---------------------------------------------------- DropListener

impl crate::inventory::item::Bindings for Ctx<'_> {
    type Handler = ();
    type Plugin = ();
    fn drop_replacement(&mut self, id: i32) -> inventory::Result<i32> {
        // DegradableEquipment.getDropReplacement: its lists are filled by
        // content subclasses; none is registered, so the item's own id.
        self.0.inner.not_ported.default_answer(
            "DegradableEquipment.getDropReplacement (no degradable equipment registered: the same id)",
        );
        Ok(id)
    }
    fn operate_handler(&mut self, _: i32) -> inventory::Result<Option<()>> {
        Err(inventory::Error::Binding(
            "operate handlers are content".into(),
        ))
    }
    fn plugin(&mut self, _: &Definition) -> inventory::Result<Option<()>> {
        Err(inventory::Error::Binding("item plugins are content".into()))
    }
}

impl drop::Context for Ctx<'_> {
    fn used_option(&mut self, player: &Node) -> Result<String> {
        // getUsedOption: the "interact:option" attribute, default "INVALID".
        let canonical = self.canonical(player)?;
        match canonical.attributes().get("interact:option") {
            None => Ok("INVALID".into()),
            Some(crate::player::attributes::AttributeValue::Text(t)) => Ok(t),
            Some(_) => Err(Error::Cast),
        }
    }
    fn is_pet(&mut self, id: i32) -> Result<bool> {
        // Pets.forId(id) != null: the baby, then grown, then overgrown maps
        // (world::familiars::pets; -1 is never a key).
        Ok(crate::world::familiars::pets::Pet::for_id(id).is_some())
    }
    fn summon(&mut self, player: &Node, item: &Node, pet: bool, deposit: bool) -> Result<()> {
        // player.familiarManager.summon(item, pet, deposit) (super::familiars).
        let p = self.player_of(player)?;
        let item = Self::item(item)?;
        let value = {
            let i = item.read();
            crate::world::familiars::Item {
                id: i.id(),
                amount: i.amount(),
                slot: i.index,
            }
        };
        self.0
            .summon_dropped(&p, value, pet, deposit)
            .map_err(|e| Error::Binding(Some(format!("{e:?}"))))
    }
    fn has_grave_at(&mut self, at: Option<[i32; 3]>) -> Result<bool> {
        // GraveController.hasGraveAt over the active graves (super::graves).
        Ok(self.0.has_grave_at(at))
    }
    fn close_all_interfaces(&mut self, player: &Node) -> Result<()> {
        let p = self.player_of(player)?;
        // interfaceManager.close() with the world's interface context (the
        // global handlers' close listeners, super::global_ui), then
        // closeChatbox().
        self.0
            .with_world_ui(&p, |ui, m| {
                crate::world::interfaces::close(ui, m).map(|_| ())
            })
            .map_err(err)?;
        self.0.inner.current = Some(p.clone());
        let manager = self.0.inner.canonical(&p).player.manager();
        crate::world::interfaces::close_chatbox(&mut self.0.inner, &manager).map_err(err)
    }
    fn queue_soft_script(&mut self, _: &Node, script: drop::DropScript<Node>) -> Result<()> {
        // queueScript(player, 1, SOFT): due at the next tick.
        let due = self.0.inner.ticks.wrapping_add(1);
        self.0.item_actions.drops.push((due, script));
        Ok(())
    }
    fn stop_executing(&mut self, _: &Node) -> Result<bool> {
        Ok(true)
    }
    fn dupe_alert(&mut self, _: &Node, text: &str) -> Result<()> {
        self.0.inner.log_line(format!("DUPE_ALERT {text}"));
        self.0
            .inner
            .not_ported
            .skip("PlayerMonitor.log DUPE_ALERT (player monitor not ported: logged only)");
        Ok(())
    }
    fn player_name(&mut self, player: &Node) -> Result<Option<String>> {
        let p = self.player_of(player)?;
        Ok(Some(self.0.inner.slot(&p).name.clone()))
    }
    fn amount(&mut self, item: &Node) -> Result<i32> {
        Ok(Self::item(item)?.read().amount())
    }
    fn name(&mut self, item: &Node) -> Result<Option<String>> {
        Ok(Self::item(item)?.read().name.clone())
    }
    fn drop_item(&mut self, item: &Node) -> Result<Node> {
        let item = Self::item(item)?;
        let definitions = self.0.inner.items.clone();
        crate::inventory::item::drop_item(&item, &definitions, self)
            .map(Node::Item)
            .map_err(err)
    }
    fn ground_create(
        &mut self,
        item: &Node,
        location: Option<[i32; 3]>,
        player: &Node,
    ) -> Result<()> {
        let item = Self::item(item)?;
        let p = self.player_of(player)?;
        let location = location.map(|[x, y, z]| crate::world::doors::Location::new(x, y, z));
        self.0
            .ground_create(item, location, Some(p.0.clone()))
            .map(|_| ())
            .map_err(err)
    }
    fn world_ticks(&mut self) -> i32 {
        self.0.inner.ticks
    }
    fn set_attribute(&mut self, player: &Node, key: &str, value: i32) -> Result<()> {
        self.canonical(player)?.attributes().set_value(
            key,
            Some(crate::player::attributes::AttributeValue::Int(value)),
        );
        Ok(())
    }
    fn save(&mut self, player: &Node) -> Result<()> {
        // PlayerParser.save(player): the save task (built here, written by
        // the saver thread).
        let p = self.player_of(player)?;
        crate::world::repository::Host::save_immediately(self.0, &p).map_err(err)
    }
    fn send_destroy_item(&mut self, _: &Node, _: i32, _: Option<&str>) -> Result<()> {
        refused("DialogueInterpreter.sendDestroyItem (not bound to the interpreter)")
    }
    fn add_dialogue_action(&mut self, _: &Node, _: drop::DestroyAction<Node>) -> Result<()> {
        refused("addDialogueAction (not bound to the interpreter)")
    }
    fn remove_item(&mut self, player: &Node, item: &Node) -> Result<bool> {
        let item = Self::item(item)?;
        self.with_container(player, Container::Inventory, |c, defs, ctx| {
            c.remove(Some(&item), None, true, defs, ctx)
        })
    }
}

// ---------------------------------------------------- EquipHandler

impl equip::Context for Ctx<'_> {
    fn name(&mut self, node: &Node) -> Result<Option<String>> {
        Ok(Self::item(node)?.read().name.clone())
    }
    fn amount(&mut self, item: &Node) -> Result<i32> {
        Ok(Self::item(item)?.read().amount())
    }
    fn equip_listeners(
        &mut self,
        id: i32,
        player: &Node,
        node: &Node,
        equip: bool,
    ) -> Result<bool> {
        // InteractionListeners.run(id, player, node, isEquip).
        let registry = self.0.item_actions.listeners.clone();
        registry
            .run_equip(self, id, player.clone(), node.clone(), equip)
            .map_err(err)
    }
    fn fire_event(
        &mut self,
        plugin: &crate::definitions::plugin::Handle,
        identifier: &str,
        player: &Node,
        _: &Node,
    ) -> Result<equip::Fired> {
        // FalconryPlugin's equipment plugin (super::items::falconry).
        if plugin.value::<falconry::FalconryEquipment>().is_some() {
            let p = self.player_of(player)?;
            return self
                .0
                .falconry_equipment_event(&p, identifier)
                .map(equip::Fired::Bool)
                .map_err(err);
        }
        refused("an equipment plugin's fireEvent (equipment plugins are content)")
    }
    fn equipment_add(
        &mut self,
        player: &Node,
        item: &Node,
        slot: i32,
        fire: bool,
        from_inventory: bool,
    ) -> Result<bool> {
        let item = Self::item(item)?;
        let p = self.player_of(player)?;
        super::equipment::add(self.0, &p, &item, slot, fire, from_inventory).map_err(err)
    }
    fn equipment_remove(&mut self, player: &Node, item: &Node) -> Result<bool> {
        let item = Self::item(item)?;
        let p = self.player_of(player)?;
        super::equipment::remove(self.0, &p, &item).map_err(err)
    }
    fn inventory_add(&mut self, player: &Node, item: &Node) -> Result<()> {
        let item = Self::item(item)?;
        self.with_container(player, Container::Inventory, |c, defs, ctx| {
            c.add_two(Some(&item), true, defs, ctx)
        })
        .map(|_| ())
    }
    fn maximum_add(&mut self, player: &Node, item: &Node) -> Result<i32> {
        let item = Self::item(item)?;
        self.container(player, Container::Inventory)?
            .maximum_add(Some(&item))
            .map_err(err)
    }
    fn register_glove(&mut self, _: &Node, _: i32) -> Result<()> {
        refused("BrawlingGlovesManager.registerGlove")
    }
    fn dialogue_close(&mut self, player: &Node) -> Result<()> {
        // player.getDialogueInterpreter().close() (super::talk).
        let p = self.player_of(player)?;
        self.0.close_dialogue_of(&p).map(|_| ()).map_err(err)
    }
    fn has_autocast(&mut self, player: &Node) -> Result<bool> {
        let p = self.player_of(player)?;
        self.0
            .inner
            .with_profile(&p, |profile| profile.persisted.spells.autocast.is_some())
            .map_err(err)
    }
    fn clear_autocast(&mut self, player: &Node) -> Result<()> {
        // player.properties.autocastSpell = null.
        let p = self.player_of(player)?;
        self.0
            .inner
            .with_profile(&p, |profile| profile.persisted.spells.autocast = None)
            .map_err(err)
    }
    fn has_weapon_interface(&mut self, player: &Node) -> Result<bool> {
        let p = self.player_of(player)?;
        Ok(self.0.inner.canonical(&p).weapon.is_some())
    }
    fn select_auto_spell(
        &mut self,
        player: &Node,
        button: i32,
        adjust: bool,
        forget: bool,
    ) -> Result<()> {
        // wif.selectAutoSpell(button, adjust, forget) on the player's tab.
        let p = self.player_of(player)?;
        let selected = self
            .0
            .tabs(&p)
            .weapon(|tabs, w| w.select_auto_spell(tabs, button, adjust, forget))
            .map_err(err);
        self.0.inner.drain(&p);
        selected
    }
    fn open_autocast_select(&mut self, player: &Node) -> Result<()> {
        // wif.openAutocastSelect().
        let p = self.player_of(player)?;
        let opened = self
            .0
            .tabs(&p)
            .weapon(|tabs, w| w.open_autocast_select(tabs))
            .map_err(err);
        self.0.inner.drain(&p);
        opened
    }
    fn is_slayer_equipment(&mut self, id: i32) -> Result<bool> {
        Ok(crate::world::slayer::combat::is_slayer_equipment(id))
    }
    fn update_slayer_flags(&mut self, player: &Node) -> Result<()> {
        let p = self.player_of(player)?;
        self.0
            .slayer_update_flags(&p)
            .map_err(|e| err(format!("SlayerEquipmentFlags.updateFlags: {e:?}")))
    }
    fn dispatch_equip(&mut self, player: &Node, id: i32, slot: i32) -> Result<()> {
        // player.dispatch(ItemEquipEvent(item.id, item.slot)).
        let p = self.player_of(player)?;
        self.0
            .entity_event(&p.0, super::events::LiveEvent::ItemEquip { item: id, slot })
            .map_err(err)
    }
    fn dispatch_unequip(&mut self, player: &Node, id: i32, slot: i32) -> Result<()> {
        // player.dispatch(ItemUnequipEvent(itemId, slot)).
        let p = self.player_of(player)?;
        self.0
            .entity_event(
                &p.0,
                super::events::LiveEvent::ItemUnequip { item: id, slot },
            )
            .map_err(err)
    }
    fn send_string(&mut self, player: &Node, text: &str, iface: i32, child: i32) -> Result<()> {
        let p = self.player_of(player)?;
        self.0.inner.text(&p, text, iface, child).map_err(err)
    }
}

// ---------------------------------------------------- examine, track finished

impl examine::Context for Ctx<'_> {
    fn item_definition(&mut self, id: i32) -> Result<Option<Definition>> {
        Ok(Some(self.0.inner.items.for_id(id)))
    }
    fn scenery_definition(&mut self, id: i32) -> Result<Option<scenery::Handle>> {
        Ok(Some(self.0.walk.scene.definitions.for_id(id)))
    }
    fn npc_definition(&mut self, id: i32) -> Result<Option<npc::Handle>> {
        // NPCDefinition.forId over the definitions the start-up's NPCs hold.
        match self.0.inner.npcs.rows.values().find(|r| r.id == id) {
            Some(row) => Ok(Some(row.definition.clone())),
            None => refused("NPCDefinition.forId of an NPC id no spawned NPC uses"),
        }
    }
    fn varbit(&mut self, _: i32) -> Result<Option<i32>> {
        refused("VarbitDefinition.forObjectID for scenery examine")
    }
    fn music_looping(&mut self, player: &Node) -> Result<bool> {
        let p = self.player_of(player)?;
        Ok(self.0.inner.canonical(&p).music.looping)
    }
    fn music_replay(&mut self, player: &Node) -> Result<()> {
        let p = self.player_of(player)?;
        Tabs::new(&mut self.0.inner, p)
            .music(|tabs, music| music.replay(tabs))
            .map_err(err)
    }
    fn music_set_playing(&mut self, player: &Node, playing: bool) -> Result<()> {
        let p = self.player_of(player)?;
        self.0.inner.slot_mut(&p).canonical.music.playing = playing;
        Ok(())
    }
}

impl actions::NpcContext for Ctx<'_> {
    fn spawn_location(&mut self, npc: &Node) -> Result<Option<[i32; 3]>> {
        let Node::Npc(h) = npc else {
            return Err(Error::Cast);
        };
        Ok(self
            .0
            .inner
            .npcs
            .rows
            .get(&h.node)
            .and_then(|r| r.properties.spawn.clone())
            .map(|l| l.coordinates()))
    }
    fn config_file_id(&mut self, npc: &Node) -> Result<i32> {
        let Node::Npc(h) = npc else {
            return Err(Error::Cast);
        };
        Ok(self
            .0
            .inner
            .npcs
            .rows
            .get(&h.node)
            .ok_or(Error::Null)?
            .definition
            .read()
            .config_file_id)
    }
    fn plugin_npc(&mut self, _: &Node, _: &Node, _: &OptionHandle) -> Result<bool> {
        // PluginInteractionManager: interaction plugins are content.
        self.0.inner.not_ported.default_answer(
            "PluginInteractionManager.handle for NPCs (content plugins not ported: false)",
        );
        Ok(false)
    }
}

// ---------------------------------------------------- InteractionListeners

impl listeners::Casing for Ctx<'_> {
    fn lowercase_default(&self, s: &[u16]) -> Text {
        text(&lowercase_root(&string(s)))
    }
    fn lowercase_root(&self, s: &[u16]) -> Text {
        text(&lowercase_root(&string(s)))
    }
}

impl listeners::Context for Ctx<'_> {
    type Player = Node;
    type Node = Node;
    type Scripts = crate::scripts::Runtime;
    type Locks = Node;
    type Script = crate::scripts::RuntimeScript;
    type Manager = ();
    type Pulse = crate::world::movement::Movement;
    type Zone = Node;
    type Location = Option<crate::world::doors::Location>;
    fn scripts(&mut self, p: &Node) -> listeners::Result<crate::scripts::Runtime> {
        // player.scripts: the canonical actor's processor.
        let p = self.player_of(p).map_err(lerr)?;
        self.0.inner.state.scripts(&p.0).map_err(lerr)
    }
    fn remove_weak(&mut self, scripts: crate::scripts::Runtime) -> listeners::Result<()> {
        scripts.remove_weak();
        Ok(())
    }
    fn locks(&mut self, p: &Node) -> listeners::Result<Node> {
        Ok(p.clone())
    }
    fn interaction_locked(&mut self, p: Node) -> listeners::Result<bool> {
        self.locked(&p, action_locks::Kind::Interaction)
            .map_err(lerr)
    }
    fn movement_locked(&mut self, p: Node) -> listeners::Result<bool> {
        self.locked(&p, action_locks::Kind::Movement).map_err(lerr)
    }
    fn set_option(&mut self, p: &Node, option: Text) -> listeners::Result<()> {
        // setAttribute(player, "interact:option", option).
        self.canonical(p).map_err(lerr)?.attributes().set_value(
            "interact:option",
            Some(crate::player::attributes::AttributeValue::Text(string(
                &option,
            ))),
        );
        Ok(())
    }
    fn dispatch_on(&mut self, p: &Node, node: &Node, option: Text) -> listeners::Result<()> {
        // player.dispatch(InteractionEvent(node, option)).
        let p = self
            .player_of(p)
            .map_err(|e| listeners::Error::Binding(format!("{e:?}")))?;
        let class = crate::world::entity_events::EventClass::Interaction;
        if !super::events::has_list(&self.0.inner.entity_hooks, p.node(), class) {
            return Ok(());
        }
        let option = String::from_utf16_lossy(&option);
        let target = Some(listeners::Context::id(self, node)?);
        self.0
            .entity_event(
                &p.0,
                super::events::LiveEvent::Interaction { target, option },
            )
            .map_err(|e| listeners::Error::Binding(e.to_string()))
    }
    fn dispatch_use(&mut self, p: &Node, used: i32, with: i32) -> listeners::Result<()> {
        // player.dispatch(UseWithEvent(used, with)).
        let p = self
            .player_of(p)
            .map_err(|e| listeners::Error::Binding(format!("{e:?}")))?;
        self.0
            .entity_event(&p.0, super::events::LiveEvent::UseWith { used, with })
            .map_err(|e| listeners::Error::Binding(e.to_string()))
    }
    fn interaction(
        &mut self,
        f: Function,
        distance: i32,
        persist: bool,
    ) -> listeners::Result<crate::scripts::RuntimeScript> {
        // Interaction(handler, distance, persist): only a handler this
        // world runs (super::scripts: the gathering listeners' and the bank
        // booths', chests' and deposit boxes'); every other content class's
        // stays refused.
        if !super::host::Live::script_installed(&f) {
            return lrefused(
                "a defineInteraction script this world did not install (InteractionListener metadata other than the gathering listeners' and the bank scenery's)",
            );
        }
        Ok(Shared::new(crate::scripts::Script::new_in(
            self.0.inner.state.identity(),
            crate::scripts::Form::Interaction { distance },
            Some(f),
            persist,
        )))
    }
    fn install(
        &mut self,
        scripts: crate::scripts::Runtime,
        n: &Node,
        script: crate::scripts::RuntimeScript,
    ) -> listeners::Result<()> {
        // scripts.setInteractionScript(node, script): the node in the
        // canonical state (a scene object's is the one its walk goes to).
        let target = match n {
            Node::Npc(h) | Node::Player(h) => h.clone(),
            Node::Scenery(object) => self
                .0
                .inner
                .state
                .scenery_target(object.clone())
                .map_err(lerr)?,
            _ => return lrefused("an interaction script whose target is an item"),
        };
        self.0
            .with_walk_host(|state, host| {
                let mut ctx = crate::world::script_runtime::Context::new(state, host, &scripts)?;
                scripts.interact_in(state, &mut ctx, Some(target), Some(&script))
            })
            .map_err(lerr)
    }
    fn manager(&mut self, p: &Node) -> listeners::Result<()> {
        // player.pulseManager: the canonical actor's (super::talk).
        self.player_of(p).map_err(lerr)?;
        Ok(())
    }
    fn movement(
        &mut self,
        a: listeners::Arrival<Node, Node>,
        flag: Option<listeners::Flag>,
        dest: Option<Function>,
    ) -> listeners::Result<crate::world::movement::Movement> {
        self.0.listener_movement(a, flag, dest)
    }
    fn run(&mut self, _: (), pulse: crate::world::movement::Movement) -> listeners::Result<()> {
        self.0.run_listener_movement(pulse)
    }
    fn invoke_on(&mut self, f: Function, p: &Node, n: &Node) -> listeners::Result<bool> {
        // TheDigSiteListeners' (super::dig_site).
        if let Some(lambda) = f.value::<super::dig_site::DigLambda>() {
            return self.0.dig_site_on(lambda.0, p, n).map_err(lerr);
        }
        // Desert Treasure's listeners (super::desert_treasure).
        if let Some(lambda) = f.value::<super::desert_treasure::DtLambda>() {
            return self.0.desert_treasure_on(lambda.0, p, n).map_err(lerr);
        }
        // HorrorFromTheDeepListeners' (super::horror_from_the_deep).
        if let Some(lambda) = f.value::<super::horror_from_the_deep::HftdLambda>() {
            return self.0.horror_from_the_deep_on(lambda.0, p, n).map_err(lerr);
        }
        // WaterfallListeners' and BaxtorianBook's (super::waterfall_quest).
        if let Some(lambda) = f.value::<super::waterfall_quest::WaterfallLambda>() {
            return self.0.waterfall_quest_on(lambda.0, p, n).map_err(lerr);
        }
        // TreeGnomeVillageListeners' (super::tree_gnome_village).
        if let Some(lambda) = f.value::<super::tree_gnome_village::TgvLambda>() {
            return self.0.tree_gnome_village_on(lambda.0, p, n).map_err(lerr);
        }
        // NSListeners', MorytaniaListeners' and SilverSicklePlugin's (super::nature_spirit).
        if let Some(lambda) = f.value::<super::nature_spirit::NsLambda>() {
            return self.0.nature_spirit_on(lambda.0, p, n).map_err(lerr);
        }
        // CreatureOfFenkenstrainListeners' and GardenerGhostDialogue's (super::creature_of_fenkenstrain).
        if let Some(lambda) = f.value::<super::creature_of_fenkenstrain::CofLambda>() {
            return self
                .0
                .creature_of_fenkenstrain_on(lambda.0, p, n)
                .map_err(lerr);
        }
        // WitchsHousePlugin's and WitchesDiaryBook's (super::witchs_house).
        if let Some(lambda) = f.value::<super::witchs_house::WhLambda>() {
            return self.0.witchs_house_on(lambda.0, p, n).map_err(lerr);
        }
        // ShieldofArravBook's (super::shield_of_arrav).
        if f.value::<super::shield_of_arrav::ArravBookLambda>()
            .is_some()
        {
            return self.0.arrav_book_on(p).map_err(lerr);
        }
        // JunglePotionListeners' (super::jungle_potion).
        if let Some(lambda) = f.value::<super::jungle_potion::JpLambda>() {
            return self.0.jungle_potion_on(lambda.0, p, n).map_err(lerr);
        }
        // SCWallListener's (super::scorpion_catcher).
        if let Some(lambda) = f.value::<super::scorpion_catcher::ScLambda>() {
            return self.0.scorpion_catcher_on(lambda.0, p, n).map_err(lerr);
        }
        // ClockTowerListener's (super::clock_tower).
        if let Some(lambda) = f.value::<super::clock_tower::CtLambda>() {
            return self.0.clock_tower_on(lambda.0, p, n).map_err(lerr);
        }
        // HeroesQuestListener's (super::heroes_quest).
        if let Some(lambda) = f.value::<super::heroes_quest::HqLambda>() {
            return self.0.heroes_quest_on(lambda.0, p, n).map_err(lerr);
        }
        // TrollStrongholdListener's (super::troll_stronghold).
        if let Some(lambda) = f.value::<super::troll_stronghold::TsLambda>() {
            return self.0.troll_stronghold_on(lambda.0, p, n).map_err(lerr);
        }
        // WitchavenLeverInteraction's (super::family_crest).
        if let Some(lambda) = f.value::<super::family_crest::FcLambda>() {
            return self.0.family_crest_on(lambda.0, p, n).map_err(lerr);
        }
        // PlagueCityListeners', SarahsBox's and MournerHQDoors' (super::plague_city).
        if let Some(lambda) = f.value::<super::plague_city::PcLambda>() {
            return self.0.plague_city_on(lambda.0, p, n).map_err(lerr);
        }
        // The Fremennik Trials' listeners (super::fremennik_trials).
        if let Some(lambda) = f.value::<super::fremennik_trials::FtLambda>() {
            return self.0.fremennik_trials_on(lambda.0, p, n).map_err(lerr);
        }
        // PickpocketSigmund's (super::lost_tribe).
        if f.value::<super::lost_tribe::PickpocketLambda>().is_some() {
            return self.0.tlt_pickpocket(p).map_err(lerr);
        }
        // A ported listener's handler (the listener kit, super::ported).
        if let Some(ported) = f.value::<super::ported::listeners::PortedOn>() {
            return self.0.ported_on(&ported, p, n);
        }
        if let Some(interaction) = f.value::<crate::world::npc_classes::listeners::Interaction>() {
            return self.0.npc_listener(*interaction, p, n);
        }
        // The global handlers' RequestOption listeners ("trade with", "req
        // assist") and their other on listeners (super::global).
        if let Some(interaction) = f.value::<crate::world::global_handlers::registry::Interaction>()
        {
            if matches!(n, Node::Scenery(_)) {
                // The global handlers' scenery functions are all
                // defineInteraction scripts (super::banks), never `on`
                // listeners invoked here.
                return lrefused("a global handler scenery function invoked as an `on` listener");
            }
            let entity = |n: &Node| match n {
                Node::Player(h) | Node::Npc(h) => Ok(super::global::GNode::Entity(P(h.clone()))),
                _ => Err(listeners::Error::Type),
            };
            let (player, node) = (entity(p)?, entity(n)?);
            return crate::world::global_handlers::registry::run_interaction(
                &mut super::global::GHost { live: self.0 },
                *interaction,
                &player,
                Some(&node),
                None,
            )
            .map_err(lerr);
        }
        // FiremakingListener's "light" on ground logs (super::firemaking).
        if f.value::<firemaking::LightLogs>().is_some() {
            return self.0.firemaking_light(p, n).map_err(lerr);
        }
        // KeldagrimListeners' doorways (super::region_access).
        if let Some(door) = f.value::<region_access::KeldagrimDoorway>() {
            let player = self.player_of(p).map_err(lerr)?;
            return self.0.keldagrim_enter(&player, door.0).map_err(lerr);
        }
        // CanoeListener's lambdas (super::agility::canoe).
        if let Some(listener) = f.value::<agility::canoe::CanoeFn>() {
            let listener = *listener;
            let player = self.player_of(p).map_err(lerr)?;
            return self.0.canoe_on(&listener, &player, n).map_err(lerr);
        }
        // YanilleAgilityDungeonListeners' lambdas (super::agility::yanille_dungeon).
        if let Some(listener) = f.value::<agility::yanille_dungeon::YanilleFn>() {
            let listener = *listener;
            let player = self.player_of(p).map_err(lerr)?;
            return self
                .0
                .yanille_dungeon_on(&listener, &player, n)
                .map_err(lerr);
        }
        // BrimhavenDungeonListeners' lambdas (super::agility::brimhaven_dungeon).
        if let Some(listener) = f.value::<agility::brimhaven_dungeon::DungeonFn>() {
            let listener = *listener;
            let player = self.player_of(p).map_err(lerr)?;
            return self
                .0
                .brimhaven_dungeon_on(&listener, &player, n)
                .map_err(lerr);
        }
        // WildernessGateHandler's "open" (super::wilderness_levers).
        if f.value::<wilderness_levers::GateListen>().is_some() {
            let player = self.player_of(p).map_err(lerr)?;
            let Node::Scenery(object) = n else {
                return Err(listeners::Error::Type);
            };
            return self
                .0
                .wilderness_gate(&player, object)
                .map_err(|e| lerr(format!("{e:?}")));
        }
        // The dungeon entrance listeners (super::dungeon_entrances).
        if let Some(listen) = f.value::<dungeon_entrances::DungeonListen>() {
            let lambda = listen.0;
            let player = self.player_of(p).map_err(lerr)?;
            let Node::Scenery(object) = n else {
                return Err(listeners::Error::Type);
            };
            return self
                .0
                .dungeon_listen(&player, lambda, object)
                .map_err(|e| lerr(format!("{e:?}")));
        }
        // ChampionsGuildDoor's "open" (super::guild_doors).
        if f.value::<guild_doors::ChampionsDoor>().is_some() {
            let player = self.player_of(p).map_err(lerr)?;
            let Node::Scenery(door) = n else {
                return Err(listeners::Error::Type);
            };
            return self.0.champions_guild_door(&player, door).map_err(lerr);
        }
        // ZogreFletchingListeners' comp ogre bow gate
        // (super::fletching_zogre).
        if f.value::<fletching_zogre::ZogreEquip>().is_some() {
            return self.0.zogre_equip(p).map_err(lerr);
        }
        // ConsumableListener's "eat" and "drink" (super::eating).
        if f.value::<super::eating::ConsumableListener>().is_some() {
            let player = self.player_of(p).map_err(lerr)?;
            let Node::Item(item) = n else {
                return Err(listeners::Error::Type);
            };
            return self.0.consume(&player, item).map_err(lerr);
        }
        // GardenObjectsPlugin's handlers (super::sorceress_garden).
        if let Some(f) = f.value::<sorceress_garden::GardenFn>() {
            return self.0.garden_on(f.0, p, n).map_err(lerr);
        }
        // PyramidPlunderMinigame's handlers (super::pyramid_plunder).
        if let Some(f) = f.value::<pyramid_plunder::PlunderFn>() {
            return self.0.plunder_on(f.0, p, n).map_err(lerr);
        }
        if let Some(shop) = f.value::<super::shopping::ShopListener>() {
            let (Node::Player(player), Node::Npc(npc)) = (p, n) else {
                return Err(listeners::Error::Type);
            };
            return self
                .0
                .shop_listener(shop.0, &P(player.clone()), &P(npc.clone()))
                .map_err(lerr);
        }
        // FarmerPayOptionHandler's "pay" options (super::farmers).
        if let Some(pay) = f.value::<farmers::FarmerPay>() {
            let (Node::Player(player), Node::Npc(npc)) = (p, n) else {
                return Err(listeners::Error::Type);
            };
            return self
                .0
                .farmer_pay(&P(player.clone()), &P(npc.clone()), pay.0)
                .map_err(lerr);
        }
        // ImpBoxListener's "bank" and "talk-to" (super::imp_box).
        if let Some(listener) = f.value::<imp_box::ImpBoxListener>() {
            let player = self.player_of(p).map_err(lerr)?;
            let Node::Item(item) = n else {
                return Err(listeners::Error::Type);
            };
            let id = item.read().id();
            return self.0.imp_box_on(*listener, &player, id).map_err(lerr);
        }
        // ImplingJarListener's "loot" (super::hunter).
        if f.value::<hunter::ImplingJarListener>().is_some() {
            let player = self.player_of(p).map_err(lerr)?;
            let Node::Item(item) = n else {
                return Err(listeners::Error::Type);
            };
            let (id, amount) = {
                let item = item.read();
                (item.id(), item.amount())
            };
            return self.0.impling_jar_loot(&player, id, amount).map_err(lerr);
        }
        // DSListeners' cell door (super::dragon_slayer).
        if f.value::<dragon_slayer::DsListener>().is_some() {
            let player = self.player_of(p).map_err(lerr)?;
            return self.0.ds_listener_on(&player).map_err(lerr);
        }
        // PitfallListeners' `on` handlers (super::pitfall).
        if let Some(handler) = f.value::<pitfall::PitfallListener>() {
            return self.0.pitfall_on(*handler, p, n).map_err(lerr);
        }
        if f.value::<AttackListener>().is_some() {
            return attack_listener(self, p, n).map_err(lerr);
        }
        // StileShortcut's and the grapples' handlers (super::agility).
        if let Some(listener) = f.value::<agility::ListenerFn>() {
            let player = self.player_of(p).map_err(lerr)?;
            let Node::Scenery(object) = n else {
                return Err(listeners::Error::Type);
            };
            return self
                .0
                .agility_listener_on(&listener, &player, object)
                .map_err(lerr);
        }
        // The Werewolf agility course's handlers (super::agility::werewolf).
        if let Some(listener) = f.value::<agility::werewolf::WerewolfFn>() {
            let player = self.player_of(p).map_err(lerr)?;
            let Node::Scenery(object) = n else {
                return Err(listeners::Error::Type);
            };
            return self.0.werewolf_on(&listener, &player, object).map_err(lerr);
        }
        // CropCircleController's listeners (super::puro).
        if let Some(listener) = f.value::<puro::CropListener>() {
            let player = self.player_of(p).map_err(lerr)?;
            return self
                .0
                .crop_listener_on(*listener, &player)
                .map_err(|e| listeners::Error::Binding(format!("{e:?}")));
        }
        // BrimhavenListeners' handlers (super::agility).
        if let Some(listener) = f.value::<agility::BrimListener>() {
            let player = self.player_of(p).map_err(lerr)?;
            return self.0.brim_listener_on(*listener, &player, n).map_err(lerr);
        }
        // The installed global_items2 `on` listeners: EnchantedGemListener's
        // "activate" (everyday).
        if let Some(interaction) = f.value::<crate::world::global_items2::registry::Interaction>() {
            let result = crate::world::global_items2::registry::run_interaction(
                &mut everyday::Everyday(Ctx(self.0)),
                *interaction,
                p,
                n,
                None,
            );
            return result.map_err(lerr);
        }
        // SapCollectListener's "empty" and CoalTruckListener's options
        // (super::withobject).
        if let Some(interaction) = f.value::<crate::world::item_on_object::Interaction>() {
            return crate::world::item_on_object::run_option(
                &mut withobject::WithObject(everyday::Everyday(Ctx(self.0))),
                *interaction,
                p,
                n,
            )
            .map_err(lerr);
        }
        // WorkForInteractionListener's and TaskListReadListener's (super::jobs).
        if let Some(lambda) = f.value::<jobs::JobsOn>() {
            return self.0.jobs_on(*lambda, p, n).map_err(lerr);
        }
        // LostCityListeners' shed door (super::super::lost_city).
        if f.value::<super::lost_city::Lambda>().as_deref() == Some(&super::lost_city::Lambda::Door)
        {
            return self.0.lost_city_on(p, n).map_err(lerr);
        }
        // PyreSiteListener's "construct" (super::pyre_site).
        if f.value::<pyre_site::Construct>().is_some() {
            return self.0.pyre_site_on(p, n).map_err(lerr);
        }
        // AFUBeaconListeners' and AFURepairClimbHandler's (super::all_fired_up).
        if let Some(lambda) = f.value::<all_fired_up::Lambda>() {
            return self.0.all_fired_up_on(*lambda, p, n).map_err(lerr);
        }
        // The ship classes' listeners (super::ships).
        if let Some(listener) = f.value::<ships::ShipListener>() {
            return self.0.ships_on(listener.0, p, n).map_err(lerr);
        }
        // FishingTrawlerInteractionHandler's listeners (super::fishing_trawler).
        if let Some(lambda) = f.value::<fishing_trawler::Lambda>() {
            return self.0.trawler_on(lambda.0, p, n).map_err(lerr);
        }
        // BrewingListener's "turn", "Drain" and "Level" (super::brewing).
        if let Some(lambda) = f.value::<brewing::Lambda>() {
            return self.0.brewing_handle(lambda.0, p, None, n).map_err(lerr);
        }
        // IncubatorHandler's "inspect" and "take-egg" (super::incubator).
        if f.value::<incubator::Inspect>().is_some() {
            return self.0.incubator_option(false, p).map_err(lerr);
        }
        if f.value::<incubator::TakeEgg>().is_some() {
            return self.0.incubator_option(true, p).map_err(lerr);
        }
        // BarbFishInteractionListeners (super::barbarian).
        if f.value::<barbarian::SearchBed>().is_some() {
            return self.0.barbarian_search_bed(p, n).map_err(lerr);
        }
        if f.value::<barbarian::UseRod>().is_some() {
            return self.0.barbarian_use_rod(p, n).map_err(lerr);
        }
        // MysteriousRuinListener's "enter" and its equip and unequip
        // lambdas (super::runecrafting).
        if f.value::<runecrafting::RuinEnter>().is_some() {
            return self.0.ruin_enter(p, n).map_err(lerr);
        }
        // AbyssPlugin's `on` lambdas (super::runecrafting).
        if let Some(listener) = f.value::<runecrafting::AbyssOn>() {
            return self.0.abyss_on(listener.0, p, n).map_err(lerr);
        }
        if f.value::<runecrafting::RuinEquip>().is_some() {
            return self.0.ruin_equip(p).map_err(lerr);
        }
        // SpellTablets' "break" (super::super::lunar_spells).
        if f.value::<super::lunar_spells::SpellTabletBreak>().is_some() {
            let Node::Item(item) = n else {
                return Err(listeners::Error::Type);
            };
            let tablet = item.read().id();
            return self.0.spell_tablet_break(p, tablet).map_err(lerr);
        }
        // HunterKitInteraction's "open" (super::super::lunar_spells).
        if f.value::<super::lunar_spells::HunterKitOpen>().is_some() {
            return self.0.hunter_kit_open(p).map_err(lerr);
        }
        // MagicAltarListener's "pray-at" and "pray" (super::super::lunar_spells).
        if f.value::<super::lunar_spells::MagicAltar>().is_some() {
            return self.0.magic_altar_pray(p, n).map_err(lerr);
        }
        // PrayerAltarListener's "pray" and "pray-at" (super::altar).
        if f.value::<altar::Check>().is_some() {
            return self.0.altar_check(p, n).map_err(lerr);
        }
        if f.value::<altar::Pray>().is_some() {
            return self.0.altar_pray(p, n).map_err(lerr);
        }
        // BoltPouchListener's "open" and "destroy" (super::skill_items).
        if let Some(on) = f.value::<skill_items::PouchOn>() {
            return self.0.pouch_on(*on, p, n).map_err(lerr);
        }
        // BoneGrinderListener's "fill", "wind", "status" and "empty"
        // (super::skill_items).
        if let Some(on) = f.value::<skill_items::GrinderOn>() {
            return self.0.grinder_on(on.0, p).map_err(lerr);
        }
        // BoneBuryListener's "bury" (super::bones).
        if f.value::<bones::Bury>().is_some() {
            return self.0.bone_bury(p, n).map_err(lerr);
        }
        // The kitchen's "Search" and "take-kettle" (super::kitchen).
        if let Some(which) = f.value::<super::kitchen::KitchenListener>() {
            return self.0.kitchen_on(*which, p, n).map_err(lerr);
        }
        // ConstructionGuideBook's "read" (super::storage).
        if f.value::<super::storage::GuideListener>().is_some() {
            let Node::Player(handle) = p else {
                return Err(lerr("ClassCastException: the guide's player"));
            };
            return self.0.guide_read(&super::P(handle.clone())).map_err(lerr);
        }
        // EaselListener's "use" and "make-helmet" (super::benches).
        if f.value::<super::benches::EaselListener>().as_deref()
            == Some(&super::benches::EaselListener::Make)
        {
            return self.0.easel_on(p, n).map_err(lerr);
        }
        // MountedGlory's options and MountedCockatriceHead's "talk-to"
        // (super::halls).
        if let Some(which) = f.value::<super::halls::HallsListener>() {
            return self.0.halls_on(*which, p, n).map_err(lerr);
        }
        // WorkbenchListeners' "work-at" and "upgrade" (super::workshop).
        if let Some(which) = f.value::<super::workshop::WorkbenchOption>() {
            return self.0.workbench_on(*which, p, n).map_err(lerr);
        }
        // BurnerListener's "light" (super::chapel).
        if f.value::<super::chapel::Light>().is_some() {
            return self.0.burner_light(p, n).map_err(lerr);
        }
        // HouseTeleTabOptionListener's "break" (super::house_tablet).
        if let Some(option) = f.value::<super::house_tablet::JewelleryOption>() {
            let equipped = option.0;
            return self.0.jewellery_option(p, n, equipped).map_err(lerr);
        }
        if f.value::<super::house_tablet::TeleTabBreak>().is_some() {
            return self.0.teletab_break(p, n).map_err(lerr);
        }
        if f.value::<super::house_tablet::Break>().is_some() {
            return self.0.house_tablet_break(p, n).map_err(lerr);
        }
        // SheepBehavior's "shear" (super::sheep).
        if f.value::<sheep::SheepFn>().is_some() {
            return self.0.sheep_shear(p, n).map_err(lerr);
        }
        // DecantListener's "decant" (super::decant).
        if let Some(lambda) = f.value::<decant::DecantFn>() {
            return self.0.decant_lambda(lambda.0, p, n, None).map_err(lerr);
        }
        // EctophialListener's "empty" (super::ectophial).
        if f.value::<super::ectophial::Empty>().is_some() {
            return self.0.ectophial_empty(p, n).map_err(lerr);
        }
        // HerbCleanListener's "clean" (super::herblore).
        if f.value::<herblore::Clean>().is_some() {
            return self.0.herb_clean(p, n).map_err(lerr);
        }
        // OttoGodblessedDialogue's "talk-to" (super::otto).
        if f.value::<otto::OttoTalk>().is_some() {
            return self.0.otto_talk(p, n).map_err(lerr);
        }
        // TheDigSiteListeners' "steal-from" (super::digsite_pickpocket).
        if f.value::<digsite_pickpocket::StealFrom>().is_some() {
            return self.0.digsite_steal_option(p, n).map_err(lerr);
        }
        // ThievingListeners' "pickpocket" (super::pickpocket).
        if f.value::<pickpocket::Pickpocket>().is_some() {
            return self.0.pickpocket_option(p, n).map_err(lerr);
        }
        // WGuildListeners' defensive shield (super::warriors_guild).
        if let Some(listener) = f.value::<warriors_guild::ShieldListener>() {
            return self.0.wg_shield_listener(p, listener.0).map_err(lerr);
        }
        // DustHandListeners' "dust-hands" (super::warriors_guild).
        if f.value::<warriors_guild::DustHands>().is_some() {
            return self.0.wg_dust_hands(p, n).map_err(lerr);
        }
        // BlastFurnaceListeners' `on` lambdas (super::blast_furnace).
        if let Some(on) = f.value::<blast_furnace::BlastOn>() {
            return self.0.blast_on(on.0, p, n).map_err(lerr);
        }
        // RunecraftingGuildListeners' `on` lambdas (super::rc_guild).
        if let Some(on) = f.value::<rc_guild::RcOn>() {
            return self.0.rc_guild_on(*on, p, n).map_err(lerr);
        }
        // Vinesweeper's `on` lambdas (super::vinesweeper).
        if let Some(on) = f.value::<vinesweeper::VsOn>() {
            return self.0.vinesweeper_on(*on, p, n).map_err(lerr);
        }
        // ShootingStarPlugin's listeners (super::shooting_star).
        if let Some(on) = f.value::<shooting_star::StarOn>() {
            return self.0.shooting_star_on(*on, p, n).map_err(lerr);
        }
        // ProspectListener's "prospect" (super::mining).
        if f.value::<mining::Prospect>().is_some() {
            return self.0.prospect_option(p, n).map_err(lerr);
        }
        if let Some(option) = f.value::<GraveListener>().map(|g| g.0) {
            let (Node::Player(player), Node::Npc(npc)) = (p, n) else {
                return Err(listeners::Error::Type);
            };
            return self.0.grave_option(option, player, npc).map_err(lerr);
        }
        match f.value::<Registered>().map(|r| r.0) {
            Some(Listener::Drop) => drop::drop(self, p, n).map_err(lerr),
            Some(Listener::Equip) => {
                equip::handle_equip(self, p, n).map_err(lerr)?;
                Ok(true)
            }
            None => lrefused("a content interaction listener"),
        }
    }
    fn invoke_use(
        &mut self,
        f: Function,
        p: &Node,
        used: &Node,
        with: &Node,
    ) -> listeners::Result<bool> {
        // TheDigSiteListeners' and DigsiteWorkmanDialogue's use-with lambdas
        // (super::dig_site).
        if let Some(lambda) = f.value::<super::dig_site::DigLambda>() {
            return self.0.dig_site_use(lambda.0, p, used, with).map_err(lerr);
        }
        // CreatureOfFenkenstrainListeners' use-with lambdas (super::creature_of_fenkenstrain).
        if let Some(lambda) = f.value::<super::creature_of_fenkenstrain::CofLambda>() {
            return self
                .0
                .creature_of_fenkenstrain_use(lambda.0, p, used, with)
                .map_err(lerr);
        }
        // NSListeners' use-with lambdas (super::nature_spirit).
        if let Some(lambda) = f.value::<super::nature_spirit::NsLambda>() {
            return self
                .0
                .nature_spirit_use(lambda.0, p, used, with)
                .map_err(lerr);
        }
        // Desert Treasure's use-with lambdas (super::desert_treasure).
        if let Some(lambda) = f.value::<super::desert_treasure::DtLambda>() {
            return self
                .0
                .desert_treasure_use(lambda.0, p, used, with)
                .map_err(lerr);
        }
        // HorrorFromTheDeepListeners' use-with lambdas (super::horror_from_the_deep).
        if let Some(lambda) = f.value::<super::horror_from_the_deep::HftdLambda>() {
            return self
                .0
                .horror_from_the_deep_use(lambda.0, p, used, with)
                .map_err(lerr);
        }
        // WaterfallListeners' use-with lambdas (super::waterfall_quest).
        if let Some(lambda) = f.value::<super::waterfall_quest::WaterfallLambda>() {
            return self
                .0
                .waterfall_quest_use(lambda.0, p, used, with)
                .map_err(lerr);
        }
        // WitchsHouseUseWithHandler's (super::witchs_house).
        if let Some(lambda) = f.value::<super::witchs_house::WhLambda>() {
            return self.0.witchs_house_use(lambda.0, p, with).map_err(lerr);
        }
        // ScorpionCatcherUseListener's (super::scorpion_catcher).
        if let Some(lambda) = f.value::<super::scorpion_catcher::ScLambda>() {
            return self
                .0
                .scorpion_catcher_use(lambda.0, p, used, with)
                .map_err(lerr);
        }
        // ClockTowerListener's use-with lambdas (super::clock_tower).
        if let Some(lambda) = f.value::<super::clock_tower::CtLambda>() {
            return self
                .0
                .clock_tower_use(lambda.0, p, used, with)
                .map_err(lerr);
        }
        // HeroesQuestListener's use-with lambdas (super::heroes_quest).
        if let Some(lambda) = f.value::<super::heroes_quest::HqLambda>() {
            return self
                .0
                .heroes_quest_use(lambda.0, p, used, with)
                .map_err(lerr);
        }
        // TrollStrongholdListener's use-with lambdas (super::troll_stronghold).
        if let Some(lambda) = f.value::<super::troll_stronghold::TsLambda>() {
            return self
                .0
                .troll_stronghold_use(lambda.0, p, used, with)
                .map_err(lerr);
        }
        // JohnathonAntiPosionInteraction's use-with lambda (super::family_crest).
        if let Some(lambda) = f.value::<super::family_crest::FcLambda>() {
            return self
                .0
                .family_crest_use(lambda.0, p, used, with)
                .map_err(lerr);
        }
        // PlagueCityListeners' use-with lambdas (super::plague_city).
        if let Some(lambda) = f.value::<super::plague_city::PcLambda>() {
            return self.0.plague_city_use(lambda.0, p, with).map_err(lerr);
        }
        // The Fremennik Trials' use-with lambdas (super::fremennik_trials).
        if let Some(lambda) = f.value::<super::fremennik_trials::FtLambda>() {
            return self
                .0
                .fremennik_trials_use(lambda.0, p, used, with)
                .map_err(lerr);
        }
        // A ported listener's handler (the listener kit, super::ported).
        if let Some(ported) = f.value::<super::ported::listeners::PortedUse>() {
            return self.0.ported_use(&ported, p, used, with);
        }
        // ImpBoxListener's onUseAnyWith (super::imp_box): the used item.
        if f.value::<imp_box::ImpBoxListener>().is_some() {
            let player = self.player_of(p).map_err(lerr)?;
            let Node::Item(item) = used else {
                return Err(listeners::Error::Type);
            };
            let used = {
                let item = item.read();
                crate::world::hunter::imp_box::Item {
                    id: item.id(),
                    amount: item.amount(),
                }
            };
            return self.0.imp_box_use(&player, used).map_err(lerr);
        }
        // BlastFurnaceListeners' ore on the belt and water on the
        // dispenser (super::blast_furnace).
        if let Some(which) = f.value::<blast_furnace::BlastUse>() {
            return self.0.blast_use(*which, p, used).map_err(lerr);
        }
        // RunecraftingGuildListeners' tiaras on the map table
        // (super::rc_guild).
        if f.value::<rc_guild::RcUse>().is_some() {
            return self.0.rc_guild_use(p, used).map_err(lerr);
        }
        // Vinesweeper's spade and flag on a hole, ogleroot on a rabbit
        // (super::vinesweeper).
        if let Some(which) = f.value::<vinesweeper::VsUse>() {
            return self.0.vinesweeper_use(*which, p, with).map_err(lerr);
        }
        // MillingListener's grain on a hopper and pot on a flour bin
        // (super::ingredients).
        if let Some(mill) = f.value::<ingredients::MillUse>() {
            let mill = mill.0;
            return self.0.milling_use(mill, p, used).map_err(lerr);
        }
        // GCItemOnCat's items on Fluffs (super::gertrudes_cat).
        if let Some(on_cat) = f.value::<gertrudes_cat::GcUse>() {
            let used = on_cat.0;
            let player = self.player_of(p).map_err(lerr)?;
            let Node::Npc(cat) = with else {
                return Err(listeners::Error::Binding(
                    "GCItemOnCat: the used-with node is not an NPC".into(),
                ));
            };
            let cat = P(cat.clone());
            return self
                .0
                .gc_item_on_cat(&player, used, &cat)
                .map_err(|e| listeners::Error::Binding(format!("GCItemOnCat: {e:?}")));
        }
        // RopeOnLadyKeli's rope on Lady Keli (super::prince_ali_rescue).
        if f.value::<prince_ali_rescue::RopeListener>().is_some() {
            let player = self.player_of(p).map_err(lerr)?;
            return self
                .0
                .par_rope(&player)
                .map_err(|e| listeners::Error::Binding(format!("RopeOnLadyKeli: {e:?}")));
        }
        // MysteriousRuinListener's talisman on the ruins (super::runecrafting).
        if f.value::<runecrafting::RuinUse>().is_some() {
            return self.0.ruin_use(p, used, with).map_err(lerr);
        }
        // TalismanEnchantingListener's talisman, tiara or staff on an altar.
        if let Some(enchant) = f.value::<runecrafting::EnchantUse>() {
            let altar = enchant.0;
            return self.0.enchant_use(altar, p, used).map_err(lerr);
        }
        // The installed content use-with lambdas (everyday).
        match self.0.content_use(&f, p, used, with) {
            Some(result) => result.map_err(lerr),
            None => lrefused("a content use-with listener this world did not register"),
        }
    }
    fn predicate(&mut self, _: Function, _: i32, _: i32) -> listeners::Result<bool> {
        lrefused("content use-with predicates")
    }
    fn id(&mut self, n: &Node) -> listeners::Result<i32> {
        Base::id(self, n).map_err(lerr)
    }
    fn is_player(&self, n: &Node) -> bool {
        matches!(n, Node::Player(_))
    }
    fn zone(&mut self, p: &Node) -> listeners::Result<Node> {
        Ok(p.clone())
    }
    fn zone_on(&mut self, z: Node, n: &Node, text: Text, _: i32) -> listeners::Result<bool> {
        // player.zoneMonitor.interact(node, option): the region zones the
        // player is in (none of the installed zones takes an entity option
        // but the wilderness' and the multiway zone's own checks).
        let p = self.player_of(&z).map_err(lerr)?;
        let monitor = self.0.monitor(&p.0);
        let target = match n {
            Node::Npc(h) | Node::Player(h) => h.clone(),
            // A scenery: of the six installed zones (ZoneBuilder.startup's)
            // only WildernessZone and DarkZone override interact, the first
            // for a Revenant NPC and the second for an Item, so every one
            // answers false.
            // The recorded content zones (super::content_zones) for
            // InteractionListeners' arrival: a scenery listener runs only
            // after them.
            Node::Scenery(object) => {
                let location = self
                    .0
                    .inner
                    .state
                    .node_location(p.node())
                    .map_err(lerr)?
                    .ok_or(listeners::Error::Null)?;
                let option = String::from_utf16_lossy(&text);
                let live = &mut *self.0;
                return super::content_zones::scenery_interact(
                    &mut live.walk,
                    &mut live.inner.not_ported,
                    &location,
                    object,
                    &option,
                    None,
                )
                .map_err(listeners::Error::Binding);
            }
            // A ground item: the recorded zones, the installed ones read
            // there too (DarkZone's light-source branch; the monitor's
            // zones host has no option name to give it).
            Node::Ground(g) => {
                let (id, name) = {
                    let item = g.read().item.clone();
                    let item = item.read();
                    (item.id(), item.name.clone())
                };
                let target = super::content_zones::Target {
                    id,
                    wrapper: None,
                    name: name.as_deref(),
                };
                return self.content_zones(
                    &p,
                    super::content_zones::Kind::Ground,
                    &target,
                    &text,
                    false,
                );
            }
            // An inventory item is not a zone target here: with no zone the
            // answer is false, and inside one the call is refused.
            _ if monitor.zones().is_empty() => return Ok(false),
            _ => {
                return lrefused(
                    "ZoneMonitor.interact for an item from a listener inside a region zone",
                );
            }
        };
        // The installed zones (ZoneBuilder.startup's) first, then the
        // recorded content zones (the original asks them all in the order
        // the player entered them; see docs/live-world-zones.md).
        if monitor
            .interact(self.0, Some(&target), Some(&()))
            .map_err(lerr)?
        {
            return Ok(true);
        }
        let (kind, id, name) = match n {
            Node::Npc(h) => {
                let id = listeners::Context::id(self, n)?;
                let name = self
                    .0
                    .inner
                    .npcs
                    .rows
                    .get(&h.node)
                    .and_then(|row| row.definition.read().name.clone());
                (super::content_zones::Kind::Npc, id, name)
            }
            // Node.getId() of a player is -1; getName() its username.
            _ => (
                super::content_zones::Kind::Player,
                -1,
                self.0
                    .inner
                    .players
                    .get(&target.node)
                    .map(|s| s.name.clone()),
            ),
        };
        let target = super::content_zones::Target {
            id,
            wrapper: None,
            name: name.as_deref(),
        };
        if let Node::Npc(h) = n
            && let Some(opened) = self.phasmatys_ghost(&p, h, &target, &text)?
        {
            return Ok(opened);
        }
        self.content_zones(&p, kind, &target, &text, true)
    }
    fn as_item(&mut self, n: &Node) -> listeners::Result<Node> {
        match n {
            Node::Item(_) | Node::Ground(_) => Ok(n.clone()),
            _ => Err(listeners::Error::Type),
        }
    }
    fn zone_use(&mut self, z: Node, _: &Node, _: &Node) -> listeners::Result<bool> {
        let p = self.player_of(&z).map_err(lerr)?;
        let monitor = self.0.monitor(&p.0);
        if monitor.zones().is_empty() {
            // ZoneMonitor.useWith with no zone: false.
            return Ok(false);
        }
        // None of the six installed zones (ZoneBuilder.startup's) overrides
        // handleUseWith, so each answers false. A zone that does needs the
        // inventory item as a canonical node first.
        self.0.inner.not_ported.default_answer(
            "ZoneMonitor.useWith inside a region zone (no installed region zone overrides handleUseWith: false)",
        );
        Ok(false)
    }
    fn location(&mut self, n: &Node) -> listeners::Result<Option<crate::world::doors::Location>> {
        match n {
            Node::Npc(h) | Node::Player(h) => {
                self.0.inner.state.node_location(h.node).map_err(lerr)
            }
            Node::Scenery(s) => Ok(Some(s.read().location.clone())),
            // A GroundItem's own location (FiremakingListener's ground
            // registrations walk to it).
            Node::Ground(g) => Ok(g.read().location.clone()),
            _ => lrefused("the location of an item in listeners"),
        }
    }
    fn face(
        &mut self,
        p: &Node,
        l: Option<crate::world::doors::Location>,
    ) -> listeners::Result<()> {
        // player.faceLocation(node.location).
        let p = self.player_of(p).map_err(lerr)?;
        let masks = self.0.inner.canonical(&p).player.masks();
        masks.face_location(l).map_err(lerr)?;
        Ok(())
    }
}

// ---------------------------------------------------- the live world's calls

impl Live {
    /// DropListener and EquipHandler's `defineListeners`, at start-up.
    pub fn define_item_listeners(&mut self) -> Result<()> {
        drop::define(&mut Ctx(self))?;
        equip::define(&mut Ctx(self))?;
        // AttackListener.defineListeners: flagInstant(), then
        // on(IntType.NPC, "attack").
        let registry = self.item_actions.listeners.clone();
        registry
            .instant_classes
            .write()
            .insert(ATTACK_LISTENER.to_owned());
        let function = Function::new(FunctionKind::On, ATTACK_LISTENER, AttackListener);
        registry
            .add_generics(&Ctx(self), &[text("attack")], Kind::Npc.ordinal(), function)
            .map_err(err)?;
        // GraveController.defineListeners: read, bless, repair, demolish.
        let ids = crate::world::player_death::GraveType::ids();
        for (option, name) in super::graves::GraveOption::ALL {
            let function = Function::new(FunctionKind::On, GRAVE_CONTROLLER, GraveListener(option));
            registry
                .add_ids(
                    &Ctx(self),
                    &ids,
                    Kind::Npc.ordinal(),
                    &[text(name)],
                    function,
                )
                .map_err(err)?;
        }
        Ok(())
    }
    /// The routed packet handlers of `world::packet_handlers`.
    pub fn item_packet(&mut self, player: &P, action: &ClientAction) -> Result<()> {
        let node = Node::Player(player.0.clone());
        let mut ctx = Ctx(self);
        if let Some(a) = actions::ItemAction::from_action(action) {
            return actions::item_action(&mut ctx, &node, a);
        }
        if let Some(a) = actions::NpcAction::from_action(action) {
            return actions::npc_action(&mut ctx, &node, a);
        }
        if let Some(a) = actions::PlayerAction::from_action(action) {
            return actions::player_action(&mut ctx, &node, a);
        }
        match *action {
            ClientAction::ItemExamine { id } => examine::item_examine(&mut ctx, &node, id),
            ClientAction::NpcExamine { id } => examine::npc_examine(&mut ctx, &node, id),
            ClientAction::SceneryExamine { id } => examine::scenery_examine(&mut ctx, &node, id),
            ClientAction::TrackFinished { .. } => examine::track_finished(&mut ctx, &node),
            _ => refused("a packet these handlers do not take"),
        }
    }
    /// `EquipHandler.unequip(player, slot, itemId)`: for the equipment tab's
    /// button (content, not installed here) to call.
    pub fn unequip(&mut self, player: &P, slot: i32, item_id: i32) -> Result<()> {
        let node = Node::Player(player.0.clone());
        equip::unequip(&mut Ctx(self), &node, slot, item_id)
    }
    /// An `InteractPlugin$1` pulse's body, if this world submitted it.
    pub fn item_pulse(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let at = self
            .item_actions
            .pulses
            .iter()
            .position(|(h, _)| h.same(pulse))?;
        let (_, task) = self.item_actions.pulses.remove(at);
        Some(item_option::pulse(&mut Ctx(self), &task))
    }
    /// The drop scripts due for a player at its tick (the script queue's
    /// SOFT entries this world queues).
    pub fn run_drop_scripts(&mut self, player: &P) -> Result<()> {
        let ticks = self.inner.ticks;
        let mut due = Vec::new();
        self.item_actions.drops.retain(|(at, script)| {
            let mine = matches!(&script.player, Node::Player(h) if h.node == player.node());
            if mine && *at <= ticks {
                due.push(script.clone());
                false
            } else {
                true
            }
        });
        for script in due {
            drop::script(&mut Ctx(self), &script)?;
        }
        Ok(())
    }
}

/// `ItemDefinition.hasRequirement(player, wield, message)`.
pub fn has_requirement(
    inner: &mut super::inner::Inner,
    p: &P,
    definition: &Definition,
    wield: bool,
    message: bool,
) -> std::result::Result<bool, String> {
    // world::packet_handlers::requirement (fixtures/wield-requirements).
    let configuration = definition.read().handlers.get("requirements").cloned();
    let levels = inner
        .with_profile(p, |profile| profile.skills.static_levels)
        .map_err(|e| format!("{e:?}"))?;
    let mut messages = Vec::new();
    let result = crate::world::packet_handlers::requirement::has_requirement(
        configuration.as_ref(),
        |skill| levels.get(skill).copied().ok_or(Error::Index(None)),
        wield,
        message,
        |text| {
            messages.push(text.to_owned());
            Ok(())
        },
        lowercase_root,
    )
    .map_err(|e| format!("{e:?}"))?;
    for text in messages {
        inner.message(p, &text).map_err(|e| format!("{e:?}"))?;
    }
    Ok(result)
}

impl Live {
    /// `InteractionListeners.run(id, GROUNDITEM, option, player, node)` of
    /// an `on` listener, deferred from a ground item option packet
    /// (super::ground_items): the walk to the item and, at the arrival, the
    /// lambda.
    pub fn ground_listener_run(
        &mut self,
        player: NodeHandle,
        id: i32,
        option: &[u16],
        item: crate::world::ground_item::Handle,
    ) -> Result<()> {
        let registry = self.item_actions.listeners.clone();
        registry
            .run(
                &mut Ctx(self),
                id,
                Kind::GroundItem,
                option,
                Node::Player(player),
                Node::Ground(item),
            )
            .map(|_| ())
            .map_err(err)
    }
    /// `InteractionListeners.run(id, ITEM, option, player, item)` called by
    /// content (IOUNoteDialogueFile reading the combination): an item
    /// listener runs at once; whether one was found.
    pub fn item_listener_run(
        &mut self,
        player: NodeHandle,
        id: i32,
        option: &[u16],
        item: ItemHandle,
    ) -> Result<bool> {
        let registry = self.item_actions.listeners.clone();
        registry
            .run(
                &mut Ctx(self),
                id,
                Kind::Item,
                option,
                Node::Player(player),
                Node::Item(item),
            )
            .map_err(err)
    }
    /// `InteractionListeners.run(id, SCENERY, option, player, node)` of an
    /// `on` listener, deferred from a scenery option packet
    /// (super::scenery): the walk to the object and, at the arrival, the
    /// lambda.
    pub fn scenery_listener_run(
        &mut self,
        player: NodeHandle,
        id: i32,
        option: &[u16],
        object: crate::world::doors::Handle,
    ) -> Result<()> {
        let registry = self.item_actions.listeners.clone();
        registry
            .run(
                &mut Ctx(self),
                id,
                Kind::Scenery,
                option,
                Node::Player(player),
                Node::Scenery(object),
            )
            .map(|_| ())
            .map_err(err)
    }
}
