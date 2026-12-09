//! The portal chamber in the live world (`world::construction::portal`):
//! PortalChamberPlugin's "direct-portal" (the scrying pool and the two
//! teleport foci), "scry" (the pool) and "enter" (the 21 directed portals)
//! on their definitions, its DirectPortalDialogue ("con:directportal") and
//! PortalChamberDialogue (dialogue 394857), each installed when the class
//! scan names its class.
//!
//! [`super::house::Visitor`] is the library's `Portals` host: the quest
//! check is the live quest repository's, the single tab is the interface
//! manager's, the reload is the house's own.
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
};
use crate::{
    definitions::{option_handler, property::Property},
    player::attributes::AttributeValue,
    world::{
        construction::{
            Error, Result,
            portal::{self, Portals},
            study::Study,
        },
        dialogue::{self as d, Arg, Plugin, PluginBody},
        doors::Handle as Scenery,
    },
};
use std::{any::Any, sync::Mutex};

/// PortalChamberPlugin's handler object on the definitions.
#[derive(Clone, Copy, Debug)]
pub struct PortalChamberPlugin;
impl option_handler::NativeOptionHandler for PortalChamberPlugin {}

impl Portals for Visitor<'_> {
    fn close_single_tab(&mut self, player: &P) -> Result<()> {
        if !self.live.inner.players.contains_key(&player.node()) {
            return Err(Error::Null);
        }
        let manager = self.live.inner.canonical(player).player.manager();
        let previous = self.live.inner.current.replace(player.clone());
        let closed = crate::world::interfaces::close_single_tab(&mut self.live.inner, &manager);
        self.live.inner.current = previous;
        self.live.inner.drain(player);
        closed.map(|_| ()).map_err(fail)
    }
    fn dp_id(&mut self, player: &P) -> Result<i32> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        match attributes.get(portal::DP_ID) {
            None => Ok(1),
            Some(AttributeValue::Int(id)) => Ok(id),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_dp_id(&mut self, player: &P, id: i32) -> Result<()> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        attributes.set_integer(portal::DP_ID, id);
        Ok(())
    }
    fn ardougne_teleport(&mut self, player: &P) -> Result<bool> {
        Study::ardougne_unlocked(self, player)
    }
    fn desert_treasure(&mut self, player: &P) -> Result<bool> {
        let ordinal = crate::world::quests::quest_ordinal("DESERT_TREASURE").ok_or(Error::Null)?;
        let done = super::quests::QuestHost::run(&mut self.live.inner, player, None, |h, me| {
            crate::world::quests::repository::is_complete(h, me, ordinal)
        });
        self.live.inner.drain(player);
        done.map_err(fail)
    }
    fn end_portal_dialogue(&mut self, player: &P) -> Result<()> {
        // DialoguePlugin.end(): the interpreter's close of the open dialogue.
        let interpreter = self.live.interpreter_of(player);
        let closed = interpreter.close(self.live);
        self.live.inner.drain(player);
        closed.map(|_| ()).map_err(fail)
    }
    fn open_direct_dialogue(&mut self, player: &P) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let key = d::Registry::<Live>::dialogue_key(&d::text(portal::DIRECT_DIALOGUE));
        let opened = interpreter.open(self.live, key, &[]);
        self.live.inner.drain(player);
        opened.map(|_| ()).map_err(fail)
    }
    fn open_chamber_dialogue(&mut self, player: &P) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let opened = interpreter.open(self.live, portal::CHAMBER_DIALOGUE, &[]);
        self.live.inner.drain(player);
        opened.map(|_| ()).map_err(fail)
    }
}

fn binding(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

/// PortalChamberPlugin.DirectPortalDialogue.
#[derive(Default)]
pub struct DirectDialogue;
impl PluginBody<Live> for DirectDialogue {
    fn class_name(&self) -> &str {
        "DirectPortalDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![d::Registry::<Live>::dialogue_key(&d::text(
            portal::DIRECT_DIALOGUE,
        ))])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, DirectDialogue).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, _: &[Arg<Live>]) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let opened = portal::direct_open(&mut Visitor { live: host }, &p);
        host.inner.drain(&p);
        opened.map_err(binding)?;
        Ok(true)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let handled = portal::direct_handle(&mut Visitor { live: host }, &p, button);
        host.inner.drain(&p);
        handled.map_err(binding)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// PortalChamberDialogue: its stage between screens.
#[derive(Default)]
pub struct ChamberDialogue(Mutex<i32>);
impl PluginBody<Live> for ChamberDialogue {
    fn class_name(&self) -> &str {
        "PortalChamberDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![portal::CHAMBER_DIALOGUE])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, ChamberDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, _: &[Arg<Live>]) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let opened = portal::chamber_open(&mut Visitor { live: host }, &p);
        host.inner.drain(&p);
        *self.0.lock().map_err(|_| d::Error::Null)? = opened.map_err(binding)?;
        Ok(true)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let stage = *self.0.lock().map_err(|_| d::Error::Null)?;
        let handled = portal::chamber_handle(&mut Visitor { live: host }, &p, stage, button);
        host.inner.drain(&p);
        let handled = handled.and_then(|stage| host.house_changed(&p).map(|()| stage));
        *self.0.lock().map_err(|_| d::Error::Null)? = handled.map_err(binding)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Live {
    /// PortalChamberPlugin.newInstance (its option handlers and the
    /// DirectPortalDialogue it defines) and PortalChamberDialogue, each if
    /// the class scan names it.
    pub fn install_portal_chamber(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        let registry = self.round.talk.registry.clone();
        if scanned.contains(&portal::CLASS) {
            let plugin = option_handler::Handler::new(portal::CLASS, PortalChamberPlugin);
            let mut keys = vec![
                (portal::FOCI[0], "option:direct-portal"),
                (portal::FOCI[0], "option:scry"),
                (portal::FOCI[1], "option:direct-portal"),
                (portal::FOCI[2], "option:direct-portal"),
            ];
            keys.extend(portal::PORTALS.map(|id| (id, "option:enter")));
            for (id, option) in keys {
                let definition = self.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers
                    .write()
                    .insert(option.into(), Property::OptionHandler(plugin.clone()));
            }
            Plugin::prototype(DirectDialogue)
                .init(self, &registry)
                .map_err(|e| format!("{}: {e:?}", portal::CLASS))?;
        }
        if scanned.contains(&portal::DIALOGUE_CLASS) {
            Plugin::prototype(ChamberDialogue::default())
                .init(self, &registry)
                .map_err(|e| format!("{}: {e:?}", portal::DIALOGUE_CLASS))?;
        }
        Ok(())
    }

    /// PortalChamberPlugin.handle.
    pub fn portal_chamber_handle(&mut self, p: &P, object: &Scenery, option: &str) -> Result<bool> {
        let handled = portal::handle(&mut Visitor { live: self }, p, object, option);
        self.inner.drain(p);
        handled
    }
}
