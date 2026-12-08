//! Kebbit tracking in the live world (`world::hunter::tracking`):
//! CommonKebbitEast's and PolarKebbitHunting's scenery option handlers
//! (HunterTracking.handle), their reward pulse on the world tick, and the
//! trails' varbits.
//!
//! Named deviations: the trail lists and indices ("hunter:tracking:*") are
//! kept in this world's tracking state, not the attribute maps (the
//! original's are not saved either); the reward pulses run with the hunter
//! catch pulses, after the world runner's other pulses, and a pulse whose
//! player left stops without its body (the original's runs on the offline
//! player); Kotlin's `Collection.random()` (the unseeded `Random.Default`)
//! draws the shared generator.
use super::{super::host::Live, Ctx, Node, P, everyday::Everyday};
use crate::world::{
    animation::Animation,
    combat_pulse as cp, combat_swing,
    hunter::{
        Error, Result,
        tracking::{self, Kind, Tracker, TrailDefinition},
    },
};
use crate::{
    definitions::{option_handler, property::Property},
    world::doors::Location,
};
use rs09_protocol::game::updates;
use std::collections::HashMap;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// A tracking plugin's handler object (the tracker's kind).
#[derive(Clone, Copy, Debug)]
pub struct TrackingPlugin(pub Kind);
impl option_handler::NativeOptionHandler for TrackingPlugin {}

/// The trackers and their per-player state in this world.
#[derive(Default)]
pub struct TrackingState {
    trackers: Vec<Tracker>,
    /// The trail lists by (player, attribute).
    trails: HashMap<(usize, String), Vec<TrailDefinition>>,
    /// The Integer attributes (the indices) by (player, attribute).
    ints: HashMap<(usize, String), i32>,
    /// The reward pulses: player, tracker, delay, updates so far, success.
    rewards: Vec<(usize, Kind, i32, i32, bool)>,
}

struct Track<'a> {
    live: &'a mut Live,
    kind: Kind,
}
impl Track<'_> {
    fn p(&mut self, node: usize) -> Result<P> {
        self.live.inner.state.retain_node(node).map(P).map_err(fail)
    }
    fn state(&mut self) -> &mut TrackingState {
        &mut self.live.walk.hunter.tracking
    }
}

impl tracking::Host for Track<'_> {
    type Player = usize;
    fn kotlin_random(&mut self, size: i32) -> Result<i32> {
        self.next_int(size)
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or(Error::Null)
    }
    fn trail(&mut self, p: &usize, key: &str) -> Result<Option<Vec<TrailDefinition>>> {
        Ok(self.state().trails.get(&(*p, key.to_owned())).cloned())
    }
    fn set_trail(&mut self, p: &usize, key: &str, trail: &[TrailDefinition]) -> Result<()> {
        self.state()
            .trails
            .insert((*p, key.to_owned()), trail.to_vec());
        Ok(())
    }
    fn sync_trail(&mut self, p: &usize, key: &str, trail: &[TrailDefinition]) -> Result<()> {
        self.set_trail(p, key, trail)
    }
    fn int_attribute(&mut self, p: &usize, key: &str, default: i32) -> Result<i32> {
        Ok(*self
            .state()
            .ints
            .get(&(*p, key.to_owned()))
            .unwrap_or(&default))
    }
    fn set_int_attribute(&mut self, p: &usize, key: &str, value: i32) -> Result<()> {
        self.state().ints.insert((*p, key.to_owned()), value);
        Ok(())
    }
    fn remove_attribute(&mut self, p: &usize, key: &str) -> Result<()> {
        let state = self.state();
        state.trails.remove(&(*p, key.to_owned()));
        state.ints.remove(&(*p, key.to_owned()));
        Ok(())
    }
    fn level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        let p = self.p(*p)?;
        combat_swing::Host::level(self.live, &p, skill).map_err(fail)
    }
    fn send_dialogue(&mut self, p: &usize, text: &str) -> Result<()> {
        // `dialogueInterpreter.sendDialogue(text)`: the one text is one line.
        let p = self.p(*p)?;
        let interpreter = self.live.interpreter_of(&p);
        let text: Vec<u16> = text.encode_utf16().collect();
        let line = crate::world::dialogue::line(&text);
        let sent = interpreter.send_dialogue(self.live, Some(&line));
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn log_warn(&mut self, class: &str, message: &str) -> Result<()> {
        self.live.inner.log_line(format!("{class} WARN {message}"));
        Ok(())
    }
    fn varp(&mut self, p: &usize, varp: i32) -> Result<i32> {
        let p = self.p(*p)?;
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::world::content_api::vars::get_varp(ctx, owner, varp)
            })
            .map_err(fail)
    }
    fn set_varp(&mut self, p: &usize, varp: i32, value: i32) -> Result<()> {
        let p = self.p(*p)?;
        let set = self
            .live
            .inner
            .variables(&p, |ctx, owner| {
                crate::world::content_api::vars::set_varp(ctx, owner, varp, value, false)
            })
            .map_err(fail);
        self.live.inner.drain(&p);
        set
    }
    fn set_varbit(&mut self, p: &usize, varbit: i32, value: i32) -> Result<()> {
        let p = self.p(*p)?;
        crate::world::login::Host::set_varbit(self.live, &p, varbit, value, false).map_err(fail)
    }
    fn equipment_contains(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let p = self.p(*p)?;
        Ok(self
            .live
            .inner
            .canonical(&p)
            .player
            .equipment()
            .contains(id, amount))
    }
    fn inventory_contains(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let p = self.p(*p)?;
        Ok(self
            .live
            .inner
            .canonical(&p)
            .player
            .inventory()
            .contains(id, amount))
    }
    fn lock(&mut self, p: &usize) -> Result<()> {
        let p = self.p(*p)?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock_forever(state, &mut crate::world::action_locks::Clock)
            .map_err(fail)
    }
    fn unlock(&mut self, p: &usize) -> Result<()> {
        let p = self.p(*p)?;
        self.live.inner.state.locks(&p.0).map_err(fail)?.unlock();
        Ok(())
    }
    fn animate(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(*p)?;
        let animator = self.live.inner.canonical(&p).animator.clone();
        let done = animator
            .animate(
                &mut self.live.walk.animations,
                Some(Animation::new(id)),
                None,
            )
            .map(|_| ())
            .map_err(fail);
        self.live.inner.drain(&p);
        done
    }
    fn audio(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .inner
            .queue_native(&p, updates::synth_sound(id, 1, 0));
        Ok(())
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(Animation::new(id).duration(&mut self.live.walk.animations))
    }
    fn submit_reward(&mut self, p: &usize, delay: i32, success: bool) -> Result<()> {
        let kind = self.kind;
        self.state().rewards.push((*p, kind, delay, 0, success));
        Ok(())
    }
    fn add_item(&mut self, p: &usize, id: i32) -> Result<bool> {
        let p = self.p(*p)?;
        let node = Node::Player(p.0.clone());
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, 1);
        self.live.inner.drain(&p);
        added.map_err(fail)
    }
    fn create_ground(&mut self, p: &usize, id: i32) -> Result<()> {
        // GroundItemManager.create(item, player): at the player, for them.
        let p = self.p(*p)?;
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let at: Option<Location> = self
            .live
            .inner
            .state
            .node_location(p.node())
            .map_err(fail)?;
        self.live
            .ground_create(item, at, Some(p.0.clone()))
            .map(|_| ())
            .map_err(fail)
    }
    fn add_experience(&mut self, p: &usize, skill: i32, xp: f64) -> Result<()> {
        // `skills.addExperience(skill, xp)`: playerMod false.
        let p = self.p(*p)?;
        let added = cp::Host::add_experience(self.live, &p, skill, xp, false);
        self.live.inner.drain(&p);
        added.map_err(fail)
    }
}

impl Live {
    /// CommonKebbitEast's and PolarKebbitHunting's `newInstance`, each if
    /// the class scan names it: `addExtraTrails` and the scenery handlers.
    pub fn install_tracking(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        for kind in [Kind::Common, Kind::Polar] {
            let class = tracking::class_of(kind);
            if !scanned.contains(&class) {
                continue;
            }
            let mut tracker = Tracker::new(kind);
            tracker
                .new_instance(&mut Track { live: self, kind })
                .map_err(|e| format!("{class}.newInstance: {e:?}"))?;
            let plugin = option_handler::Handler::new(class, TrackingPlugin(kind));
            for &(id, option) in tracker.handlers() {
                let definition = self.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers.write().insert(
                    format!("option:{option}"),
                    Property::OptionHandler(plugin.clone()),
                );
            }
            self.walk.hunter.tracking.trackers.push(tracker);
        }
        Ok(())
    }

    fn tracker(&self, kind: Kind) -> Result<Tracker> {
        self.walk
            .hunter
            .tracking
            .trackers
            .iter()
            .find(|t| t.kind == kind)
            .cloned()
            .ok_or(Error::Null)
    }

    /// HunterTracking.handle(player, node, option) of a scenery.
    pub fn tracking_handle(
        &mut self,
        p: &P,
        kind: Kind,
        object: &crate::world::doors::Handle,
        option: &str,
    ) -> Result<bool> {
        let tracker = self.tracker(kind)?;
        let target = {
            let o = object.read();
            (o.id, o.location.coordinates())
        };
        let result = tracking::handle(
            &mut Track { live: self, kind },
            &tracker,
            &p.node(),
            target,
            option,
        );
        self.inner.drain(p);
        result
    }

    /// The reward pulses (`Pulse(KEBBIT_ANIM.duration)` on the world
    /// pulser).
    pub fn tracking_tick(&mut self) {
        let pulses = std::mem::take(&mut self.walk.hunter.tracking.rewards);
        let mut kept = Vec::new();
        for (player, kind, delay, ticks, success) in pulses {
            if !self.inner.node_active(player) {
                continue;
            }
            let ticks = ticks + 1;
            if ticks < delay {
                kept.push((player, kind, delay, ticks, success));
                continue;
            }
            let ran = self.tracker(kind).and_then(|t| {
                tracking::reward_pulse(&mut Track { live: self, kind }, &t, &player, success)
            });
            if let Err(e) = ran {
                self.inner.log_line(format!(
                    "{}'s reward pulse failed: {e:?}",
                    tracking::class_of(kind)
                ));
            }
            if let Ok(p) = self.inner.state.retain_node(player) {
                self.inner.drain(&P(p));
            }
        }
        kept.append(&mut self.walk.hunter.tracking.rewards);
        self.walk.hunter.tracking.rewards = kept;
    }

    /// A player's trails go with the player (the original's are not saved).
    pub fn tracking_logout(&mut self, player: usize) {
        let state = &mut self.walk.hunter.tracking;
        state.trails.retain(|(p, _), _| *p != player);
        state.ints.retain(|(p, _), _| *p != player);
    }
}
