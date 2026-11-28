//! Pottery in the live world (`world::crafting_pottery`, whose library has
//! the JVM corpus `fixtures/crafting-pottery`; this binding has none):
//! PotteryPlugin's `UseWithHandler` registrations on the four potter's
//! wheels, FireOvenPlugin on the four ovens' "fire" option, FireUseHandler's
//! registrations on the same ovens, the two FIVE_OPTION skill dialogues
//! (`dialogue_dsl::skill`) and PotteryPulse and FirePotteryPulse on the
//! player's pulse manager.
//!
//! Joined: the canonical inventory, the dynamic level, messages, the
//! experience, the item definitions' names, the location, the spun-bowl
//! attribute, the Varrock and Lumbridge diaries and the animator.
use super::{
    super::host::Live,
    Ctx, Node, P,
    everyday::Everyday,
    woodcutting::{Bound, bind},
};
use crate::{
    definitions::{item::Shared, option_handler},
    player::attributes::AttributeValue,
    pulses,
    world::{
        animation::{Animation, Priority},
        combat_pulse, combat_swing,
        crafting_pottery::{self as pottery, Dialogue, Error, Host, Pulse, Result},
        dialogue::{self as d, NodeHandle},
        dialogue_dsl::skill::{Handler, HandlerBody, SkillDialogue},
        packet_handlers::use_with::{Event, HandlerData, OBJECT_TYPE},
        player_managers::diary,
    },
};

/// PotteryPlugin's and FireUseHandler's handler ids in this world
/// (`UseWithHandler.handle`, super::milking's `use_handler_handle`).
pub const WHEEL_HANDLER: usize = 12;
pub const FIRE_HANDLER: usize = 13;

/// `MapDistance.RENDERING.distance`, `withinDistance(other)`'s default.
const RENDERING: i32 = 15;

/// The FireOvenPlugin object on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct OvenPlugin;
impl option_handler::NativeOptionHandler for OvenPlugin {}

/// The state of pottery in this world.
#[derive(Default)]
pub struct CraftingPotteryWorld {
    /// The pulses with their player.
    pulses: Vec<(pulses::Handle, usize, Pulse)>,
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn dialogue_error(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::Cast => d::Error::Cast,
        Error::Index => d::Error::Index,
        Error::Binding(text) => d::Error::Binding(text),
    }
}

/// `crafting_pottery::Host` over the live world, for one player. `used` is
/// the used item of the event whose `handle` is running.
struct Crafter<'a> {
    live: &'a mut Live,
    p: P,
    used: Option<i32>,
}
impl Crafter<'_> {
    fn node(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
}
impl Host for Crafter<'_> {
    fn open_dialogue(&mut self, dialogue: Dialogue, items: [i32; 5]) -> Result<()> {
        let items = items
            .iter()
            .map(|id| Everyday(Ctx(self.live)).native(*id, 1))
            .collect();
        let body = match dialogue {
            Dialogue::Spin => Body::Spin(self.used),
            Dialogue::Fire => Body::Fire,
        };
        let handler = Handler::new(
            self.p.0.clone(),
            Some(SkillDialogue::FiveOption),
            items,
            body,
        );
        let opened = handler.open(self.live);
        self.live.inner.drain(&self.p);
        opened.map_err(fail)
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().contains(id, amount))
    }
    fn amount(&mut self, id: i32) -> Result<i32> {
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().amount(Some(&item)))
    }
    fn remove(&mut self, id: i32) -> Result<bool> {
        let node = self.node();
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, 1);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(&self.p);
        removed.map_err(fail)
    }
    fn add(&mut self, id: i32) -> Result<()> {
        let node = self.node();
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, 1);
        self.live.inner.drain(&self.p);
        added.map(|_| ()).map_err(fail)
    }
    fn level(&mut self) -> Result<i32> {
        combat_swing::Host::level(self.live, &self.p, pottery::CRAFTING).map_err(fail)
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        // The Item's name is its definition's from when the enum was
        // initialised; the definitions do not change after boot.
        Ok(self.live.inner.items.for_id(id).read().name.clone())
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
    }
    fn add_experience(&mut self, xp: f64) -> Result<()> {
        let added =
            combat_pulse::Host::add_experience(self.live, &self.p, pottery::CRAFTING, xp, true);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn within_distance(&mut self, [ox, oy, oz]: [i32; 3]) -> Result<bool> {
        // `withinDistance(other)`: the same plane and a Euclidean distance
        // of at most the rendering distance.
        let at = self
            .live
            .inner
            .state
            .node_location(self.p.node())
            .map_err(fail)?
            .ok_or(Error::Null)?;
        let [x, y, z] = at.coordinates();
        let (dx, dy) = (i64::from(x - ox), i64::from(y - oy));
        Ok(z == oz && ((dx * dx + dy * dy) as f64).sqrt() <= f64::from(RENDERING))
    }
    fn set_spun_bowl(&mut self) -> Result<()> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes.set_value(pottery::SPUN_BOWL_SAVED, Some(AttributeValue::Bool(true)));
        Ok(())
    }
    fn spun_bowl(&mut self) -> Result<bool> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes
            .boolean(pottery::SPUN_BOWL, false)
            .map_err(|_| Error::Cast)
    }
    fn finish_task(&mut self, kind: i32, level: i32, index: i32) -> Result<()> {
        let p = self.p.clone();
        let finished = super::super::subclasses::with_diaries(self.live, &p, |h, owner| {
            diary::finish_task(h, owner, owner, Some(kind as usize), level, index)
        });
        self.live.inner.drain(&self.p);
        finished.map_err(fail)
    }
    fn run_pulse(&mut self, pulse: Pulse) -> Result<()> {
        let p = self.p.clone();
        self.live.run_pottery_pulse(&p, pulse)
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        // `Animation.create(id)` and `new Animation(id)`.
        self.live
            .entity_visualize(&self.p, Some(Animation::new(id)), None)
            .map_err(fail)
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

/// One of the two anonymous SkillDialogueHandlers: the wheel's, with the
/// event's used item, or the oven's.
enum Body {
    Spin(Option<i32>),
    Fire,
}
impl Body {
    fn parts(&self) -> (Dialogue, Option<i32>) {
        match self {
            Self::Spin(used) => (Dialogue::Spin, *used),
            Self::Fire => (Dialogue::Fire, None),
        }
    }
}
fn crafter<'a>(live: &'a mut Live, player: &NodeHandle) -> d::Result<Crafter<'a>> {
    if !live.inner.players.contains_key(&player.node) {
        return Err(d::Error::Cast);
    }
    Ok(Crafter {
        live,
        p: P(player.clone()),
        used: None,
    })
}
impl HandlerBody<Live> for Body {
    fn create(
        &self,
        host: &mut Live,
        handler: &Handler<Live>,
        amount: i32,
        index: i32,
    ) -> d::Result<()> {
        let (dialogue, used) = self.parts();
        let mut host = crafter(host, handler.player())?;
        pottery::create(&mut host, dialogue, used, amount, index).map_err(dialogue_error)
    }
    fn get_all(&self, host: &mut Live, handler: &Handler<Live>, index: i32) -> d::Result<i32> {
        let (dialogue, _) = self.parts();
        let mut host = crafter(host, handler.player())?;
        pottery::get_all(&mut host, dialogue, index).map_err(dialogue_error)
    }
}

impl Live {
    /// `PotteryPlugin.newInstance(null)`, if the class scan names it: the
    /// FireOvenPlugin on the ovens' "fire" option, FireUseHandler on the
    /// ovens and the plugin itself on the wheels.
    pub fn install_crafting_pottery(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&pottery::PLUGIN_CLASS) {
            return Ok(());
        }
        let plugin = option_handler::Handler::new(pottery::OVEN_CLASS, OvenPlugin);
        for id in pottery::OVENS {
            let definition = self.walk.scene.definitions.for_id(id);
            let handlers = definition.read().handlers.clone();
            handlers.write().insert(
                "option:fire".to_owned(),
                crate::definitions::property::Property::OptionHandler(plugin.clone()),
            );
        }
        let fire = Shared::new(HandlerData {
            name: "FireUseHandler".into(),
            allowed_nodes: Some(pottery::UNFIRED.to_vec()),
            dynamic: false,
            handler: FIRE_HANDLER,
        });
        for id in pottery::OVENS {
            self.item_actions
                .use_handlers
                .add_handler(id, OBJECT_TYPE, &fire);
        }
        let wheel = Shared::new(HandlerData {
            name: "PotteryPlugin".into(),
            allowed_nodes: Some(vec![pottery::SOFT_CLAY]),
            dynamic: false,
            handler: WHEEL_HANDLER,
        });
        for id in pottery::WHEELS {
            self.item_actions
                .use_handlers
                .add_handler(id, OBJECT_TYPE, &wheel);
        }
        Ok(())
    }

    /// `PotteryPlugin.handle(event)`.
    pub fn pottery_wheel_handle(&mut self, player: &P, event: &Event<Node>) -> Bound<bool> {
        // `event.getUsedItem()`: null when what was used is not an item.
        let used = match &event.used {
            Node::Item(item) => Some(item.read().id()),
            _ => None,
        };
        let mut host = Crafter {
            live: self,
            p: player.clone(),
            used,
        };
        let result = pottery::wheel_handle(&mut host);
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// `FireOvenPlugin.handle(player, node, option)` and
    /// `FireUseHandler.handle(event)`.
    pub fn pottery_oven_handle(&mut self, player: &P) -> Bound<bool> {
        let mut host = Crafter {
            live: self,
            p: player.clone(),
            used: None,
        };
        let result = pottery::oven_handle(&mut host);
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// `player.getPulseManager().run(pulse)`: `SkillPulse` is constructed
    /// stopped and its `start()` checks the requirements.
    fn run_pottery_pulse(&mut self, p: &P, mut pulse: Pulse) -> Result<()> {
        self.round
            .crafting_pottery
            .pulses
            .retain(|(handle, ..)| handle.read().running);
        let class = match pulse {
            Pulse::Spin(_) => pottery::SPIN_PULSE_CLASS,
            Pulse::Fire(_) => pottery::FIRE_PULSE_CLASS,
        };
        // `Pulse(1, player, node)`: the node is null or a loose Item, which
        // is always active; the player leaving stops the pulse.
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            class.into(),
        ));
        let mut started = Ok(());
        let submitted = self
            .run_content_pulse(p, handle.clone(), |live| {
                let mut host = Crafter {
                    live,
                    p: p.clone(),
                    used: None,
                };
                started = pulse.start(&mut host);
                started.is_ok() && pulse.running()
            })
            .map_err(fail)?;
        if let Err(error) = started {
            // `start()` threw inside PulseManager.run: nothing is submitted.
            pulses::stop_base(&handle);
            return Err(error);
        }
        if submitted {
            self.walk.stopping_pulses.push(handle.clone());
            let pulses = &mut self.round.crafting_pottery.pulses;
            pulses.push((handle, p.node(), pulse));
        }
        Ok(())
    }

    /// A pottery pulse by identity: `Some` with whether the runner drops it.
    pub fn crafting_pottery_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Bound<bool>> {
        let pulses = &mut self.round.crafting_pottery.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            // The player left: the pulse ends.
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = Crafter {
            live: self,
            p,
            used: None,
        };
        match task.pulse(&mut host) {
            Ok(false) => {
                let pulses = &mut self.round.crafting_pottery.pulses;
                pulses.push((handle, owner, task));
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

    /// A pottery pulse a pulse manager stopped: `SkillPulse.stop()`.
    pub fn crafting_pottery_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Option<Bound<()>> {
        let pulses = &mut self.round.crafting_pottery.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (_, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(()));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = Crafter {
            live: self,
            p,
            used: None,
        };
        Some(task.stop(&mut host).map_err(bind))
    }
}
