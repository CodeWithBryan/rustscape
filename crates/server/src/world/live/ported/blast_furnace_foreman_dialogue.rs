//! The live world's answers to `world::content::keldagrim::blast_furnace_foreman_dialogue::Host`
//! (content/region/misc/keldagrim/dialogue/BlastFurnaceForemanDialogue.kt):
//! `setComponentVisibility` is PacketDispatch.sendInterfaceConfig (as
//! player death's), `submitIndividualPulse` runs the flashing pulse as a
//! STANDARD pulse of the player's pulse manager (so the next part's pulse
//! stops the previous one, and walking stops the last); its ticks are
//! `Live::foreman_flash_body` (the pulse-body chain, live/host.rs).
use super::super::{P, host::Live};
use crate::{
    definitions::item::Shared,
    pulses,
    world::{
        content::keldagrim::blast_furnace_foreman_dialogue as foreman,
        dialogue::{Error, NodeHandle, Result},
    },
};

/// The flashing pulses' class (the dialogue's anonymous Pulse).
pub const FLASH_CLASS: &str =
    "content.region.misc.keldagrim.dialogue.BlastFurnaceForemanDialogue$handle$1";

/// A running flashing pulse: its handle, player, child and `flash`.
pub struct Flash {
    pub handle: pulses::Handle,
    pub player: usize,
    pub child: i32,
    pub on: bool,
}

impl foreman::Host for Live {
    fn set_component_visibility(
        &mut self,
        player: &NodeHandle,
        iface: i32,
        child: i32,
        hide: bool,
    ) -> Result<()> {
        // PacketDispatch.sendInterfaceConfig: InterfaceConfig with the
        // manager's packet counter.
        let p = P(player.clone());
        let counter = self.inner.canonical(&p).player.manager().packet_count(1);
        let frame = rs09_protocol::game::updates::interface_hidden(
            hide,
            counter,
            iface.wrapping_shl(16) | child,
        );
        self.inner.queue_native(&p, frame);
        Ok(())
    }
    fn submit_flash_pulse(&mut self, player: &NodeHandle, child: i32) -> Result<()> {
        let p = P(player.clone());
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            FLASH_CLASS.into(),
        ));
        let submitted = self
            .run_standard_pulse(&p, handle.clone())
            .map_err(Error::Binding)?;
        let flashes = &mut self.inner.blast.flashes;
        flashes.retain(|f| f.handle.read().running);
        if submitted {
            flashes.push(Flash {
                handle,
                player: player.node,
                child,
                on: true,
            });
        }
        Ok(())
    }
}

impl Live {
    /// A flashing pulse's tick, if `pulse` is one: `Some` with whether it
    /// ended (never, unless its player is gone).
    pub fn foreman_flash_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let at = self
            .inner
            .blast
            .flashes
            .iter()
            .position(|f| f.handle.same(pulse))?;
        let (owner, child, mut on) = {
            let f = &self.inner.blast.flashes[at];
            (f.player, f.child, f.on)
        };
        let Ok(player) = self.inner.state.retain_node(owner) else {
            let f = self.inner.blast.flashes.remove(at);
            pulses::stop_base(&f.handle);
            return Some(Ok(true));
        };
        let result = foreman::flash(self, &player, child, &mut on);
        if let Some(f) = self
            .inner
            .blast
            .flashes
            .iter_mut()
            .find(|f| f.handle.same(pulse))
        {
            f.on = on;
        }
        self.inner.drain(&P(player));
        Some(result)
    }
}
