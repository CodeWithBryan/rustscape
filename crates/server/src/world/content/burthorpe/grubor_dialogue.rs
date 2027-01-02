//! `GruborDialogue` and the file it opens, `GruborDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/heroesquest/GruborDialogue.kt). Grubor (789) behind the Black Arm Gang's
//! Brimhaven door: busy once he has let a Black Arm member in, the password ("Four leaved clover":
//! `gruborletsyouin`) for a Black Arm member from stage 2, the brush-off for anyone else.
//!
//! Checked against fixtures/grubor-dialogue (oracle/grubor-dialogue), which compiles the class with the original HeroesQuest,
//! ShieldofArrav, Quest and QuestRepository under the quest kit overlay; docs/heroes-quest.md has the scope.
use super::{heroes_quest as q, hq};
#[allow(unused_imports)]
use crate::world::{
    content::{
        self,
        burthorpe::files as f,
        desert::dt::{self, Chain},
    },
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// `NPCs.GRUBOR_789`.
pub const NPC: i32 = 789;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.quest.heroesquest.GruborDialogue",
    topic: "grubor-dialogue",
    live: true,
};

/// `GruborDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GruborDialogue)
}

/// `GruborDialogue`.
pub struct GruborDialogue;
impl<H: content::Host> PluginBody<H> for GruborDialogue {
    fn class_name(&self) -> &str {
        "GruborDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, GruborDialogue).map(Some)
    }
    /// `openDialogue(player, GruborDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `GruborDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("GruborDialogueFile", |b: &mut Builder<H>| {
        b.on_predicate(|host, player| {
            Ok(hq::stage(host, player)? >= 2
                && hq::attr(host, player, q::ATTR_GRUBOR_LETS_YOU_IN)?
                && hq::is_black_arm(host, player)?)
        })
        .pl("Hi.")?
        .nl("Hi, I'm a little busy right now.")?
        .end()?;

        let menu = b
            .on_predicate(|host, player| {
                Ok(hq::stage(host, player)? >= 2
                    && !hq::attr(host, player, q::ATTR_GRUBOR_LETS_YOU_IN)?
                    && hq::is_black_arm(host, player)?)
            })
            .nlx(F::Thinking, "Yes? What do you want?")?
            .options()?;
        menu.option_playerl("Rabbit's foot.")?
            .nl("Eh? What are you on about? Go away!")?
            .end()?;
        menu.option_playerl("Four leaved clover.")?
            .nl("Oh you're one of the gang are you? Ok, hold up a second, I'll just let you in through here.")?
            .linel("You hear the door being unbarred from inside.")?
            .end_with(|host, _, player| hq::set_attr(host, player, q::ATTR_GRUBOR_LETS_YOU_IN))?;
        menu.option_playerl("Lucky horseshoe.")?
            .nl("Eh? What are you on about? Go away!")?
            .end()?;
        menu.option_playerl("Black cat.")?
            .nl("Eh? What are you on about? Go away!")?
            .end()?;

        let menu = b
            .on_predicate(|_, _| Ok(true))
            .nlx(F::Thinking, "Yes? What do you want?")?
            .options()?;
        menu.option_playerl("Would you like your hedges trimming?")?
            .nl("Eh? Don't be daft! We don't even HAVE any hedges!")?
            .end()?;
        menu.option_playerl("I want to come in.")?
            .nl("No, go away.")?
            .end()?;
        menu.option_playerl("Do you want to trade?")?
            .nl("No, I'm busy.")?
            .end()
    })
}
