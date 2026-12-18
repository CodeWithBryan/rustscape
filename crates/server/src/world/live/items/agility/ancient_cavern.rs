//! The Ancient Cavern (`world::ancient_cavern`: AncientCavern with
//! WhirlpoolWarningDialogue) over the live world, on the agility binding's
//! host (`AgilityHandler.forceWalk` is the agility port's):
//!
//! - the whirlpool's OptionHandler on scenery 25274 ("option:dive in"),
//!   put on the definition at boot when the class scan names the class,
//!   with its `getDestination` (walk.rs: MovementPulse passes the mover);
//! - the zone's `interact` (the log 25216 and the skeleton piles 25362)
//!   from the recorded content zones (`content_zones::Decision::Cavern`),
//!   run with the whole world right after the scenery option;
//! - the three anonymous pulses as world pulses of `GameWorld.Pulser`
//!   among the agility binding's (`Kept::Cavern`): the dive's checks its
//!   player, the log ride's and the skeleton's check none (the skeleton's
//!   runs without its player, who may have left);
//! - WhirlpoolWarningDialogue as a native DialogueFile.
//!
//! Not installed: the log ride overlay's CloseEvent (the overlay opens as
//! any other; nothing in this world closes the overlay during the ride but
//! the ride itself, which sets "canClose" first).
use super::{
    super::{super::host::Live, woodcutting::Bound, woodcutting::bind},
    Agile, Kept, P, fail,
};
use crate::{
    definitions::{item::Shared, option_handler},
    pulses,
    world::{
        agility::{self as ag, Error, Result},
        ancient_cavern::{self as ac, Loc, Pulse},
        dialogue::{self as d, File, FileBody},
        doors,
    },
};

/// The whirlpool's OptionHandler on the scenery definition.
#[derive(Clone, Copy, Debug)]
pub struct CavernPlugin;
impl option_handler::NativeOptionHandler for CavernPlugin {}

/// The class's pulse as the agility binding keeps it.
pub type CavernPulse = Pulse<doors::Handle, P>;

/// `ancient_cavern::Host` over the agility binding's host; the warning
/// file being handled, for its `end()`.
struct Cavern<'a, 'b> {
    agile: &'b mut Agile<'a>,
    file: Option<File<Live>>,
}

impl Cavern<'_, '_> {
    fn live(&mut self) -> &mut Live {
        self.agile.live
    }
    fn ui<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut Live,
            &crate::world::player_walk::NodeHandle,
        ) -> crate::world::activities::Result<T>,
    ) -> Result<T> {
        let done = f(self.live(), &p.0).map_err(fail);
        self.live().inner.drain(p);
        done
    }
    fn node(p: &P) -> super::super::Node {
        super::super::Node::Player(p.0.clone())
    }
}

fn location(l: Loc) -> doors::Location {
    doors::Location::new(l[0], l[1], l[2])
}

impl ac::Host for Cavern<'_, '_> {
    type P = P;
    type O = doors::Handle;
    type N = P;
    fn attribute_int(&mut self, p: &P, key: &str, default: i32) -> Result<i32> {
        use crate::player::attributes::AttributeValue;
        match self.live().inner.canonical(p).player.attributes().get(key) {
            None => Ok(default),
            Some(AttributeValue::Int(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    fn attribute_bool(&mut self, p: &P, key: &str, default: bool) -> Result<bool> {
        use super::super::super::combat::Attr;
        use crate::player::attributes::AttributeValue;
        // A saved key ("/save:") is the profile's; "canClose" is a plain one.
        if key.starts_with("/save:") {
            return match self.live().inner.canonical(p).player.attributes().get(key) {
                None => Ok(default),
                Some(AttributeValue::Bool(v)) => Ok(v),
                Some(_) => Err(Error::Cast),
            };
        }
        match self.live().inner.attribute(p.node(), key) {
            None => Ok(default),
            Some(Attr::Bool(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_attribute_bool(&mut self, p: &P, key: &str, value: bool) -> Result<()> {
        use super::super::super::combat::Attr;
        if key.starts_with("/save:") {
            self.live()
                .inner
                .canonical(p)
                .player
                .attributes()
                .set_boolean(key, value);
            return Ok(());
        }
        self.live()
            .inner
            .set_attribute(p.node(), key, Attr::Bool(value));
        Ok(())
    }
    fn remove_attribute(&mut self, p: &P, key: &str) -> Result<()> {
        self.live().inner.remove_attribute(p.node(), key);
        Ok(())
    }
    fn lifepoints(&mut self, _: &P) -> Result<i32> {
        ag::Host::lifepoints(self.agile)
    }
    fn has_familiar(&mut self, p: &P) -> Result<bool> {
        Ok(self.live().has_familiar_of(p.node()))
    }
    fn send_message(&mut self, p: &P, text: &str) -> Result<()> {
        self.live().inner.message(p, text).map_err(fail)
    }
    fn send_messages(&mut self, p: &P, lines: &[&str]) -> Result<()> {
        for line in lines {
            self.live().inner.message(p, line).map_err(fail)?;
        }
        Ok(())
    }
    fn open_warning(&mut self, p: &P, whirlpool: &doors::Handle) -> Result<()> {
        // openDialogue(player, file): the interpreter's close, then the file.
        let interpreter = self.live().interpreter_of(p);
        interpreter.close(self.live()).map_err(fail)?;
        let file = File::new(WarningFile {
            whirlpool: whirlpool.clone(),
        });
        let opened = interpreter.open_file(self.live(), Some(&file), &[]);
        self.live().inner.drain(p);
        opened.map_err(fail)
    }
    fn lock(&mut self, _: &P, ticks: i32) -> Result<()> {
        ag::Host::lock_for(self.agile, ticks)
    }
    fn unlock(&mut self, p: &P) -> Result<()> {
        self.live().inner.state.locks(&p.0).map_err(fail)?.unlock();
        Ok(())
    }
    fn location(&mut self, _: &P) -> Result<Loc> {
        ag::Host::player_location(self.agile)
    }
    fn force_walk(
        &mut self,
        _: &P,
        start: Loc,
        end: Loc,
        animation: i32,
        speed: i32,
        experience: f64,
    ) -> Result<()> {
        // AgilityHandler.forceWalk(player, -1, start, end,
        // Animation.create(anim), speed, experience, null).
        let anim = ag::animation(animation);
        ag::force_walk(
            self.agile,
            -1,
            Some(start),
            Some(end),
            Some(anim),
            speed,
            experience,
            None,
            None,
        )
        .map(drop)
    }
    fn submit(&mut self, p: &P, pulse: CavernPulse) -> Result<()> {
        // GameWorld.getPulser().submit(pulse): the dive's checks its player.
        let checks = pulse.has_player();
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            checks.then(|| Shared::new(vec![Some(p.node())])),
            pulses::Class::Other,
            pulse.class().into(),
        ));
        self.live()
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        // The skeleton's pulse reads no player: its owner is none.
        let owner = if checks || matches!(pulse, Pulse::Log { .. }) {
            p.node()
        } else {
            usize::MAX
        };
        let kept = &mut self.live().round.agility.pulses;
        kept.push((handle, owner, Kept::Cavern(pulse)));
        Ok(())
    }
    fn open_overlay(&mut self, p: &P, id: i32, _guarded: bool) -> Result<()> {
        self.ui(p, |live, p| {
            crate::world::activities::Host::open_overlay(live, p, id)
        })
    }
    fn close_interface(&mut self, p: &P) -> Result<()> {
        self.ui(p, |live, p| {
            crate::world::activities::Host::close_interfaces(live, p).map(drop)
        })
    }
    fn close_overlay(&mut self, p: &P) -> Result<()> {
        self.ui(p, crate::world::activities::Host::close_overlay)
    }
    fn reset_animator(&mut self, _: &P) -> Result<()> {
        ag::Host::animator_reset(self.agile)
    }
    fn teleport(&mut self, _: &P, at: Loc) -> Result<()> {
        // properties.setTeleportLocation(location).
        ag::Host::teleport_location(self.agile, at)
    }
    fn manual_hit(&mut self, _: &P, amount: i32) -> Result<()> {
        ag::Host::manual_hit(self.agile, amount)
    }
    fn disable_impacts(&mut self, p: &P, ticks: i32) -> Result<()> {
        crate::world::combat_pulse::impact::set_disabled_ticks(self.live(), p, ticks).map_err(fail)
    }
    fn minimap_state(&mut self, p: &P, state: i32) -> Result<()> {
        self.ui(p, |live, p| {
            crate::world::activities::Host::minimap_state(live, p, state)
        })
    }
    fn remove_tabs(&mut self, p: &P, tabs: &[i32]) -> Result<()> {
        self.ui(p, |live, p| {
            crate::world::activities::Host::remove_tabs(live, p, tabs)
        })
    }
    fn restore_tabs(&mut self, p: &P) -> Result<()> {
        self.ui(p, crate::world::activities::Host::restore_tabs)
    }
    fn free_slots(&mut self, p: &P) -> Result<i32> {
        crate::world::construction::servant::Servants::free_slots(
            &mut super::super::super::house::Visitor { live: self.live() },
            p,
        )
        .map_err(fail)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        Ok(crate::world::drop_tables::random::random(
            &mut self.live().inner.generators,
            bound,
        ))
    }
    fn add_item_or_drop(&mut self, p: &P, id: i32, amount: i32) -> Result<()> {
        let node = Self::node(p);
        let added = crate::world::global_items2::Host::add_item_or_drop(
            &mut super::super::everyday::Everyday(super::super::Ctx(self.live())),
            &node,
            id,
            amount,
        );
        self.live().inner.drain(p);
        added.map_err(fail)
    }
    fn object_location(&mut self, object: &doors::Handle) -> Result<Loc> {
        Ok(object.read().location.coordinates())
    }
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<P> {
        self.live()
            .npc_construct_transient(id, Some(location(at)), None)
            .map(P)
            .map_err(fail)
    }
    fn npc_init(&mut self, npc: &P) -> Result<()> {
        self.live().npc_init(npc.node()).map_err(fail)
    }
    fn npc_set_respawn(&mut self, npc: &P, value: bool) -> Result<()> {
        self.live().inner.set_attribute(
            npc.node(),
            "npc:no-respawn",
            super::super::super::combat::Attr::Bool(!value),
        );
        Ok(())
    }
    fn npc_attack(&mut self, npc: &P, p: &P) -> Result<()> {
        self.live().combat_attack(npc, p).map_err(fail)
    }
    fn npc_active(&mut self, npc: &P) -> Result<bool> {
        Ok(self.live().inner.node_active(npc.node()))
    }
    fn npc_clear(&mut self, npc: &P) -> Result<()> {
        self.live().npc_clear(&npc.0).map_err(fail)
    }
    fn scenery_remove(&mut self, object: &doors::Handle) -> Result<()> {
        use crate::world::scenery as builder;
        let walk = &mut self.live().walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::remove(&mut world, Some(object))
            .map(drop)
            .map_err(fail)
    }
    fn scenery_add(&mut self, object: &doors::Handle) -> Result<()> {
        use crate::world::scenery as builder;
        let walk = &mut self.live().walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::add(&mut world, Some(object), -1, None)
            .map(drop)
            .map_err(fail)
    }
    fn dialogue_lines(&mut self, p: &P, lines: &[&str]) -> Result<()> {
        // sendDialogueLines: `dialogueInterpreter.sendDialogue(*lines)`.
        let interpreter = self.live().interpreter_of(p);
        let lines = crate::world::content::java_plugin::lines(lines);
        let sent = interpreter.send_dialogue(self.live(), Some(&lines));
        self.live().inner.drain(p);
        sent.map(drop).map_err(fail)
    }
    fn dialogue_options(&mut self, p: &P, title: &str, options: &[&str]) -> Result<()> {
        // sendDialogueOptions: `dialogueInterpreter.sendOptions(title, *options)`.
        let interpreter = self.live().interpreter_of(p);
        let lines = crate::world::content::java_plugin::lines(options);
        let sent = interpreter.send_options(self.live(), Some(d::text(title)), &lines);
        self.live().inner.drain(p);
        sent.map(drop).map_err(fail)
    }
    fn end(&mut self, p: &P) -> Result<()> {
        let file = self.file.clone().ok_or(Error::Null)?;
        let ended = file.end(self.live()).map_err(fail);
        self.live().inner.drain(p);
        ended
    }
}

/// WhirlpoolWarningDialogue: the whirlpool its confirm dives into.
pub struct WarningFile {
    whirlpool: doors::Handle,
}
impl FileBody<Live> for WarningFile {
    fn class_name(&self) -> &str {
        ac::WARNING_CLASS
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, button: i32) -> d::Result<()> {
        let player = P(this.player().ok_or(d::Error::Null)?);
        let mut stage = this.base_stage();
        let mut agile = Agile::new(host, Some(player.clone()));
        let mut cavern = Cavern {
            agile: &mut agile,
            file: Some(this.clone()),
        };
        let result = ac::warning(&mut cavern, &player, &self.whirlpool, &mut stage, button);
        this.set_base_stage(stage);
        host.inner.drain(&player);
        result.map_err(|e| d::Error::Binding(format!("{}: {e:?}", ac::WARNING_CLASS)))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// AncientCavern's `newInstance(null)`, if the class scan names it: the
    /// whirlpool's handler on its definition (the zone itself is recorded:
    /// world::zone_claims).
    pub fn install_ancient_cavern(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&ac::CLASS) {
            return Ok(());
        }
        let plugin = option_handler::Handler::new(ac::HANDLER_CLASS, CavernPlugin);
        let definition = self.walk.scene.definitions.for_id(ac::WHIRLPOOL);
        let handlers = definition.read().handlers.clone();
        handlers.write().insert(
            ac::DIVE_KEY.to_owned(),
            crate::definitions::property::Property::OptionHandler(plugin),
        );
        Ok(())
    }

    /// The whirlpool handler's `handle(player, node, option)`.
    pub fn cavern_dive(&mut self, p: &P, whirlpool: &doors::Handle) -> Bound<bool> {
        let mut agile = Agile::new(self, Some(p.clone()));
        let mut cavern = Cavern {
            agile: &mut agile,
            file: None,
        };
        let result = ac::dive(&mut cavern, p, whirlpool);
        self.inner.drain(p);
        result.map_err(bind)
    }

    /// The zone's `interact(player, target, option)` for a scenery target
    /// it takes (the log or a skeleton pile).
    pub fn cavern_interact(&mut self, p: &P, object: &doors::Handle) -> Result<()> {
        let id = object.read().id;
        let mut agile = Agile::new(self, Some(p.clone()));
        agile.object = Some(object.clone());
        let mut cavern = Cavern {
            agile: &mut agile,
            file: None,
        };
        let result = ac::interact(&mut cavern, p, id, object).map(drop);
        self.inner.drain(p);
        result
    }

    /// The skeleton's Pulse(200): no player.
    pub(super) fn cavern_skeleton_pulse(&mut self, pulse: &CavernPulse) -> Result<bool> {
        let Pulse::Skeleton { object, spawn } = pulse else {
            return Err(Error::Binding("not the skeleton's pulse".into()));
        };
        let mut agile = Agile::new(self, None);
        let mut cavern = Cavern {
            agile: &mut agile,
            file: None,
        };
        ac::skeleton_pulse(&mut cavern, object, spawn.as_ref())
    }
}

/// The dive's or the log ride's `pulse()` over the agility runner's host.
pub(super) fn pulse_with(agile: &mut Agile<'_>, pulse: &mut CavernPulse) -> Result<bool> {
    let p = agile.p()?;
    ac::pulse(&mut Cavern { agile, file: None }, &p, pulse)
}
