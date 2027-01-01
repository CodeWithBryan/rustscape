//! `RuneMysteries` (content/region/misthalin/lumbridge/quest/runemysteries/
//! RuneMysteries.java): the quest class, its journal and its reward screen.
//! The dialogues that drive it are their own ports: Duke Horacio
//! (`duke_horacio_dialogue`: the start), Sedridor (`wiztower::
//! sedridor_dialogue`: stages 20 and 30, the finish) and Aubury
//! (`wiztower::aubury_dialogue_plugin`: stages 40 and 50).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by the
//! three dialogue corpora (fixtures/rune-mysteries, sedridor-dialogue,
//! aubury-dialogue-plugin), which compile it under the quest kit's overlay.
//! docs/rune-mysteries.md has the scope.
use crate::world::{
    content, dialogue as d,
    quests::{self, Definition, Host as QuestHost, Player, Quest, Result, api, quest, repository},
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.lumbridge.quest.runemysteries.RuneMysteries";
/// `Quests.RUNE_MYSTERIES`.
pub const RUNE_MYSTERIES: &str = "RUNE_MYSTERIES";
/// The air talisman: the reward screen's item.
pub const AIR_TALISMAN: i32 = 1438;

/// The quest object: `super(Quests.RUNE_MYSTERIES, 27, 26, 1, 63, 0, 1, 6)`;
/// `newInstance` answers itself.
pub struct RuneMysteries {
    definition: Definition,
}

impl Default for RuneMysteries {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(RUNE_MYSTERIES).expect("a Quests constant"),
                index: 27,
                button: 26,
                points: 1,
                configs: vec![63, 0, 1, 6],
            },
        }
    }
}

const B: &str = quest::BLUE;
const R: &str = quest::RED;

/// The struck lines every stage after 10 starts with, from line 11.
const TOLD: [&str; 4] = [
    "<str>I spoke to Duke Horacio and he showed me a strange",
    "<str>talisman that had been found by one of his subjects.",
    "<str>I agreed to take it to the Wizards' Tower, South West of",
    "<str>Lumbridge for further examination by the wizards.",
];
const HELPED: [&str; 2] = [
    "<str>I gave the Talisman to the Head of the Tower and",
    "<str>agreed to help him with his research into rune stones.",
];
const DELIVERED: &str = "<str>I took the research package to Varrock and delivered it.";
const NOTES: [&str; 2] = [
    "<str>Aubury was interested in the research package and gave",
    "<str>me his own research notes to deliver to Sedridor.",
];

/// `line(player, text, at)` for each text, from `at` on.
fn lines(h: &mut dyn QuestHost, player: Player, texts: &[&str], at: i32) -> Result<()> {
    for (i, text) in texts.iter().enumerate() {
        quest::line(h, player, text, at + i as i32)?;
    }
    Ok(())
}

impl RuneMysteries {
    /// `getStage(player)`: the base body (RuneMysteries does not override it).
    fn stage(&self, h: &mut dyn QuestHost, player: Player) -> Result<i32> {
        quest::get_stage(h, &self.definition, player)
    }
}

impl Quest for RuneMysteries {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then one block per
    /// stage. Each of the first six tests reads `getStage(player)` again;
    /// the last tests the `stage` argument (`if (stage == 100)`).
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        if self.stage(h, player)? == 0 {
            let first = format!("{B}I can start this quest by speaking to {R}Duke Horacio {B}of");
            quest::line(h, player, &first, 4 + 7)?;
            let second = format!("{R}Lumbridge, {B}upstairs in {R}Lumbridge Castle.");
            quest::line(h, player, &second, 5 + 7)?;
        }
        if self.stage(h, player)? == 10 {
            lines(h, player, &TOLD, 4 + 7)?;
            let next =
                format!("{B}I need to find the {R}Head Wizard {B}and give him the {R}Talisman");
            quest::line(h, player, &next, 8 + 7)?;
        }
        if self.stage(h, player)? == 20 {
            lines(h, player, &TOLD, 4 + 7)?;
            let refused = [
                "<str>I gave the Talisman to the Wizard but I didn't want to help",
                "<str>him in his research right now.",
            ];
            lines(h, player, &refused, 8 + 7)?;
            let next = format!("{B}I should talk to {R}Sedridor {B}again to continue this quest.");
            quest::line(h, player, &next, 10 + 7)?;
        }
        if self.stage(h, player)? == 30 {
            lines(h, player, &TOLD, 4 + 7)?;
            lines(h, player, &HELPED, 8 + 7)?;
            let next = format!(
                "{B}I should take this {R}Research Package {B}to {R}Aubury {B}in {R}Varrock"
            );
            quest::line(h, player, &next, 10 + 7)?;
        }
        if self.stage(h, player)? == 40 {
            lines(h, player, &TOLD, 4 + 7)?;
            lines(h, player, &HELPED, 8 + 7)?;
            quest::line(h, player, DELIVERED, 10 + 7)?;
            let next = format!("{B}I should speak to {R}Aubury {B}again when he has finished");
            quest::line(h, player, &next, 11 + 7)?;
            let next = format!("{B}examining the {R}research package {B} I have delivered to him.");
            quest::line(h, player, &next, 12 + 7)?;
        }
        if self.stage(h, player)? == 50 {
            lines(h, player, &TOLD, 4 + 7)?;
            lines(h, player, &HELPED, 8 + 7)?;
            quest::line(h, player, DELIVERED, 10 + 7)?;
            lines(h, player, &NOTES, 11 + 7)?;
            let next =
                format!("{B}I should take the {R}notes {B}to {R}Sedridor {B}and see what he says");
            quest::line(h, player, &next, 13 + 7)?;
        }
        if stage == 100 {
            lines(h, player, &TOLD, 4 + 7)?;
            lines(h, player, &HELPED, 8 + 7)?;
            quest::line(h, player, DELIVERED, 10 + 7)?;
            lines(h, player, &NOTES, 11 + 7)?;
            let done = [
                "<str>I brought Sedridor the research notes that Aubury had",
                "<str>compiled so that he could compare their research. They",
                "<str>They discovered that it was now possible to create new rune",
                "<str>stones, a skill that had been thought lost forever.",
                "<str>In return for all of my help they taught me how to do this,",
                "<str>and will teleport me to mine blank runes anytime.",
            ];
            lines(h, player, &done, 13 + 7)?;
            quest::line(h, player, "<col=FF0000>QUEST COMPLETE!", 20 + 7)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, then the reward screen's texts and
    /// the talisman's model.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "1 Quest Point", 277, 8 + 2)?;
        h.send_string(player, "Runecrafting skill", 277, 9 + 2)?;
        h.send_string(player, "Air talisman", 277, 10 + 2)?;
        h.send_string(
            player,
            "You have completed the Rune Mysteries Quest!",
            277,
            2 + 2,
        )?;
        h.item_zoom(player, AIR_TALISMAN, 240, 277, 3 + 2)
    }
}

/// A quest call of Rune Mysteries' dialogues on
/// `player.getQuestRepository()`: on the quest object `getQuest(quest)`
/// (`Stage` .. `IsCompleted`) or on the repository itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestCall {
    /// `getQuestRepository().getQuest(quest)` alone (a field kept for later
    /// reads): `Some(0)`, nothing else called.
    Get,
    /// `getQuest(quest).getStage(player)`.
    Stage,
    /// `getQuest(quest).setStage(player, stage)`.
    SetStage(i32),
    /// `getQuest(quest).start(player)`.
    Start,
    /// `getQuest(quest).finish(player)`.
    Finish,
    /// `getQuest(quest).isStarted(player)`: 1 or 0.
    IsStarted,
    /// `getQuest(quest).isCompleted(player)`: 1 or 0.
    IsCompleted,
    /// `getQuest(quest).hasRequirements(player)` (the class's override): 1 or 0.
    HasRequirements,
    /// `questRepository.getStage(quest)`: 0 for an unregistered quest.
    RepositoryStage,
    /// `questRepository.isComplete(quest)`: 1 or 0 (an unregistered quest
    /// logs and is not complete).
    RepositoryIsComplete,
    /// `questRepository.hasStarted(quest)`: 1 or 0 (an unregistered quest
    /// fails on the null quest).
    RepositoryHasStarted,
    /// `questRepository.syncronizeTab(player)` (`quest` is not read): 0.
    SyncTab,
    /// `questRepository.getPoints()` (`quest` is not read): the points.
    RepositoryPoints,
    /// ContentAPI `getQuestStage(player, quest)`.
    ApiStage,
    /// ContentAPI `setQuestStage(player, quest, stage)` (the repository's
    /// `setStage(getQuests()[quest]!!, stage)`, then the tab): 0.
    ApiSetStage(i32),
    /// ContentAPI `isQuestComplete(player, quest)`: 1 or 0.
    ApiIsComplete,
    /// ContentAPI `hasRequirement(player, quest)` (the message on): 1 or 0.
    ApiHasRequirement,
    /// ContentAPI `startQuest(player, quest)`: 1 when started, 0 when the
    /// requirements refuse it.
    ApiStart,
    /// ContentAPI `finishQuest(player, quest)`: 0.
    ApiFinish,
}

/// The calls Rune Mysteries' dialogues (DukeHoracioDialogue and its
/// DialogueFiles, WizardTowerPlugin's SedridorDialogue and
/// AuburyDialoguePlugin) make outside the dialogue library that no shared
/// service answers. Containers, entity graphics, the shop, the skillcape
/// purchase and the diary task are the shared services
/// (`content::Services`, `lumbridge::tutors::Host`,
/// `lumbridge::lumbridge_guide_dialogue::Host::finish_diary_task`).
pub trait Host: content::Services {
    /// A quest call ([`QuestCall`]; `quest` is the Quests constant's name)
    /// through the quest framework: `None` when `getQuest` answers null
    /// (nothing is called), else the stage, the boolean as 1 or 0, or 0.
    /// Hosts answer it with [`quest_call`] over their quest framework host.
    fn rune_quest(
        &mut self,
        player: &d::NodeHandle,
        quest: &str,
        call: QuestCall,
    ) -> d::Result<Option<i32>>;
    /// `GroundItemManager.create(item, location, player)`, which is
    /// `create(new GroundItem(item, location, player))`: the item dropped
    /// for the player at the location (read before the call).
    fn ground_create(
        &mut self,
        player: &d::NodeHandle,
        item: &Self::Item,
        location: &Self::Location,
    ) -> d::Result<()>;
    /// `Skillcape.isMaster(player, skill)`.
    fn skillcape_master(&mut self, player: &d::NodeHandle, skill: i32) -> d::Result<bool>;
    /// `EssenceTeleport.teleport(npc, player)`: the NPC's spell to the rune
    /// essence mine.
    fn essence_teleport(&mut self, npc: &Self::Npc, player: &d::NodeHandle) -> d::Result<()>;
    /// `player.lock(ticks)`.
    fn lock_player(&mut self, player: &d::NodeHandle, ticks: i32) -> d::Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(delay) {...})` from
    /// Sedridor's stage 806: the pulse that, `delay` ticks later, says the
    /// package is retrieved and moves the dialogue to stage 807.
    fn submit_retrieval_pulse(&mut self, player: &d::NodeHandle, delay: i32) -> d::Result<()>;
}

/// [`Host::rune_quest`] over the quest framework: `QuestRepository.getQuest`
/// (`QUESTS.get`) then the call on the quest object, or the repository's
/// own member.
pub fn quest_call(
    h: &mut dyn QuestHost,
    me: Player,
    quest: &str,
    call: QuestCall,
) -> Result<Option<i32>> {
    let ordinal = quests::quest_ordinal(quest)
        .ok_or_else(|| quests::Error::Binding(format!("no Quests constant {quest}")))?;
    match call {
        QuestCall::RepositoryStage => return repository::stage_of(h, me, ordinal).map(Some),
        QuestCall::RepositoryIsComplete => {
            return repository::is_complete(h, me, ordinal).map(|c| Some(i32::from(c)));
        }
        QuestCall::RepositoryHasStarted => {
            return repository::has_started(h, me, ordinal).map(|c| Some(i32::from(c)));
        }
        QuestCall::SyncTab => return repository::syncronize_tab(h, me).map(|()| Some(0)),
        QuestCall::RepositoryPoints => return Ok(Some(h.repository(me)?.points)),
        QuestCall::ApiStage => return api::get_quest_stage(h, me, ordinal).map(Some),
        QuestCall::ApiSetStage(stage) => {
            return api::set_quest_stage(h, me, ordinal, stage).map(|()| Some(0));
        }
        QuestCall::ApiIsComplete => {
            return api::is_quest_complete(h, me, ordinal).map(|c| Some(i32::from(c)));
        }
        QuestCall::ApiHasRequirement => {
            return api::has_requirement(h, me, ordinal, true).map(|c| Some(i32::from(c)));
        }
        QuestCall::ApiStart => {
            return api::start_quest(h, me, ordinal).map(|c| Some(i32::from(c)));
        }
        QuestCall::ApiFinish => return api::finish_quest(h, me, ordinal).map(|()| Some(0)),
        _ => {}
    }
    let Some(object) = repository::get_quest(h, ordinal) else {
        return Ok(None);
    };
    let definition = object.definition().clone();
    match call {
        // getStage, isStarted and isCompleted are not overridden by any
        // registered class (quests::table): the base bodies.
        QuestCall::Get => Ok(Some(0)),
        QuestCall::Stage => quest::get_stage(h, &definition, me).map(Some),
        QuestCall::IsStarted => quest::is_started(h, &definition, me).map(|b| Some(i32::from(b))),
        QuestCall::IsCompleted => {
            quest::is_completed(h, &definition, me).map(|b| Some(i32::from(b)))
        }
        // The virtual members: a class's override (or a NotPorted object's
        // named refusal) runs.
        QuestCall::SetStage(stage) => object.set_stage(h, me, stage).map(|()| Some(0)),
        QuestCall::Start => object.start(h, me).map(|()| Some(0)),
        QuestCall::Finish => object.finish(h, me).map(|()| Some(0)),
        QuestCall::HasRequirements => object.has_requirements(h, me).map(|b| Some(i32::from(b))),
        QuestCall::RepositoryStage
        | QuestCall::RepositoryIsComplete
        | QuestCall::RepositoryHasStarted
        | QuestCall::SyncTab
        | QuestCall::RepositoryPoints
        | QuestCall::ApiStage
        | QuestCall::ApiSetStage(_)
        | QuestCall::ApiIsComplete
        | QuestCall::ApiHasRequirement
        | QuestCall::ApiStart
        | QuestCall::ApiFinish => unreachable!(),
    }
}

/// [`Host::rune_quest`] for a call the original makes with no null check:
/// a null quest is a NullPointerException.
pub fn quest_value<H: Host>(
    host: &mut H,
    player: &d::NodeHandle,
    quest: &str,
    call: QuestCall,
) -> d::Result<i32> {
    host.rune_quest(player, quest, call)?.ok_or(d::Error::Null)
}
