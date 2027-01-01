//! `HeroesQuest` (content/region/asgarnia/burthorpe/quest/heroesquest/HeroesQuest.kt): Achietties lets the player
//! into the Heroes' Guild for an Entranan firebird feather, a cooked lava eel and a Master Thieves' armband, the
//! armband won with a player of the rival gang (the Phoenix Gang's member kills Grip, the Black Arm Gang's member
//! opens Scarface Pete's treasure chest with Grip's keys). Its journal (the requirements before it starts, the items
//! held, each gang's stages), its reward screen, `reset` (the attributes and `ShieldofArrav.swapGang`) and the
//! companion's functions the dialogues and listeners share.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters, and run by the dialogue corpora under the quest kit's overlay. docs/heroes-quest.md has the
//! scope.
use crate::world::content::varrock::shield_of_arrav::{self as arrav, BLACK_ARM_GANG};
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, api, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.asgarnia.burthorpe.quest.heroesquest.HeroesQuest";
/// `Quests.HEROES_QUEST`.
pub const HEROES_QUEST: &str = "HEROES_QUEST";
/// The companion's attribute names (their `/save:` prefix kept, as the source spells them).
pub const ATTR_GRUBOR_LETS_YOU_IN: &str = "/save:quest:heroesquest-gruborletsyouin";
pub const ATTR_GRIP_TOOK_PAPERS: &str = "/save:quest:heroesquest-griptookpapers";
pub const ATTR_GRIP_SAID_DUTIES: &str = "/save:quest:heroesquest-gripsaidduties";
pub const ATTR_HAS_OPENED_BACKDOOR: &str = "/save:quest:heroesquest-hasopenedbackdoor";
pub const ATTR_HAS_OPENED_CHEST_DOOR: &str = "/save:quest:heroesquest-hasopenedchestdoor";
/// `Items.FIRE_FEATHER_1583`, `LAVA_EEL_2149`, `THIEVES_ARMBAND_1579`, `DRAGON_BATTLEAXE_1377` (the reward's model).
pub const FIRE_FEATHER: i32 = 1583;
pub const LAVA_EEL: i32 = 2149;
pub const THIEVES_ARMBAND: i32 = 1579;
pub const DRAGON_BATTLEAXE: i32 = 1377;
/// The quests the requirements name, in their order.
pub const REQUIRED_QUESTS: [(&str, &str); 4] = [
    ("!!The Shield of Arrav??", "SHIELD_OF_ARRAV"),
    ("!!The Lost City??", "LOST_CITY"),
    ("!!Merlin's Crystal??", "MERLINS_CRYSTAL"),
    ("!!The Dragon Slayer??", "DRAGON_SLAYER"),
];
/// `Skills` slots and the levels `hasRequirements` and the journal check, in their order.
pub const REQUIRED_SKILLS: [(&str, i32, i32); 4] = [
    ("!!Level 25 Herblore??", 15, 25),
    ("!!Level 50 Mining??", 14, 50),
    ("!!Level 53 Fishing??", 10, 53),
    ("!!Level 53 Cooking??", 7, 53),
];
/// The reward's experience (`rewardXP`), in the source's order.
pub const REWARD_XP: [(i32, f64); 12] = [
    (0, 3075.0),
    (1, 3075.0),
    (2, 3075.0),
    (3, 3075.0),
    (4, 2075.0),
    (10, 2725.0),
    (7, 2825.0),
    (8, 1575.0),
    (11, 1575.0),
    (13, 2725.0),
    (14, 2575.0),
    (15, 1325.0),
];
/// The reward component.
const REWARD: i32 = 277;

fn ordinal(name: &str) -> Result<i32> {
    quests::quest_ordinal(name).ok_or(quests::Error::Null)
}

/// `hasLevelStat(player, skill, level)`.
fn has_level_stat(h: &mut dyn QuestHost, player: Player, skill: i32, level: i32) -> Result<bool> {
    Ok(h.static_level(player, skill)? >= level)
}

/// The companion's `checkQuestsAreComplete(player)`: the four quests, then 55 quest points (`&&` stops at the
/// first that is not).
pub fn check_quests_are_complete(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    for (_, name) in REQUIRED_QUESTS {
        if !api::is_quest_complete(h, player, ordinal(name)?)? {
            return Ok(false);
        }
    }
    Ok(api::get_quest_points(h, player)? >= 55)
}

/// The companion's `isPhoenix(player)`: `ShieldofArrav.isPhoenix`.
pub fn is_phoenix(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    arrav::is_phoenix(h, player)
}

/// The companion's `isBlackArm(player)`: `ShieldofArrav.isBlackArm` (`getAttribute("black-arm-gang", false)`).
pub fn is_black_arm(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    h.attribute_bool(player, BLACK_ARM_GANG, false)
}

/// The companion's `hasRequirements(player)`: every element of the array is evaluated (the four levels, the four
/// quests, the points), then `all`.
pub fn has_requirements(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    let mut all = true;
    for (_, skill, level) in REQUIRED_SKILLS {
        all &= has_level_stat(h, player, skill, level)?;
    }
    for (_, name) in REQUIRED_QUESTS {
        all &= api::is_quest_complete(h, player, ordinal(name)?)?;
    }
    all &= api::get_quest_points(h, player)? >= 55;
    Ok(all)
}

/// The companion's `allItemsInInventory(player)`: the feather, the eel, then the armband (`&&`).
pub fn all_items_in_inventory(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    for id in [FIRE_FEATHER, LAVA_EEL, THIEVES_ARMBAND] {
        if !h.api_in_inventory(player, id, 1)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `ShieldofArrav.swapGang(player)`: a Phoenix joins the Black Arm Gang, a Black Arm the Phoenix Gang, anyone else
/// the Phoenix Gang (`player.setAttribute("/save:...", value)`).
pub fn swap_gang(h: &mut dyn QuestHost, player: Player) -> Result<()> {
    if arrav::is_phoenix(h, player)? {
        h.set_attribute_bool(player, "/save:black-arm-gang", true)?;
        h.set_attribute_bool(player, "/save:phoenix-gang", false)
    } else if h.attribute_bool(player, BLACK_ARM_GANG, false)? {
        h.set_attribute_bool(player, "/save:black-arm-gang", false)?;
        h.set_attribute_bool(player, "/save:phoenix-gang", true)
    } else {
        h.set_attribute_bool(player, "/save:phoenix-gang", true)
    }
}

/// The quest object: `Quest(Quests.HEROES_QUEST, 75, 74, 1, 188, 0, 1, 15)`; `newInstance` answers itself.
pub struct HeroesQuest {
    definition: Definition,
}

impl Default for HeroesQuest {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(HEROES_QUEST).expect("a Quests constant"),
                index: 75,
                button: 74,
                points: 1,
                configs: vec![188, 0, 1, 15],
            },
        }
    }
}

/// The journal's `line` counter.
struct Journal<'a> {
    h: &'a mut dyn QuestHost,
    player: Player,
    at: i32,
}

impl Journal<'_> {
    /// `line++` on its own.
    fn skip(&mut self) {
        self.at = self.at.wrapping_add(1);
    }
    /// `line(player, text, line++)`.
    fn plain(&mut self, text: &str) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line(self.h, self.player, text, at)
    }
    /// `line(player, text, line++, crossed)`.
    fn crossed(&mut self, text: &str, crossed: bool) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
    /// `inInventory(player, id)`.
    fn holds(&mut self, id: i32) -> Result<bool> {
        self.h.api_in_inventory(self.player, id, 1)
    }
}

/// One gang's armband lines (`isPhoenix` or `isBlackArm`): the armband held, or the stages' lines.
fn gang(j: &mut Journal<'_>, stage: i32, lines: &GangLines) -> Result<()> {
    if j.holds(THIEVES_ARMBAND)? {
        j.crossed("A Master Thieves Armband - I now have one on me!", true)?;
    } else {
        j.plain(lines.wanted)?;
    }
    if !j.holds(THIEVES_ARMBAND)? {
        if stage >= 2 {
            j.crossed(lines.spoke, true)?;
        }
        if stage >= 3 {
            j.crossed(lines.three_done, true)?;
        } else if stage >= 2 {
            for text in lines.two {
                j.plain(text)?;
            }
        }
        if stage >= 4 {
            for text in lines.four_done {
                j.crossed(text, true)?;
            }
        } else if stage >= 3 {
            for text in lines.three {
                j.plain(text)?;
            }
        }
        if stage >= 6 {
            for text in lines.six_done {
                j.crossed(text, true)?;
            }
        } else if stage >= 4 {
            for text in lines.four {
                j.plain(text)?;
            }
        }
    }
    Ok(())
}

struct GangLines {
    wanted: &'static str,
    spoke: &'static str,
    two: &'static [&'static str],
    three_done: &'static str,
    three: &'static [&'static str],
    four_done: &'static [&'static str],
    four: &'static [&'static str],
    six_done: &'static [&'static str],
}

const PHOENIX_LINES: GangLines = GangLines {
    wanted: "A !!Master Thieves Armband?? - the !!Phoenix Gang can help me??",
    spoke: "I spoke to Straven about the Master Thieves Armband.",
    two: &[
        "He told me I can get one by stealing !!Pete's Candlestick??",
        "I should use the password he gave me at !!Brimhaven??",
    ],
    three_done: "Then I told Alfonse the password 'Gherkin'.",
    three: &["He said, secretly speak to !!Charlie?? round the back."],
    four_done: &[
        "Charlie told me about a secret door into Scarface Pete's",
        "hideout, but he couldn't find a way of getting through it.",
    ],
    four: &["Maybe !!another player?? can help to get through this !!door???."],
    six_done: &[
        "A rival gang member collected a candlestick for me after I",
        "killed Grip and got the Treasure Room key for them.",
        "I gave Straven Scarface Pete's candlestick, and in reward",
        "he gave me a Master Thieves Armband to prove my skills.",
    ],
};

const BLACK_ARM_LINES: GangLines = GangLines {
    wanted: "A !!Master Thieves Armband?? - the !!Black Arms can help me??",
    spoke: "I spoke to Katrine about the Master Thieves Armband.",
    two: &[
        "She told me I can get one by stealing !!Pete's Candlestick??",
        "I should use the password she gave me at !!Brimhaven??",
    ],
    three_done: "I used the Black Arm password to enter the Brimhaven HQ.",
    three: &[
        "I need to disguise myself as !!Hartigen the Black Knight?? in",
        "order to get inside !!Scarface Pete's hideout??",
    ],
    four_done: &[
        "I managed to pass myself off as Hartigen and enter the",
        "HQ.",
    ],
    four: &[
        "I can move around the hideout, but now I need Grips keys",
        "to get into the treasure room and get the candlesticks.",
        "I need !!another player's help?? with this, as it's so risky.",
    ],
    six_done: &[
        "I collected the candlesticks with the Treasure Room key",
        "after a rival gang member killed Grip.",
        "I gave Katrine Scarface Pete's candlestick, and in reward",
        "she gave me a Master Thieves Armband to prove my skills.",
    ],
};

impl Quest for HeroesQuest {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body; then `var stage = getStage(player)` shadows the argument, and
    /// `getQuestStage(player, Quests.HEROES_QUEST) > 0` chooses between the requirements and the stages' lines.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let stage = quest::get_stage(h, &self.definition, player)?;
        let started = api::get_quest_stage(h, player, self.definition.quest)? > 0;
        let mut j = Journal { h, player, at: 12 };
        if !started {
            if check_quests_are_complete(j.h, player)? {
                j.plain("I can start this quest by speaking to !!Achietties?? at the")?;
                j.plain("!!Heroes' Guild?? located !!North?? of !!Taverly??")?;
                j.plain("as all required quests are complete, and I have enough QP.")?;
            } else {
                j.plain("I can start this quest by speaking to !!Achietties?? at the")?;
                j.plain("!!Heroes' Guild?? located !!North?? of !!Taverly?? after completing")?;
                for (text, name) in REQUIRED_QUESTS {
                    let at = j.at;
                    j.skip();
                    let done = api::is_quest_complete(j.h, player, ordinal(name)?)?;
                    quest::line_crossed(j.h, player, text, at, done)?;
                }
                let at = j.at;
                j.skip();
                let enough = api::get_quest_points(j.h, player)? >= 55;
                quest::line_crossed(j.h, player, "!!and gaining 55 Quest Points??", at, enough)?;
            }
            j.crossed("To complete this quest I need:", false)?;
            for (text, skill, level) in REQUIRED_SKILLS {
                let at = j.at;
                j.skip();
                let met = has_level_stat(j.h, player, skill, level)?;
                quest::line_crossed(j.h, player, text, at, met)?;
            }
        } else if stage < 100 {
            j.plain("!!Achietties?? will let me into the !!Heroes' Guild?? if I can get:")?;
            if j.holds(FIRE_FEATHER)? {
                j.crossed("An Entranan Firebird Feather - I now have one on me!", true)?;
            } else {
                j.plain("An !!Entranan Firebird Feather?? - I should check on !!Entrana??")?;
            }
            if j.holds(LAVA_EEL)? {
                j.crossed("A cooked lava eel - I now have one on me!", true)?;
            } else {
                j.plain("A !!cooked lava eel?? - I should speak to a !!Fishing Expert??")?;
            }
            if is_phoenix(j.h, player)? {
                gang(&mut j, stage, &PHOENIX_LINES)?;
            }
            if is_black_arm(j.h, player)? {
                gang(&mut j, stage, &BLACK_ARM_LINES)?;
            }
            if all_items_in_inventory(j.h, player)? {
                j.plain("Now that I have !!all the required items??, I should go and speak to")?;
                j.plain("!!Achietties?? and give them to her")?;
            }
        } else {
            for text in [
                "I gave Achietties an Entranan Firebird Feather, A cooked",
                "lava eel from a dangerous fishing spot and after some",
                "difficulty, a Master Thief Armband.",
                "Once I had handed these over to Achietties I had proved",
                "myself worthy of entrance to the Heroes' Guild.",
            ] {
                j.crossed(text, true)?;
            }
            j.skip();
            j.skip();
            let at = j.at;
            quest::line(j.h, player, "<col=FF0000>QUEST COMPLETE!</col>", at)?;
        }
        Ok(())
    }

    /// `reset(player)`: at stage 0 the five attributes removed, the `println` (standard output, not modelled) and
    /// `ShieldofArrav.swapGang`.
    fn reset(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        if api::get_quest_stage(h, player, self.definition.quest)? == 0 {
            for a in [
                ATTR_GRUBOR_LETS_YOU_IN,
                ATTR_GRIP_TOOK_PAPERS,
                ATTR_GRIP_SAID_DUTIES,
                ATTR_HAS_OPENED_BACKDOOR,
                ATTR_HAS_OPENED_CHEST_DOOR,
            ] {
                h.api_remove_attribute(player, a)?;
            }
            swap_gang(h, player)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the line at 277:4, the dragon battleaxe's model (zoom 240), four reward
    /// lines from 10 and the twelve skills' experience (`rewardXP`).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "You have completed the Heroes Quest!", REWARD, 4)?;
        h.item_zoom(player, DRAGON_BATTLEAXE, 240, REWARD, 5)?;
        for (at, text) in (10..).zip([
            "1 Quest Point",
            "Access to the Heroes' Guild",
            "A total of 29,232 XP spread",
            "over twelve skills",
        ]) {
            quest::draw_reward(h, player, text, at)?;
        }
        for (skill, amount) in REWARD_XP {
            h.reward_xp(player, skill, amount)?;
        }
        Ok(())
    }
}
