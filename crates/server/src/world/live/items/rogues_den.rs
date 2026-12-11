//! The Rogues' Den in the live world (`world::rogues_den`, corpus
//! `fixtures/rogues-den`): ThievingGuidePlugin on the wall safes' "crack"
//! (7236), the floor trap's "disarm" (7227) and the door's "open" (7256),
//! and its two anonymous pulses as world pulses of `GameWorld.Pulser`.
//!
//! `Cracker` is the library's `Host` over the live world, for the player
//! and the scenery of the option: the dynamic Thieving level, the
//! canonical inventory, the player's dialogue interpreter (Brian
//! O'Richard's line at the door), the lock, `player.animate`, the impact
//! handler's manual hit, the experience, `Scenery.transform` and
//! `SceneryBuilder.replace` over the cache scene, and the world's shared
//! generators for RandomFunction and `Collections.shuffle`.
use super::{super::host::Live, Ctx, Node, P, everyday::Everyday};
use crate::{
    definitions::{item::Shared, option_handler},
    pulses,
    world::{
        action_locks,
        animation::{Animation, Priority as AnimPriority},
        combat_pulse::{self as cp, impact},
        combat_swing,
        dialogue::FacialExpression,
        doors,
        drop_tables::random as rf,
        packet_handlers::Container as Held,
        rogues_den::{self as den, Error, Host, Priority, Pulse, Result},
        scenery::{self as builder, ReplaceMode},
    },
};

/// The ThievingGuidePlugin object on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct DenPlugin;
impl option_handler::NativeOptionHandler for DenPlugin {}

/// The running pulses, by their pulse object, with the player's node and
/// the safe the crack started on.
#[derive(Default)]
pub struct DenWorld {
    pub pulses: Vec<(pulses::Handle, usize, doors::Handle, Pulse)>,
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// `world::rogues_den`'s host over the live world.
struct Cracker<'a> {
    live: &'a mut Live,
    p: P,
    node: doors::Handle,
}
impl Cracker<'_> {
    fn player(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
}

impl Host for Cracker<'_> {
    fn message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
    }
    fn npc_dialogue(&mut self, npc: i32, lines: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(&self.p);
        let text = crate::world::content::java_plugin::lines(lines);
        interpreter
            .send_dialogues(
                self.live,
                npc,
                FacialExpression::or_unset(None),
                false,
                &text,
            )
            .map(|_| ())
            .map_err(fail)
    }
    fn level(&mut self) -> Result<i32> {
        combat_swing::Host::level(self.live, &self.p, den::THIEVING).map_err(fail)
    }
    fn free_slots(&mut self) -> Result<i32> {
        let node = self.player();
        let inventory = Ctx(self.live)
            .container(&node, Held::Inventory)
            .map_err(fail)?;
        Ok(inventory.free_slots())
    }
    fn has_stethoscope(&mut self) -> Result<bool> {
        let node = self.player();
        let inventory = Ctx(self.live)
            .container(&node, Held::Inventory)
            .map_err(fail)?;
        Ok(inventory.contains(den::STETHOSCOPE, 1))
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<bool> {
        // Container.add(item): `add(item, true, -1)`.
        let node = self.player();
        Everyday(Ctx(self.live))
            .add_to_inventory(&node, id, amount)
            .map_err(fail)
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&self.p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn animate(&mut self, id: i32, priority: Priority) -> Result<()> {
        let animation = match priority {
            Priority::Mid => Animation::new(id),
            Priority::High => Animation::with(id, 0, Some(AnimPriority::High)),
        };
        self.live
            .entity_visualize(&self.p, Some(animation), None)
            .map_err(fail)
    }
    fn manual_hit(&mut self, hit: i32) -> Result<()> {
        let kind = Some(cp::HitsplatType::Normal);
        impact::manual_hit(self.live, &self.p, Some(&self.p), hit, kind)
            .map(|_| ())
            .map_err(fail)
    }
    fn add_experience(&mut self, experience: f64) -> Result<()> {
        cp::Host::add_experience(self.live, &self.p, den::THIEVING, experience, true).map_err(fail)
    }
    fn replace(&mut self, id: i32, ticks: i32) -> Result<()> {
        // `object.transform(id)`: the id at the object's location, with its
        // type and rotation.
        let (location, shape, rotation) = {
            let node = self.node.read();
            (node.location.clone(), node.shape, node.rotation)
        };
        let walk = &mut self.live.walk;
        let cracked = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            location,
            shape,
            rotation,
            false,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        let mode = ReplaceMode::Temporary { clip: true, ticks };
        builder::replace(&mut world, Some(&self.node), Some(&cracked), mode)
            .map(|_| ())
            .map_err(fail)
    }
    fn submit(&mut self, pulse: Pulse) -> Result<()> {
        // `GameWorld.getPulser().submit(new Pulse(delay[, player]) {...})`.
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            pulse.class().into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let owner = self.p.node();
        let node = self.node.clone();
        self.live
            .round
            .rogues_den
            .pulses
            .push((handle, owner, node, pulse));
        Ok(())
    }
    fn random(&mut self, max_value: i32) -> Result<i32> {
        Ok(rf::random(&mut self.live.inner.generators, max_value))
    }
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32> {
        Ok(rf::random_range(&mut self.live.inner.generators, a, b))
    }
    fn shuffle_int(&mut self, bound: i32) -> Result<i32> {
        Ok(rf::Source::shuffle_int(
            &mut self.live.inner.generators,
            bound,
        ))
    }
}

impl Live {
    /// `ThievingGuidePlugin.newInstance(null)`, if the class scan names it.
    pub fn install_rogues_den(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&den::CLASS) {
            return Ok(());
        }
        let plugin = option_handler::Handler::new(den::CLASS, DenPlugin);
        for (id, key) in den::KEYS {
            let definition = self.walk.scene.definitions.for_id(id);
            let handlers = definition.read().handlers.clone();
            handlers.write().insert(
                key.to_owned(),
                crate::definitions::property::Property::OptionHandler(plugin.clone()),
            );
        }
        Ok(())
    }

    /// `ThievingGuidePlugin.handle(player, node, option)`.
    pub fn rogues_den_handle(
        &mut self,
        player: &P,
        node: &doors::Handle,
        option: &str,
    ) -> Result<bool> {
        let mut cracker = Cracker {
            live: self,
            p: player.clone(),
            node: node.clone(),
        };
        let handled = den::handle(&mut cracker, option);
        self.inner.drain(player);
        handled
    }

    /// A pulse of this binding by identity: `Some` with whether the runner
    /// drops it.
    pub fn rogues_den_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.round.rogues_den.pulses;
        let at = pulses.iter().position(|(h, _, _, _)| h.same(pulse))?;
        let (handle, owner, node, task) = pulses.remove(at);
        let present = self.inner.players.contains_key(&owner);
        // `Pulse.hasInactiveNode()` of the crack's `Pulse(3, player)`.
        if task.checks_player() && (!present || !self.inner.node_active(owner)) {
            pulses::stop_base(&handle);
            return Some(Ok(true));
        }
        if !present {
            // The reset pulse checks nothing, but its player is gone: there
            // is no one to animate.
            pulses::stop_base(&handle);
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(fail(e))),
        };
        let mut cracker = Cracker {
            live: self,
            p: p.clone(),
            node,
        };
        let result = task.pulse(&mut cracker);
        self.inner.drain(&p);
        pulses::stop_base(&handle);
        Some(result)
    }
}
