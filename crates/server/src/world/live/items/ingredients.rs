//! Raw ingredients in the live world (`world::ingredients`, corpus
//! `fixtures/ingredients`): SoftclayPlugin's `UseWithHandler`
//! registrations on the three waters (ITEM_TYPE, reached through
//! `UseWithHandler.run`'s item-on-item pulse, super::use_with) with its
//! ONE_OPTION skill dialogue (`dialogue_dsl::skill`) and its `Pulse(2,
//! player)` on the player's pulse manager; FieldPickingPlugin on the
//! plants' "option:pick" and the budding branch's "option:take-cutting"
//! with its `Pulse(1, player)` on the world pulser; and MillingListener's
//! two `defineInteraction` scripts (the hopper controls and the flour bins,
//! installed with the player's script processor as the gathering
//! listeners' are, super::super::scripts) and its two `onUseWith` lambdas.
//!
//! `Gatherer` is the library's `Host` over the live world: the canonical
//! inventory and equipment, item names, messages, the synth sound, varps,
//! the attribute store, the Lumbridge diary, the region, the tick count,
//! the scenery node (`active`, `charge`), `Scenery.transform` and
//! `SceneryBuilder.replace` over the cache scene, the interaction lock,
//! the animator, the ResourceProducedEvent (super::super::events), the
//! manual poison hit and `RandomFunction.RANDOM`. The binding has no JVM
//! corpus.
use super::{super::host::Live, Ctx, Node, P, everyday::Everyday};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    pulses,
    world::{
        action_locks,
        animation::Animation,
        combat_pulse::{self as cp, impact},
        dialogue::{self as d, NodeHandle},
        dialogue_dsl::skill::{Handler, HandlerBody, SkillDialogue},
        doors,
        ingredients::{self as ing, ClayEvent, ClayPulse, Error, Host, Mill, PickPulse, Result},
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::{
            Container as Held,
            use_with::{Event, HandlerData, ITEM_TYPE},
        },
        player_managers::diary,
        scenery::{self as builder, ReplaceMode},
    },
};
use rs09_protocol::game::updates;

/// SoftclayPlugin's handler id in this world (`UseWithHandler.handle`,
/// super::milking's `use_handler_handle`).
pub const SOFTCLAY_HANDLER: usize = 36;

/// The FieldPickingPlugin object on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct PickingPlugin;
impl option_handler::NativeOptionHandler for PickingPlugin {}

/// One of MillingListener's `onUseWith` lambdas.
#[derive(Clone, Copy, Debug)]
pub struct MillUse(pub Mill);
impl crate::world::component_objects::NativeObject for MillUse {}

/// The running pulses of this binding.
#[derive(Default)]
pub struct IngredientsWorld {
    clay: Vec<(pulses::Handle, usize, ClayPulse)>,
    picks: Vec<(pulses::Handle, usize, PickPulse<doors::Handle>)>,
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// `world::ingredients`' host over the live world, for one player.
struct Gatherer<'a> {
    live: &'a mut Live,
    p: P,
}
impl Gatherer<'_> {
    fn player(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
}

impl Host for Gatherer<'_> {
    type Scenery = doors::Handle;

    fn amount(&mut self, id: i32) -> Result<i32> {
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().amount(Some(&item)))
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().contains(id, amount))
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.player();
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(&self.p);
        removed.map_err(fail)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.player();
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, amount);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.player();
        let item = Everyday(Ctx(self.live)).native(id, amount);
        let inventory = Ctx(self.live)
            .container(&node, Held::Inventory)
            .map_err(fail)?;
        inventory.has_space_for(Some(&item)).map_err(fail)
    }
    fn free_slot(&mut self) -> Result<i32> {
        let node = self.player();
        let inventory = Ctx(self.live)
            .container(&node, Held::Inventory)
            .map_err(fail)?;
        Ok(inventory.free_slot())
    }
    fn equipment_get(&mut self, slot: i32) -> Result<Option<i32>> {
        let node = self.player();
        let equipment = Ctx(self.live)
            .container(&node, Held::Equipment)
            .map_err(fail)?;
        Ok(equipment.get(slot).map(|item| item.read().id()))
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        Ok(self.live.inner.items.for_id(id).read().name.clone())
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(fail)
    }
    fn audio(&mut self, id: i32, delay: i32, loops: i32) -> Result<()> {
        self.live
            .inner
            .queue_native(&self.p, updates::synth_sound(id, loops, delay));
        Ok(())
    }
    fn varp(&mut self, index: i32, value: i32, save: bool) -> Result<()> {
        let set = self.live.inner.variables(&self.p, |ctx, owner| {
            crate::player::variables::set_varp(ctx, Some(owner), index, value, save)
        });
        self.live.inner.drain(&self.p);
        set.map_err(fail)
    }
    fn attribute(&mut self, key: &str, default: i32) -> Result<i32> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        // A value of another type is the cast's exception.
        attributes
            .integer(key, default)
            .map_err(|_| Error::Binding(format!("attribute {key} is not an integer")))
    }
    fn set_attribute(&mut self, key: &str, value: i32) -> Result<()> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes.set_integer(key, value);
        Ok(())
    }
    fn has_completed_task(&mut self, kind: i32, level: i32, index: i32) -> Result<bool> {
        let p = self.p.clone();
        super::super::subclasses::with_diaries(self.live, &p, |h, owner| {
            diary::has_completed_task(h, owner, Some(kind as usize), level, index)
        })
        .map_err(fail)
    }
    fn finish_task(&mut self, kind: i32, level: i32, index: i32) -> Result<()> {
        let p = self.p.clone();
        let finished = super::super::subclasses::with_diaries(self.live, &p, |h, owner| {
            diary::finish_task(h, owner, owner, Some(kind as usize), level, index)
        });
        self.live.inner.drain(&self.p);
        finished.map_err(fail)
    }
    fn region_id(&mut self) -> Result<i32> {
        let at = self
            .live
            .inner
            .state
            .node_location(self.p.node())
            .map_err(fail)?
            .ok_or(Error::Null)?;
        Ok(super::super::walk::region_id(&at))
    }
    fn open_clay_dialogue(&mut self, event: ClayEvent) -> Result<()> {
        let items = vec![Everyday(Ctx(self.live)).native(ing::SOFT_CLAY, 1)];
        let handler = Handler::new(
            self.p.0.clone(),
            Some(SkillDialogue::OneOption),
            items,
            ClayHandler { event },
        );
        let opened = handler.open(self.live);
        self.live.inner.drain(&self.p);
        opened.map_err(fail)
    }
    fn run_clay_pulse(&mut self, pulse: ClayPulse) -> Result<()> {
        let p = self.p.clone();
        self.live.run_clay_pulse(&p, pulse)
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn scenery_id(&mut self, node: &doors::Handle) -> i32 {
        node.read().id
    }
    fn is_active(&mut self, node: &doors::Handle) -> Result<bool> {
        Ok(node.read().active)
    }
    fn set_active(&mut self, node: &doors::Handle, active: bool) -> Result<()> {
        node.write().active = active;
        Ok(())
    }
    fn charge(&mut self, node: &doors::Handle) -> Result<i32> {
        Ok(node.read().charge)
    }
    fn set_charge(&mut self, node: &doors::Handle, charge: i32) -> Result<()> {
        node.write().charge = charge;
        Ok(())
    }
    fn transform(&mut self, node: &doors::Handle, id: i32) -> Result<doors::Handle> {
        // `node.transform(id)`: the id at the node's location, with its
        // type and rotation.
        let (location, shape, rotation) = {
            let node = node.read();
            (node.location.clone(), node.shape, node.rotation)
        };
        let walk = &mut self.live.walk;
        crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            location,
            shape,
            rotation,
            false,
        )
        .map_err(fail)
    }
    fn replace(
        &mut self,
        remove: &doors::Handle,
        construct: &doors::Handle,
        ticks: Option<i32>,
    ) -> Result<()> {
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        // `replace(remove, construct)` is `replace(remove, construct, true,
        // false)`; the three-argument one restores after the ticks.
        let mode = match ticks {
            None => ReplaceMode::default(),
            Some(ticks) => ReplaceMode::Temporary { clip: true, ticks },
        };
        builder::replace(&mut world, Some(remove), Some(construct), mode)
            .map(|_| ())
            .map_err(fail)
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&self.p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn player_animate(&mut self, id: i32) -> Result<()> {
        self.animate(id)
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.live
            .entity_visualize(&self.p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn resource_produced(&mut self, id: i32, amount: i32, _: &doors::Handle) -> Result<()> {
        let p = self.p.0.clone();
        self.live
            .entity_event(
                &p,
                super::super::events::LiveEvent::ResourceProduced { item: id, amount },
            )
            .map_err(fail)
    }
    fn poison_hit(&mut self, hit: i32) -> Result<()> {
        let kind = Some(cp::HitsplatType::Poison);
        impact::manual_hit(self.live, &self.p, Some(&self.p), hit, kind)
            .map(|_| ())
            .map_err(fail)
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        let drawn = self.live.inner.generators.shared_next_int(bound);
        drawn.ok_or_else(|| fail("RandomFunction.RANDOM.nextInt"))
    }
    fn submit_pick(&mut self, pulse: PickPulse<doors::Handle>) -> Result<()> {
        // `GameWorld.getPulser().submit(new Pulse(1, player) {..})`.
        let handle = Shared::new(pulses::Pulse::new(
            PickPulse::<doors::Handle>::DELAY,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            ing::PICKING_PULSE_CLASS.into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let owner = self.p.node();
        let picks = &mut self.live.round.ingredients.picks;
        picks.retain(|(h, ..)| h.read().running);
        picks.push((handle, owner, pulse));
        Ok(())
    }
}

/// SoftclayPlugin's anonymous SkillDialogueHandler: the event it captured.
struct ClayHandler {
    event: ClayEvent,
}
fn dialogue_error(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::Binding(text) => d::Error::Binding(text),
    }
}
fn gatherer<'a>(live: &'a mut Live, player: &NodeHandle) -> d::Result<Gatherer<'a>> {
    if !live.inner.players.contains_key(&player.node) {
        return Err(d::Error::Cast);
    }
    Ok(Gatherer {
        live,
        p: P(player.clone()),
    })
}
impl HandlerBody<Live> for ClayHandler {
    fn create(
        &self,
        host: &mut Live,
        handler: &Handler<Live>,
        amount: i32,
        _index: i32,
    ) -> d::Result<()> {
        let mut host = gatherer(host, handler.player())?;
        ing::softclay_dialogue_create(&mut host, self.event, amount).map_err(dialogue_error)
    }
    fn get_all(&self, host: &mut Live, handler: &Handler<Live>, _index: i32) -> d::Result<i32> {
        let mut host = gatherer(host, handler.player())?;
        ing::softclay_dialogue_get_all(&mut host).map_err(dialogue_error)
    }
}

impl Live {
    /// `SoftclayPlugin.newInstance(null)` and
    /// `FieldPickingPlugin.newInstance(null)`, each if the class scan names
    /// it.
    pub fn install_ingredients(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if scanned.contains(&ing::SOFTCLAY_CLASS) {
            let handler = Shared::new(HandlerData {
                name: "SoftclayPlugin".into(),
                allowed_nodes: Some(vec![ing::CLAY]),
                dynamic: false,
                handler: SOFTCLAY_HANDLER,
            });
            for (water, _) in ing::WATERS {
                self.item_actions
                    .use_handlers
                    .add_handler(water, ITEM_TYPE, &handler);
            }
        }
        if scanned.contains(&ing::PICKING_CLASS) {
            let plugin = option_handler::Handler::new(ing::PICKING_CLASS, PickingPlugin);
            for (id, key) in ing::picking_options() {
                let definition = self.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers
                    .write()
                    .insert(key.to_owned(), Property::OptionHandler(plugin.clone()));
            }
        }
        Ok(())
    }

    /// `MillingListener.defineListeners()`, if scan.contentInterfaces names
    /// the class: the two interactions as metadata (their own map) and the
    /// two use-with lambdas, in the source's order.
    pub fn define_milling_listener(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&ing::MILLING_CLASS) {
            return Ok(());
        }
        let registry = self.item_actions.listeners.clone();
        for (mill, ids, options, persist, distance) in ing::MILL_INTERACTIONS {
            let options: Vec<Vec<u16>> =
                options.iter().map(|o| o.encode_utf16().collect()).collect();
            registry.add_metadata(
                &super::super::global::RootCasing,
                ids,
                listeners::Kind::Scenery,
                &options,
                Shared::new(listeners::Metadata {
                    function: super::super::scripts::Interaction::Milling(mill).function(),
                    distance,
                    persist,
                }),
            );
        }
        let scenery = listeners::Kind::Scenery.ordinal();
        for (mill, used, with) in ing::MILL_USES {
            let function = Function::new(FunctionKind::UseWith, mill.class(), MillUse(mill));
            let added = if used.len() == 1 {
                // onUseWith(type, used: Int, vararg with).
                registry.add_use_ids(scenery, used[0], with, function)
            } else {
                // onUseWith(type, used: IntArray, vararg with).
                registry.add_use_arrays(scenery, used, with, function)
            };
            added.map_err(|e| format!("{}: {e:?}", ing::MILLING_CLASS))?;
        }
        Ok(())
    }

    /// `SoftclayPlugin.handle(event)`.
    pub fn softclay_handle(&mut self, player: &P, event: &Event<Node>) -> Result<bool> {
        // `event.getUsedItem()` and `event.getBaseItem()`: null when the
        // node is not an item.
        let id = |node: &Node| match node {
            Node::Item(item) => Some(item.read().id()),
            _ => None,
        };
        let event = ClayEvent {
            used: id(&event.used),
            with: id(&event.with),
        };
        let mut host = Gatherer {
            live: self,
            p: player.clone(),
        };
        let result = ing::softclay_handle(&mut host, event);
        self.inner.drain(player);
        result
    }

    /// `FieldPickingPlugin.handle(player, node, option)`.
    pub fn picking_handle(&mut self, player: &P, plant: &doors::Handle) -> Result<bool> {
        let mut host = Gatherer {
            live: self,
            p: player.clone(),
        };
        let result = ing::pick(&mut host, plant);
        self.inner.drain(player);
        result
    }

    /// One of MillingListener's handlers: an interaction script's
    /// execution (`target` the scenery) or a use-with lambda (`used` the
    /// item).
    pub fn milling_handle(&mut self, player: &P, mill: Mill, used: Option<i32>) -> Result<bool> {
        let mut host = Gatherer {
            live: self,
            p: player.clone(),
        };
        let result = ing::mill(&mut host, mill, used);
        self.inner.drain(player);
        result
    }

    /// A MillingListener use-with lambda (super::super::items' `invoke_use`).
    pub fn milling_use(&mut self, mill: Mill, player: &Node, used: &Node) -> Result<bool> {
        let Node::Player(player) = player else {
            return Err(fail("a milling use-with by a node that is not a player"));
        };
        let Node::Item(item) = used else {
            return Err(Error::Null);
        };
        let used = item.read().id();
        self.milling_handle(&P(player.clone()), mill, Some(used))
    }

    /// `player.getPulseManager().run(new Pulse(2, player) {..})`.
    fn run_clay_pulse(&mut self, p: &P, pulse: ClayPulse) -> Result<()> {
        self.round
            .ingredients
            .clay
            .retain(|(handle, ..)| handle.read().running);
        let handle = Shared::new(pulses::Pulse::new(
            ClayPulse::DELAY,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            ing::SOFTCLAY_PULSE_CLASS.into(),
        ));
        // `start()` only sets running.
        let submitted = self
            .run_content_pulse(p, handle.clone(), |_| true)
            .map_err(fail)?;
        if submitted {
            self.walk.stopping_pulses.push(handle.clone());
            self.round.ingredients.clay.push((handle, p.node(), pulse));
        }
        Ok(())
    }

    /// A pulse of this binding by identity: `Some` with whether the runner
    /// drops it.
    pub fn ingredients_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        if let Some(at) = self
            .round
            .ingredients
            .clay
            .iter()
            .position(|(h, ..)| h.same(pulse))
        {
            let (handle, owner, mut task) = self.round.ingredients.clay.remove(at);
            let Some(p) = self.pulse_owner(&handle, owner) else {
                return Some(Ok(true));
            };
            let mut host = Gatherer {
                live: self,
                p: p.clone(),
            };
            let result = task.pulse(&mut host);
            self.inner.drain(&p);
            match result {
                Ok(false) => self.round.ingredients.clay.push((handle, owner, task)),
                _ => pulses::stop_base(&handle),
            }
            return Some(result);
        }
        let at = self
            .round
            .ingredients
            .picks
            .iter()
            .position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, task) = self.round.ingredients.picks.remove(at);
        let Some(p) = self.pulse_owner(&handle, owner) else {
            return Some(Ok(true));
        };
        let mut host = Gatherer {
            live: self,
            p: p.clone(),
        };
        let result = task.pulse(&mut host);
        self.inner.drain(&p);
        pulses::stop_base(&handle);
        Some(result)
    }

    /// `Pulse.hasInactiveNode()` of a pulse checking its player: the
    /// player, or `None` (the pulse stopped) when the player left or is
    /// not active.
    fn pulse_owner(&mut self, handle: &pulses::Handle, owner: usize) -> Option<P> {
        if !self.inner.players.contains_key(&owner) || !self.inner.node_active(owner) {
            pulses::stop_base(handle);
            return None;
        }
        match self.inner.state.retain_node(owner) {
            Ok(h) => Some(P(h)),
            Err(_) => {
                pulses::stop_base(handle);
                None
            }
        }
    }
}
