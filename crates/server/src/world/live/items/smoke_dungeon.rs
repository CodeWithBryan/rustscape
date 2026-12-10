//! The Smoke Dungeon in the live world (`world::smoke_dungeon`, corpus
//! `fixtures/smoke-dungeon`): its MapZone over the dungeon's borders
//! (enter and leave of a player), the static smoke pulse and the well and
//! rope handler (`SmokeDungeon$2`, put on the definitions by
//! super::slayer_entrances with SlayerPlugin's).
//!
//! The pulse is a `Pulse(3)` of the world pulser in the original; here it
//! runs among the installed tick listeners (`content_tick_listeners`, after
//! GraveController) with Pulse.update's counting: once started it runs
//! `pulse()` every third tick and stops when that answers true. Its place in
//! the tick (after the tick listeners, not at the pulser's turn) is the
//! deviation, as for Puro Puro's world pulses (super::puro).
//!
//! Joined: the zone monitor's enter and leave, the world's tick count,
//! messages, the interface manager (`isOpened`, `hasChatbox`, the overlay),
//! the movement lock, the player's attributes, the slayer equipment flags
//! (`hasFaceMask`), `RandomFunction.RANDOM`, the player's ForceChat mask and
//! `manualHit`. The binding has no JVM corpus of its own.
use super::super::{P, host::Live};
use crate::world::{
    action_locks,
    player_walk::NodeHandle,
    smoke_dungeon::{self as sd, Error, Host, Result},
    zones::{self, Borders, EntityKind, Zone},
};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The static `PLAYERS` list and the pulse's state.
#[derive(Default)]
pub struct SmokeWorld {
    /// The zone was installed (the class is in the scan).
    pub installed: bool,
    /// `PLAYERS`, by node.
    pub players: Vec<usize>,
    /// The pulse's `running` flag and `ticksPassed`, and whether the pulser
    /// holds it.
    pub running: bool,
    pub ticks_passed: i32,
    pub submitted: bool,
}

/// The library's Host over the live world.
struct Smoke<'a> {
    live: &'a mut Live,
}

impl Smoke<'_> {
    fn p(&mut self, node: &usize) -> Result<P> {
        let handle = self.live.inner.state.retain_node(*node).map_err(fail)?;
        Ok(P(handle))
    }
    fn ui(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut super::super::inner::Inner,
            &crate::world::interfaces::Manager,
        ) -> crate::world::interfaces::Result<()>,
    ) -> Result<()> {
        let manager = self.live.inner.canonical(p).player.manager();
        self.live.inner.current = Some(p.clone());
        let done = f(&mut self.live.inner, &manager);
        self.live.inner.drain(p);
        done.map_err(fail)
    }
}

impl Host for Smoke<'_> {
    type P = usize;
    fn players(&mut self) -> &mut Vec<usize> {
        &mut self.live.round.smoke.players
    }
    fn pulse_running(&mut self) -> Result<bool> {
        Ok(self.live.round.smoke.running)
    }
    fn pulse_restart(&mut self) -> Result<()> {
        self.live.round.smoke.ticks_passed = 0;
        Ok(())
    }
    fn pulse_start(&mut self) -> Result<()> {
        self.live.round.smoke.running = true;
        Ok(())
    }
    fn pulse_stop(&mut self) -> Result<()> {
        self.live.round.smoke.running = false;
        Ok(())
    }
    fn submit(&mut self) -> Result<()> {
        self.live.round.smoke.submitted = true;
        Ok(())
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn teleport(&mut self, _: &usize, _: [i32; 3]) -> Result<()> {
        // The handler runs in super::slayer_entrances.
        Err(Error::Binding(
            "the smoke zone's host teleports no one".into(),
        ))
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(p)?;
        self.live.inner.message(&p, text).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn is_opened(&mut self, p: &usize) -> Result<bool> {
        let p = self.p(p)?;
        let manager = self.live.inner.canonical(&p).player.manager();
        Ok(crate::world::interfaces::is_opened(&manager))
    }
    fn has_chatbox(&mut self, p: &usize) -> Result<bool> {
        let p = self.p(p)?;
        let manager = self.live.inner.canonical(&p).player.manager();
        Ok(crate::world::interfaces::has_chatbox(&manager))
    }
    fn movement_locked(&mut self, p: &usize) -> Result<bool> {
        let p = self.p(p)?;
        let state = &mut self.live.inner.state;
        state
            .locks(&p.0)
            .map_err(fail)?
            .is_kind_locked(
                action_locks::Kind::Movement,
                state,
                &mut action_locks::Clock,
            )
            .map_err(fail)
    }
    fn open_overlay(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(p)?;
        self.ui(&p, |inner, m| {
            let c = inner.registry.component(id);
            crate::world::interfaces::open_overlay(inner, m, Some(c))
        })
    }
    fn close_overlay(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        self.ui(&p, crate::world::interfaces::close_overlay)
    }
    fn delay(&mut self, p: &usize) -> Result<i32> {
        match self.live.inner.attribute(*p, sd::ATTRIBUTE) {
            None => Ok(0),
            Some(super::super::combat::Attr::Int(v)) => Ok(v),
            Some(_) => Err(Error::Binding(
                "getAttribute(\"smoke-delay\", 0): not an Integer".into(),
            )),
        }
    }
    fn set_delay(&mut self, p: &usize, tick: i32) -> Result<()> {
        self.live
            .inner
            .set_attribute(*p, sd::ATTRIBUTE, super::super::combat::Attr::Int(tick));
        Ok(())
    }
    fn remove_delay(&mut self, p: &usize) -> Result<()> {
        self.live.inner.remove_attribute(*p, sd::ATTRIBUTE);
        Ok(())
    }
    fn face_mask(&mut self, p: &usize) -> Result<bool> {
        // SlayerEquipmentFlags.hasFaceMask: the manager's flag bit 2.
        let p = self.p(p)?;
        let flags = self.live.slayer_flags(&p).equipment_flags;
        Ok((flags >> crate::world::slayer::combat::Protection::FaceMask as i32) & 1 == 1)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        // RandomFunction.random(bound): RANDOM.nextInt(bound), 0 below 1.
        if bound <= 0 {
            return Ok(0);
        }
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| Error::Binding("RandomFunction.random bound".into()))
    }
    fn chat(&mut self, p: &usize, text: &str) -> Result<()> {
        // `player.sendChat(text)`: the ForceChat mask.
        let p = self.p(p)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .masks()
            .force_chat(text)
            .map(|_| ())
            .map_err(fail)
    }
    fn manual_hit(&mut self, p: &usize, hit: i32) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .timer_manual_hit(
                &p,
                &p,
                hit,
                crate::world::combat_pulse::HitsplatType::Normal,
            )
            .map_err(Error::Binding)
    }
}

/// SmokeDungeon's MapZone.
pub struct SmokeArea;
impl zones::Behavior<Live> for SmokeArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(&self, _: &Zone<Live>, host: &mut Live, entity: &NodeHandle) -> zones::Result<bool> {
        // A player: the smoke's enter; any other entity: true (no super).
        if !matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            return Ok(true);
        }
        sd::enter(&mut Smoke { live: host }, &entity.node).map_err(zerr)
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        _: bool,
    ) -> zones::Result<bool> {
        if !matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            return Ok(true);
        }
        sd::leave(&mut Smoke { live: host }, &entity.node).map_err(zerr)
    }
}

fn zerr(e: Error) -> zones::Error {
    match e {
        Error::Null => zones::Error::Null,
        Error::Binding(text) => zones::Error::Binding(text),
    }
}

impl Live {
    /// SmokeDungeon's `ZoneBuilder.configure(this)`: its borders
    /// registered, then `configure`'s `pulse.stop()`, when the class is in
    /// the scan.
    pub fn install_smoke_dungeon(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&sd::CLASS) {
            return Ok(());
        }
        let zone = Zone::new(Some(sd::NAME), true, &[], SmokeArea);
        let [x1, y1, x2, y2] = sd::BORDERS;
        zone.register(self, &Borders::new(x1, y1, x2, y2))
            .map_err(|e| format!("{}: {e:?}", sd::CLASS))?;
        zone.configure(self)
            .map_err(|e| format!("{}: {e:?}", sd::CLASS))?;
        sd::configure(&mut Smoke { live: self }).map_err(|e| format!("{}: {e:?}", sd::CLASS))?;
        self.round.smoke.installed = true;
        Ok(())
    }

    /// The smoke pulse's `Pulse.update()` once a tick while the pulser
    /// holds it (see the module's deviation).
    pub fn smoke_tick(&mut self) -> std::result::Result<(), String> {
        let s = &mut self.round.smoke;
        if !s.installed || !s.submitted {
            return Ok(());
        }
        if !s.running {
            s.submitted = false;
            return Ok(());
        }
        s.ticks_passed += 1;
        if s.ticks_passed < sd::PULSE_DELAY {
            return Ok(());
        }
        s.ticks_passed = 0;
        let mut host = Smoke { live: self };
        match sd::pulse(&mut host) {
            Ok(true) => {
                host.pulse_stop().map_err(|e| format!("{e:?}"))?;
                self.round.smoke.submitted = false;
                Ok(())
            }
            Ok(false) => {
                if !self.round.smoke.running {
                    self.round.smoke.submitted = false;
                }
                Ok(())
            }
            Err(e) => {
                // Pulse.update catches the exception, stops the pulse and
                // prints it.
                self.round.smoke.running = false;
                self.round.smoke.submitted = false;
                Err(format!("{}.pulse: {e:?}", sd::PULSE_CLASS))
            }
        }
    }
}
