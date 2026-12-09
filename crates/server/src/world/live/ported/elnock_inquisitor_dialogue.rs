//! The live world's answers to `world::content::minigame::elnock_inquisitor_dialogue::Host`
//! (content/minigame/puropuro/ElnockInquisitorDialogue.java): the saved
//! ActivityData's `elnockSupplies`, the exchange interface (540) opened and
//! closed with the world's interface context (as player death's), the
//! ComponentPlugin set on 540's definition ([`ElnockExchangePlugin`], run by
//! live/buttons.rs) and the "exchange" attribute holding the
//! `ElnockExchange` itself.
use super::super::{P, host::Live};
use crate::{
    player::attributes::AttributeValue,
    world::{
        component_objects::{NativeObject, Plugin as ComponentPlugin},
        content::{self, minigame::elnock_inquisitor_dialogue as elnock},
        dialogue::{Error, NodeHandle, Result},
    },
};
use std::sync::Arc;

/// `ElnockExchangeInterfaceHandler` on interface 540's definition.
pub struct ElnockExchangePlugin;
impl NativeObject for ElnockExchangePlugin {}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl elnock::Host for Live {
    fn elnock_supplies(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = self.content_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.saved.activity.elnock_supplies)
            .map_err(bind)
    }
    fn set_elnock_supplies(&mut self, player: &NodeHandle, value: bool) -> Result<()> {
        let p = self.content_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.saved.activity.elnock_supplies = value)
            .map_err(bind)
    }
    fn define_plugin(&mut self, class: &'static str) -> Result<()> {
        // ClassScanner.definePlugin: the plugin's newInstance(null).
        let plugin = content::component_plugin::<Live>(class)
            .ok_or_else(|| content::refused(&format!("ClassScanner.definePlugin of {class}")))?;
        (plugin.new_instance)(self)
    }
    fn set_component_plugin(&mut self, id: i32) -> Result<()> {
        self.inner.registry.for_id(id).write().plugin =
            Some(ComponentPlugin::new(ElnockExchangePlugin));
        Ok(())
    }
    fn open_component(&mut self, player: &NodeHandle, id: i32) -> Result<()> {
        crate::world::player_death::Host::open_component(self, player, id).map_err(bind)
    }
    fn close_interfaces(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = P(player.clone());
        self.close_interfaces_of(&p).map_err(bind)
    }
    fn exchange_attribute(&mut self, player: &NodeHandle) -> Result<Option<elnock::Exchange>> {
        let p = self.content_player(player)?;
        let value = self.inner.canonical(&p).player.attributes().get("exchange");
        match value {
            None => Ok(None),
            Some(AttributeValue::Object(o)) => o
                .as_any()
                .downcast_ref::<elnock::Exchange>()
                .copied()
                .map(Some)
                .ok_or(Error::Cast),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_exchange_attribute(
        &mut self,
        player: &NodeHandle,
        exchange: elnock::Exchange,
    ) -> Result<()> {
        let value = AttributeValue::Object(Arc::new(exchange));
        self.content_set_attribute_value(player, "exchange", Some(value))
    }
}

impl Live {
    /// A button of interface 540 with ElnockExchangeInterfaceHandler set:
    /// its `handle(player, component, opcode, button, slot, itemId)`.
    pub fn elnock_exchange_button(&mut self, p: &P, button: i32) -> Result<bool> {
        elnock::handler_handle(self, &p.0, button)
    }
}
