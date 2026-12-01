//! The live world's answers to
//! `world::content::lumbridge::lumbridge_cook_dialogue::Host`
//! (content/region/misthalin/lumbridge/quest/cooksassistant/LumbridgeCookDialogue.kt).
//! Every quest call runs through the world's quest framework
//! (`inner.quest_call`, world/live/quests.rs) over its registry of the 66
//! original quests: Cook's Assistant is the native `CooksAssistant`, The
//! Lost Tribe a `NotPorted` object whose stage is the save's. A saved
//! attribute is the dialogue host's `setAttribute` with the "/save:" key,
//! which GameAttributes stores without the prefix. The live binding has no
//! corpus of its own: the scenario tests/live_quests/cooks_assistant.toml
//! walks it.
use super::super::{P, host::Live};
use crate::world::{
    content::lumbridge::lumbridge_cook_dialogue::{self as cook, QuestCall},
    dialogue::{self as d, Error, NodeHandle, Result},
};

impl cook::Host for Live {
    fn cook_quest(
        &mut self,
        player: &NodeHandle,
        quest: &str,
        call: QuestCall,
    ) -> Result<Option<i32>> {
        if !self.inner.players.contains_key(&player.node) {
            return Err(Error::Cast);
        }
        let p = P(player.clone());
        self.inner
            .quest_call(&p, |h, me| cook::quest_call(h, me, quest, call))
            .map_err(cook::dialogue_error)
    }
    fn cook_saved_attribute(&mut self, player: &NodeHandle, key: &str, value: bool) -> Result<()> {
        let key = format!("/save:{key}");
        d::Host::set_attribute(self, player, &key, d::Attribute::Bool(value))
    }
}
