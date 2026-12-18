//! The canoes along the River Lum (`world::canoe`: CanoeListener) over the
//! live world: its registrations in the InteractionListeners registry and
//! the interface listeners when the class scan names the class, the
//! scenery lambdas at their arrival, the destination overrides, the queued
//! scripts (`scripts::Queued::Canoe`), the onOpen listeners of 52 and 53
//! (recorded while this binding's own `openInterface` runs and run right
//! after it returns; an open of those interfaces from anywhere else is
//! refused by name), their buttons, and the shaping pulse and the ride
//! among the agility binding's pulses (`Kept::Canoe`, on the player's pulse
//! manager).
use super::{
    super::{
        super::host::Live,
        woodcutting::{Bound, PLAYER, Target as Gathered, bind},
    },
    Agile, Kept, P, fail,
};
use crate::{
    definitions::item::Shared,
    pulses,
    world::{
        agility::{self as ag, Error, Result},
        canoe::{self as canoe, CanoePulse, Handler, Loc, Registration, Script, Target},
        doors,
        gathering::tools::Tool,
        interaction_listeners::{Function, FunctionKind},
        interface_listeners::Callback,
    },
};

/// A CanoeListener scenery lambda (`on`) in the InteractionListeners
/// registry.
#[derive(Clone, Copy, Debug)]
pub struct CanoeFn(pub Handler);
impl crate::world::component_objects::NativeObject for CanoeFn {}

/// A CanoeListener destination override: true the float tile.
#[derive(Clone, Copy, Debug)]
pub struct CanoeDest(pub bool);
impl crate::world::component_objects::NativeObject for CanoeDest {}

/// CanoeListener's interface listeners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanoeIface {
    Open,
    Button,
}
impl crate::world::component_objects::NativeObject for CanoeIface {}

/// This binding's state: while its own open runs, the onOpen listeners of
/// 52 and 53 are recorded (player node, interface) and run right after.
#[derive(Default)]
pub struct CanoeWorld {
    pub opening: bool,
    pub opened: Vec<(usize, i32)>,
}

/// `canoe::Host` over the agility binding's host.
struct Canoe<'a, 'b> {
    agile: &'b mut Agile<'a>,
}

impl Canoe<'_, '_> {
    fn live(&mut self) -> &mut Live {
        self.agile.live
    }
    fn p(&self) -> Result<P> {
        self.agile.p()
    }
    fn ui<T>(
        &mut self,
        f: impl FnOnce(
            &mut Live,
            &crate::world::player_walk::NodeHandle,
        ) -> crate::world::activities::Result<T>,
    ) -> Result<T> {
        let p = self.p()?;
        let done = f(self.live(), &p.0).map_err(fail);
        self.live().inner.drain(&p);
        done
    }
    /// The scenery the lambda was given (the clicked child), by id and tile.
    fn object(&mut self, scenery: Target) -> Result<doors::Handle> {
        if let Some(o) = self.agile.object.clone().filter(|o| {
            let o = o.read();
            o.id == scenery.id && o.location.coordinates() == scenery.location
        }) {
            return Ok(o);
        }
        Err(Error::Binding(format!(
            "a canoe station other than the clicked one: {scenery:?}"
        )))
    }
}

impl canoe::Host for Canoe<'_, '_> {
    fn register(&mut self, r: Registration) -> Result<()> {
        use crate::world::interaction_listeners::Kind as K;
        let live = self.live();
        let utf = |options: &[&str]| -> Vec<Vec<u16>> {
            options.iter().map(|o| o.encode_utf16().collect()).collect()
        };
        let registry = live.item_actions.listeners.clone();
        let scenery = K::Scenery.ordinal();
        match r {
            Registration::Dest(float, options) => {
                let lambda = format!(
                    "{}$defineDestinationOverrides${}",
                    canoe::CLASS,
                    1 + float as i32
                );
                let ctx = super::super::Ctx(live);
                let f = Function::new(FunctionKind::Destination, lambda, CanoeDest(float));
                registry
                    .add_destinations(&ctx, scenery, Some(&canoe::STATION_IDS), &utf(options), f)
                    .map_err(fail)
            }
            Registration::On(handler, options) => {
                let n = match handler {
                    Handler::Chop => 1,
                    Handler::Shape => 2,
                    Handler::Float => 3,
                    Handler::Paddle => 4,
                };
                let lambda = format!("{}$defineListeners${n}", canoe::CLASS);
                let ctx = super::super::Ctx(live);
                let f = Function::new(FunctionKind::On, lambda, CanoeFn(handler));
                registry
                    .add_ids(&ctx, &canoe::STATION_IDS, scenery, &utf(options), f)
                    .map_err(fail)
            }
            Registration::Open(id) => live
                .listeners
                .add_open(id, Callback::open(CanoeIface::Open))
                .map_err(fail),
            Registration::Button(id) => live
                .listeners
                .add(id, None, Callback::button(CanoeIface::Button))
                .map_err(fail),
        }
    }
    fn location(&mut self) -> Result<Loc> {
        ag::Host::player_location(self.agile)
    }
    fn hatchet(&mut self) -> Result<Option<Tool>> {
        // SkillingTool.getHatchet over the gathering host.
        let p = self.p()?;
        self.live()
            .gather_at(&p, Gathered::None, "woodcutting", |g| {
                crate::world::gathering::tools::get_hatchet(g, PLAYER)
            })
            .map_err(fail)
    }
    fn config_file(&mut self, scenery: Target) -> Result<Option<i32>> {
        // `node.asScenery().definition.configFile`: the child's definition,
        // whose configFileId getChildObject set from the wrapper's.
        let object = self.object(scenery)?;
        let definition = object.read().definition.clone().ok_or(Error::Null)?;
        let file = definition.read().config_file_id;
        Ok((file != -1).then_some(file))
    }
    fn message(&mut self, text: &str) -> Result<()> {
        ag::Host::api_message(self.agile, text)
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        let p = self.p()?;
        crate::world::combat_swing::Host::static_level(self.live(), &p, skill).map_err(fail)
    }
    fn dynamic_level(&mut self, skill: i32) -> Result<i32> {
        ag::Host::level(self.agile, skill)
    }
    fn familiar_boost(&mut self, skill: i32) -> Result<i32> {
        // familiarManager.getBoost(skill).
        let p = self.p()?;
        Ok(self
            .live()
            .familiar_of_player(p.node())
            .map_or(0, |f| f.get_boost(skill)))
    }
    fn duration(&mut self, animation: i32) -> Result<i32> {
        ag::Host::animation_duration(self.agile, animation)
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        ag::Host::lock_for(self.agile, ticks)
    }
    fn unlock(&mut self) -> Result<()> {
        let p = self.p()?;
        self.live().inner.state.locks(&p.0).map_err(fail)?.unlock();
        Ok(())
    }
    fn face(&mut self, at: Loc) -> Result<()> {
        ag::Host::face_location(self.agile, at)
    }
    fn animate(&mut self, animation: i32) -> Result<()> {
        // ContentAPI.animate(player, anim): `entity.animate(anim)`.
        ag::Host::player_animate(self.agile, animation)
    }
    fn animator_stop(&mut self) -> Result<()> {
        // Animator.stop(): `animate(Animation.RESET)`.
        let p = self.p()?;
        let reset = crate::world::animation::Animation::with(
            -1,
            0,
            Some(crate::world::animation::Priority::VeryHigh),
        );
        self.live()
            .entity_visualize(&p, Some(reset), None)
            .map_err(fail)
    }
    fn queue_script(&mut self, delay: i32, script: Script) -> Result<()> {
        let p = self.p()?;
        let lambda = match script {
            Script::Chop { .. } => format!("{}$defineListeners$1$1", canoe::CLASS),
            Script::Float { .. } => format!("{}$defineListeners$3$1", canoe::CLASS),
        };
        let function = Function::new(
            FunctionKind::Void,
            lambda,
            super::super::super::scripts::Queued::Canoe(script),
        );
        let call = super::super::super::scripts::ScriptCall::Queue(
            function,
            delay,
            crate::scripts::Strength::Soft,
            false,
        );
        self.live().script_call(&p, call).map(|_| ()).map_err(fail)
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        ag::Host::delay_script(self.agile, ticks)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        ag::Host::stop_executing(self.agile)
    }
    fn set_varbit(&mut self, varbit: i32, value: i32) -> Result<()> {
        let p = self.p()?;
        let done = crate::world::login::Host::set_varbit(self.live(), &p, varbit, value, false)
            .map_err(fail);
        self.live().inner.drain(&p);
        done
    }
    fn animate_scenery_for(&mut self, scenery: Target, animation: i32) -> Result<()> {
        // sendSceneryAnimation(object, animation, global = false): the
        // AnimateObjectPacket to the player alone.
        let object = self.object(scenery)?;
        let animated = {
            let o = object.read();
            crate::world::command_packets::AnimatedObject {
                location: o.location.coordinates(),
                kind: o.shape,
                rotation: o.rotation,
            }
        };
        let p = self.p()?;
        let last = self
            .live()
            .inner
            .canonical(&p)
            .render
            .read()
            .last_scene
            .clone()
            .map(|l| l.coordinates());
        let frame = crate::world::command_packets::animate_object(animated, animation, last)
            .map_err(fail)?;
        // The original's one buffer holds two packets: the zone origin (26,
        // two bytes) and the object animation (20, four bytes). The session
        // writes them as two frames: the same bytes (no opcode cipher).
        let (origin, rest) = frame.payload.split_at(2);
        let (opcode, body) = rest.split_first().ok_or(Error::Null)?;
        let zone = rs09_protocol::game::Frame {
            opcode: frame.opcode,
            payload: origin.to_vec(),
        };
        let anim = rs09_protocol::game::Frame {
            opcode: *opcode,
            payload: body.to_vec(),
        };
        self.live().inner.queue_native(&p, zone);
        self.live().inner.queue_native(&p, anim);
        Ok(())
    }
    fn attribute(&mut self, key: &str, default: i32) -> Result<i32> {
        use super::super::super::combat::Attr;
        let p = self.p()?;
        match self.live().inner.attribute(p.node(), key) {
            None => Ok(default),
            Some(Attr::Int(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_attribute(&mut self, key: &str, value: i32) -> Result<()> {
        use super::super::super::combat::Attr;
        let p = self.p()?;
        self.live()
            .inner
            .set_attribute(p.node(), key, Attr::Int(value));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        // openInterface(player, id): with the onOpen listeners of 52 and 53
        // run right after the open returns.
        let p = self.p()?;
        let outer = self.live().inner.canoe.opening;
        self.live().inner.canoe.opening = true;
        let opened =
            crate::world::player_death::Host::open_component(self.live(), &p.0, id).map_err(fail);
        self.live().inner.canoe.opening = outer;
        self.live().inner.drain(&p);
        opened?;
        let pending = std::mem::take(&mut self.live().inner.canoe.opened);
        for (_, component) in pending {
            if component == canoe::SHAPING_INTERFACE {
                canoe::open_shaping(self)?;
            } else {
                canoe::open_destinations(self, component)?;
            }
        }
        Ok(())
    }
    fn close_interface(&mut self) -> Result<()> {
        self.ui(|live, p| crate::world::activities::Host::close_interfaces(live, p).map(drop))
    }
    fn open_overlay(&mut self, id: i32) -> Result<()> {
        self.ui(|live, p| crate::world::activities::Host::open_overlay(live, p, id))
    }
    fn close_overlay(&mut self) -> Result<()> {
        self.ui(crate::world::activities::Host::close_overlay)
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        // ContentAPI.playAudio(player, id): the AudioPacket (no location).
        let p = self.p()?;
        self.live()
            .inner
            .queue_native(&p, rs09_protocol::game::updates::synth_sound(id, 1, 0));
        Ok(())
    }
    fn set_component_visibility(&mut self, iface: i32, child: i32, hide: bool) -> Result<()> {
        // setComponentVisibility: `packetDispatch.sendInterfaceConfig`.
        let p = self.p()?;
        let counter = self
            .live()
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let frame = rs09_protocol::game::updates::interface_hidden(
            hide,
            counter,
            iface.wrapping_shl(16) | child,
        );
        self.live().inner.queue_native(&p, frame);
        Ok(())
    }
    fn submit_individual_pulse(&mut self, pulse: CanoePulse) -> Result<()> {
        // submitIndividualPulse(player, pulse): `pulseManager.run(pulse)`
        // (STANDARD); a pulse without node checks.
        let p = self.p()?;
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            None,
            pulses::Class::Other,
            pulse.class().to_owned(),
        ));
        let run = self
            .live()
            .run_standard_pulse(&p, handle.clone())
            .map_err(Error::Binding)?;
        if run {
            let kept = &mut self.live().round.agility.pulses;
            kept.push((handle, p.node(), Kept::Canoe(pulse)));
        }
        Ok(())
    }
    fn random_double(&mut self, max: f64) -> Result<f64> {
        // RandomFunction.randomDouble(max): ThreadLocalRandom's
        // nextDouble(0.0, max).
        self.live()
            .inner
            .generators
            .thread_local_next_double(0.0, max)
            .map_err(fail)
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        // rewardXP: `skills.addExperience(skill, amount)` (playerMod false).
        let p = self.p()?;
        let added =
            crate::world::combat_pulse::Host::add_experience(self.live(), &p, skill, xp, false);
        self.live().inner.drain(&p);
        added.map_err(fail)
    }
    fn has_familiar(&mut self) -> Result<bool> {
        let p = self.p()?;
        Ok(self.live().has_familiar_of(p.node()))
    }
    fn teleport(&mut self, at: Loc) -> Result<()> {
        ag::Host::teleport(self.agile, at).map(drop)
    }
    fn animate_interface(&mut self, iface: i32, child: i32, animation: i32) -> Result<()> {
        // sendAnimationInterface(anim, iface, child).
        let p = self.p()?;
        let counter = self
            .live()
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let frame = rs09_protocol::game::updates::interface_animation(
            iface.wrapping_shl(16) | child,
            animation,
            counter,
        );
        self.live().inner.queue_native(&p, frame);
        Ok(())
    }
    fn minimap_state(&mut self, state: i32) -> Result<()> {
        self.ui(|live, p| crate::world::activities::Host::minimap_state(live, p, state))
    }
    fn remove_tabs(&mut self, tabs: &[i32]) -> Result<()> {
        self.ui(|live, p| crate::world::activities::Host::remove_tabs(live, p, tabs))
    }
    fn restore_tabs(&mut self) -> Result<()> {
        self.ui(crate::world::activities::Host::restore_tabs)
    }
    fn add_animated_scenery(
        &mut self,
        id: i32,
        [x, y, z]: Loc,
        rotation: i32,
        ticks: i32,
        animation: i32,
    ) -> Result<()> {
        // SceneryBuilder.add(Scenery(id, at, rotation), ticks): type 10;
        // then animateScenery(it, animation): the region chunk's flag.
        use crate::world::scenery as builder;
        let live = self.live();
        let walk = &mut live.walk;
        let object = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            doors::Location::new(x, y, z),
            10,
            rotation,
            false,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::add(&mut world, Some(&object), ticks, None).map_err(fail)?;
        let animated = crate::world::command_packets::AnimatedObject {
            location: [x, y, z],
            kind: 10,
            rotation,
        };
        live.flag_scenery_animation(animated, animation)
            .map_err(Error::Binding)
    }
}

impl Live {
    /// CanoeListener's `defineDestinationOverrides`, `defineListeners` and
    /// `defineInterfaceListeners` (ClassScanner).
    pub(super) fn install_canoe(&mut self) -> Result<()> {
        let mut agile = Agile::new(self, None);
        canoe::define(&mut Canoe { agile: &mut agile })
    }

    /// A CanoeListener scenery lambda at its arrival: the clicked station.
    pub fn canoe_on(&mut self, f: &CanoeFn, player: &P, node: &super::super::Node) -> Bound<bool> {
        let super::super::Node::Scenery(object) = node else {
            return Err(bind("CanoeListener given a node other than scenery"));
        };
        let target = {
            let o = object.read();
            Target {
                id: o.id,
                location: o.location.coordinates(),
            }
        };
        let mut agile = Agile::new(self, Some(player.clone()));
        agile.object = Some(object.clone());
        let result = canoe::handle(&mut Canoe { agile: &mut agile }, f.0, target);
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// A CanoeListener destination override (the station's tile).
    pub fn canoe_dest(&mut self, d: &CanoeDest, object: &doors::Handle) -> Bound<[i32; 3]> {
        let target = {
            let o = object.read();
            Target {
                id: o.id,
                location: o.location.coordinates(),
            }
        };
        canoe::destination(d.0, target).map_err(|e| bind(format!("{e:?}")))
    }

    /// A CanoeListener queued script at `stage`.
    pub fn canoe_queued(
        &mut self,
        p: &P,
        script: Script,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let tree = match script {
            Script::Chop { tree, .. } => tree,
            Script::Float { node, .. } => node,
        };
        // The lambda's captured scenery: the scene's object there.
        let object = {
            let walk = &mut self.walk;
            walk.scene
                .context(&mut walk.maps)
                .object(
                    doors::Location::new(tree.location[0], tree.location[1], tree.location[2]),
                    -1,
                    -1,
                )
                .ok()
                .flatten()
        };
        let mut agile = Agile::new(self, Some(p.clone()));
        agile.object = object.and_then(|o| child_named(&o, tree.id));
        let result = canoe::script(&mut Canoe { agile: &mut agile }, script, stage);
        self.inner.drain(p);
        result.map_err(|e| crate::scripts::Error::Binding(format!("canoe: {e:?}")))
    }

    /// The buttons of 52 and 53, if the callback is this binding's.
    pub fn canoe_button(
        &mut self,
        callback: &Callback,
        owner: &crate::world::player_walk::NodeHandle,
        component: i32,
        button: crate::world::interface_listeners::Button,
    ) -> Option<Result<bool>> {
        if *callback.value::<CanoeIface>()? != CanoeIface::Button {
            return Some(Err(Error::Binding("a canoe onOpen as a button".into())));
        }
        let p = P(owner.clone());
        let mut agile = Agile::new(self, Some(p.clone()));
        let mut host = Canoe { agile: &mut agile };
        let result = if component == canoe::SHAPING_INTERFACE {
            canoe::shaping_button(&mut host, button.button)
        } else {
            canoe::destination_button(&mut host, button.button)
        };
        self.inner.drain(&p);
        Some(result)
    }
}

/// The shaping pulse's or the ride's `pulse()` over the agility runner's
/// host.
pub(super) fn pulse_with(agile: &mut Agile<'_>, pulse: &mut CanoePulse) -> Result<bool> {
    canoe::pulse(&mut Canoe { agile }, pulse)
}

/// The scenery itself or, for a wrapper, its child of `id`.
fn child_named(object: &doors::Handle, id: i32) -> Option<doors::Handle> {
    if object.read().id == id {
        return Some(object.clone());
    }
    let children = object.read().children.clone()?;
    children.read().iter().find(|c| c.read().id == id).cloned()
}
