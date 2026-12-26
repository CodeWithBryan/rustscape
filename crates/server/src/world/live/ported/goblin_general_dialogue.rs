//! The live world's answers to
//! `world::content::goblinvillage::goblin_general_dialogue::Host`
//! (GDiplomacyCutscene.GoblinGeneralDialogue): Repository.findNPC over the
//! world's NPC list and the emote manager's unlock on the player's tabs.
use super::super::{P, host::Live, tabs::Tabs};
use crate::world::{
    content::goblinvillage::goblin_general_dialogue::{self as ggd, GoblinEmote},
    dialogue::{Error, NodeHandle, Result},
    player_tabs::emotes::{self as tab_emotes, Emote},
};

impl ggd::Host for Live {
    fn general_find_npc(&mut self, id: i32) -> Result<Option<P>> {
        // Repository.findNPC(id): the first NPC of the repository's list
        // with the id.
        let node = self
            .inner
            .npcs
            .rows
            .iter()
            .filter(|(_, row)| row.id == id)
            .map(|(node, _)| *node)
            .find(|node| self.inner.node_active(*node));
        Ok(node.and_then(|n| self.inner.state.retain_node(n).ok().map(P)))
    }
    fn general_unlock_emote(&mut self, player: &NodeHandle, emote: GoblinEmote) -> Result<()> {
        let emote = match emote {
            GoblinEmote::Bow => Emote::GoblinBow,
            GoblinEmote::Salute => Emote::GoblinSalute,
        };
        Tabs::new(&mut self.inner, P(player.clone()))
            .emotes(|tabs, manager| tab_emotes::unlock(tabs, manager, emote))
            .map(|_| ())
            .map_err(|e| Error::Binding(format!("EmoteManager.unlock: {e:?}")))
    }
}
