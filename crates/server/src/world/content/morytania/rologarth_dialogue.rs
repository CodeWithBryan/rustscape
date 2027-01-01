//! `LordRologarthDialogue` and the file it opens, `LordRologarthDialogueFile`
//! (content/region/morytania/quest/creatureoffenkenstrain/LordRologarthDialogue.kt). The creature, Lord Rologarth
//! (1673; the plugin also claims 1671 and 1672), tells the truth at stage 6 (stage 7), of the Ring of Charos at 7,
//! and of the werewolves at 8 and 100.
//!
//! Checked against fixtures/rologarth-dialogue (oracle/rologarth-dialogue), which compiles the class with
//! CreatureOfFenkenstrain under the quest kit's overlay; docs/creature-of-fenkenstrain.md has the scope.
use super::fenkenstrain_dialogue::{advance, on_stages};
use crate::world::{
    content::{
        self,
        desert::dt::{self, Chain},
    },
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder,
};

/// `NPCs.DR_FENKENSTRAIN_1671`, `NPCs.DR_FENKENSTRAIN_1672`, `NPCs.FENKENSTRAINS_MONSTER_1673`.
pub const ROLOGARTH_IDS: [i32; 3] = [1671, 1672, 1673];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.morytania.quest.creatureoffenkenstrain.LordRologarthDialogue",
    topic: "rologarth-dialogue",
    live: true,
};

/// `LordRologarthDialogue()`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(LordRologarthDialogue)
}

/// `LordRologarthDialogue`.
pub struct LordRologarthDialogue;
impl<H: content::Host> PluginBody<H> for LordRologarthDialogue {
    fn class_name(&self) -> &str {
        "LordRologarthDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(ROLOGARTH_IDS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, LordRologarthDialogue).map(Some)
    }
    /// `openDialogue(player, LordRologarthDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = rologarth_file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `LordRologarthDialogueFile()`.
pub fn rologarth_file<H: content::Host>() -> Result<File<H>> {
    builder::file("LordRologarthDialogueFile", |b| {
        on_stages(b, &[6])
            .pl("I am commanded to destroy you, creature!")?
            .nl("Oh that's *hic* not very *hic* nice ...")?
            .pl("Are you feeling ok?")?
            .nl("Abso *hic* lutely. Never *buuurrp* better.")?
            .pl("You don't look very dangerous.")?
            .nl("How *hic* do I look?")?
            .pl("You really don't know, do you? Have a look for yourself.")?
            .l(&[
                "The creature stumbles over towards the mirror, focuses upon his",
                "reflection and...",
            ])?
            .nl("AAAAARRGGGGHHHH!")?
            .l(&[
                "The creature becomes instantly sober, horror all too evident in his",
                "undead eyes.",
            ])?
            .pl("I'm sorry. I suppose I'm partly to blame for this.")?
            .nl("No - it was him I wager - Fenkenstrain - wasn't it? He's brought me back to life!")?
            .pl("Who are - were - you?")?
            .nl("I was Rologarth, Lord of the North Coast - this castle was once mine. Fenkenstrain was the castle doctor.")?
            .pl("So the castle wasn't really abandoned when he found it?")?
            .nl("Is that what he told you? No, no, this castle was once full of people and life. Fenkenstrain advised me to sell them to the vampyres, which - I am sad to say - I did.")?
            .pl("I found your brain in a jar in Canifis, so he must have sold you too.")?
            .nl("Of that I will not speak. There lie memories that should rest with the dead, the living unable to bear them.")?
            .pl("That's it - I'm leaving this dreadful place, whether I get paid or not. Is there anything I can do for you before I leave?")?
            .nl("Only one - please stop Fenkenstrain from carrying on his experiments, once and for all, so that no other poor soul has to endure suffering such as that of my people and I.")?
            .end_with(|host, _, player| advance(host, player, 6, 7))?;
        on_stages(b, &[7])
            .plx(F::Thinking, "Do you know how I can stop Fenkenstrain's experiments?")?
            .nl("Take the Ring of Charos from him.")?
            .plx(F::Thinking, "What is this ring?")?
            .nl("It was my birthright, passed down to me through the ages, its origin forgotten.")?
            .nl("The Ring of Charos has many powers, but Fenkenstrain has bent them to his down evil purposes. Without the power of the ring, he will not be able to raise the dead from their sleep.")?
            .nl("It has one other, extremely important use - it confuses the werewolves' senses, making them believe that they smell one of their own kind. Without the ring, Fenkenstrain will be at their mercy.")?
            .end()?;
        on_stages(b, &[8, 100])
            .nl("How goes it, friend?")?
            .pl("I stole the Ring of Charos from Fenkenstrain.")?
            .nl("I saw him climb up into the Tower to hide. It doesn't matter - soon the werewolves will come for him, and his experiments will be forever ceased.")?
            .plx(F::Thinking, "Do you want the ring back? It is yours after all.")?
            .nl("No, you keep it, my friend. Werewolves hunger for the scent of live flesh - I have no need for the ring. I have my castle back, if not my soul.")?
            .end()
    })
}
