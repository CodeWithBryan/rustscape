//! `AzzanadraDialogue` and the file it opens, `AzzanadraDialogueFile`
//! (content/region/desert/quest/deserttreasure/AzzanadraDialogue.kt).
//! Azzanadra (1971; the class also lists 1970, which the source's comment
//! calls wrong: `NPCs.SCARABS_1970`), freed in the pyramid: at Desert
//! Treasure stage 10 his speech ends the quest, teaching the Ancient Magicks
//! (the spellbook set to ANCIENT and the tab updated).
//!
//! Checked against fixtures/azzanadra-dialogue (oracle/azzanadra-dialogue),
//! which compiles the class with the original DesertTreasure, Quest and
//! QuestRepository under the quest kit's overlay (with the port's own Player
//! and SpellBookManager stand-ins); docs/desert-treasure.md has the scope.
use super::dt::{self, Chain};
use crate::world::{
    content,
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// The calls Azzanadra makes that no shared service answers.
pub trait Host: content::Services {
    /// `player.spellBookManager.setSpellBook(SpellBookManager.SpellBook.ANCIENT)`
    /// then `player.spellBookManager.update(player)`.
    fn azzanadra_ancient_spellbook(&mut self, player: &NodeHandle) -> Result<()>;
}

/// `NPCs.SCARABS_1970` (the source's id list), `NPCs.AZZANADRA_1971`.
pub const AZZANADRA: [i32; 2] = [1970, 1971];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.quest.deserttreasure.AzzanadraDialogue",
    topic: "azzanadra-dialogue",
    live: true,
};

/// `AzzanadraDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(AzzanadraDialogue)
}

/// `AzzanadraDialogue`.
pub struct AzzanadraDialogue;
impl<H: content::Host> PluginBody<H> for AzzanadraDialogue {
    fn class_name(&self) -> &str {
        "AzzanadraDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(AZZANADRA.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, AzzanadraDialogue).map(Some)
    }
    /// `openDialogue(player!!, AzzanadraDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `AzzanadraDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("AzzanadraDialogueFile", |b: &mut Builder<H>| {
        let old = F::OldDefault;
        dt::on_stages(b, &[10])
            .nlx(old, "I knew they could not trap me here for long!")?
            .nlx(old, "Well done, soldier, tell me, how goes the battle?")?
            .plx(F::Thinking, "Battle?")?
            .nlx(old, "You do not know of the battle?")?
            .nlx(old, "More time must have passed than I had thought...")?
            .nlx(old, "Tell me, what news of great Paddewwa? Do the shining spires of Lassar still stand? And what of glorious Annakarl? The fortress is still intact?")?
            .p(&["Uh...", "Sorry, I've never heard of them..."])?
            .nlx(F::OldSad, "No!")?
            .nlx(F::OldSad, "My lord... What has become of you? I cannot hear your voice in my mind anymore!")?
            .nlx(old, "My thanks to you brave warrior for your help in freeing me from this accursed tomb, but it seems I have much to do to make amends.")?
            .nlx(old, "If the shining cities no longer stand, then it means that we must have failed my lord...")?
            .nlx(old, "How long have I been trapped here? Master... Have you truly been dispatched from this world?")?
            .nlx(old, "Warrior, for your efforts in freeing me, I offer you the gift of knowledge.")?
            .nlx(old, "I bestow upon you the ancient magicks, taught me by my Lord before his disappearance, may you use them well in battle for our people!")?
            .nlx(old, "They will replace the knowledge you previously had, but you may switch between them by praying at the altar in this room at any time.")?
            .nlx(old, "I trust that we shall meet again adventurer, I offer you the blessings of myself and my master in all of your endeavours!")?
            .nlx(old, "Now, I must leave you, for there must be some trace of my master's power left somewhere. Feel free to use the portal I shall create to return here easily in the future!")?
            .end_with(|host, _, player| {
                if dt::stage(host, player)? == 10 {
                    host.api_send_message(player, "A strange wisdom has filled your mind...")?;
                    dt::finish(host, player)?;
                    H::azzanadra_ancient_spellbook(host, player)?;
                }
                Ok(())
            })?;
        Ok(())
    })
}
