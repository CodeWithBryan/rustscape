//! The Kharidian desert's heat in the live world (`world::desert_zone`,
//! corpus `fixtures/desert-zone`): DesertZone's MapZone over the desert's
//! borders less its ten exceptions (enter and leave of a player) and the
//! static heat pulse (`DesertZone$1`): the water vessels that evaporate,
//! the waterskins drunk and the thirst damage.
//!
//! The pulse is a `Pulse(3)` of the world pulser in the original; here it
//! runs among the installed tick listeners (`content_tick_listeners`, after
//! SmokeDungeon's) with Pulse.update's counting: once started it runs
//! `pulse()` every third tick and stops when that answers true. Its place in
//! the tick (after the tick listeners, not at the pulser's turn) is the
//! deviation, as for SmokeDungeon's pulse (super::smoke_dungeon).
//!
//! Joined: the zone monitor's enter and leave, the world's tick count, the
//! player's attributes (`tutorial:complete`, `tutorial:stage`,
//! `desert-delay`), the interface manager (`isOpened`, `hasChatbox`), the
//! movement lock, the inventory and equipment, the item definitions'
//! names, messages, `RandomFunction.random(a, b)` (the shared RANDOM), the
//! animator, the synth sound and ContentAPI `impact` (`manualHit`, then the
//! hurt sound).
use super::super::{P, host::Live};
use crate::world::{
    action_locks,
    combat_pulse::{self as cp, impact},
    content::{Services, everyday::Container as Holding, lumbridge::tutors},
    desert_zone::{self as dz, Error, Host, Result},
    player_walk::NodeHandle,
    zones::{self, Borders, EntityKind, Zone},
};
use rs09_protocol::game::updates;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The static `PLAYERS` list and the pulse's state.
#[derive(Default)]
pub struct DesertWorld {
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
struct Desert<'a> {
    live: &'a mut Live,
}

impl Desert<'_> {
    fn p(&mut self, node: &usize) -> Result<P> {
        let handle = self.live.inner.state.retain_node(*node).map_err(fail)?;
        Ok(P(handle))
    }
}

impl Host for Desert<'_> {
    type P = usize;
    fn players(&mut self) -> &mut Vec<usize> {
        &mut self.live.round.desert.players
    }
    fn pulse_running(&mut self) -> Result<bool> {
        Ok(self.live.round.desert.running)
    }
    fn pulse_restart(&mut self) -> Result<()> {
        self.live.round.desert.ticks_passed = 0;
        Ok(())
    }
    fn pulse_start(&mut self) -> Result<()> {
        self.live.round.desert.running = true;
        Ok(())
    }
    fn pulse_stop(&mut self) -> Result<()> {
        self.live.round.desert.running = false;
        Ok(())
    }
    fn submit(&mut self) -> Result<()> {
        self.live.round.desert.submitted = true;
        Ok(())
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn attribute_bool(&mut self, p: &usize, key: &str) -> Result<bool> {
        let p = self.p(p)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .boolean(key, false)
            .map_err(fail)
    }
    fn attribute_int(&mut self, p: &usize, key: &str, fallback: i32) -> Result<i32> {
        if key == dz::ATTRIBUTE {
            return match self.live.inner.attribute(*p, key) {
                None => Ok(fallback),
                Some(super::super::combat::Attr::Int(v)) => Ok(v),
                Some(_) => Err(Error::Binding(
                    "getAttribute(\"desert-delay\", -1): not an Integer".into(),
                )),
            };
        }
        let p = self.p(p)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .integer(key, fallback)
            .map_err(fail)
    }
    fn set_delay(&mut self, p: &usize, tick: i32) -> Result<()> {
        self.live
            .inner
            .set_attribute(*p, dz::ATTRIBUTE, super::super::combat::Attr::Int(tick));
        Ok(())
    }
    fn remove_delay(&mut self, p: &usize) -> Result<()> {
        self.live.inner.remove_attribute(*p, dz::ATTRIBUTE);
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
    fn inventory_contains(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let p = self.p(p)?;
        Services::container_contains(self.live, &p.0, Holding::Inventory, id, amount).map_err(fail)
    }
    fn inventory_contains_item(&mut self, p: &usize, id: i32) -> Result<bool> {
        let p = self.p(p)?;
        let item = tutors::Host::constant_item(self.live, id, 1).map_err(fail)?;
        Services::container_contains_item(self.live, &p.0, Holding::Inventory, &item).map_err(fail)
    }
    fn inventory_remove(&mut self, p: &usize, id: i32) -> Result<bool> {
        let p = self.p(p)?;
        let item = tutors::Host::constant_item(self.live, id, 1).map_err(fail)?;
        let removed =
            Services::container_remove(self.live, &p.0, Holding::Inventory, &item).map_err(fail);
        self.live.inner.drain(&p);
        removed
    }
    fn inventory_add(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(p)?;
        let item = tutors::Host::constant_item(self.live, id, 1).map_err(fail)?;
        let added = Services::container_add(self.live, &p.0, Holding::Inventory, &item)
            .map(drop)
            .map_err(fail);
        self.live.inner.drain(&p);
        added
    }
    fn equipment_contains(&mut self, p: &usize, id: i32) -> Result<bool> {
        // getEquipment().contains(id, 1).
        let p = self.p(p)?;
        Services::container_contains(self.live, &p.0, Holding::Equipment, id, 1).map_err(fail)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        // ItemDefinition.forId(id).getName().
        Ok(self
            .live
            .inner
            .items
            .for_id(id)
            .read()
            .name
            .clone()
            .unwrap_or_else(|| "null".into()))
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(p)?;
        self.live.inner.message(&p, text).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn location_y(&mut self, p: &usize) -> Result<i32> {
        let p = self.p(p)?;
        self.live
            .inner
            .state
            .node_location(p.node())
            .map_err(fail)?
            .map(|l| l.coordinates()[1])
            .ok_or(Error::Null)
    }
    fn random(&mut self, low: i32, high: i32) -> Result<i32> {
        // RandomFunction.random(a, b): a + RANDOM.nextInt(b - a), a when
        // the range is empty.
        let n = high - low;
        if n <= 0 {
            return Ok(low);
        }
        self.live
            .inner
            .generators
            .shared_next_int(n)
            .map(|v| low + v)
            .ok_or_else(|| Error::Binding("RandomFunction.random bound".into()))
    }
    fn impact(&mut self, p: &usize, amount: i32) -> Result<()> {
        // ContentAPI.impact: `manualHit(entity, amount, NORMAL)`, then
        // `playHurtAudio(entity)`.
        let p = self.p(p)?;
        impact::manual_hit(
            self.live,
            &p,
            Some(&p),
            amount,
            Some(cp::HitsplatType::Normal),
        )
        .map_err(fail)?;
        self.live.content_hurt_audio(&p, 0);
        Ok(())
    }
    fn animate(&mut self, p: &usize, animation: i32) -> Result<()> {
        let p = self.p(p)?;
        cp::Host::animate(
            self.live,
            &p,
            Some(&crate::world::animation::Animation::new(animation)),
        )
        .map(drop)
        .map_err(fail)
    }
    fn play_audio(&mut self, p: &usize, id: i32) -> Result<()> {
        // ContentAPI playAudio(player, id): delay 0, one loop.
        let p = self.p(p)?;
        self.live
            .inner
            .queue_native(&p, updates::synth_sound(id, 1, 0));
        Ok(())
    }
}

/// DesertZone's MapZone.
pub struct DesertArea;
impl zones::Behavior<Live> for DesertArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(&self, _: &Zone<Live>, host: &mut Live, entity: &NodeHandle) -> zones::Result<bool> {
        // A player: the heat's enter; any other entity: true (no super).
        if !matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            return Ok(true);
        }
        // A player already cleared (finishClear: Entity.clear, then the
        // zone monitor's logout leave) is never moved again in the
        // original: the repository drops it. Here its walk can still finish
        // a region move in the same tick; entering would keep it in
        // PLAYERS after it is gone, so it does not enter.
        if !host.inner.node_active(entity.node) {
            return Ok(true);
        }
        dz::enter(&mut Desert { live: host }, &entity.node).map_err(zerr)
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
        dz::leave(&mut Desert { live: host }, &entity.node).map_err(zerr)
    }
}

fn zerr(e: Error) -> zones::Error {
    match e {
        Error::Null => zones::Error::Null,
        Error::Binding(text) => zones::Error::Binding(text),
    }
}

impl Live {
    /// DesertZone's `ZoneBuilder.configure(this)`: its borders with their
    /// exceptions registered, then `configure`'s `pulse.stop()`, when the
    /// class is in the scan.
    pub fn install_desert_zone(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&dz::CLASS) {
            return Ok(());
        }
        let zone = Zone::new(Some(dz::NAME), true, &[], DesertArea);
        let [x1, y1, x2, y2] = dz::BORDERS;
        let borders = Borders::new(x1, y1, x2, y2);
        for [x1, y1, x2, y2] in dz::EXCEPTIONS {
            borders.add_exception(Borders::new(x1, y1, x2, y2));
        }
        zone.register(self, &borders)
            .map_err(|e| format!("{}: {e:?}", dz::CLASS))?;
        zone.configure(self)
            .map_err(|e| format!("{}: {e:?}", dz::CLASS))?;
        dz::configure(&mut Desert { live: self }).map_err(|e| format!("{}: {e:?}", dz::CLASS))?;
        self.round.desert.installed = true;
        Ok(())
    }

    /// The heat pulse's `Pulse.update()` once a tick while the pulser
    /// holds it (see the module's deviation).
    pub fn desert_tick(&mut self) -> std::result::Result<(), String> {
        let s = &mut self.round.desert;
        if !s.installed || !s.submitted {
            return Ok(());
        }
        if !s.running {
            s.submitted = false;
            return Ok(());
        }
        s.ticks_passed += 1;
        if s.ticks_passed < dz::PULSE_DELAY {
            return Ok(());
        }
        s.ticks_passed = 0;
        let mut host = Desert { live: self };
        match dz::pulse(&mut host) {
            Ok(true) => {
                host.pulse_stop().map_err(|e| format!("{e:?}"))?;
                self.round.desert.submitted = false;
                Ok(())
            }
            Ok(false) => {
                if !self.round.desert.running {
                    self.round.desert.submitted = false;
                }
                Ok(())
            }
            Err(e) => {
                // Pulse.update catches the exception, stops the pulse and
                // prints it.
                self.round.desert.running = false;
                self.round.desert.submitted = false;
                Err(format!("{}.pulse: {e:?}", dz::PULSE_CLASS))
            }
        }
    }
}
