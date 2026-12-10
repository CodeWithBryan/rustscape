//! `DruidicRitual` (content/region/asgarnia/taverley/quest/DruidicRitual.kt):
//! the quest that unlocks Herblore. Its journal, its reward screen and its
//! close event (Kaqemeex's Herblore lesson, queued a tick after the reward
//! screen closes). The dialogues that drive it are Kaqemeex's
//! (`kaqemeex_dialogue`: the start and the finish) and Sanfew's
//! (`sanfew_dialogue`: stages 20 and 99); the meats are enchanted at the
//! Cauldron of Thunder (`global::cauldron_of_thunder_listener`).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by the
//! Kaqemeex and Sanfew corpora under the quest kit's overlay.
//! docs/druidic-ritual.md has the scope.
use crate::scripts::Strength;
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Queued, Result, api, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.asgarnia.taverley.quest.DruidicRitual";
/// `Quests.DRUIDIC_RITUAL`.
pub const DRUIDIC_RITUAL: &str = "DRUIDIC_RITUAL";
/// `Skills.HERBLORE`.
pub const HERBLORE: i32 = 15;
/// `Items.CLEAN_GUAM_249`.
pub const CLEAN_GUAM: i32 = 249;
/// Kaqemeex: the NPC and the dialogue the close event opens.
pub const KAQEMEEX: i32 = 455;

/// The quest object: `Quest(Quests.DRUIDIC_RITUAL, 48, 47, 4, 80, 0, 3, 4)`;
/// `newInstance` answers itself.
pub struct DruidicRitual {
    definition: Definition,
}

impl Default for DruidicRitual {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(DRUIDIC_RITUAL).expect("a Quests constant"),
                index: 48,
                button: 47,
                points: 4,
                configs: vec![80, 0, 3, 4],
            },
        }
    }
}

/// The journal's line counter (`var line = 12`).
struct Journal<'a> {
    h: &'a mut dyn QuestHost,
    player: Player,
    at: i32,
}

impl Journal<'_> {
    /// `line(player, text, line++)`.
    fn plain(&mut self, text: &str) -> Result<()> {
        let at = self.at;
        self.at += 1;
        quest::line(self.h, self.player, text, at)
    }
    /// `line(player, text, line++, true)`.
    fn crossed(&mut self, text: &str) -> Result<()> {
        let at = self.at;
        self.at += 1;
        quest::line_crossed(self.h, self.player, text, at, true)
    }
}

impl Quest for DruidicRitual {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body with the argument, then
    /// the blocks of the stage read again (`var stage = getStage(player)`,
    /// shadowing the argument); whether it started is ContentAPI
    /// `getQuestStage(player, DRUIDIC_RITUAL) > 0`.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let stage = quest::get_stage(h, &self.definition, player)?;
        let started = api::get_quest_stage(h, player, self.definition.quest)? > 0;
        let mut j = Journal { h, player, at: 12 };
        if !started {
            j.plain("I can start this quest by speaking to !!Kaqemeex?? who is at")?;
            j.plain("the !!Druids Circle?? just !!north?? of !!Taverly??.")?;
            return Ok(());
        }
        j.crossed("Kaqemeex and the druids are preparing a ceremony to")?;
        j.crossed("purify the Varrock stone circle. I told Kaqemeex I would")?;
        j.crossed("help them.")?;
        if stage >= 20 {
            // The line disappears.
        } else if stage >= 10 {
            j.at += 1;
            j.plain("I should speak to !!Sanfew?? in the village to the !!south??.")?;
        }
        if stage >= 99 {
            j.crossed("The ceremony required various meats being placed in the")?;
            j.crossed("Cauldron of Thunder. I did this and gave them to Sanfew.")?;
        } else if stage >= 20 {
            j.at += 1;
            j.plain("!!Sanfew?? told me for the ritual they would need me to place")?;
            j.plain("!!raw bear meat??, !!raw chicken??, !!raw rat meat??, and !!raw beef?? in")?;
            j.plain("the !!Cauldron of Thunder?? in the !!dungeon south?? of !!Taverley??.")?;
        }
        if stage >= 100 {
            j.crossed("Kaqemeex then taught me the basics of the Heblore skill.")?;
        } else if stage >= 99 {
            j.at += 1;
            j.plain("I should speak to !!Kaqemeex?? again and claim my !!reward??.")?;
        }
        if stage >= 100 {
            j.at += 1;
            j.plain("<col=FF0000>QUEST COMPLETE!</col>")?;
            j.plain("I gained !!4 quest points??, !!250 Heblore XP?? and access to")?;
            // `line(player, "the !!Heblore skill??.", line)`: the counter is
            // not bumped.
            quest::line(j.h, player, "the !!Heblore skill??.", j.at)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the completion text again, the clean
    /// guam's model, the three reward lines from line 10, 250 Herblore
    /// experience (ContentAPI `rewardXP`: `skills.addExperience`) and the
    /// chatbox closed.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(
            player,
            "You have completed the Druidic Ritual Quest!",
            277,
            4,
        )?;
        h.item_zoom(player, CLEAN_GUAM, 230, 277, 5)?;
        let rewards = [
            "4 Quest Points",
            "250 Herblore XP",
            "Access to Herblore skill",
        ];
        for (ln, text) in (10..).zip(rewards) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.reward_xp(player, HERBLORE, 250.0)?;
        h.close_chatbox(player)
    }

    /// `questCloseEvent(player, component)`: `queueScript(player, 1, SOFT)`
    /// of [`close_script`].
    fn quest_close_event(&self, h: &mut dyn QuestHost, player: Player, _: i32) -> Result<()> {
        h.queue_script(
            player,
            1,
            Strength::Soft,
            false,
            Queued::DruidicRitualLesson,
        )
    }
}

/// What the close event's script reaches.
pub trait ScriptHost {
    /// An NPC made by `NPC.create`.
    type Npc;
    type Error;
    /// `player.location` (`getLocation()`).
    fn location(&mut self) -> std::result::Result<[i32; 3], Self::Error>;
    /// `NPC.create(id, location)`.
    fn npc_create(&mut self, id: i32, at: [i32; 3]) -> std::result::Result<Self::Npc, Self::Error>;
    /// ContentAPI `openDialogue(player, dialogue, npc, flag)`.
    fn open_dialogue(
        &mut self,
        dialogue: i32,
        npc: Self::Npc,
        flag: bool,
    ) -> std::result::Result<(), Self::Error>;
    /// ContentAPI `stopExecuting(player)`.
    fn stop_executing(&mut self) -> std::result::Result<bool, Self::Error>;
}

/// The queued script of `questCloseEvent`: Kaqemeex (a new NPC where the
/// player stands) opens his dialogue with a second argument, the Herblore
/// lesson; then `stopExecuting`.
pub fn close_script<H: ScriptHost>(h: &mut H) -> std::result::Result<bool, H::Error> {
    let at = h.location()?;
    let npc = h.npc_create(KAQEMEEX, at)?;
    h.open_dialogue(KAQEMEEX, npc, true)?;
    h.stop_executing()
}
