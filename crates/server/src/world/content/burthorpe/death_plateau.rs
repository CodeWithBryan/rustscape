//! `DeathPlateau`
//! (content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateau.kt):
//! the Imperial Guard's quest in Burthorpe, which unlocks the claws and the
//! Troll Stronghold. Its journal and its reward screen. The dialogues that
//! drive it are Denulth's, Eohric's, Harold's, Saba's, Tenzing's and
//! Dunstan's DialogueFiles (their plugins' modules in this area and in
//! `trollheim`), the IOU and the stone mechanism are
//! `death_plateau_interaction_listener`'s.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by the
//! dialogue corpora of its dialogues under the quest kit's overlay.
//! docs/death-plateau.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, quest, repository,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.asgarnia.burthorpe.quest.deathplateau.DeathPlateau";
/// `Quests.DEATH_PLATEAU`.
pub const DEATH_PLATEAU: &str = "DEATH_PLATEAU";
/// `Quests.TROLL_STRONGHOLD`.
pub const TROLL_STRONGHOLD: &str = "TROLL_STRONGHOLD";
/// `Skills.ATTACK`.
pub const ATTACK: i32 = 0;
/// `Items.STEEL_CLAWS_3097`.
pub const STEEL_CLAWS: i32 = 3097;
/// The journal's item attributes (Tenzing's three items, crossed out once
/// held).
pub const BREAD_ATTRIBUTE: &str = "deathplateau:bread";
pub const TROUT_ATTRIBUTE: &str = "deathplateau:trout";
pub const BOOTS_ATTRIBUTE: &str = "deathplateau:boots";

/// The quest object: `Quest(Quests.DEATH_PLATEAU, 44, 43, 1, 314, 0, 1, 80)`;
/// `newInstance` answers itself.
pub struct DeathPlateau {
    definition: Definition,
}

impl Default for DeathPlateau {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(DEATH_PLATEAU).expect("a Quests constant"),
                index: 44,
                button: 43,
                points: 1,
                configs: vec![314, 0, 1, 80],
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
        self.at = self.at.wrapping_add(1);
        quest::line(self.h, self.player, text, at)
    }
    /// `line(player, text, line++, crossed)`.
    fn line(&mut self, text: &str, crossed: bool) -> Result<()> {
        let at = self.at;
        self.at = self.at.wrapping_add(1);
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
    /// `line++`: a blank line.
    fn skip(&mut self) {
        self.at = self.at.wrapping_add(1);
    }
    /// `getAttribute(player, key, false)` (ContentAPI: `entity.getAttribute(key, false)`).
    fn attribute(&mut self, key: &str) -> Result<bool> {
        self.h.attribute_bool(self.player, key, false)
    }
}

impl Quest for DeathPlateau {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body with the argument, then
    /// the blocks of the stage read again (`var stage = getStage(player)`,
    /// shadowing the argument); whether it started is
    /// `questRepository.getStage(DEATH_PLATEAU) > 0`.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let stage = quest::get_stage(h, &self.definition, player)?;
        let started = repository::stage_of(h, player, self.definition.quest)? > 0;
        let mut j = Journal { h, player, at: 12 };
        if !started {
            j.plain("I can start this quest by speaking to !!Denulth?? who is in his")?;
            j.plain("tent at the !!Imperial Guard camp?? in !!Burthorpe")?;
            return Ok(());
        }
        if stage >= 5 {
            match stage {
                1..=18 => {
                    j.plain("I have offered to help !!Denulth?? by finding !!another way?? up")?;
                    j.plain("!!Death Plateau.?? I also need to find the !!combination?? to the")?;
                    j.plain("!!equipment room?? and !!unlock?? the door.")?;
                }
                // Done in parallel with the stone mechanism above.
                19..=100 => {
                    j.line("I have found another way up Death Plateau.", stage > 26)?;
                    j.skip();
                    let done = stage > 18;
                    j.line(
                        "I have found the combination to the equipment room and",
                        done,
                    )?;
                    j.line("unlocked the door.", done)?;
                    j.skip();
                }
                _ => {}
            }
        }
        let guard = stage > 18;
        if stage >= 10 {
            const INN: &str = "The equipment room guard is staying at the local inn, the";
            match stage {
                10 => {
                    j.line(INN, guard)?;
                    j.line("!!Toad and Chicken.??", guard)?;
                }
                11..=12 => {
                    j.line(INN, guard)?;
                    j.line(
                        "!!Toad and Chicken.?? the guard wouldn't talk to me!",
                        guard,
                    )?;
                }
                13..=14 => {
                    j.line(INN, guard)?;
                    j.line(
                        "!!Toad and Chicken.?? the guard wouldn't talk to me! I bought",
                        guard,
                    )?;
                    j.line("the guard a drink and he seemed more helpful.", guard)?;
                }
                15..=100 => {
                    j.line(INN, guard)?;
                    j.line(
                        "!!Toad and Chicken.?? the guard wouldn't talk to me! I bought",
                        guard,
                    )?;
                    j.line(
                        "the guard a drink and he seemed more helpful. I gambled",
                        guard,
                    )?;
                    j.line(
                        "with the guard until he ran out of money, he wrote out an !!IOU.??",
                        guard,
                    )?;
                    j.skip();
                }
                _ => {}
            }
        }
        if stage >= 16 {
            const IOU: &str = "It turned out the IOU was written on the back of the";
            match stage {
                16 => {
                    j.line(IOU, guard)?;
                    j.line("combination!", guard)?;
                }
                17..=100 => {
                    j.line(IOU, guard)?;
                    j.line(
                        "combination! I put the stone balls in the right places on the",
                        guard,
                    )?;
                    j.line("stone mechanism and unlocked the door!", guard)?;
                    j.skip();
                }
                _ => {}
            }
        }
        if stage >= 20 {
            const FOUND: &str = "I found the !!sherpa's?? house. I gave Tenzing the ten loaves";
            const GAVE: &str = "of bread, ten cooked trout and the Spiked boots. Tenzing";
            match stage {
                20 => {
                    j.line(
                        "!!Saba?? says that there is a !!sherpa?? living !!nearby?? that may",
                        false,
                    )?;
                    j.line("know another way up Death Plateau.", false)?;
                }
                21 => {
                    j.line("I found the !!sherpa's?? house.", true)?;
                    j.line(
                        "!!Tenzing?? will show me a !!secret way?? up Death Plateau if I get",
                        false,
                    )?;
                    j.line("him some items:", false)?;
                    let bread = j.attribute(BREAD_ATTRIBUTE)?;
                    j.line("Ten loaves of bread.", bread)?;
                    let trout = j.attribute(TROUT_ATTRIBUTE)?;
                    j.line("Ten cooked trout.", trout)?;
                    let boots = j.attribute(BOOTS_ATTRIBUTE)?;
                    j.line("Spiked boots.", boots)?;
                    j.skip();
                    j.line(
                        "!!Tenzing?? gave me his !!climbing boots??, I need to take them to",
                        false,
                    )?;
                    j.line("!!Dunstan?? in !!Burthorpe?? for the !!spikes??", false)?;
                }
                24 | 25 => {
                    j.line(FOUND, true)?;
                    j.line(GAVE, true)?;
                    j.line("has given me a map of the secret way.", true)?;
                    j.skip();
                    j.line(
                        "I need to !!check?? that the !!secret way?? is !!safe?? for the !!Imperial??",
                        false,
                    )?;
                    j.line("!!Guard?? to use.", false)?;
                }
                26..=100 => {
                    j.line(FOUND, true)?;
                    j.line(GAVE, true)?;
                    j.line("has given me a map of the secret way. I checked the", true)?;
                    j.line(
                        "secret way and it is safe for the Imperial Guard to use.",
                        true,
                    )?;
                    j.skip();
                }
                _ => {}
            }
            match stage {
                22..=23 => {
                    j.line(
                        "!!Dunstan?? will help me if I get his !!son signed up?? for the",
                        false,
                    )?;
                    j.line(
                        "!!Imperial Guard??. I will need an !!Iron bar?? for the boots",
                        false,
                    )?;
                }
                24..=100 => {
                    j.line(
                        "I have given Dunstan the certificate to prove that his son",
                        true,
                    )?;
                    j.line(
                        "has been signed up for the Imperial Guard. Dunstan made",
                        true,
                    )?;
                    j.line("me the Spiked boots.", true)?;
                    j.skip();
                }
                _ => {}
            }
        }
        match stage {
            30..=40 => {
                j.line(
                    "I should go and tell !!Denulth?? I've completed my mission.",
                    false,
                )?;
            }
            41..=100 => {
                j.line(
                    "I gave Denulth the secret way map and the combination.",
                    true,
                )?;
                j.line("Denulth gave me some Steel claws and trained me in.", true)?;
                j.line(
                    "attack. I'm now an honorary member of the Imperial Guard!",
                    true,
                )?;
            }
            _ => {}
        }
        if stage >= 100 {
            j.skip();
            // `line(player, "...", line)`: the counter is not bumped.
            quest::line(j.h, player, "<col=FF0000>QUEST COMPLETE!</col>", j.at)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the completion text again, the steel
    /// claws' model at zoom 240, the four reward lines from line 10, the
    /// claws (ContentAPI `addItemOrDrop`) and 3,000 Attack experience
    /// (`skills.addExperience`).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(
            player,
            "You have completed the Death Plateau Quest!",
            277,
            4,
        )?;
        h.item_zoom(player, STEEL_CLAWS, 240, 277, 5)?;
        for (line, text) in [
            "1 Quest Point",
            "3,000 Attack XP",
            "Some Steel Claws",
            "Ability to make Claws",
        ]
        .into_iter()
        .enumerate()
        {
            quest::draw_reward(h, player, text, 10 + line as i32)?;
        }
        h.api_add_item_or_drop(player, STEEL_CLAWS, 1)?;
        h.add_experience(player, ATTACK, 3000.0)
    }
}
