//! The Burthorpe villagers' shared body (no content of their own): Breoca,
//! Ceolburg (also Hild's), Hygd, Ocga and Penda say "Hi!", then one line
//! drawn with Kotlin's `(1..n).toIntArray().random()`, from a thankful set
//! once Death Plateau is complete (`isQuestComplete`).
use super::death_plateau::DEATH_PLATEAU;
use super::files::{Line, Line::P, say_plugin};
use crate::world::{
    content::{
        self,
        global::gardener_dialogue_plugin::Host as KotlinRandom,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
        START_DIALOGUE,
    },
};

/// One villager class: its scanned name, NPC and the two sets of lines (the
/// last line of `before` is followed by the player's "Thanks!").
pub struct Villager {
    pub class: &'static str,
    pub npc: i32,
    pub complete: &'static [Line],
    pub before: &'static [Line],
    /// `newInstance`'s class: HildDialogue builds a CeolburgDialogue.
    pub instance: fn() -> Villager,
}

impl<H: content::Host> PluginBody<H> for Villager {
    fn class_name(&self) -> &str {
        self.class
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![self.npc])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, (self.instance)()).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = this.player().ok_or(d::Error::Null)?;
        let complete = quest_value(host, &p, DEATH_PLATEAU, QuestCall::ApiIsComplete)? == 1;
        let lines = if complete { self.complete } else { self.before };
        let stage = this.stage();
        if stage == START_DIALOGUE {
            say_plugin(host, this, P(F::Friendly, "Hi!"))?;
            let index = KotlinRandom::kotlin_random(host, lines.len() as i32)?;
            this.set_stage(index + 1);
        } else if (1..=lines.len() as i32).contains(&stage) {
            say_plugin(host, this, lines[(stage - 1) as usize])?;
            let welcome = !complete && stage == lines.len() as i32;
            this.set_stage(if welcome { stage + 1 } else { END_DIALOGUE });
        } else if !complete && stage == lines.len() as i32 + 1 {
            say_plugin(host, this, P(F::Friendly, "Thanks!"))?;
            this.set_stage(END_DIALOGUE);
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
