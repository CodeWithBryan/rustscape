//! Puro Puro in the live world (`world::hunter::puro`, corpus
//! `fixtures/hunter` group 10): PuroPuroPlugin's "puro puro" zone on region
//! 10307 (installed with HunterPlugin, its `enter` and `leave` from the
//! zone monitors, its `interact` on the wheat through
//! super::super::content_zones), the wheat's PULSE and wheat pulses, the
//! PuroOptionHandler (the jar generator's and the impling scroll's item
//! options, Elnock's "trade"), CropCircleController (its tick listener and
//! its "enter", "leave" and "quick-leave" listeners) and
//! ImpDefenderBehavior (its tick before the NPC kernel, as the impling
//! behaviours', and its onCreation over the spawned imp defenders at the
//! first tick listener call).
//!
//! Deviations, by name (docs/hunter.md "Live world"): PULSE, the wheat
//! pulses and the defenders' TryReleasePulse run on the content tick (at
//! CropCircleController's place among the tick listeners), not on the world
//! pulser and the NPC's pulse manager; `RegionManager.getLocalPlayers` is
//! the players within the distance in node order. Elnock's "trade" runs
//! ElnockInquisitorDialogue's `openShop` (world::content's port);
//! CropCircleController's login listener sends its message at the login.
use super::super::{P, combat::Attr, host::Live};
use super::agility::PlayerCall;
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    inventory::item::{Handle as ItemHandle, Item},
    player::attributes::{AttributeLocation, AttributeValue},
    world::{
        animation::Animation,
        doors::{Handle as Scenery, Location},
        hunter::{
            Error, Host as _, Loc, Placement, Result, implings as imp,
            puro::{self, CropCircle, Node as PNode, Puro, ReleasePulse, WheatPulse, Who},
        },
        player_walk::NodeHandle,
        zones,
    },
};
use std::collections::HashMap;

/// PuroOptionHandler's object on the item definitions.
#[derive(Clone, Copy, Debug)]
pub struct PuroOptionHandler;
impl option_handler::NativeOptionHandler for PuroOptionHandler {}

/// CropCircleController's listeners in the InteractionListeners registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CropListener {
    /// "enter" on the crop circle's centre (24991).
    Enter,
    /// "leave" and "quick-leave" on the maze's exit (25014).
    Leave,
}
impl crate::world::component_objects::NativeObject for CropListener {}

/// A pulse on the world pulser: PULSE (the static [`Puro`]) or one wheat
/// object's.
pub enum WorldPulse {
    Wheat,
    Set(WheatPulse<Scenery>),
}

/// Puro Puro's state in this world.
#[derive(Default)]
pub struct PuroState {
    pub installed: bool,
    pub zone: Option<zones::Zone<Live>>,
    pub option: Option<option_handler::Handle>,
    /// PuroPuroPlugin's and CropCircleController's statics.
    pub plugin: Puro<Scenery>,
    pub crop: CropCircle<Scenery>,
    pub pulses: Vec<WorldPulse>,
    /// The defenders' TryReleasePulse (one per NPC: `pulseManager.run`
    /// replaces the running one) and their capture attributes (player,
    /// jar id).
    pub releases: Vec<(usize, ReleasePulse)>,
    pub captures: HashMap<usize, (usize, i32)>,
    /// Whether onCreation ran over the spawned imp defenders.
    pub created: bool,
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn location([x, y, z]: Loc) -> Location {
    Location::new(x, y, z)
}

/// The Puro Puro classes' host over the live world.
pub struct Pur<'a> {
    pub live: &'a mut Live,
}
impl Pur<'_> {
    fn p(&mut self, node: usize) -> Result<P> {
        self.live.inner.state.retain_node(node).map(P).map_err(fail)
    }
    fn hunt(&mut self) -> super::hunter::Hunt<'_> {
        super::hunter::Hunt { live: self.live }
    }
    fn imp(&mut self) -> imp_host::Imp<'_> {
        imp_host::Imp { live: self.live }
    }
    fn state(&mut self) -> &mut PuroState {
        &mut self.live.walk.hunter.puro
    }
    fn call(&mut self, p: usize, call: PlayerCall) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .content_player_call(&p, call)
            .map_err(Error::Binding)
    }
    fn who_node(who: &Who<usize, usize>) -> usize {
        match who {
            Who::Player(n) | Who::Npc(n) => *n,
        }
    }
}
use super::implings as imp_host;

impl puro::Host for Pur<'_> {
    type Player = usize;
    type Npc = usize;
    type Scenery = Scenery;
    type Item = ItemHandle;

    fn set_zone_uid(&mut self, uid: i32) -> Result<()> {
        let zone = self.state().zone.clone().ok_or(Error::Null)?;
        zone.set_uid(uid);
        Ok(())
    }
    fn register_region(&mut self, region: i32) -> Result<()> {
        let zone = self.state().zone.clone().ok_or(Error::Null)?;
        zone.register_region(self.live, region).map_err(fail)
    }
    fn define_plugin(&mut self, class: &str) -> Result<()> {
        // The three dialogues are content-kit ports (the dialogue registry
        // holds them); the option handler's newInstance puts its keys.
        if class == puro::OPTION_CLASS {
            puro::option_new_instance(self)?;
        }
        Ok(())
    }
    fn put_npc_handler(&mut self, id: i32, key: &str) -> Result<()> {
        self.live
            .put_content_npc_handler(id, key, puro::OPTION_CLASS);
        Ok(())
    }
    fn put_item_handler(&mut self, id: i32, key: &str) -> Result<()> {
        let handler = self.state().option.clone().ok_or(Error::Null)?;
        let definition = self.live.inner.items.for_id(id);
        definition
            .write()
            .handlers
            .insert(key.to_owned(), Property::OptionHandler(handler));
        Ok(())
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn api_ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        self.hunt().random(bound)
    }
    fn random_double(&mut self, max: f64) -> Result<f64> {
        // ThreadLocalRandom.current().nextDouble(0.0, max).
        self.live
            .inner
            .generators
            .thread_local_next_double(0.0, max)
            .map_err(fail)
    }
    fn kotlin_random(&mut self, size: i32) -> Result<i32> {
        // Kotlin's Random.Default is the world thread's ThreadLocalRandom.
        self.live
            .inner
            .generators
            .thread_local_next_int(size)
            .ok_or(Error::Null)
    }
    fn borders_random_loc(&mut self, [x1, y1, x2, y2]: [i32; 4]) -> Result<Loc> {
        // Two `new Random().nextInt(..)` (an axis of one tile draws none).
        let mut axis = |a: i32, b: i32| -> Result<i32> {
            if b - a == 0 {
                return Ok(a);
            }
            let generators = &mut self.live.inner.generators;
            let mut random = generators.construct_unseeded(|n| n as i64);
            Ok(random.next_bound(b - a + 1).ok_or(Error::Null)? + a)
        };
        let x = axis(x1, x2)?;
        let y = axis(y1, y2)?;
        Ok([x, y, 0])
    }
    fn new_scenery(&mut self, id: i32, at: Loc, kind: i32, rotation: i32) -> Result<Scenery> {
        self.hunt().new_scenery(Placement {
            id,
            location: at,
            kind,
            rotation,
        })
    }
    fn scenery_add(&mut self, object: &Scenery) -> Result<()> {
        self.hunt().add_scenery(object).map(|_| ())
    }
    fn scenery_remove(&mut self, object: &Scenery) -> Result<bool> {
        self.hunt().remove_scenery(object)
    }
    fn scenery_location(&mut self, object: &Scenery) -> Result<Loc> {
        Ok(object.read().location.coordinates())
    }
    fn object_at(&mut self, at: Loc) -> Result<bool> {
        self.hunt().object_at(at).map(|o| o.is_some())
    }
    fn animate_scenery(&mut self, object: &Scenery, id: i32) -> Result<()> {
        let animated = {
            let o = object.read();
            crate::world::command_packets::AnimatedObject {
                location: o.location.coordinates(),
                kind: o.shape,
                rotation: o.rotation,
            }
        };
        self.live
            .flag_scenery_animation(animated, id)
            .map_err(Error::Binding)
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        self.hunt().animation_duration(id)
    }
    fn submit_wheat_pulse(&mut self) -> Result<()> {
        self.state().pulses.push(WorldPulse::Wheat);
        Ok(())
    }
    fn submit_world_pulse(&mut self, pulse: WheatPulse<Scenery>) -> Result<()> {
        self.state().pulses.push(WorldPulse::Set(pulse));
        Ok(())
    }
    fn send_news(&mut self, message: &str) -> Result<()> {
        // Repository.sendNews(message, 12, "CC6600").
        let repository = self.live.repository.clone();
        repository
            .send_news(self.live, message, 12, "CC6600", false)
            .map_err(fail)
    }
    fn base_enter(&mut self, e: &Who<usize, usize>) -> Result<bool> {
        let zone = self.state().zone.clone().ok_or(Error::Null)?;
        let entity = self
            .live
            .inner
            .state
            .retain_node(Self::who_node(e))
            .map_err(fail)?;
        zones::base_enter(&zone, self.live, &entity).map_err(fail)
    }
    fn base_leave(&mut self, _: &Who<usize, usize>, _: bool) -> Result<bool> {
        Ok(true)
    }
    fn minimap_state(&mut self, p: &usize, state: i32) -> Result<()> {
        self.call(*p, PlayerCall::MinimapState(state))
    }
    fn close_interface(&mut self, p: &usize) -> Result<()> {
        self.call(*p, PlayerCall::CloseInterface)
    }
    fn close_overlay(&mut self, p: &usize) -> Result<()> {
        self.call(*p, PlayerCall::CloseOverlay)
    }
    fn has_overlay(&mut self, p: &usize) -> Result<bool> {
        let p = self.p(*p)?;
        let manager = self.live.inner.canonical(&p).player.manager();
        Ok(manager.fields.read().overlay.is_some())
    }
    fn open_overlay(&mut self, p: &usize, id: i32) -> Result<()> {
        self.call(*p, PlayerCall::OpenOverlay(id))
    }
    fn in_zone(&mut self, p: &usize, name: &str) -> Result<bool> {
        let p = self.p(*p)?;
        self.live.monitor(&p.0).is_in_zone(Some(name)).map_err(fail)
    }
    fn player_location(&mut self, p: &usize) -> Result<Loc> {
        self.hunt().player_location(p)
    }
    fn static_level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        self.hunt()
            .static_level(&crate::world::hunter::Who::Player(*p), skill)
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        self.hunt().message(p, text)
    }
    fn api_message(&mut self, p: &usize, text: &str) -> Result<()> {
        self.hunt().message(p, text)
    }
    fn send_dialogue(&mut self, p: &usize, lines: &[&str]) -> Result<()> {
        let p = self.p(*p)?;
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_dialogue(self.live, Some(&super::super::talk::lines(lines)));
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn api_send_dialogue(&mut self, p: &usize, message: &str) -> Result<()> {
        // ContentAPI sendDialogue: `splitLines(message, 54)`.
        let lines = crate::world::content_api::ui::split_lines(message, 54).map_err(fail)?;
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        self.send_dialogue(p, &lines)
    }
    fn inventory_contains(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.hunt().contains(p, id, amount)
    }
    fn inventory_contains_item(&mut self, p: &usize, id: i32) -> Result<bool> {
        self.hunt().contains(p, id, 1)
    }
    fn inventory_add(&mut self, p: &usize, id: i32) -> Result<bool> {
        self.hunt().add_item(p, id, 1).map(|()| true)
    }
    fn inventory_remove(&mut self, p: &usize, item: &ItemHandle) -> Result<bool> {
        let id = item.read().id();
        self.hunt().remove_item(p, id, 1)
    }
    fn api_remove_item(&mut self, p: &usize, id: i32) -> Result<bool> {
        self.hunt().remove_item(p, id, 1)
    }
    fn set_attribute_true(&mut self, p: &usize, key: &str) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .set_value(key, Some(AttributeValue::Bool(true)));
        Ok(())
    }
    fn set_location_attribute(&mut self, p: &usize, key: &str, [x, y, z]: Loc) -> Result<()> {
        let p = self.p(*p)?;
        let value = AttributeValue::Location(AttributeLocation::new(x, y, z));
        self.live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .set_value(key, Some(value));
        Ok(())
    }
    fn location_attribute(&mut self, p: &usize, key: &str, default: Loc) -> Result<Loc> {
        let p = self.p(*p)?;
        let value = self.live.inner.canonical(&p).player.attributes().get(key);
        match value {
            None => Ok(default),
            Some(AttributeValue::Location(l)) => Ok(l.coordinates()),
            Some(other) => Err(Error::Binding(format!(
                "the {key} attribute is not a Location ({})",
                other.java_string()
            ))),
        }
    }
    fn lock(&mut self, p: &usize, ticks: i32) -> Result<()> {
        self.hunt()
            .lock(&crate::world::hunter::Who::Player(*p), ticks)
    }
    fn animate(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .entity_visualize(&p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn force_move(
        &mut self,
        p: &usize,
        start: Loc,
        dest: Loc,
        start_arrive: i32,
        dest_arrive: i32,
        anim: i32,
    ) -> Result<()> {
        self.call(
            *p,
            PlayerCall::ForceMove {
                start,
                dest,
                start_arrive,
                dest_arrive,
                anim,
            },
        )
    }
    fn teleport_puro(&mut self, p: &usize, to: Loc) -> Result<bool> {
        let p = self.p(*p)?;
        let at = location(to);
        let sent = self.live.with_teleports(|t| {
            let manager = crate::world::teleport::Host::teleporter(t, &p)?;
            manager.send_type(
                t,
                Some(&at),
                Some(crate::world::teleport::TeleportType::PuroPuro),
            )
        });
        self.live.inner.drain(&p);
        sent.map_err(fail)
    }
    fn open_elnock_shop(&mut self, p: &usize) -> Result<()> {
        // ElnockInquisitorDialogue.openShop (world::content's port).
        let p = self.p(*p)?;
        crate::world::content::minigame::elnock_inquisitor_dialogue::open_shop(self.live, &p.0)
            .map_err(fail)
    }
    fn item_charge(&mut self, item: &ItemHandle) -> Result<i32> {
        Ok(item.read().charge())
    }
    fn set_item_charge(&mut self, item: &ItemHandle, charge: i32) -> Result<()> {
        item.write().set_charge(charge);
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.hunt().item_name(id)
    }
    fn set_walks(&mut self, n: &usize, walks: bool) -> Result<()> {
        imp::Host::set_walks(&mut self.imp(), n, walks)
    }
    fn set_never_walks(&mut self, n: &usize, never: bool) -> Result<()> {
        imp::Host::set_never_walks(&mut self.imp(), n, never)
    }
    fn set_walk_radius(&mut self, n: &usize, radius: i32) -> Result<()> {
        imp::Host::set_walk_radius(&mut self.imp(), n, radius)
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        imp::Host::npc_location(&mut self.imp(), n)
    }
    fn next_capture_tick(&mut self, n: &usize) -> Result<i32> {
        Ok(match self.live.inner.attribute(*n, "next-capture-tick") {
            Some(Attr::Int(v)) => v,
            _ => 0,
        })
    }
    fn set_next_capture_tick(&mut self, n: &usize, tick: i32) -> Result<()> {
        self.live
            .inner
            .set_attribute(*n, "next-capture-tick", Attr::Int(tick));
        Ok(())
    }
    fn set_capture(&mut self, n: &usize, player: &usize, jar: i32) -> Result<()> {
        self.state().captures.insert(*n, (*player, jar));
        Ok(())
    }
    fn capture(&mut self, n: &usize) -> Result<(Option<usize>, Option<i32>)> {
        Ok(match self.state().captures.get(n) {
            Some((p, jar)) => (Some(*p), Some(*jar)),
            None => (None, None),
        })
    }
    fn local_players(&mut self, [x, y, z]: Loc, distance: i32) -> Result<Vec<usize>> {
        let mut near = Vec::new();
        let nodes: Vec<usize> = self.live.inner.players.keys().copied().collect();
        for node in nodes {
            let Some(at) = self.live.inner.state.node_location(node).map_err(fail)? else {
                continue;
            };
            let [px, py, pz] = at.coordinates();
            if pz == z && (px - x).abs() <= distance && (py - y).abs() <= distance {
                near.push(node);
            }
        }
        Ok(near)
    }
    fn submit_release_pulse(&mut self, n: &usize, pulse: ReleasePulse) -> Result<()> {
        let releases = &mut self.state().releases;
        releases.retain(|(npc, _)| npc != n);
        releases.push((*n, pulse));
        Ok(())
    }
    fn npc_face(&mut self, n: &usize, player: &usize) -> Result<()> {
        let target = self.p(*player)?;
        self.live
            .npc_face(
                *n,
                Some(super::super::combat::masks::FaceTarget::Player(target.0)),
            )
            .map(|_| ())
            .map_err(fail)
    }
    fn npc_animate(&mut self, n: &usize, id: i32) -> Result<()> {
        let npc = self.p(*n)?;
        self.live
            .entity_visualize(&npc, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn npc_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        imp::Host::send_chat(&mut self.imp(), n, text)
    }
    fn npc_reset_face(&mut self, n: &usize) -> Result<()> {
        // resetFace(entity): face(null), then faceLocation(its location).
        self.live.npc_face(*n, None).map_err(fail)?;
        let at = imp::Host::npc_location(&mut self.imp(), n)?;
        self.live
            .npc_face_location(*n, Some(location(at)))
            .map(|_| ())
            .map_err(fail)
    }
    fn ground_create(&mut self, id: i32, at: Loc, owner: &usize) -> Result<()> {
        let owner = self.p(*owner)?;
        let item = Shared::new(Item::new(id, 1, 1000, &self.live.inner.items));
        let manager = self.live.walk.ground.manager.clone();
        crate::world::ground_manager::create_at(
            self.live,
            &manager,
            Some(item),
            Some(location(at)),
            Some(owner.0.clone()),
        )
        .map(|_| ())
        .map_err(fail)
    }
}

/// PuroPuroPlugin as a MapZone of the live world.
pub struct PuroZone;
impl PuroZone {
    fn who(host: &Live, entity: &NodeHandle) -> Who<usize, usize> {
        if host.inner.players.contains_key(&entity.node) {
            Who::Player(entity.node)
        } else {
            Who::Npc(entity.node)
        }
    }
}
impl zones::Behavior<Live> for PuroZone {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(
        &self,
        _: &zones::Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
    ) -> zones::Result<bool> {
        let who = Self::who(host, entity);
        host.with_puro(|state, h| state.enter(h, &who))
            .map_err(|e| zones::Error::Binding(format!("PuroPuroPlugin.enter: {e:?}")))
    }
    fn leave(
        &self,
        _: &zones::Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        logout: bool,
    ) -> zones::Result<bool> {
        let who = Self::who(host, entity);
        host.with_puro(|state, h| state.leave(h, &who, logout))
            .map_err(|e| zones::Error::Binding(format!("PuroPuroPlugin.leave: {e:?}")))
    }
}

impl Live {
    /// Runs PuroPuroPlugin's static state against the world.
    fn with_puro<T>(
        &mut self,
        f: impl FnOnce(&mut Puro<Scenery>, &mut Pur<'_>) -> Result<T>,
    ) -> Result<T> {
        let mut state = std::mem::take(&mut self.walk.hunter.puro.plugin);
        let out = f(&mut state, &mut Pur { live: self });
        self.walk.hunter.puro.plugin = state;
        out
    }

    /// PuroPuroPlugin.newInstance (if the class scan names it) and
    /// CropCircleController's defineListeners.
    pub fn install_puro(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&puro::PLUGIN_CLASS) {
            return Ok(());
        }
        // `new PuroPuroPlugin()`: MapZone("puro puro", true), SAFE.
        let zone = zones::Zone::new(Some(puro::ZONE), true, &[], PuroZone);
        zone.set_zone_type(zones::ZoneType::Safe.id());
        let state = &mut self.walk.hunter.puro;
        state.zone = Some(zone);
        state.option = Some(option_handler::Handler::new(
            puro::OPTION_CLASS,
            PuroOptionHandler,
        ));
        state.installed = true;
        self.with_puro(|s, h| s.new_instance(h))
            .map_err(|e| format!("{}.newInstance: {e:?}", puro::PLUGIN_CLASS))?;
        self.install_crop_listeners()
    }

    fn install_crop_listeners(&mut self) -> std::result::Result<(), String> {
        use crate::world::interaction_listeners::{Function, FunctionKind, Kind};
        let handlers: [(i32, &str, usize, CropListener); 3] = [
            (puro::CIRCLE_CENTER, "enter", 1, CropListener::Enter),
            (puro::PURO_EXIT, "leave", 2, CropListener::Leave),
            (puro::PURO_EXIT, "quick-leave", 2, CropListener::Leave),
        ];
        let registry = self.item_actions.listeners.clone();
        for (id, option, n, handler) in handlers {
            let lambda = format!("{}$defineListeners${n}", puro::CROP_CLASS);
            let function = Function::new(FunctionKind::On, lambda, handler);
            let texts = vec![option.encode_utf16().collect::<Vec<u16>>()];
            let ctx = super::Ctx(self);
            registry
                .add_ids(&ctx, &[id], Kind::Scenery.ordinal(), &texts, function)
                .map_err(|e| format!("{}.defineListeners: {e:?}", puro::CROP_CLASS))?;
        }
        Ok(())
    }

    /// A CropCircleController listener at its arrival (always true).
    pub fn crop_listener_on(&mut self, listener: CropListener, p: &P) -> Result<bool> {
        let mut host = Pur { live: self };
        let result = match listener {
            CropListener::Enter => puro::circle_enter(&mut host, &p.node()),
            CropListener::Leave => puro::circle_leave(&mut host, &p.node()),
        };
        self.inner.drain(p);
        result
    }

    /// PuroOptionHandler's handler object.
    pub fn is_puro_option(handle: &option_handler::Handle) -> bool {
        handle.read().value::<PuroOptionHandler>().is_some()
    }

    /// PuroOptionHandler.handle(player, item, option) of an inventory item.
    pub fn puro_item_option(&mut self, p: &P, item: ItemHandle, option: &str) -> Result<bool> {
        let id = item.read().id();
        let node = PNode::Item(item, id);
        let result = puro::option_handle(&mut Pur { live: self }, &p.node(), &node, option);
        self.inner.drain(p);
        result
    }

    /// PuroOptionHandler.handle(player, npc, option) (Elnock's "trade").
    pub fn puro_npc_option(&mut self, p: &P, npc: usize, option: &str) -> Result<bool> {
        let id = self.inner.npcs.rows.get(&npc).map_or(-1, |row| row.id);
        let node = PNode::Npc(npc, id);
        let result = puro::option_handle(&mut Pur { live: self }, &p.node(), &node, option);
        self.inner.drain(p);
        result
    }

    /// PuroPuroPlugin.interact's body for the wheat it takes: `pushThrough`.
    pub fn puro_push(&mut self, p: &P, object: &Scenery) -> Result<()> {
        let result = puro::push_through(&mut Pur { live: self }, &p.node(), object);
        self.inner.drain(p);
        result
    }

    /// CropCircleController.tick() at its place among the tick listeners,
    /// after the wheat's world pulses and the defenders' release pulses
    /// (see the module's deviations).
    pub fn puro_tick(&mut self) -> std::result::Result<(), String> {
        if !self.walk.hunter.puro.installed {
            return Ok(());
        }
        if !self.walk.hunter.puro.created {
            self.walk.hunter.puro.created = true;
            let nodes: Vec<usize> = self
                .inner
                .npcs
                .rows
                .iter()
                .filter(|(_, row)| row.active && row.id == puro::DEFENDER)
                .map(|(n, _)| *n)
                .collect();
            for n in nodes {
                puro::defender_on_creation(&mut Pur { live: self }, &n)
                    .map_err(|e| format!("{}.onCreation: {e:?}", puro::DEFENDER_CLASS))?;
            }
        }
        let pulses = std::mem::take(&mut self.walk.hunter.puro.pulses);
        let mut kept = Vec::new();
        for mut pulse in pulses {
            let done = match &mut pulse {
                WorldPulse::Wheat => self.with_puro(|s, h| s.pulse_update(h)),
                WorldPulse::Set(set) => set.update(&mut Pur { live: self }),
            }
            .map_err(|e| format!("{}'s pulse: {e:?}", puro::PLUGIN_CLASS))?;
            if !done {
                kept.push(pulse);
            }
        }
        kept.append(&mut self.walk.hunter.puro.pulses);
        self.walk.hunter.puro.pulses = kept;
        let releases = std::mem::take(&mut self.walk.hunter.puro.releases);
        let mut kept = Vec::new();
        for (n, mut pulse) in releases {
            if !self.inner.node_active(n) {
                continue;
            }
            let done = pulse
                .update(&mut Pur { live: self }, &n)
                .map_err(|e| format!("{}$TryReleasePulse: {e:?}", puro::DEFENDER_CLASS))?;
            if !done {
                kept.push((n, pulse));
            }
        }
        // A release submitted during the pass replaces the NPC's.
        let added = std::mem::take(&mut self.walk.hunter.puro.releases);
        kept.retain(|(n, _)| !added.iter().any(|(m, _)| m == n));
        kept.extend(added);
        self.walk.hunter.puro.releases = kept;
        let mut crop = std::mem::take(&mut self.walk.hunter.puro.crop);
        let ticked = crop.tick(&mut Pur { live: self });
        self.walk.hunter.puro.crop = crop;
        ticked.map_err(|e| format!("{}.tick: {e:?}", puro::CROP_CLASS))
    }

    /// CropCircleController.login as a login listener (the class is one of
    /// GameWorld.loginListeners when the class scan names it).
    pub fn crop_login(&mut self, p: &P) -> Result<()> {
        let crop = std::mem::take(&mut self.walk.hunter.puro.crop);
        let result = crop.login(&mut Pur { live: self }, &p.node());
        self.walk.hunter.puro.crop = crop;
        result
    }

    /// A player left the world: a defender's capture of it and the pending
    /// TryReleasePulse go (the original's pulse would run on the departed
    /// Player object; here its slot is gone, so the release is cancelled).
    pub fn puro_logout(&mut self, node: usize) {
        let puro = &mut self.walk.hunter.puro;
        let held: Vec<usize> = puro
            .captures
            .iter()
            .filter(|(_, (player, _))| *player == node)
            .map(|(npc, _)| *npc)
            .collect();
        for npc in &held {
            puro.captures.remove(npc);
        }
        puro.releases.retain(|(npc, _)| !held.contains(npc));
    }

    /// ImpDefenderBehavior.tick of an imp defender (true: the kernel goes on).
    pub fn puro_defender_tick(&mut self, n: usize) -> std::result::Result<(), String> {
        if !self.walk.hunter.puro.installed {
            return Ok(());
        }
        puro::defender_tick(&mut Pur { live: self }, &n)
            .map(|_| ())
            .map_err(|e| format!("{}.tick: {e:?}", puro::DEFENDER_CLASS))
    }
}
