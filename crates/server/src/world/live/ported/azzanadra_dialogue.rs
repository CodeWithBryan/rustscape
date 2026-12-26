//! The live world's answer to `world::content::desert::azzanadra_dialogue::Host`
//! (content/region/desert/quest/deserttreasure/AzzanadraDialogue.kt).
use super::super::{P, host::Live, modern_spells::ModernHost};
use crate::world::{
    content::desert::azzanadra_dialogue,
    dialogue::{Error, NodeHandle, Result},
    spells::{book::SpellBook, lunar::Host as _},
};

impl azzanadra_dialogue::Host for Live {
    /// `player.spellBookManager.setSpellBook(ANCIENT)`, then `update(player)`:
    /// the spells port's SpellBookManager over the canonical profile (the
    /// tab opened and varbit 357 set), as the ancient altar's swap does.
    fn azzanadra_ancient_spellbook(&mut self, player: &NodeHandle) -> Result<()> {
        let mut host = ModernHost {
            live: self,
            p: P(player.clone()),
        };
        let bind = |e: crate::world::spells::modern::Error| Error::Binding(format!("{e:?}"));
        host.set_spell_book(SpellBook::Ancient).map_err(bind)?;
        host.update_spell_book().map_err(bind)
    }
}
