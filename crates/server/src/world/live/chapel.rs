//! The chapel in the live world (`world::construction::chapel`):
//! BoneOfferPlugin and ShieldBlessingPlugin on the altars (UseWithHandlers
//! 31 and 32, no getDestination override), BoneOfferPlugin's 1-tick
//! individual pulse and BurnerListener's `on(burners, SCENERY, "light")`.
//!
//! [`super::house::Visitor`] is the library's `Chapel` host.
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
};
use crate::{
    definitions::item::Shared,
    pulses,
    world::{
        construction::{
            Error, Result,
            chapel::{self, Chapel, Offering},
            servant::Servants,
            visit::Visit,
        },
        doors::{Handle as Scenery, Location},
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::use_with::{Event, HandlerData, OBJECT_TYPE},
    },
};

/// The classes the scans name.
pub const BONE_OFFER_CLASS: &str =
    "content.global.skill.construction.decoration.chapel.BoneOfferPlugin";
pub const SHIELD_BLESSING_CLASS: &str =
    "content.global.skill.construction.decoration.chapel.ShieldBlessingPlugin";
pub const BURNER_CLASS: &str = "content.global.skill.construction.decoration.chapel.BurnerListener";
const BURNER_LAMBDA: &str =
    "content.global.skill.construction.decoration.chapel.BurnerListener$defineListeners$1";
/// The offering pulse's class (BoneOfferPlugin's anonymous Pulse).
const OFFER_PULSE_CLASS: &str =
    "content.global.skill.construction.decoration.chapel.BoneOfferPlugin$1";
/// The handlers among the world's use-with handlers (super::items::milking's
/// `use_handler_handle`).
pub const BONE_OFFER_HANDLER: usize = 31;
pub const SHIELD_BLESSING_HANDLER: usize = 32;

/// BurnerListener's "light" lambda.
pub struct Light;
impl crate::world::component_objects::NativeObject for Light {}

impl Chapel for Visitor<'_> {
    fn is_ironman(&mut self, player: &P) -> Result<bool> {
        let manager = self.live.inner.canonical(player).player.ironman();
        Ok(manager
            .mode()
            .is_some_and(|m| m != crate::player::ironman::Mode::None))
    }
    fn object_id_at(&mut self, at: [i32; 3]) -> Result<Option<i32>> {
        let [x, y, z] = at;
        let live = &mut *self.live;
        Ok(live
            .walk
            .scene
            .context(&mut live.walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(|e| Error::Service(e.0))?
            .map(|o| o.read().id))
    }
    fn scenery_options(&mut self, id: i32) -> Result<Option<Vec<Option<String>>>> {
        let definition = self.live.walk.scene.definitions.for_id(id);
        let options = definition.read().options.clone();
        Ok(options.map(|o| o.read().clone()))
    }
    fn rotation(&mut self, object: &Scenery) -> Result<i32> {
        Ok(object.read().rotation)
    }
    fn facing(&mut self, player: &P) -> Result<Location> {
        use rs09_game_core::direction::Direction as D;
        let at = self.location(player)?.ok_or(Error::Null)?;
        let direction = self
            .live
            .inner
            .state
            .actor(player.node())
            .map_err(fail)?
            .queue
            .entity()
            .direction;
        // Location.transform(direction, 1).
        let (dx, dy) = match direction.ok_or(Error::Null)? {
            D::North => (0, 1),
            D::East => (1, 0),
            D::South => (0, -1),
            D::West => (-1, 0),
            D::NorthEast => (1, 1),
            D::SouthEast => (1, -1),
            D::SouthWest => (-1, -1),
            D::NorthWest => (-1, 1),
        };
        let [x, y, z] = at.coordinates();
        Ok(Location::new(x + dx, y + dy, z))
    }
    fn play_audio(&mut self, player: &P, id: i32) -> Result<()> {
        // playAudio(player, id): delay 0, one loop.
        self.live
            .inner
            .queue_native(player, rs09_protocol::game::updates::synth_sound(id, 1, 0));
        Ok(())
    }
    fn positioned_graphics(&mut self, player: &P, id: i32, at: &Location) -> Result<()> {
        if !self
            .live
            .send_positioned_graphic(player, [id, 0, 0], at.coordinates())
        {
            return Err(Error::Null);
        }
        Ok(())
    }
    fn send_dialogue(&mut self, player: &P, lines: &[&str]) -> Result<()> {
        self.plain_dialogue(player, lines)
    }
    fn replace_for(&mut self, object: &Scenery, id: i32, ticks: i32) -> Result<()> {
        use crate::world::scenery::{self as builder, ReplaceMode};
        let bind =
            |e: &dyn std::fmt::Debug| Error::Service(format!("SceneryBuilder.replace: {e:?}"));
        let at = object.read().location.clone();
        let walk = &mut self.live.walk;
        // new Scenery(id, location): type 10, rotation 0.
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            at,
            10,
            0,
            false,
        )
        .map_err(|e| bind(&e))?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(object),
            Some(&construct),
            ReplaceMode::Temporary { clip: true, ticks },
        )
        .map_err(|e| bind(&e))?;
        Ok(())
    }
    fn random_between(&mut self, min: i32, max: i32) -> Result<i32> {
        // RandomFunction.random(a, b): min(a, b) + random(|b - a|).
        let n = max.wrapping_sub(min).wrapping_abs();
        let low = min.min(max);
        let draw = if n == 0 {
            0
        } else {
            crate::world::combat_swing::Host::next_int(self.live, n).map_err(fail)?
        };
        Ok(low.wrapping_add(draw))
    }
    fn add_item(&mut self, player: &P, id: i32) -> Result<bool> {
        Servants::add(self, player, id, 1)
    }
    fn add_xp(&mut self, player: &P, skill: i32, xp: f64) -> Result<()> {
        let added =
            crate::world::combat_pulse::Host::add_experience(self.live, player, skill, xp, false);
        self.live.inner.drain(player);
        added.map_err(fail)
    }
    fn run_offering(&mut self, player: &P, pulse: Offering) -> Result<()> {
        // submitIndividualPulse: player.getPulseManager().run(pulse).
        let handle = Shared::new(pulses::Pulse::new(
            1,
            None,
            pulses::Class::Other,
            OFFER_PULSE_CLASS.into(),
        ));
        let submitted = self
            .live
            .run_standard_pulse(player, handle.clone())
            .map_err(Error::Service)?;
        if submitted {
            self.live.walk.stopping_pulses.push(handle.clone());
            self.live
                .inner
                .houses
                .offerings
                .push((handle, player.clone(), pulse));
        }
        Ok(())
    }
}

impl Live {
    /// BoneOfferPlugin's and ShieldBlessingPlugin's `newInstance` (the
    /// handlers on the five altars), each if the class scan names it.
    pub fn install_chapel(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        for (class, name, items, id) in [
            (
                BONE_OFFER_CLASS,
                "BoneOfferPlugin",
                chapel::OFFERED.to_vec(),
                BONE_OFFER_HANDLER,
            ),
            (
                SHIELD_BLESSING_CLASS,
                "ShieldBlessingPlugin",
                vec![chapel::HOLY_ELIXIR, chapel::SPIRIT_SHIELD],
                SHIELD_BLESSING_HANDLER,
            ),
        ] {
            if !scanned.contains(&class) {
                continue;
            }
            let handler = Shared::new(HandlerData {
                name: name.into(),
                allowed_nodes: Some(items),
                dynamic: false,
                handler: id,
            });
            for altar in chapel::ALTARS {
                self.item_actions
                    .use_handlers
                    .add_handler(altar, OBJECT_TYPE, &handler);
            }
        }
        Ok(())
    }

    /// BurnerListener.defineListeners.
    pub fn define_burner_listener(&mut self) -> std::result::Result<(), String> {
        let casing = super::global::RootCasing;
        self.item_actions
            .listeners
            .clone()
            .add_ids(
                &casing,
                &chapel::BURNERS,
                listeners::Kind::Scenery.ordinal(),
                &["light".encode_utf16().collect()],
                Function::new(FunctionKind::On, BURNER_LAMBDA, Light),
            )
            .map_err(|e| format!("{BURNER_CLASS}: {e:?}"))
    }

    /// The "light" lambda.
    pub fn burner_light(
        &mut self,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> std::result::Result<bool, String> {
        let (super::items::Node::Player(handle), super::items::Node::Scenery(burner)) =
            (player, node)
        else {
            return Err("ClassCastException: the burner's nodes".into());
        };
        let p = P(handle.clone());
        let out = chapel::light(&mut Visitor { live: self }, &p, burner);
        self.inner.drain(&p);
        out.map_err(|e| format!("BurnerListener: {e:?}"))
    }

    /// BoneOfferPlugin.handle or ShieldBlessingPlugin.handle.
    pub fn chapel_use(
        &mut self,
        player: &P,
        handler: usize,
        event: &Event<super::items::Node>,
    ) -> Result<bool> {
        let used = match &event.used {
            super::items::Node::Item(item) => item.read().id(),
            _ => return Err(Error::Cast),
        };
        let mut visitor = Visitor { live: self };
        let handled = if handler == SHIELD_BLESSING_HANDLER {
            chapel::bless(&mut visitor, player)
        } else {
            let super::items::Node::Scenery(altar) = &event.with else {
                return Err(Error::Cast);
            };
            chapel::offer(&mut visitor, player, used, altar)
        };
        self.inner.drain(player);
        handled
    }

    /// The body of an offering pulse, if `pulse` is one.
    pub fn offering_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let pulses = &mut self.inner.houses.offerings;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, p, mut task) = pulses.remove(at);
        let result = task.pulse(&mut Visitor { live: self }, &p);
        self.inner.drain(&p);
        if matches!(result, Ok(false)) {
            self.inner.houses.offerings.push((handle, p, task));
        }
        Some(result.map_err(|e| format!("BoneOfferPlugin's pulse: {e:?}")))
    }

    /// An offering pulse a pulse manager stopped (Pulse.stop: nothing more).
    pub fn offering_stopped(&mut self, pulse: &pulses::Handle) -> bool {
        let pulses = &mut self.inner.houses.offerings;
        let before = pulses.len();
        pulses.retain(|(h, ..)| !h.same(pulse));
        pulses.len() != before
    }
}
