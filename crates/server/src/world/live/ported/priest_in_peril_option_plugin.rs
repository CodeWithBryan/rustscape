//! The live world's answers to
//! `world::content::misthalin::priest_in_peril_option_plugin::Host`, and the
//! scenery side of ported option handler plugins
//! (`content::scenery_option_handler`): the handler object their
//! `newInstance` puts into scenery definitions, which the scenery
//! InteractPlugin's lookup (super::super::scenery, `SceneryPlugin::Content`)
//! finds, and the deferred `handle(player, scenery, option)` the scenery
//! arrival reaches (super::super::global).
use super::super::{P, host::Live, items::doors::Opener};
use crate::{
    definitions::{option_handler, property::Property},
    world::{
        combat_swing::CombatStyle,
        content::{self, SceneryRef, misthalin::priest_in_peril_option_plugin as pip},
        dialogue::{Error, NodeHandle, Result},
        doors,
    },
};

/// A ported content scenery handler object: the scanned class it belongs to.
pub struct ContentSceneryHandler {
    pub class: &'static str,
}
impl option_handler::NativeOptionHandler for ContentSceneryHandler {}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    /// The scenery object `door` names: the one of its id at its location.
    pub fn content_scenery(&mut self, door: &SceneryRef) -> Result<doors::Handle> {
        let [x, y, z] = door.at;
        let walk = &mut self.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(doors::Location::new(x, y, z), door.id, -1)
            .map_err(bind)?
            .ok_or(Error::Null)
    }

    /// Runs a ported content scenery option handler on the clicked object:
    /// `handle(player, scenery, option)`; `false` is the legacy arrival's
    /// "Nothing interesting happens.".
    pub fn run_content_scenery_handler(
        &mut self,
        player: &P,
        class: &'static str,
        object: &doors::Handle,
        option: &str,
    ) -> Result<bool> {
        let Some(handler) = content::scenery_option_handler::<Live>(class) else {
            return Err(Error::Binding(format!(
                "{class}: no native port of the scenery option handler"
            )));
        };
        let scenery = {
            let o = object.read();
            SceneryRef {
                id: o.id,
                at: o.location.coordinates(),
            }
        };
        let handled = (handler.handle)(self, &player.0, &scenery, option);
        self.inner.drain(player);
        handled
    }
}

impl pip::Host for Live {
    fn put_scenery_option_handler(
        &mut self,
        id: i32,
        key: &str,
        class: &'static str,
    ) -> Result<()> {
        // One handler object per class (the original's plugin instance).
        let plugin = option_handler::Handler::new(class, ContentSceneryHandler { class });
        let definition = self.walk.scene.definitions.for_id(id);
        let handlers = definition.read().handlers.clone();
        handlers
            .write()
            .insert(key.to_owned(), Property::OptionHandler(plugin));
        Ok(())
    }
    fn pip_handle_door(&mut self, player: &NodeHandle, door: &SceneryRef) -> Result<()> {
        // ContentAPI handleDoor: DoorActionHandler.handleDoor for a player.
        let object = self.content_scenery(door)?;
        let mut opener = Opener { live: self };
        doors::handle(&mut opener, player.node, &object).map_err(bind)
    }
    fn pip_teleport(&mut self, player: &NodeHandle, [x, y, z]: [i32; 3]) -> Result<()> {
        let actor = self.inner.state.actor(player.node).map_err(bind)?;
        actor.queue.state.write().entity.teleport_location = Some(doors::Location::new(x, y, z));
        Ok(())
    }
    fn pip_melee_impact(&mut self, player: &NodeHandle, hit: i32) -> Result<()> {
        // player.getImpactHandler().handleImpact(player, hit, MELEE).
        let p = P(player.clone());
        let result = crate::world::combat_pulse::impact::handle_impact(
            self,
            &p,
            Some(&p),
            hit,
            Some(CombatStyle::Melee),
            None,
            false,
        )
        .map(|_| ())
        .map_err(bind);
        self.sync_combat();
        result
    }
    fn pip_combat_attack(&mut self, player: &NodeHandle, npc: &P) -> Result<()> {
        let p = P(player.clone());
        self.combat_attack(&p, npc).map_err(bind)
    }
    fn pip_combat_stop(&mut self, player: &NodeHandle) -> Result<()> {
        self.combat_stop_of(player.node).map_err(bind)
    }
    fn pip_game_attribute_int(
        &mut self,
        player: &NodeHandle,
        key: &str,
        default: i32,
    ) -> Result<i32> {
        let p = P(player.clone());
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .integer(key, default)
            .map_err(|_| Error::Cast)
    }
    fn pip_game_set_attribute_int(
        &mut self,
        player: &NodeHandle,
        key: &str,
        value: i32,
    ) -> Result<()> {
        // The canonical attributes keep a "/save:" key's rest, saved.
        let p = P(player.clone());
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .set_integer(key, value);
        Ok(())
    }
    fn pip_talked_drezel(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = P(player.clone());
        self.inner
            .with_profile(&p, |profile| profile.saved.quest.talked_drezel)
            .map_err(bind)
    }
    fn pip_set_talked_drezel(&mut self, player: &NodeHandle, value: bool) -> Result<()> {
        let p = P(player.clone());
        self.inner
            .with_profile(&p, |profile| profile.saved.quest.talked_drezel = value)
            .map_err(bind)
    }
    fn pip_npc_definition_set_name(&mut self, id: i32, name: &str) -> Result<()> {
        let definition = self.npc_definition(id).map_err(Error::Binding)?;
        definition.write().name = Some(name.to_owned());
        Ok(())
    }
    fn pip_game_attribute_bool(
        &mut self,
        player: &NodeHandle,
        key: &str,
        default: bool,
    ) -> Result<bool> {
        let p = P(player.clone());
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .boolean(key, default)
            .map_err(|_| Error::Cast)
    }
}
