//! Falconry in the live world (`world::hunter::falconry`, corpus
//! `fixtures/hunter` group 8): FalconryActivityPlugin registered as
//! HunterPlugin.newInstance defines it (ActivityManager.register: its
//! FalconryPlugin on Matthias's "quick-falconry", the falcon's "retrieve"
//! and the kebbits' "catch" as content NPC handlers, and its equipment
//! plugin on the falconer's gloves), ActivityManager.start of "falconry"
//! (the Falconry stile and the login plugin) registering a new instance
//! zone, the zone's enter/leave/teleport, FalconryCatchPulse as a content
//! pulse, the falcon's return pulse on the hunter tick, and
//! PiscFalconryListener's map area zone.
//!
//! Deviations, by name (docs/hunter.md): ActivityManager holds only the
//! falconry activity here (another name is refused by name);
//! ActivityPlugin's own enter/leave set the player's safe zone, safe
//! respawn and (on leave) spawn location but keep no "activity" attribute
//! (the attribute's object has no live reader); the catch pulse compares the
//! kebbit's location by value; positioned sounds are plain synth sounds;
//! `Math.random()` of `RandomFunction.getRandom` draws the unseeded
//! generators.
use super::super::{P, host::Live};
use crate::{
    definitions::{item::Shared, plugin, property::Property},
    pulses,
    world::{
        combat_pulse as cp,
        doors::Location,
        hunter::{
            Error, Host as _, Loc, Result,
            falconry::{self as fal, CatchPulse, FalconCatch, ReturnPulse, Who},
        },
        player_managers::hint_icons::{self, Target},
        player_walk::NodeHandle,
        zones::{self, Borders, EntityKind, Zone},
    },
};
use std::collections::HashMap;

/// The falconry state of this world.
#[derive(Default)]
pub struct FalconryState {
    /// ActivityManager holds the falconry plugin.
    pub registered: bool,
    /// The running catch pulses with their player.
    pub pulses: Vec<(pulses::Handle, usize, CatchPulse<usize>)>,
    /// The falcons' return pulses with their player.
    pub returns: Vec<(usize, ReturnPulse<usize>)>,
    /// The falcons' "falcon:owner" and "falcon:catch" attributes.
    pub owners: HashMap<usize, String>,
    pub catches: HashMap<usize, FalconCatch>,
    /// The instance zones ActivityManager.start registered (the original
    /// keeps registering a new one at every start).
    pub zones: Vec<Zone<Live>>,
}

/// The equipment plugin FalconryPlugin.newInstance defines.
pub struct FalconryEquipment;
impl plugin::NativePlugin for FalconryEquipment {
    fn label(&self) -> &str {
        fal::EQUIPMENT_CLASS
    }
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn location([x, y, z]: Loc) -> Location {
    Location::new(x, y, z)
}

/// `falconry::Host` over the live world.
pub struct Falc<'a> {
    pub live: &'a mut Live,
}
impl Falc<'_> {
    fn p(&mut self, node: usize) -> Result<P> {
        self.live.inner.state.retain_node(node).map(P).map_err(fail)
    }
    fn hunt(&mut self) -> super::hunter::Hunt<'_> {
        super::hunter::Hunt { live: self.live }
    }
    fn who(w: &Who<usize, usize>) -> usize {
        match w {
            Who::Player(n) | Who::Npc(n) => *n,
        }
    }
}

impl fal::Host for Falc<'_> {
    type Player = usize;
    type Npc = usize;

    fn put_npc_handler(&mut self, id: i32, key: &str, _: &str) -> Result<()> {
        self.live
            .put_content_npc_handler(id, key, fal::PLUGIN_CLASS);
        Ok(())
    }
    fn put_item_handler(&mut self, id: i32, key: &str, _: &str) -> Result<()> {
        let existing = [fal::FALCON, fal::GLOVE].iter().find_map(|i| {
            match self.live.inner.items.for_id(*i).read().handlers.get(key) {
                Some(Property::Plugin(p)) if p.value::<FalconryEquipment>().is_some() => {
                    Some(p.clone())
                }
                _ => None,
            }
        });
        let handle = existing.unwrap_or_else(|| plugin::Handle::new(FalconryEquipment));
        self.live
            .inner
            .items
            .for_id(id)
            .write()
            .handlers
            .insert(key.into(), Property::Plugin(handle));
        Ok(())
    }
    fn define_plugin(&mut self, class: &str) -> Result<()> {
        match class {
            fal::PLUGIN_CLASS => fal::plugin_new_instance(self),
            fal::EQUIPMENT_CLASS => fal::equipment_new_instance(self),
            other => Err(Error::Binding(format!(
                "not ported in the live world: ClassScanner.definePlugin({other})"
            ))),
        }
    }
    fn activity_registered(&mut self, name: &str) -> Result<bool> {
        Ok(name == fal::NAME && self.live.walk.hunter.falconry.registered)
    }
    fn get_activity(&mut self, name: &str) -> Result<bool> {
        self.activity_registered(name)
    }
    fn unhandled_activity(&mut self, name: &str) -> Result<()> {
        if self.live.inner.settings.dev_mode {
            self.live
                .inner
                .log_line(format!("ERR  Unhandled activity - {name}!"));
        }
        Ok(())
    }
    fn zone_register(&mut self, name: &str, [x1, y1, x2, y2, z]: [i32; 5]) -> Result<()> {
        // newInstance(player).configure(): a new zone object, registered.
        let zone = Zone::new(
            Some(name),
            true,
            &[zones::Restriction::RandomEvents],
            FalconryZone,
        );
        zone.configure(self.live).map_err(fail)?;
        zone.register(self.live, &Borders::with_plane(x1, y1, x2, y2, z))
            .map_err(fail)?;
        self.live.walk.hunter.falconry.zones.push(zone);
        Ok(())
    }
    fn activity_base_enter(&mut self, who: &Who<usize, usize>) -> Result<bool> {
        // ActivityPlugin.enter: no spawn location (getSpawnLocation is
        // null), safe zone off, the home as safe respawn.
        if let Who::Player(n) = who {
            let p = self.p(*n)?;
            let home = self.live.inner.constants.home_location.clone();
            self.live
                .inner
                .with_profile(&p, |profile| {
                    profile.properties.safe_zone = false;
                    profile.properties.safe_respawn = home;
                })
                .map_err(fail)?;
        }
        Ok(true)
    }
    fn activity_base_leave(&mut self, who: &Who<usize, usize>, _logout: bool) -> Result<bool> {
        // ActivityPlugin.leave: the home as spawn location and safe respawn,
        // safe zone off (no spawn location, so a logout stays put).
        if let Who::Player(n) = who {
            let p = self.p(*n)?;
            let home = self.live.inner.constants.home_location.clone();
            self.live
                .inner
                .with_profile(&p, |profile| {
                    profile.properties.spawn_location = home.clone();
                    profile.properties.safe_zone = false;
                    profile.properties.safe_respawn = home;
                })
                .map_err(fail)?;
        }
        Ok(true)
    }
    fn set_attribute_true(&mut self, p: &usize, key: &str) -> Result<()> {
        let p = self.p(*p)?;
        self.live.inner.canonical(&p).player.attributes().set_value(
            key,
            Some(crate::player::attributes::AttributeValue::Bool(true)),
        );
        Ok(())
    }
    fn remove_attribute(&mut self, p: &usize, key: &str) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .remove(key);
        Ok(())
    }
    fn in_zone(&mut self, p: &usize, name: &str) -> Result<bool> {
        let p = self.p(*p)?;
        self.live.monitor(&p.0).is_in_zone(Some(name)).map_err(fail)
    }
    fn inventory_amount(&mut self, p: &usize, id: i32) -> Result<i32> {
        let p = self.p(*p)?;
        let items = self.live.inner.items.clone();
        Ok(self
            .live
            .inner
            .canonical(&p)
            .player
            .inventory()
            .amount_id(id, &items))
    }
    fn inventory_remove(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.hunt().remove_item(p, id, amount)
    }
    fn inventory_add(&mut self, p: &usize, id: i32) -> Result<bool> {
        let free = self.hunt().free_slots(p)?;
        let stacks = self.hunt().contains(p, id, 1)?;
        let stackable = self.live.inner.items.for_id(id).read().is_stackable();
        if free == 0 && !(stackable && stacks) {
            return Ok(false);
        }
        self.hunt().add_item(p, id, 1)?;
        Ok(true)
    }
    fn free_slots(&mut self, p: &usize) -> Result<i32> {
        self.hunt().free_slots(p)
    }
    fn equipment_slot(&mut self, p: &usize, slot: i32) -> Result<Option<i32>> {
        let p = self.p(*p)?;
        let equipment = self.live.inner.canonical(&p).player.equipment();
        Ok(equipment.get(slot).map(|item| item.read().id()))
    }
    fn equipment_contains(&mut self, p: &usize, id: i32) -> Result<bool> {
        self.hunt().equipped(p, id)
    }
    fn equipment_remove(&mut self, p: &usize, id: i32) -> Result<bool> {
        let p = self.p(*p)?;
        let item = Shared::new(crate::inventory::item::Item::new(
            id,
            1,
            1000,
            &self.live.inner.items,
        ));
        super::super::equipment::remove(self.live, &p, &item).map_err(fail)
    }
    fn equipment_add(
        &mut self,
        p: &usize,
        id: i32,
        fire: bool,
        from_inventory: bool,
    ) -> Result<bool> {
        let p = self.p(*p)?;
        let item = Shared::new(crate::inventory::item::Item::new(
            id,
            1,
            1000,
            &self.live.inner.items,
        ));
        // add(item, fire, fromInventory): the item's inventory slot (-1).
        let slot = self
            .live
            .inner
            .canonical(&p)
            .player
            .inventory()
            .slot(Some(&item), false);
        super::super::equipment::add(self.live, &p, &item, slot, fire, from_inventory).map_err(fail)
    }
    fn remove_all(&mut self, p: &usize, id: i32, equipment: bool) -> Result<bool> {
        let player = self.p(*p)?;
        if equipment {
            let items = self.live.inner.items.clone();
            let amount = self
                .live
                .inner
                .canonical(&player)
                .player
                .equipment()
                .amount_id(id, &items);
            let item = Shared::new(crate::inventory::item::Item::new(
                id,
                amount,
                1000,
                &self.live.inner.items,
            ));
            super::super::equipment::remove(self.live, &player, &item).map_err(fail)
        } else {
            let amount = self.inventory_amount(p, id)?;
            self.hunt().remove_item(p, id, amount)
        }
    }
    fn username(&mut self, p: &usize) -> Result<String> {
        self.hunt().player_name(p)
    }
    fn player_location(&mut self, p: &usize) -> Result<Loc> {
        self.hunt().player_location(p)
    }
    fn level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        let p = self.p(*p)?;
        crate::world::combat_swing::Host::level(self.live, &p, skill).map_err(fail)
    }
    fn add_experience(&mut self, p: &usize, skill: i32, xp: f64, _: bool) -> Result<()> {
        // addExperience(skill, xp, true).
        self.hunt().add_experience(p, skill, xp)
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        self.hunt().message(p, text)
    }
    fn send_dialogue(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(*p)?;
        let interpreter = self.live.interpreter_of(&p);
        let text: Vec<u16> = text.encode_utf16().collect();
        let line = crate::world::dialogue::line(&text);
        let sent = interpreter.send_dialogue(self.live, Some(&line));
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn open_quick_falconry(&mut self, p: &usize) -> Result<()> {
        // getDialogueInterpreter().open(5093, null, true).
        use crate::world::dialogue::Arg as D;
        let p = self.p(*p)?;
        let interpreter = self.live.interpreter_of(&p);
        let opened = interpreter.open(self.live, fal::MATTHIAS, &[D::Null, D::Bool(true)]);
        self.live.inner.drain(&p);
        match opened {
            Ok(_) => Ok(()),
            Err(e) => {
                self.live.end_refused_dialogue(&p, &format!("{e:?}"));
                Err(fail(e))
            }
        }
    }
    fn face(&mut self, p: &usize, npc: Option<&usize>) -> Result<()> {
        let p = self.p(*p)?;
        let target = match npc {
            Some(n) => Some(self.p(*n)?),
            None => None,
        };
        self.live.entity_face(&p, target.as_ref()).map_err(fail)
    }
    fn face_temporary(&mut self, p: &usize, npc: &usize, ticks: i32) -> Result<()> {
        let p = self.p(*p)?;
        let npc = self.p(*npc)?;
        cp::Host::face_temporary(self.live, &p, Some(&npc), ticks).map_err(fail)
    }
    fn walk_reset(&mut self, p: &usize) -> Result<()> {
        self.hunt()
            .walk_reset(&crate::world::hunter::Who::Player(*p))
    }
    fn lock(&mut self, p: &usize, ticks: i32) -> Result<()> {
        self.hunt()
            .lock(&crate::world::hunter::Who::Player(*p), ticks)
    }
    fn unlock(&mut self, p: &usize) -> Result<()> {
        let p = self.p(*p)?;
        self.live.inner.state.locks(&p.0).map_err(fail)?.unlock();
        Ok(())
    }
    fn reset_animation(&mut self, p: &usize) -> Result<()> {
        self.hunt().reset_animation(p)
    }
    fn audio(
        &mut self,
        p: &usize,
        id: i32,
        delay: i32,
        _: i32,
        location: Option<Loc>,
        radius: i32,
    ) -> Result<()> {
        self.hunt().audio(p, id, delay, location, radius)
    }
    fn run_pulse(&mut self, p: &usize, mut pulse: CatchPulse<usize>) -> Result<()> {
        let owner = *p;
        let player = self.p(owner)?;
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            fal::PULSE_CLASS.into(),
        ));
        let mut started = Ok(());
        let submitted = self
            .live
            .run_content_pulse(&player, handle.clone(), |live| {
                started = pulse.start(&mut Falc { live }, &owner);
                started.is_ok() && pulse.running
            })
            .map_err(fail)?;
        if let Err(error) = started {
            pulses::stop_base(&handle);
            return Err(error);
        }
        if submitted {
            self.live.walk.stopping_pulses.push(handle.clone());
            self.live
                .walk
                .hunter
                .falconry
                .pulses
                .push((handle, owner, pulse));
        }
        Ok(())
    }
    fn hint_icon(&mut self, p: &usize, npc: &usize) -> Result<i32> {
        let p = self.p(*p)?;
        let npc = self.p(*npc)?;
        hint_icons::register(self.live, &p, Some(&Target::Entity(npc.0.clone()))).map_err(fail)
    }
    fn remove_hint_icon(&mut self, p: &usize, slot: i32) -> Result<()> {
        let p = self.p(*p)?;
        hint_icons::remove(self.live, &p, slot).map_err(fail)
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        self.hunt().npc_location(n)
    }
    fn npc_walk_reset(&mut self, n: &usize) -> Result<()> {
        self.hunt().walk_reset(&crate::world::hunter::Who::Npc(*n))
    }
    fn npc_lock(&mut self, n: &usize, ticks: i32) -> Result<()> {
        self.hunt().lock(&crate::world::hunter::Who::Npc(*n), ticks)
    }
    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        self.hunt().npc_id(n)
    }
    fn npc_active(&mut self, n: &usize) -> Result<bool> {
        Ok(self.live.inner.node_active(*n))
    }
    fn npc_finalize_death(&mut self, n: &usize, p: &usize) -> Result<()> {
        self.hunt().npc_finalize_death(n, p)
    }
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<usize> {
        let npc = self
            .live
            .npc_construct(id, Some(location(at)), None)
            .map_err(fail)?;
        Ok(npc.node)
    }
    fn npc_init(&mut self, n: &usize) -> Result<()> {
        self.live.npc_init(*n).map_err(fail)
    }
    fn npc_clear(&mut self, n: &usize) -> Result<()> {
        // NPC.clear keeps the NPC's attributes (retrieve reads
        // "falcon:catch" after it): falconry_tick drops a cleared falcon's.
        let npc = self.p(*n)?;
        self.live.npc_clear(&npc.0).map_err(fail)
    }
    fn set_falcon_owner(&mut self, n: &usize, name: &str) -> Result<()> {
        self.live
            .walk
            .hunter
            .falconry
            .owners
            .insert(*n, name.into());
        Ok(())
    }
    fn set_falcon_catch(&mut self, n: &usize, catch: FalconCatch) -> Result<()> {
        self.live.walk.hunter.falconry.catches.insert(*n, catch);
        Ok(())
    }
    fn falcon_owner(&mut self, n: &usize) -> Result<String> {
        Ok(self
            .live
            .walk
            .hunter
            .falconry
            .owners
            .get(n)
            .cloned()
            .unwrap_or_default())
    }
    fn falcon_catch(&mut self, n: &usize) -> Result<Option<FalconCatch>> {
        Ok(self.live.walk.hunter.falconry.catches.get(n).copied())
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<usize>> {
        // Repository.findNPC(id): the first NPC of the repository's list
        // with the id.
        Ok(self
            .live
            .inner
            .npcs
            .rows
            .iter()
            .filter(|(_, row)| row.id == id)
            .map(|(node, _)| *node)
            .find(|node| self.live.inner.node_active(*node)))
    }
    fn projectile(
        &mut self,
        source: &Who<usize, usize>,
        victim: &Who<usize, usize>,
        id: i32,
        start_height: i32,
        end_height: i32,
        delay: i32,
        speed: i32,
        angle: i32,
        distance: i32,
    ) -> Result<()> {
        let source = self.p(Self::who(source))?;
        let victim = self.p(Self::who(victim))?;
        let mut sent = self.live.projectile_create(
            &source,
            Some(&victim),
            id,
            start_height,
            end_height,
            delay,
            speed,
            angle,
        );
        sent.distance = distance;
        self.live.projectile_send(sent).map_err(fail)
    }
    fn submit_return(&mut self, p: &usize, pulse: ReturnPulse<usize>) -> Result<()> {
        self.live.walk.hunter.falconry.returns.push((*p, pulse));
        Ok(())
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        self.hunt().random(bound)
    }
    fn math_random(&mut self, max: i32) -> Result<i32> {
        // (int) (Math.random() * (max + 1)): the world's persistent
        // Math.random() stream.
        let drawn = self.live.inner.generators.math_random();
        Ok((drawn * f64::from(max.wrapping_add(1))) as i32)
    }
}

/// An instance zone of the falconry activity (FalconryActivityPlugin).
pub struct FalconryZone;
impl zones::Behavior<Live> for FalconryZone {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(
        &self,
        zone: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
    ) -> zones::Result<bool> {
        let who = host.falconry_who(entity)?;
        fal::activity_enter(&mut Falc { live: host }, &who).map_err(zerr)?;
        zones::base_enter(zone, host, entity)
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        logout: bool,
    ) -> zones::Result<bool> {
        let who = host.falconry_who(entity)?;
        let left = fal::activity_leave(&mut Falc { live: host }, &who, logout).map_err(zerr);
        host.falconry_drain(entity);
        left
    }
    fn teleport(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        _: i32,
        _: Option<&<Live as zones::Host>::Target>,
    ) -> zones::Result<bool> {
        // `(Player) entity`: an NPC fails the cast.
        let Who::Player(p) = host.falconry_who(entity)? else {
            return Err(zones::Error::ClassCast);
        };
        let done = fal::activity_teleport(&mut Falc { live: host }, &p).map_err(zerr);
        host.falconry_drain(entity);
        done
    }
}

/// PiscFalconryListener's map area zone.
pub struct PiscFalconryArea;
impl zones::Behavior<Live> for PiscFalconryArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        logout: bool,
    ) -> zones::Result<bool> {
        let who = host.falconry_who(entity)?;
        let left = fal::area_leave(&mut Falc { live: host }, &who, logout).map_err(zerr);
        host.falconry_drain(entity);
        left.map(|()| true)
    }
}

fn zerr(e: Error) -> zones::Error {
    match e {
        Error::Null => zones::Error::Null,
        Error::Cast => zones::Error::ClassCast,
        other => zones::Error::Binding(format!("{other:?}")),
    }
}

impl Live {
    fn falconry_who(&mut self, entity: &NodeHandle) -> zones::Result<Who<usize, usize>> {
        Ok(match zones::Host::kind(self, entity)? {
            EntityKind::Player => Who::Player(entity.node),
            _ => Who::Npc(entity.node),
        })
    }
    fn falconry_drain(&mut self, entity: &NodeHandle) {
        if self.inner.players.contains_key(&entity.node) {
            self.inner.drain(&P(entity.clone()));
        }
    }

    /// FalconryActivityPlugin (HunterPlugin.newInstance's
    /// ClassScanner.definePlugin: ActivityManager.register) and
    /// PiscFalconryListener's zone (the scan of contentInterfaces).
    pub fn install_falconry(&mut self) -> std::result::Result<(), String> {
        fal::activity_register(&mut Falc { live: self }).map_err(|e| format!("{e:?}"))?;
        self.walk.hunter.falconry.registered = true;
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if scanned.contains(&fal::AREA_CLASS) {
            let [x1, y1, x2, y2, z] = fal::AREA_BORDERS;
            let zone = Zone::new(
                Some("PiscFalconryListenerMapArea"),
                true,
                &[],
                PiscFalconryArea,
            );
            zone.configure(self).map_err(|e| format!("{e:?}"))?;
            zone.register(self, &Borders::with_plane(x1, y1, x2, y2, z))
                .map_err(|e| format!("{e:?}"))?;
        }
        Ok(())
    }

    /// `ActivityManager.start(player, name, login)` (the Falconry stile and
    /// the login plugin): only the falconry activity is held here.
    pub fn activity_start(&mut self, p: &P, name: &str, login: bool) -> Result<bool> {
        if name == crate::world::summoning::fluffy::NAME {
            let result = self
                .manager_start(p, name, login)
                .map_err(|e| Error::Binding(format!("{e:?}")));
            self.inner.drain(p);
            return result;
        }
        if name != fal::NAME {
            return Err(Error::Binding(format!(
                "not ported in the live world: ActivityManager.start of \"{name}\""
            )));
        }
        let result = fal::activity_start(&mut Falc { live: self }, &p.node(), login);
        self.inner.drain(p);
        result
    }

    /// `ActivityManager.getActivity(name).leave(player, logout)`.
    pub fn activity_leave(&mut self, p: &P, name: &str, logout: bool) -> Result<bool> {
        if name != fal::NAME {
            return Err(Error::Binding(format!(
                "not ported in the live world: ActivityManager.getActivity(\"{name}\")"
            )));
        }
        if !self.walk.hunter.falconry.registered {
            return Err(Error::Null);
        }
        let result = fal::activity_leave(&mut Falc { live: self }, &Who::Player(p.node()), logout);
        self.inner.drain(p);
        result
    }

    /// FalconryPlugin.handle(player, npc, option).
    pub fn falconry_option(&mut self, p: &P, npc: usize, option: &str) -> Result<bool> {
        let option = option.to_lowercase();
        let result = fal::handle(&mut Falc { live: self }, &p.node(), &npc, &option);
        self.inner.drain(p);
        result
    }

    /// The equipment plugin's fireEvent(identifier, player, item).
    pub fn falconry_equipment_event(&mut self, p: &P, identifier: &str) -> Result<bool> {
        let result = fal::equipment_event(&mut Falc { live: self }, &p.node(), identifier);
        self.inner.drain(p);
        result
    }

    /// A FalconryCatchPulse by identity: `Some` with whether the runner
    /// drops it.
    pub fn falconry_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let state = &mut self.walk.hunter.falconry;
        let at = state.pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task) = state.pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(true));
        }
        let result = task.update(&mut Falc { live: self }, &owner);
        if let Ok(p) = self.inner.state.retain_node(owner) {
            self.inner.drain(&P(p));
        }
        match result {
            Ok(false) => self.walk.hunter.falconry.pulses.push((handle, owner, task)),
            _ => pulses::stop_base(&handle),
        }
        Some(result)
    }

    /// A FalconryCatchPulse a pulse manager stopped: its `stop()`.
    pub fn falconry_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Option<Result<()>> {
        let state = &mut self.walk.hunter.falconry;
        let at = state.pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (_, owner, mut task) = state.pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(()));
        }
        let result = task.stop(&mut Falc { live: self }, &owner);
        if let Ok(p) = self.inner.state.retain_node(owner) {
            self.inner.drain(&P(p));
        }
        Some(result)
    }

    /// A return pulse whose player logged out: the original's body still
    /// runs (its message goes to a player no longer in the world, so only
    /// the projectile and the falcon's clear are seen).
    fn falconry_return_offline(&mut self, pulse: &mut ReturnPulse<usize>) -> Result<bool> {
        if !self.inner.node_active(pulse.falcon) || !pulse.running {
            return Ok(true);
        }
        pulse.ticks_passed += 1;
        if pulse.ticks_passed < 100 {
            return Ok(false);
        }
        pulse.running = false;
        let mut f = Falc { live: self };
        if let Some(matthias) = fal::Host::find_npc(&mut f, fal::MATTHIAS)? {
            fal::Host::projectile(
                &mut f,
                &Who::Npc(pulse.kebbit),
                &Who::Npc(matthias),
                fal::PROJECTILE,
                40,
                36,
                41,
                80,
                5,
                32,
            )?;
            fal::Host::npc_clear(&mut f, &pulse.falcon)?;
        }
        Ok(true)
    }

    /// The falcons' return pulses the world pulser holds, once a tick.
    pub fn falconry_tick(&mut self) {
        let returns = std::mem::take(&mut self.walk.hunter.falconry.returns);
        let mut kept = Vec::new();
        for (owner, mut pulse) in returns {
            // The pulse's body messages the player it was made for.
            let result = if self.inner.players.contains_key(&owner) {
                pulse.update(&mut Falc { live: self }, &owner)
            } else {
                self.falconry_return_offline(&mut pulse)
            };
            match result {
                Ok(false) => kept.push((owner, pulse)),
                Ok(true) => {}
                Err(e) => self
                    .inner
                    .log_line(format!("{} failed: {e:?}", fal::RETURN_CLASS)),
            }
            if let Ok(p) = self.inner.state.retain_node(owner) {
                self.inner.drain(&P(p));
            }
        }
        kept.append(&mut self.walk.hunter.falconry.returns);
        self.walk.hunter.falconry.returns = kept;
        // The attributes of falcons no longer in the world.
        let gone: Vec<usize> = (self.walk.hunter.falconry.owners.keys())
            .chain(self.walk.hunter.falconry.catches.keys())
            .copied()
            .filter(|n| !self.inner.node_active(*n))
            .collect();
        for n in gone {
            self.walk.hunter.falconry.owners.remove(&n);
            self.walk.hunter.falconry.catches.remove(&n);
        }
    }
}
