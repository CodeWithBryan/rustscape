//! The live world's answer to `world::content::varrock::wormbrain_dialogue::Host`
//! (content/region/misthalin/varrock/quest/dragonslayer/WormbrainDialogue.java).
use super::super::host::Live;
use crate::world::{
    content::varrock::wormbrain_dialogue,
    dialogue::{NodeHandle, Result},
};

impl wormbrain_dialogue::Host for Live {
    /// `Discord.sendToOpenRSC(name, message)`: the original returns at once
    /// while `DISCORD_OPENRSC_HOOK` is empty (its default); the live world
    /// has no Discord integration, a named skip.
    fn discord_send_to_open_rsc(&mut self, _: &NodeHandle, message: &str) -> Result<()> {
        self.inner.log_line(format!(
            "Skipped: Discord.sendToOpenRSC({message:?}) (no Discord integration)"
        ));
        Ok(())
    }
}
