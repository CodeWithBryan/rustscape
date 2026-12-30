//! Shield of Arrav's live answers (docs/shield-of-arrav.md): the rest of
//! `world::content::varrock::shield_arrav_plugin::Host` (ShieldArravPlugin,
//! CertificatePlugin). Nothing is kept per player.
//!
//! - CertificatePlugin is a use handler ([`CERTIFICATE_HANDLER`],
//!   dispatched by items::milking) over the Phoenix half (11173) on the
//!   Black Arm half (11174).
//! - A Phoenix crossbow's "take" (ShieldArravPlugin's ground item option,
//!   767) is refused by name: the live ground item options run PickupPlugin
//!   alone (super::ground_items), and the weapons master's guard is not
//!   ported there.
use super::{P, host::Live};
use crate::world::{
    content::varrock::{shield_arrav_plugin as sap, shield_of_arrav as soa},
    dialogue::{Error, NodeHandle, Result},
    packet_handlers::use_with::{HandlerData, ITEM_TYPE},
};

/// The UseWithHandler id of CertificatePlugin (items::milking dispatches it).
pub const CERTIFICATE_HANDLER: usize = 98;

/// The named refusal of a Phoenix crossbow's take.
pub const CROSSBOW_REFUSAL: &str = "not ported in the live world: ShieldArravPlugin's take of a Phoenix crossbow (767, the weapons master's guard)";

impl Live {
    /// CertificatePlugin.handle(event): the used and the base items' ids.
    pub fn arrav_certificate_use(
        &mut self,
        player: &P,
        event: &crate::world::packet_handlers::use_with::Event<super::items::Node>,
    ) -> Result<bool> {
        let (super::items::Node::Item(used), super::items::Node::Item(with)) =
            (&event.used, &event.with)
        else {
            return Err(Error::Binding(
                "CertificatePlugin: an event node that is not an item".into(),
            ));
        };
        let (used, with) = (used.read().id(), with.read().id());
        let handled = sap::certificate_handle(self, &player.0, used, with);
        self.inner.drain(player);
        handled
    }
}

impl sap::Host for Live {
    fn arrav_load_class(&mut self) -> Result<()> {
        // The static Component is a value made on each open here.
        Ok(())
    }
    fn arrav_npc_invisible(&mut self, npc: &P) -> Result<bool> {
        Ok(self.rg_invisible(npc))
    }
    fn arrav_open_report(&mut self, player: &NodeHandle) -> Result<()> {
        crate::world::player_death::Host::open_component(self, player, sap::REPORT_INTERFACE)
            .map_err(|e| Error::Binding(format!("{e:?}")))
    }
    fn arrav_take_crossbow(&mut self, _: &NodeHandle) -> Result<bool> {
        Err(Error::Binding(CROSSBOW_REFUSAL.into()))
    }
    fn arrav_add_certificate_handler(&mut self) -> Result<()> {
        let handler = crate::definitions::item::Shared::new(HandlerData {
            name: sap::CERTIFICATE_SIMPLE_NAME.into(),
            allowed_nodes: Some(vec![soa::PHOENIX_CERTIFICATE]),
            dynamic: false,
            handler: CERTIFICATE_HANDLER,
        });
        self.item_actions
            .use_handlers
            .add_handler(soa::BLACKARM_CERTIFICATE, ITEM_TYPE, &handler);
        Ok(())
    }
}
