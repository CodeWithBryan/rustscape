//! Fist of Guthix in the live world (`world::fist_of_guthix`, corpus
//! `fixtures/fist-of-guthix`): FOGRewardsInterface on component 732 (the
//! token shop's value, buy-1/5/10 and examine options), ReggieDialogue
//! (NPC 7601: the shop and, with `allow_token_purchase` set, the tokens for
//! coins) and FogInteractionHandler (PluginInteractionManager's OBJECT
//! plugin for the ladders 30204 and 30203: a MovementPulse to the ladder
//! whose arrival faces it and runs ClimbActionHandler.climbLadder), each if
//! scan.initializable names the class. FOGActivityPlugin (the game, its
//! zones and the "enter" option) is not loaded by the original either.
//!
//! [`Fog`] answers the library's Host over this world.
use super::{super::host::Live, Ctx, Node, P, everyday::Everyday};
use crate::{
    definitions::item::Shared,
    inventory::item::Item as NativeItem,
    world::{
        dialogue::{self as d, Arg, Lines, Plugin, PluginBody},
        fist_of_guthix::{self as fog, Error, Host, Reggie, Result},
        interaction::{Approach, ApproachKind, OptionData, OptionHandle},
        packet_handlers::Container as Held,
    },
};
use std::sync::Mutex;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

fn lines(texts: &[&str]) -> Lines {
    Lines::new(texts.iter().map(|l| Some(d::text(l))).collect())
}

/// FOGRewardsInterface on component 732.
#[derive(Clone, Copy, Debug)]
pub struct RewardsPlugin;
impl crate::world::component_objects::NativeObject for RewardsPlugin {}

/// A ClimbPulse on its way to a ladder: its option handle (the walk finds
/// the arrival by it), the player and the ladder.
pub struct FogClimb {
    pub option: OptionHandle,
    pub player: P,
    pub ladder: crate::world::doors::Handle,
}

/// `fist_of_guthix::Host` over the live world, with the open dialogue
/// plugin and the ladder being handled.
struct Fog<'a> {
    live: &'a mut Live,
    plugin: Option<Plugin<Live>>,
    ladder: Option<crate::world::doors::Handle>,
}

impl<'a> Fog<'a> {
    fn new(live: &'a mut Live) -> Self {
        Self {
            live,
            plugin: None,
            ladder: None,
        }
    }
    fn plugin(&self) -> Result<Plugin<Live>> {
        self.plugin.clone().ok_or(Error::Null)
    }
}

impl Host for Fog<'_> {
    type P = P;
    fn contains(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let container = Ctx(self.live)
            .container(&Node::Player(p.0.clone()), Held::Inventory)
            .map_err(fail)?;
        Ok(container.contains(id, amount))
    }
    fn has_space_for(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let container = Ctx(self.live)
            .container(&Node::Player(p.0.clone()), Held::Inventory)
            .map_err(fail)?;
        let item = Shared::new(NativeItem::new(id, amount, 1000, &self.live.inner.items));
        container.has_space_for(Some(&item)).map_err(fail)
    }
    fn remove(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let node = Node::Player(p.0.clone());
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(p);
        removed.map_err(fail)
    }
    fn add(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let node = Node::Player(p.0.clone());
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, amount);
        self.live.inner.drain(p);
        added.map_err(fail)
    }
    fn message(&mut self, p: &P, text: &str) -> Result<()> {
        self.live.inner.message(p, text).map_err(fail)?;
        self.live.inner.drain(p);
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        let name = self.live.inner.items.for_id(id).read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn item_examine(&mut self, id: i32) -> Result<String> {
        let examine = self.live.inner.items.for_id(id).read().examine.clone();
        Ok(examine.unwrap_or_else(|| "null".into()))
    }
    fn warn(&mut self, text: &str) -> Result<()> {
        self.live
            .inner
            .log_line(format!("[FOGRewardsInterface] WARN {text}"));
        Ok(())
    }
    fn allow_token_purchase(&mut self) -> Result<bool> {
        Ok(self.live.inner.settings.allow_token_purchase)
    }
    fn options(&mut self, p: &P, options: &[&str]) -> Result<()> {
        let plugin = self.plugin()?;
        let sent = plugin.options(self.live, &lines(options));
        self.live.inner.drain(p);
        sent.map(drop).map_err(fail)
    }
    fn options_titled(&mut self, p: &P, title: &str, options: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(p);
        let sent = interpreter.send_options(self.live, Some(d::text(title)), &lines(options));
        self.live.inner.drain(p);
        sent.map(drop).map_err(fail)
    }
    fn npc(&mut self, p: &P, texts: &[&str]) -> Result<()> {
        let plugin = self.plugin()?;
        let sent = plugin.npc_lines(self.live, &lines(texts));
        self.live.inner.drain(p);
        sent.map(drop).map_err(fail)
    }
    fn end(&mut self, p: &P) -> Result<()> {
        let plugin = self.plugin()?;
        let ended = plugin.end(self.live);
        self.live.inner.drain(p);
        ended.map_err(fail)
    }
    fn open_interface(&mut self, p: &P, id: i32) -> Result<()> {
        let opened =
            crate::world::player_death::Host::open_component(self.live, &p.0, id).map_err(fail);
        self.live.inner.drain(p);
        opened
    }
    fn register_rewards(&mut self) -> Result<()> {
        self.live
            .inner
            .registry
            .for_id(fog::COMPONENT)
            .write()
            .plugin = Some(crate::world::component_objects::Plugin::new(RewardsPlugin));
        Ok(())
    }
    fn run_climb_pulse(&mut self, p: &P, _: i32) -> Result<()> {
        // player.pulseManager.run(ClimbPulse(player, ladder)): a
        // MovementPulse(player, ladder, DestinationFlag.OBJECT) whose
        // arrival is the walk's (Deferred::FogClimb).
        let ladder = self.ladder.clone().ok_or(Error::Null)?;
        let target = self
            .live
            .inner
            .state
            .scenery_target(ladder.clone())
            .map_err(fail)?;
        let option = Shared::new(OptionData::new(None, -1));
        let approach = Approach {
            player: p.node(),
            target: Some(target.node),
            option: Some(option.clone()),
            kind: ApproachKind::Option,
        };
        let motion = self
            .live
            .with_walk(|world| world.follow_motion(approach, crate::world::movement::SMART))
            .map_err(fail)?;
        // A pulse the manager replaced never arrives.
        self.live.walk.fog_climbs.retain(|c| c.player != *p);
        self.live.walk.fog_climbs.push(FogClimb {
            option,
            player: p.clone(),
            ladder,
        });
        self.live
            .with_walk(|world| world.run_motion(p.node(), motion))
            .map_err(fail)
    }
    fn face_location(&mut self, p: &P, [x, y, z]: [i32; 3]) -> Result<()> {
        // player.faceLocation(location): the face-coordinates mask.
        self.live
            .inner
            .canonical(p)
            .player
            .masks()
            .face_location(Some(crate::world::doors::Location::new(x, y, z)))
            .map(drop)
            .map_err(fail)
    }
    fn climb_ladder(&mut self, p: &P, option: &str) -> Result<bool> {
        let ladder = self.ladder.clone().ok_or(Error::Null)?;
        let climbed = crate::world::global_handlers::climb::climb_ladder(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            Some(&super::super::global::GNode::Scenery(ladder)),
            Some(option),
        );
        self.live.inner.drain(p);
        climbed.map_err(fail)
    }
}

/// ReggieDialogue with its instance's stage.
struct ReggieDialogue(Mutex<Reggie>);
impl ReggieDialogue {
    fn run<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Fog<'_>, &P, &mut Reggie) -> Result<T>,
    ) -> d::Result<T> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut fields = *self.0.lock().map_err(|_| d::Error::Null)?;
        let mut h = Fog::new(host);
        h.plugin = Some(this.clone());
        let result = f(&mut h, &p, &mut fields);
        *self.0.lock().map_err(|_| d::Error::Null)? = fields;
        this.set_stage(fields.stage);
        host.inner.drain(&p);
        result.map_err(|e| match e {
            Error::Null => d::Error::Null,
            other => d::Error::Binding(format!("ReggieDialogue: {other:?}")),
        })
    }
}
impl PluginBody<Live> for ReggieDialogue {
    fn class_name(&self) -> &str {
        "ReggieDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![fog::REGGIE])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        // `FOGRewardsInterface().newInstance(Unit)`, then the new plugin.
        let fields = fog::reggie_new_instance(&mut Fog::new(host))
            .map_err(|e| d::Error::Binding(format!("ReggieDialogue: {e:?}")))?;
        Plugin::new(host, player, ReggieDialogue(Mutex::new(fields))).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, _: &[Arg<Live>]) -> d::Result<bool> {
        self.run(host, this, |h, p, r| fog::reggie_open(h, p, r))
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        self.run(host, this, |h, p, r| fog::reggie_handle(h, p, r, button))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// FOGRewardsInterface's, FogInteractionHandler's and ReggieDialogue's
    /// `newInstance` when scan.initializable names them.
    pub fn install_fist_of_guthix(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if scanned.contains(&fog::REWARDS_CLASS) {
            Fog::new(self)
                .register_rewards()
                .map_err(|e| format!("{}: {e:?}", fog::REWARDS_CLASS))?;
        }
        if scanned.contains(&fog::LADDERS_CLASS) {
            // PluginInteractionManager.register(this, OBJECT).
            self.walk.fog_ladders = true;
        }
        if scanned.contains(&fog::REGGIE_CLASS) {
            let talk = self.round.talk.registry.clone();
            Plugin::prototype(ReggieDialogue(Mutex::default()))
                .init(self, &talk)
                .map_err(|e| format!("{}: {e:?}", fog::REGGIE_CLASS))?;
        }
        Ok(())
    }

    /// FOGRewardsInterface.handle(player, component, opcode, button, slot,
    /// itemId).
    pub fn fog_rewards_button(
        &mut self,
        p: &P,
        opcode: i32,
        button: i32,
    ) -> std::result::Result<bool, String> {
        let handled = fog::rewards_handle(&mut Fog::new(self), p, opcode, button);
        self.inner.drain(p);
        handled.map_err(|e| format!("FOGRewardsInterface: {e:?}"))
    }

    /// FogInteractionHandler.handle(player, node) (the walk's
    /// Deferred::FogLadder): the ClimbPulse for either ladder.
    pub fn fog_ladder(
        &mut self,
        p: &P,
        ladder: &crate::world::doors::Handle,
    ) -> std::result::Result<(), String> {
        let id = ladder.read().id;
        let mut h = Fog::new(self);
        h.ladder = Some(ladder.clone());
        let handled = fog::ladder_handle(&mut h, p, id).map(drop);
        self.inner.drain(p);
        handled.map_err(|e| format!("FogInteractionHandler: {e:?}"))
    }

    /// A ClimbPulse reached its ladder (the walk's Deferred::FogClimb):
    /// `pulse()`.
    pub fn fog_climb_arrival(&mut self, option: &OptionHandle) -> std::result::Result<(), String> {
        let Some(at) = self
            .walk
            .fog_climbs
            .iter()
            .position(|c| c.option.same(option))
        else {
            return Ok(());
        };
        let climb = self.walk.fog_climbs.remove(at);
        if !self.inner.players.contains_key(&climb.player.node()) {
            return Ok(());
        }
        let (id, location) = {
            let ladder = climb.ladder.read();
            (ladder.id, ladder.location.coordinates())
        };
        let mut h = Fog::new(self);
        h.ladder = Some(climb.ladder.clone());
        let result = fog::climb_arrive(&mut h, &climb.player, id, location).map(drop);
        self.drain_all();
        result.map_err(|e| format!("FogInteractionHandler$ClimbPulse: {e:?}"))
    }
}
