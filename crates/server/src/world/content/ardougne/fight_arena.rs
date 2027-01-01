//! `FightArena` (content/region/kandarin/ardougne/quest/arena/FightArena.kt): Lady Servil's son and husband held in
//! General Khazard's arena. The journal's sections open at stages 10, 20, 35, 50, 60, 68, 71, 88, 91, 99 and 100,
//! each struck once a later stage is reached; stage 0 strikes the level line for a combat level of 89 or more.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters. docs/fight-arena.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.kandarin.ardougne.quest.arena.FightArena";
/// `Quests.FIGHT_ARENA`.
pub const FIGHT_ARENA: &str = "FIGHT_ARENA";
/// `Items.COINS_995`, `Skills.ATTACK`, `Skills.THIEVING`.
pub const COINS: i32 = 995;
pub const ATTACK: i32 = 0;
pub const THIEVING: i32 = 17;

/// The quest object: `Quest(Quests.FIGHT_ARENA, 61, 60, 2, 17, 0, 1, 14)`; `newInstance` answers itself.
pub struct FightArena {
    definition: Definition,
}

impl Default for FightArena {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(FIGHT_ARENA).expect("a Quests constant"),
                index: 61,
                button: 60,
                points: 2,
                configs: vec![17, 0, 1, 14],
            },
        }
    }
}

/// `line(player, text, line++)` (`crossed` `None`) or `line(player, text, line++, crossed)`.
fn put(
    h: &mut dyn QuestHost,
    player: Player,
    n: &mut i32,
    text: &str,
    crossed: Option<bool>,
) -> Result<()> {
    let at = *n;
    *n = n.wrapping_add(1);
    match crossed {
        None => quest::line(h, player, text, at),
        Some(crossed) => quest::line_crossed(h, player, text, at, crossed),
    }
}

impl Quest for FightArena {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the sections from line 11 by the argument.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut n: i32 = 11;
        let n = &mut n;
        if stage == 0 {
            put(
                h,
                player,
                n,
                "I can start this quest by speaking to !!Lady Servil?? just",
                None,
            )?;
            put(
                h,
                player,
                n,
                "!!North-West?? of the !!Khazard Port??.",
                None,
            )?;
            *n += 1;
            let strong = h.combat_level(player)? >= 89;
            put(
                h,
                player,
                n,
                "I must be able to defeat a !!level 137?? enemy.",
                Some(strong),
            )?;
            *n += 1;
        }
        let sections: [(bool, bool, &[&str]); 9] = [
            (
                stage >= 20,
                stage > 20,
                &[
                    "I found some Khazard armour in the armoury, on the north-east edge of",
                    "town. I used it to disguise myself as a guard so I could look around",
                ],
            ),
            (
                stage >= 35,
                stage > 40,
                &[
                    "I found Lady Servil's son, Jeremy Servil, in one of the prison cells.",
                    "He told me that a bald, fat, lazy guard",
                    "with a goatee was in charge of the keys.",
                ],
            ),
            (
                stage >= 50,
                stage > 55,
                &[
                    "I found the guard Jeremy mentioned. He said that he'd like a drink,",
                    "but too much Khali brew would make him fall asleep.",
                ],
            ),
            (
                stage >= 60,
                stage > 67,
                &[
                    "I plied the lazy guard with some Khali brew and he passed out.",
                    "I was able to get his keys.",
                ],
            ),
            (
                stage >= 68,
                stage > 69,
                &[
                    "I found and freed Jeremy, who told me that his father",
                    "had been taken to fight in the Fight Arena. We went there to save him.",
                ],
            ),
            (
                stage >= 71,
                stage > 72,
                &[
                    "I had to fight a large ogre to stop it killing Sir Servil.",
                    "When I'd defeated it, General Khazard had locked me up.",
                ],
            ),
            // The two lines of stage 88 strike at different stages; drawn below.
            (false, false, &[]),
            (
                stage >= 91,
                stage >= 99,
                &[
                    "General Khazard released the Servils, but he was so angry",
                    "that I'd killed Bouncer that he came to fight me himself.",
                ],
            ),
            (
                stage >= 99,
                stage == 100,
                &[
                    "I escaped from the arena and returned to Lady Servil",
                    "She thanked me profusely and rewarded me for my help.",
                ],
            ),
        ];
        if stage >= 10 {
            *n += 1;
            let crossed = Some(stage > 10);
            put(
                h,
                player,
                n,
                "I encountered a distraught Lady Servil, who said that her son and",
                crossed,
            )?;
            put(
                h,
                player,
                n,
                "husband had been kidnapped by the evil General Khazard,",
                crossed,
            )?;
            put(
                h,
                player,
                n,
                "and were being forced to fight in his fight arena.",
                crossed,
            )?;
            *n += 1;
            put(
                h,
                player,
                n,
                "I headed to the arena to try and find Lady Servil's son and husband.",
                crossed,
            )?;
            *n += 1;
        }
        for (k, (open, crossed, texts)) in sections.iter().enumerate() {
            if k == 6 && stage >= 88 {
                put(
                    h,
                    player,
                    n,
                    "I was led to the fight arena and forced to fight a colossal scorpion,",
                    Some(stage > 88),
                )?;
                put(
                    h,
                    player,
                    n,
                    "followed by Khazard's monstrous pet dog called Bouncer.",
                    Some(stage > 90),
                )?;
                *n += 1;
            }
            if !open {
                continue;
            }
            for text in texts.iter() {
                put(h, player, n, text, Some(*crossed))?;
            }
            *n += 1;
        }
        if stage == 100 {
            *n += 1;
            quest::line(h, player, "%%QUEST COMPLETE!&&", *n)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the coins' model, the four reward lines (children 10 to 13), 12,175 Attack
    /// and 2,175 Thieving experience and 1,000 coins added or dropped.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        let ln = 10;
        h.item_zoom(player, COINS, 230, 277, 5)?;
        quest::draw_reward(h, player, "2 Quest Point", ln)?;
        quest::draw_reward(h, player, "1000 gold coins", ln + 1)?;
        quest::draw_reward(h, player, "12,175 Attack XP", ln + 2)?;
        quest::draw_reward(h, player, "2,175 Thieving XP", ln + 3)?;
        h.reward_xp(player, ATTACK, 12175.0)?;
        h.reward_xp(player, THIEVING, 2175.0)?;
        h.api_add_item_or_drop(player, COINS, 1000)
    }
}
