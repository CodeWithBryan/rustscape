//! `FremennikTrials` (content/region/fremennik/rellekka/quest/thefremenniktrials/FremennikTrials.kt,
//! declared in the package `core.game.content.quest.fremtrials`): the quest
//! that makes the player an honorary Fremennik. Its journal (the
//! requirements before it starts, the seven council votes while it runs,
//! the Fremennik name after it) and its reward screen. Chieftain Brundt's
//! dialogue (`chieftan_brundt`) starts and finishes it; the trials set the
//! `fremtrials:*-vote` attributes the journal reads.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by
//! Brundt's corpus under the quest kit's overlay. docs/fremennik-trials.md
//! has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name (its package is not its folder's).
pub const CLASS: &str = "core.game.content.quest.fremtrials.FremennikTrials";
/// `Quests.THE_FREMENNIK_TRIALS`.
pub const THE_FREMENNIK_TRIALS: &str = "THE_FREMENNIK_TRIALS";
/// `Items.FREMENNIK_HELM_3748`, the reward screen's model.
pub const FREMENNIK_HELM: i32 = 3748;
/// `Skills` slots.
pub const ATTACK: i32 = 0;
pub const DEFENCE: i32 = 1;
pub const STRENGTH: i32 = 2;
pub const HITPOINTS: i32 = 3;
pub const WOODCUTTING: i32 = 8;
pub const FLETCHING: i32 = 9;
pub const FISHING: i32 = 10;
pub const CRAFTING: i32 = 12;
pub const AGILITY: i32 = 16;
pub const THIEVING: i32 = 17;
/// The experience `finish` gives in each of its ten skills.
pub const REWARD_XP: f64 = 2812.4;
/// `finish`'s skills, in its order.
pub const REWARD_SKILLS: [i32; 10] = [
    STRENGTH,
    DEFENCE,
    ATTACK,
    HITPOINTS,
    FISHING,
    THIEVING,
    AGILITY,
    CRAFTING,
    FLETCHING,
    WOODCUTTING,
];
/// The vote attributes the journal reads, with the councillor's line, in
/// its order.
pub const VOTES: [(&str, &str); 7] = [
    ("Manni the Reveller", "fremtrials:manni-vote"),
    ("Swensen the Navigator", "fremtrials:swensen-vote"),
    ("Sigli the Huntsman", "fremtrials:sigli-vote"),
    ("Olaf the Bard", "fremtrials:olaf-vote"),
    ("Thorvald the Warrior", "fremtrials:thorvald-vote"),
    ("Sigmund the Merchant", "fremtrials:sigmund-vote"),
    ("Peer the Seer", "fremtrials:peer-vote"),
];
/// The vote count attribute.
pub const VOTE_COUNT: &str = "fremtrials:votes";
/// The Fremennik name Brundt gives at the end.
pub const NAME: &str = "fremennikname";

/// The quest object: `Quest(Quests.THE_FREMENNIK_TRIALS, 64, 63, 3, 347, 0,
/// 1, 10)` (varp 347: 0, 1 started, 10 done; no `getConfig` override).
/// `newInstance` adds three `SkillRequirement`s to a list nothing reads and
/// answers itself.
pub struct FremennikTrials {
    definition: Definition,
}

impl Default for FremennikTrials {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(THE_FREMENNIK_TRIALS).expect("a Quests constant"),
                index: 64,
                button: 63,
                points: 3,
                configs: vec![347, 0, 1, 10],
            },
        }
    }
}

/// The journal's line counter (`var line = 11`).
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
    /// `line(player, text, line++, crossed)`.
    fn crossed(&mut self, text: &str, crossed: bool) -> Result<()> {
        let at = self.at;
        self.at += 1;
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
    /// `line(player, text, line++, getStaticLevel(skill) >= level)`.
    fn level(&mut self, text: &str, skill: i32, level: i32) -> Result<()> {
        let at = self.at;
        self.at += 1;
        let met = self.h.static_level(self.player, skill)? >= level;
        quest::line_crossed(self.h, self.player, text, at, met)
    }
}

impl Quest for FremennikTrials {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then whether it started
    /// (`questRepository.getStage(THE_FREMENNIK_TRIALS) > 0`) and the stage
    /// argument choose the block.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let started = quests::repository::stage_of(h, player, self.definition.quest)? > 0;
        let mut j = Journal { h, player, at: 11 };
        if !started {
            j.plain("Requirements to complete quest:")?;
            j.at += 1;
            j.level("Level 40 Woodcutting", WOODCUTTING, 40)?;
            j.level("Level 40 Crafting", CRAFTING, 40)?;
            j.level("Level 25 Fletching", FLETCHING, 25)?;
            j.plain("I must also be able to defeat a !!level 69 enemy?? and must")?;
            j.plain("not be afraid of !!combat without any weapons or armour.")?;
            j.at += 1;
            j.plain("I can start this quest by speaking to !!Chieftan Brundt?? on")?;
            j.plain("the !!Fremennik Longhall,?? which is in the town of !!Rellekka?? to")?;
            // `line(player, ..., line)`: the counter is not bumped.
            quest::line(j.h, player, "the north of !!Sinclair Mansion??.", j.at)?;
        } else if stage != 100 {
            j.plain("In order to join the Fremenniks, I need to")?;
            j.plain("!!earn the approval?? of !!7 members?? of the elder council.")?;
            j.plain("I've written down the members who I can try to help:")?;
            for (who, key) in VOTES {
                let voted = j.h.attribute_bool(player, key, false)?;
                j.crossed(who, voted)?;
            }
            let count = j.h.attribute_int(player, VOTE_COUNT, 0)?;
            let votes = if count == 1 {
                "1 vote".to_string()
            } else {
                format!("{count} votes")
            };
            j.plain(&format!("So far I have gotten {votes}."))?;
        } else {
            j.plain("I made my way to the far north of !!Kandarin?? and found")?;
            j.plain("the Barbarian hometown of !!Rellekka??. The tribe that live")?;
            j.plain("there call themselves the !!Fremennik??, and offerred me the")?;
            j.plain("chance to join them if I could pass their trials.")?;
            j.at += 1;
            j.plain("I managed to persuade !!seven?? of the !!twelve?? council of")?;
            j.plain("elders to vote for me at their next meeting. and become an")?;
            j.plain("honorary member of the !!Fremennik??.")?;
            j.at += 1;
            j.plain("---QUEST COMPLETE---")?;
            j.plain("They also gave me a new name:")?;
            let name = j.h.attribute_string(player, NAME, "hingerdinger lmao")?;
            j.plain(&name)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the helm's model at zoom 235, the
    /// five reward lines from 10, 2,812.4 experience in each of ten skills
    /// and the tab synchronised.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, FREMENNIK_HELM, 235, 277, 5)?;
        let rewards = [
            "3 Quest points, 2.8k XP in:",
            "Strength, Defence, Attack,",
            "Hitpoints, Fishing, Thieving,",
            "Agility,Crafting, Fletching,",
            "Woodcutting",
        ];
        for (ln, text) in (10..).zip(rewards) {
            quest::draw_reward(h, player, text, ln)?;
        }
        for skill in REWARD_SKILLS {
            h.add_experience(player, skill, REWARD_XP)?;
        }
        quests::repository::syncronize_tab(h, player)
    }
}
