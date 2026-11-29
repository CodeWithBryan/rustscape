//! Light sources and snelms in the live world (`world::crafting_lights`,
//! whose library has the JVM corpus `fixtures/crafting-lights`; this
//! binding has none): LanternCrafting, LightSourceLighter and
//! SnelmCraftPlugin in `UseWithHandler.HANDLERS`, LightSourceExtinguisher as
//! the item definitions' "extinguish" option handler, and SnelmCraftPulse on
//! the player's pulse manager.
//!
//! Joined: the canonical inventory and equipment, the dynamic and static
//! levels, messages, the location and its region, the teleport location,
//! the dialogue interpreter and chatbox, the action locks, the experience,
//! the item definitions' names, the log, the animator and the entity event
//! hooks (`LitLightSourceEvent`). The snelm pulse keeps the event's shell
//! item and reads its slot when it runs. Not joined: a pulse does not
//! otherwise watch its shell.
use super::{
    super::{host::Live, now_millis},
    Ctx, Node, P,
    everyday::Everyday,
    woodcutting::{Bound, bind},
};
use crate::{
    definitions::{item::Shared, option_handler},
    inventory::item::Item as NativeItem,
    pulses,
    world::{
        animation::{Animation, Priority},
        combat_pulse, combat_swing,
        crafting_lights::{self as lights, Error, Host, Item, Result, SnelmPulse},
        dialogue as d,
        packet_handlers::use_with::{Event, HandlerData, ITEM_TYPE},
    },
};

/// The plugins' handler ids in this world (`UseWithHandler.handle`,
/// super::milking's `use_handler_handle`).
pub const LANTERN_HANDLER: usize = 17;
pub const LIGHTER_HANDLER: usize = 18;
pub const SNELM_HANDLER: usize = 19;
/// `LightSource`'s products in the enum's order
/// (`content.data.LightSource`), for `getActiveLightSource`.
const PRODUCTS: [i32; 10] = [33, 32, 594, 4531, 4524, 4539, 4550, 4702, 9065, 5013];

/// A use-with plugin's class, name, allowed nodes, handler id and keys.
type Plugin = (&'static str, &'static str, Vec<i32>, usize, Vec<i32>);

/// The LightSourceExtinguisher object on the item definitions.
#[derive(Clone, Copy, Debug)]
pub struct ExtinguishPlugin;
impl option_handler::NativeOptionHandler for ExtinguishPlugin {}

/// The state of these plugins in this world.
#[derive(Default)]
pub struct CraftingLightsWorld {
    /// The extinguisher (`this` of `newInstance`).
    pub plugin: Option<option_handler::Handle>,
    /// The used item of the event `SnelmCraftPlugin.handle` is running on.
    shell: Option<Node>,
    /// The snelm pulses with their player and their shell (`SkillPulse.node`,
    /// the event's item itself, whose slot a slot switch moves).
    pulses: Vec<(pulses::Handle, usize, SnelmPulse, Option<Node>)>,
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// `crafting_lights::Host` over the live world, for one player.
struct Crafter<'a> {
    live: &'a mut Live,
    p: P,
}
impl Crafter<'_> {
    fn node(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
    fn at(&mut self) -> Result<[i32; 3]> {
        let at = self
            .live
            .inner
            .state
            .node_location(self.p.node())
            .map_err(fail)?
            .ok_or(Error::Null)?;
        Ok(at.coordinates())
    }
}
impl Host for Crafter<'_> {
    fn remove(&mut self, item: Item) -> Result<bool> {
        let node = self.node();
        let mut everyday = Everyday(Ctx(self.live));
        let native = everyday.native(item.id, item.amount);
        let removed = everyday.remove_from_inventory(&node, &native);
        self.live.inner.drain(&self.p);
        removed.map_err(fail)
    }
    fn add(&mut self, id: i32) -> Result<()> {
        let node = self.node();
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, 1);
        self.live.inner.drain(&self.p);
        added.map(|_| ()).map_err(fail)
    }
    fn replace(&mut self, id: i32, slot: i32) -> Result<()> {
        let mut target = self.live.inner.canonical(&self.p).player.inventory();
        if !(0..target.capacity()).contains(&slot) {
            // The original's array index.
            return Err(Error::Index);
        }
        let item = Shared::new(NativeItem::new(id, 1, 1000, &self.live.inner.items));
        let canonical = self.live.inner.canonical(&self.p).player.clone();
        let inner = &mut self.live.inner;
        let replaced = canonical.apply(
            &mut inner.state,
            &mut inner.frames,
            now_millis,
            |_, defs, ctx| target.replace(Some(&item), slot, true, defs, ctx),
        );
        inner.drain(&self.p);
        replaced.map(|_| ()).map_err(fail)
    }
    fn level(&mut self, skill: i32) -> Result<i32> {
        combat_swing::Host::level(self.live, &self.p, skill).map_err(fail)
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        combat_swing::Host::static_level(self.live, &self.p, skill).map_err(fail)
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
    }
    fn api_send_message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
    }
    fn location(&mut self) -> Result<[i32; 3]> {
        self.at()
    }
    fn in_region(&mut self, region: i32) -> Result<bool> {
        // `regionId`: `x shr 6 shl 8 or (y shr 6)`.
        let [x, y, _] = self.at()?;
        Ok(((x >> 6) << 8 | (y >> 6)) == region)
    }
    fn within_distance(&mut self, [ox, oy, oz]: [i32; 3], dist: i32) -> Result<bool> {
        // The same plane and a Euclidean distance of at most `dist`.
        let [x, y, z] = self.at()?;
        let (dx, dy) = (i64::from(x - ox), i64::from(y - oy));
        Ok(z == oz && ((dx * dx + dy * dy) as f64).sqrt() <= f64::from(dist))
    }
    fn teleport(&mut self, [x, y, z]: [i32; 3]) -> Result<()> {
        // INSTANT: `entity.properties.teleportLocation = loc`.
        self.live
            .inner
            .state
            .actor(self.p.node())
            .map_err(fail)?
            .queue
            .state
            .write()
            .entity
            .teleport_location = Some(crate::world::doors::Location::new(x, y, z));
        Ok(())
    }
    fn close_dialogue(&mut self) -> Result<()> {
        // `player.dialogueInterpreter.close()`, then
        // `player.interfaceManager.closeChatbox()`.
        self.live.close_dialogue_of(&self.p).map_err(fail)?;
        let manager = self.live.inner.canonical(&self.p).player.manager();
        d::Host::close_chatbox(self.live, manager).map_err(fail)?;
        self.live.inner.drain(&self.p);
        Ok(())
    }
    fn dispatch_lit(&mut self, id: i32) -> Result<()> {
        // player.dispatch(LitLightSourceEvent(id)).
        let p = self.p.0.clone();
        self.live
            .entity_event(
                &p,
                super::super::events::LiveEvent::LitLightSource { light: id },
            )
            .map_err(fail)
    }
    fn active_light_name(&mut self) -> Result<Option<Option<String>>> {
        // `getActiveLightSource`: the first item of the inventory, then of
        // the equipment, that is a light source's product.
        let player = &self.live.inner.canonical(&self.p).player;
        for container in [player.inventory(), player.equipment()] {
            for slot in 0..container.capacity() {
                let Some(item) = container.get(slot) else {
                    continue;
                };
                let id = item.read().id();
                if PRODUCTS.contains(&id) {
                    // `product.name`: the product Item's definition name.
                    return Ok(Some(self.live.inner.items.for_id(id).read().name.clone()));
                }
            }
        }
        Ok(None)
    }
    fn log_warn(&mut self, message: &str) -> Result<()> {
        self.live.inner.log_line(format!(
            "{} {} {message}",
            lights::EXTINGUISHER_CLASS,
            "WARN"
        ));
        Ok(())
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        let p = self.p.0.clone();
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p).map_err(fail)?;
        locks
            .lock(ticks, state, &mut crate::world::action_locks::Clock)
            .map_err(fail)
    }
    fn add_experience(&mut self, xp: f64) -> Result<()> {
        let added =
            combat_pulse::Host::add_experience(self.live, &self.p, lights::CRAFTING, xp, true);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn run_pulse(&mut self, pulse: SnelmPulse) -> Result<()> {
        let p = self.p.clone();
        self.live.run_snelm_pulse(&p, pulse)
    }
    fn reset_animation(&mut self) -> Result<()> {
        self.live
            .entity_visualize(
                &self.p,
                Some(Animation::with(-1, 0, Some(Priority::High))),
                None,
            )
            .map_err(fail)
    }
}

/// An event's node as the plugins read it: an inventory item's id, amount
/// and slot.
fn event_item(node: &Node) -> Option<Item> {
    match node {
        Node::Item(item) => {
            let item = item.read();
            Some(Item {
                id: item.id(),
                amount: item.amount(),
                slot: item.index,
            })
        }
        _ => None,
    }
}

impl Live {
    /// The four plugins' `newInstance(null)`, each if the class scan names
    /// it.
    pub fn install_crafting_lights(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        // SnelmCraftPlugin adds each shell once for each of its two entries.
        let shells: Vec<i32> = lights::SNELMS
            .iter()
            .flat_map(|data| data.iter().map(|_| data[0]))
            .collect();
        let plugins: [Plugin; 3] = [
            (
                lights::LANTERN_CLASS,
                "LanternCrafting",
                lights::LANTERN_ALLOWED.to_vec(),
                LANTERN_HANDLER,
                lights::LANTERN_KEYS.to_vec(),
            ),
            (
                lights::LIGHTER_CLASS,
                "LightSourceLighter",
                lights::LIGHTER_ALLOWED.to_vec(),
                LIGHTER_HANDLER,
                lights::LIGHTER_KEYS.to_vec(),
            ),
            (
                lights::SNELM_CLASS,
                "SnelmCraftPlugin",
                vec![lights::CHISEL],
                SNELM_HANDLER,
                shells,
            ),
        ];
        for (class, name, allowed, id, keys) in plugins {
            if !scanned.contains(&class) {
                continue;
            }
            let handler = Shared::new(HandlerData {
                name: name.into(),
                allowed_nodes: Some(allowed),
                dynamic: false,
                handler: id,
            });
            for key in keys {
                self.item_actions
                    .use_handlers
                    .add_handler(key, ITEM_TYPE, &handler);
            }
        }
        if scanned.contains(&lights::EXTINGUISHER_CLASS) {
            let plugin = option_handler::Handler::new(lights::EXTINGUISHER_CLASS, ExtinguishPlugin);
            option_handler::set_option_handler(
                &self.walk.ground.options.defaults(),
                Some(lights::EXTINGUISH.into()),
                Some(plugin.clone()),
            );
            self.round.crafting_lights.plugin = Some(plugin);
        }
        Ok(())
    }

    /// LightSourceExtinguisher's handler object.
    pub fn is_extinguish_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<ExtinguishPlugin>().is_some()
    }

    /// The three use-with plugins' `handle(event)`.
    pub fn crafting_lights_handle(
        &mut self,
        handler: usize,
        player: &P,
        event: &Event<Node>,
    ) -> Bound<bool> {
        let (used, with) = (event_item(&event.used), event_item(&event.with));
        let mut host = Crafter {
            live: self,
            p: player.clone(),
        };
        let result = match handler {
            // `event.used.asItem()` and `event.usedWith.asItem()`: both are
            // items, the handlers are keyed by ITEM_TYPE.
            LANTERN_HANDLER => match used.zip(with) {
                Some(event) => lights::lantern_handle(&mut host, Some(event)),
                None => Err(Error::Cast),
            },
            LIGHTER_HANDLER => match used.zip(with) {
                Some(event) => lights::lighter_handle(&mut host, Some(event)),
                None => Err(Error::Cast),
            },
            _ => {
                host.live.round.crafting_lights.shell = Some(event.used.clone());
                let handled = lights::snelm_handle(&mut host, used);
                host.live.round.crafting_lights.shell = None;
                handled
            }
        };
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// `LightSourceExtinguisher.handle(player, item, "extinguish")`.
    pub fn extinguish_option(&mut self, player: &P, item: Item) -> Bound<bool> {
        let mut host = Crafter {
            live: self,
            p: player.clone(),
        };
        let result = lights::extinguish_handle(&mut host, Some(item));
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// `PulseManager.run(pulse)`: the constructor leaves the pulse stopped;
    /// `start()` runs it when its requirements hold.
    fn run_snelm_pulse(&mut self, p: &P, mut pulse: SnelmPulse) -> Result<()> {
        self.round
            .crafting_lights
            .pulses
            .retain(|(handle, ..)| handle.read().running);
        let shell = self.round.crafting_lights.shell.clone();
        // `Pulse(1, player, node)`: the shell is not watched (the module
        // comment); the player leaving stops the pulse.
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            lights::SNELM_PULSE_CLASS.into(),
        ));
        let mut started = Ok(());
        let submitted = self
            .run_content_pulse(p, handle.clone(), |live| {
                let mut host = Crafter { live, p: p.clone() };
                started = pulse.start(&mut host);
                started.is_ok() && pulse.running
            })
            .map_err(fail)?;
        if let Err(error) = started {
            // `start()` threw inside PulseManager.run: nothing is submitted.
            pulses::stop_base(&handle);
            return Err(error);
        }
        if submitted {
            self.walk.stopping_pulses.push(handle.clone());
            let pulses = &mut self.round.crafting_lights.pulses;
            pulses.push((handle, p.node(), pulse, shell));
        }
        Ok(())
    }

    /// A snelm pulse by identity: `Some` with whether the runner drops it.
    pub fn crafting_lights_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Bound<bool>> {
        let pulses = &mut self.round.crafting_lights.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task, shell) = pulses.remove(at);
        // `node.slot` is read from the shell when the pulse runs: a slot
        // switch since the submission moved it.
        if let (Some(node), Some(Node::Item(item))) = (task.node.as_mut(), shell.as_ref()) {
            node.slot = item.read().index;
        }
        if !self.inner.players.contains_key(&owner) {
            // The player left: the pulse ends.
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = Crafter { live: self, p };
        match task.pulse(&mut host) {
            Ok(false) => {
                let pulses = &mut self.round.crafting_lights.pulses;
                pulses.push((handle, owner, task, shell));
                Some(Ok(false))
            }
            finished => {
                // `Pulse.update()` stops a finished pulse: `SkillPulse.stop()`
                // resets the animation.
                let stopped = task.stop(&mut host);
                pulses::stop_base(&handle);
                Some(finished.and(stopped).map(|()| true).map_err(bind))
            }
        }
    }

    /// A snelm pulse a pulse manager stopped: `SkillPulse.stop()`.
    pub fn crafting_lights_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Option<Bound<()>> {
        let pulses = &mut self.round.crafting_lights.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (_, owner, mut task, _) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(()));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = Crafter { live: self, p };
        Some(task.stop(&mut host).map_err(bind))
    }
}
