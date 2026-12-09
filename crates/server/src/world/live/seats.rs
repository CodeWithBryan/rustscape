//! The house's seats and fireplaces in the live world
//! (`world::construction::seats`): ChairBenchPlugin's "sit-on" and
//! FireplacePlugin's "light", each installed when the class scan names it.
//!
//! The seat's ForceMovement is agility's (`Live::force_movement_run`), its
//! Pulse(2) a standard pulse on the player's pulse manager whose `stop()`
//! (the interaction lock lifted, the stand animation) runs when the manager
//! stops it; the fireplace's Pulse(2, player) is a world pulse and its lit
//! form SceneryBuilder's temporary replace.
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    pulses,
    world::{
        action_locks,
        construction::{
            Error, Result,
            seats::{self, SeatPulse, Seats},
        },
        doors::{Handle as Scenery, Location},
        force_movement::Direction,
    },
};

/// ChairBenchPlugin's and FireplacePlugin's handler object on the
/// definitions.
#[derive(Clone, Copy, Debug)]
pub struct SeatsPlugin;
impl option_handler::NativeOptionHandler for SeatsPlugin {}

/// A running pulse of the seats or the fireplaces.
pub enum SeatTask {
    Seat(SeatPulse),
    Fire(Scenery),
}

impl Seats for Visitor<'_> {
    fn force_movement(
        &mut self,
        player: &P,
        start: Location,
        destination: Location,
        animation: i32,
        direction: Direction,
    ) -> Result<()> {
        self.live
            .force_movement_run(
                player,
                start.coordinates(),
                destination.coordinates(),
                animation,
                direction,
                seats::WALKING_SPEED,
            )
            .map_err(|e| Error::Service(format!("ForceMovement.run: {e:?}")))
    }
    fn lock_interactions(&mut self, player: &P, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        state
            .locks(&player.0)
            .map_err(fail)?
            .lock_kind(
                action_locks::Kind::Interaction,
                ticks,
                state,
                &mut action_locks::Clock,
            )
            .map_err(fail)
    }
    fn unlock_interaction(&mut self, player: &P) -> Result<()> {
        let state = &mut self.live.inner.state;
        state
            .locks(&player.0)
            .map_err(fail)?
            .unlock_kind(action_locks::Kind::Interaction)
            .map_err(fail)
    }
    fn run_seat_pulse(&mut self, player: &P, pulse: SeatPulse) -> Result<()> {
        let handle = Shared::new(pulses::Pulse::new(
            2,
            None,
            pulses::Class::Other,
            seats::SEAT_PULSE_CLASS.into(),
        ));
        let submitted = self
            .live
            .run_standard_pulse(player, handle.clone())
            .map_err(Error::Service)?;
        if !submitted {
            return Ok(());
        }
        self.live.walk.stopping_pulses.push(handle.clone());
        self.live
            .inner
            .houses
            .seats
            .push((handle, player.clone(), SeatTask::Seat(pulse)));
        Ok(())
    }
    fn submit_fire_pulse(&mut self, player: &P, fireplace: &Scenery) -> Result<()> {
        // new Pulse(2, player): the player is the pulse's check.
        let handle = Shared::new(pulses::Pulse::new(
            2,
            Some(Shared::new(vec![Some(player.node())])),
            pulses::Class::Other,
            seats::FIRE_PULSE_CLASS.into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live.inner.houses.seats.push((
            handle,
            player.clone(),
            SeatTask::Fire(fireplace.clone()),
        ));
        Ok(())
    }
    fn replace_lit(&mut self, fireplace: &Scenery, ticks: i32) -> Result<()> {
        use crate::world::scenery::{self as builder, ReplaceMode};
        let bind =
            |e: &dyn std::fmt::Debug| Error::Service(format!("SceneryBuilder.replace: {e:?}"));
        let (at, id, rotation) = {
            let o = fireplace.read();
            (o.location.clone(), o.id, o.rotation)
        };
        let walk = &mut self.live.walk;
        // new Scenery(id, location): type 10, rotation 0, found by its
        // location and layer.
        let remove = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            at.clone(),
            10,
            0,
            false,
        )
        .map_err(|e| bind(&e))?;
        // new Scenery(id + 1, location, rotation): type 10.
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id + 1,
            at,
            10,
            rotation,
            false,
        )
        .map_err(|e| bind(&e))?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(&remove),
            Some(&construct),
            ReplaceMode::Temporary { clip: true, ticks },
        )
        .map_err(|e| bind(&e))?;
        Ok(())
    }
}

impl Live {
    /// ChairBenchPlugin's and FireplacePlugin's `newInstance`, each if the
    /// class scan names it.
    pub fn install_seats(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        for (class, option) in [
            (seats::CHAIR_CLASS, "sit-on"),
            (seats::FIREPLACE_CLASS, "light"),
        ] {
            if !scanned.contains(&class) {
                continue;
            }
            let plugin = option_handler::Handler::new(class, SeatsPlugin);
            for (id, _) in seats::registrations()
                .into_iter()
                .filter(|(_, o)| *o == option)
            {
                let definition = self.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers.write().insert(
                    format!("option:{option}"),
                    Property::OptionHandler(plugin.clone()),
                );
            }
        }
        Ok(())
    }

    /// ChairBenchPlugin.handle or FireplacePlugin.handle.
    pub fn seats_handle(&mut self, p: &P, object: &Scenery, option: &str) -> Result<bool> {
        let mut visitor = Visitor { live: self };
        let handled = match option {
            "sit-on" => seats::sit(&mut visitor, p, object),
            "light" => seats::light(&mut visitor, p, object),
            _ => Ok(false),
        };
        self.inner.drain(p);
        handled
    }

    /// The body of a seat's or a fireplace's pulse, if `pulse` is one.
    pub fn seats_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let pulses = &mut self.inner.houses.seats;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, p, task) = pulses.remove(at);
        if !self.inner.players.contains_key(&p.node()) {
            return Some(Ok(true));
        }
        let mut visitor = Visitor { live: self };
        let result = match &task {
            SeatTask::Seat(seat) => seat.pulse(&mut visitor, &p),
            SeatTask::Fire(fireplace) => seats::fire_pulse(&mut visitor, &p, fireplace),
        };
        self.inner.drain(&p);
        if matches!(result, Ok(false)) {
            self.inner.houses.seats.push((handle, p, task));
        }
        Some(result.map_err(|e| format!("the seat's pulse: {e:?}")))
    }

    /// A seat's pulse a pulse manager stopped: its `stop()` override.
    pub fn seat_stopped(&mut self, pulse: &pulses::Handle) -> Option<Result<()>> {
        let pulses = &mut self.inner.houses.seats;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (_, p, task) = pulses.remove(at);
        let SeatTask::Seat(seat) = task else {
            return Some(Ok(()));
        };
        if !self.inner.players.contains_key(&p.node()) {
            return Some(Ok(()));
        }
        let stopped = seat.stop(&mut Visitor { live: self }, &p);
        self.inner.drain(&p);
        Some(stopped)
    }
}
