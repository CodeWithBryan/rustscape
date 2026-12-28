//! The live world's answers to `world::content::lumbridge::restless_ghost_plugin::Host`
//! (The Restless Ghost's game attributes and handlers, docs/restless-ghost.md).
use super::super::{P, host::Live};
use crate::world::{
    content::{SceneryRef, lumbridge::restless_ghost_plugin},
    dialogue::{NodeHandle, Result},
};

impl restless_ghost_plugin::Host for Live {
    fn rg_game_attribute_present(&mut self, player: &NodeHandle, key: &str) -> Result<bool> {
        let p = P(player.clone());
        Ok(self
            .inner
            .canonical(&p)
            .player
            .attributes()
            .contains_key(key))
    }
    fn rg_game_set_attribute_bool(
        &mut self,
        player: &NodeHandle,
        key: &str,
        value: bool,
    ) -> Result<()> {
        // The canonical attributes keep a "/save:" key's rest, saved.
        let p = P(player.clone());
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .set_boolean(key, value);
        Ok(())
    }
    // RestlessGhostPlugin's ghost, coffins and skeleton:
    // super::super::restless_ghost keeps their state.
    fn rg_ghost(&mut self) -> Result<Option<P>> {
        Ok(self.rg_ghost_npc())
    }
    fn rg_new_ghost(&mut self, id: i32, at: [i32; 3]) -> Result<P> {
        self.rg_make_ghost(id, at)
    }
    fn rg_npc_init(&mut self, npc: &P) -> Result<()> {
        self.rg_init(npc)
    }
    fn rg_npc_set_invisible(&mut self, npc: &P, invisible: bool) -> Result<()> {
        self.rg_invisible_set(npc, invisible)
    }
    fn rg_npc_invisible(&mut self, npc: &P) -> Result<bool> {
        Ok(self.rg_invisible(npc))
    }
    fn rg_submit_hide(&mut self, _: &P) -> Result<()> {
        self.rg_hide_later();
        Ok(())
    }
    fn rg_scenery_replace(&mut self, scenery: &SceneryRef, with: i32) -> Result<()> {
        self.rg_replace(scenery, with)
    }
    fn rg_npc_create(&mut self, id: i32, at: [i32; 3]) -> Result<P> {
        self.rg_create(id, at)
    }
    fn rg_npc_set_walks(&mut self, npc: &P, walks: bool) -> Result<()> {
        self.rg_walks(npc, walks)
    }
    fn rg_npc_set_respawn(&mut self, npc: &P, respawn: bool) -> Result<()> {
        self.rg_respawn(npc, respawn);
        Ok(())
    }
    fn rg_npc_set_player(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        self.rg_owner(npc, player);
        Ok(())
    }
    fn rg_npc_melee(&mut self, npc: &P) -> Result<()> {
        // CombatPulse.setStyle(MELEE): the NPC's combat style, as
        // RestlessGhostNPC.init sets it.
        crate::world::npc_classes::Host::set_combat_style(
            &mut crate::world::live::subclasses::Classes::new(self),
            npc,
            crate::world::npc_classes::CombatStyle::Melee,
        )
        .map_err(|e| crate::world::dialogue::Error::Binding(format!("{e:?}")))
    }
    fn rg_define_npc_class(&mut self) -> Result<()> {
        self.rg_define_class()
    }
    fn rg_npc_attack(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        self.rg_attack(npc, player)
    }
    fn rg_add_use_handler(&mut self, scenery: i32) -> Result<()> {
        self.rg_use_handler(scenery);
        Ok(())
    }
}
