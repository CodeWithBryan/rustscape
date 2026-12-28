//! `DesertTreasure` (content/region/desert/quest/deserttreasure/DesertTreasure.kt): the quest that
//! unlocks the Ancient Magicks. Its journal (the requirements before it starts, each stage's lines, the four
//! diamonds' sub-stages while they are hunted), its reward screen, `reset`, the `setStage` override and
//! `updateVarps` (the cave entrance, the Ring of Visibility's ladder, the four obelisks, the troll family and the
//! quest's own varbits 358 and 392).
//!
//! The dialogues that drive it are the archaeologist's (stages 0 to 5), Terry Balando's (1 to 3), the bartender's
//! (5 to 6), Eblis's (6 to 9), Malak's, Rasolo's, the troll child's and Azzanadra's (the finish); the diamonds,
//! the obelisks and the pyramid are its listeners (`world::content::desert::desert_treasure_listeners`).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters, and run by the dialogue corpora under the quest kit's overlay. docs/desert-treasure.md has
//! the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, api, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.desert.quest.deserttreasure.DesertTreasure";
/// `Quests.DESERT_TREASURE`.
pub const DESERT_TREASURE: &str = "DESERT_TREASURE";
/// `Items.ANCIENT_STAFF_4675`, the reward screen's model.
pub const ANCIENT_STAFF: i32 = 4675;
/// `Items.RING_OF_VISIBILITY_4657`.
pub const RING_OF_VISIBILITY: i32 = 4657;
/// `Skills` slots.
pub const MAGIC: i32 = 6;
pub const FIREMAKING: i32 = 11;
pub const THIEVING: i32 = 17;
pub const SLAYER: i32 = 18;

/// `varbitDesertTreasure`: the quest's own varbit (the Eblis NPCs and the mirrors follow it).
pub const VARBIT_DESERT_TREASURE: i32 = 358;
pub const VARBIT_MIRRORS: i32 = 392;
pub const VARBIT_TORCH_NE: i32 = 360;
pub const VARBIT_TORCH_SE: i32 = 361;
pub const VARBIT_TORCH_SW: i32 = 362;
pub const VARBIT_TORCH_NW: i32 = 363;
pub const VARBIT_FROZEN_FATHER: i32 = 380;
pub const VARBIT_FROZEN_MOTHER: i32 = 381;
pub const VARBIT_CHILD_REUNITE: i32 = 382;
pub const VARBIT_CAVE_ENTRANCE: i32 = 378;
pub const VARBIT_RING_OF_VISIBILITY: i32 = 393;
pub const VARBIT_BLOOD_OBELISK: i32 = 390;
pub const VARBIT_SMOKE_OBELISK: i32 = 387;
pub const VARBIT_ICE_OBELISK: i32 = 389;
pub const VARBIT_SHADOW_OBELISK: i32 = 388;

/// The companion's attribute names (their `/save:` prefix kept, as the source spells them).
pub const ATTR_BOUGHT_BEER: &str = "/save:quest:deserttreasure-boughtbeer";
pub const ATTR_MAGIC_LOGS: &str = "/save:quest:deserttreasure-countmagiclogs";
pub const ATTR_STEEL_BARS: &str = "/save:quest:deserttreasure-countsteelbars";
pub const ATTR_MOLTEN_GLASS: &str = "/save:quest:deserttreasure-countmoltenglass";
pub const ATTR_BONES: &str = "/save:quest:deserttreasure-countbones";
pub const ATTR_ASHES: &str = "/save:quest:deserttreasure-countashes";
/// Spelled "countcharocal" in the original.
pub const ATTR_CHARCOAL: &str = "/save:quest:deserttreasure-countcharocal";
pub const ATTR_BLOOD_RUNE: &str = "/save:quest:deserttreasure-countbloodrune";
pub const ATTR_BLOOD_STAGE: &str = "/save:quest:deserttreasure-bloodstage";
pub const ATTR_DESSOUS_INSTANCE: &str = "quest:deserttreasure-dessousinstance";
pub const ATTR_SMOKE_STAGE: &str = "/save:quest:deserttreasure-smokestage";
pub const ATTR_UNLOCKED_GATE: &str = "/save:quest:deserttreasure-unlockedgate";
pub const ATTR_FAREED_INSTANCE: &str = "quest:deserttreasure-fareedinstance";
pub const ATTR_ICE_STAGE: &str = "/save:quest:deserttreasure-icestage";
/// Spelled "iciclecount" in the original.
pub const ATTR_TROLL_KILL_COUNT: &str = "/save:quest:deserttreasure-iciclecount";
pub const ATTR_KAMIL_INSTANCE: &str = "quest:deserttreasure-kamilinstance";
pub const ATTR_SHADOW_STAGE: &str = "/save:quest:deserttreasure-shadowstage";
pub const ATTR_DAMIS_WARNING: &str = "quest:deserttreasure-damiswarning";
pub const ATTR_DAMIS_INSTANCE: &str = "quest:deserttreasure-damisinstance";
pub const ATTR_BLOOD_INSERTED: &str = "/save:quest:deserttreasure-blooddiamondinserted";
pub const ATTR_SMOKE_INSERTED: &str = "/save:quest:deserttreasure-smokediamondinserted";
pub const ATTR_ICE_INSERTED: &str = "/save:quest:deserttreasure-icediamondinserted";
pub const ATTR_SHADOW_INSERTED: &str = "/save:quest:deserttreasure-shadowdiamondinserted";

/// The quests `hasRequirements` and the journal check, in their order.
pub const REQUIRED_QUESTS: [(&str, &str); 6] = [
    ("The Digsite Quest", "THE_DIG_SITE"),
    ("The Tourist Trap", "THE_TOURIST_TRAP"),
    ("The Temple of Ikov", "TEMPLE_OF_IKOV"),
    ("Priest In Peril", "PRIEST_IN_PERIL"),
    ("Waterfall Quest", "WATERFALL_QUEST"),
    ("Troll Stronghold", "TROLL_STRONGHOLD"),
];
/// The skills `hasRequirements` and the journal check, in their order.
pub const REQUIRED_SKILLS: [(&str, i32, i32); 4] = [
    ("Level 10 Slayer", SLAYER, 10),
    ("Level 50 Firemaking", FIREMAKING, 50),
    ("Level 50 Magic", MAGIC, 50),
    ("Level 53 Thieving", THIEVING, 53),
];

fn ordinal(name: &str) -> Result<i32> {
    quests::quest_ordinal(name).ok_or(quests::Error::Null)
}

/// The companion's `getSubStage(player, attributeName)`: `getAttribute(player, attributeName, 0)`.
pub fn get_sub_stage(h: &mut dyn QuestHost, player: Player, attribute: &str) -> Result<i32> {
    h.api_attribute_int(player, attribute, 0)
}

/// The companion's `completedAllSubstages(player)`: blood, smoke, ice, then shadow at 100, stopping at the first
/// that is not.
pub fn completed_all_substages(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    for attribute in [
        ATTR_BLOOD_STAGE,
        ATTR_SMOKE_STAGE,
        ATTR_ICE_STAGE,
        ATTR_SHADOW_STAGE,
    ] {
        if get_sub_stage(h, player, attribute)? != 100 {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `hasLevelStat(player, skill, level)`.
fn has_level_stat(h: &mut dyn QuestHost, player: Player, skill: i32, level: i32) -> Result<bool> {
    Ok(h.static_level(player, skill)? >= level)
}

/// The companion's `hasRequirements(player)`: every element of the array is evaluated (the four levels, then the
/// six quests), then `all`.
pub fn has_requirements(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    let mut all = true;
    for (_, skill, level) in REQUIRED_SKILLS {
        all &= has_level_stat(h, player, skill, level)?;
    }
    for (_, name) in REQUIRED_QUESTS {
        all &= api::is_quest_complete(h, player, ordinal(name)?)?;
    }
    Ok(all)
}

/// The quest object: `Quest(Quests.DESERT_TREASURE, 45, 44, 3, 440, 358, 0, 1, 15)` (varbit 358 of varp 440: 0,
/// 1 started, 15 done); `newInstance` answers itself.
pub struct DesertTreasure {
    definition: Definition,
}

impl Default for DesertTreasure {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(DESERT_TREASURE).expect("a Quests constant"),
                index: 45,
                button: 44,
                points: 3,
                configs: vec![440, 358, 0, 1, 15],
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
    fn sub(&mut self, attribute: &str) -> Result<i32> {
        get_sub_stage(self.h, self.player, attribute)
    }
    fn all_done(&mut self) -> Result<bool> {
        completed_all_substages(self.h, self.player)
    }
}

/// The four diamonds' blocks of the stage-9 journal.
fn diamonds(j: &mut Journal<'_>) -> Result<()> {
    j.skip();
    // DIAMOND OF BLOOD (DESSOUS)
    if j.sub(ATTR_BLOOD_STAGE)? == 100 {
        j.crossed(
            "I defeated a vampire named Dessous to claim the Diamond",
            true,
        )?;
        j.crossed("of Blood.", true)?;
    } else if j.sub(ATTR_BLOOD_STAGE)? >= 1 {
        j.crossed(
            "I discovered that the location of the Diamond of Blood was",
            true,
        )?;
        j.crossed("somewhere in Morytania, and in the possession of a", true)?;
        j.crossed("vampire warrior named Dessous.", true)?;
        if j.sub(ATTR_BLOOD_STAGE)? >= 3 {
            j.crossed(
                "I don't fully trust Malek, but he has agreed to help me kill",
                true,
            )?;
            j.crossed("Dessous.", true)?;
            j.crossed(
                "I made a special blessed pot, filled with blood, garlic and",
                true,
            )?;
            j.crossed("spices, which I used to lure Dessous from his tomb.", true)?;
            j.crossed("I managed to defeat the vampire warrior Dessous, but", true)?;
            j.crossed("there was no sign of the Diamond of Blood anywhere.", true)?;
            j.crossed(
                "I should find out what game !!Malek?? has been playing with",
                false,
            )?;
            j.crossed(
                "me, and where I can actually find the !!Diamond of Blood??.",
                false,
            )?;
        } else if j.sub(ATTR_BLOOD_STAGE)? >= 2 {
            j.crossed(
                "I don't fully trust Malek, but he has agreed to help me kill",
                true,
            )?;
            j.crossed("Dessous.", true)?;
            j.crossed(
                "Apparently I can find an old !!assistant of Count Draynor?? in",
                false,
            )?;
            j.crossed(
                "the !!sewers of Draynor Village??, who will be able to help me",
                false,
            )?;
            j.crossed("make a !!sacrificial pot??", false)?;
            j.crossed(
                "I then need to take that !!sacrificial pot?? to !!Entrana?? and get",
                false,
            )?;
            j.crossed("it blessed by the !!head priest??", false)?;
            j.crossed(
                "When I have done that, I should return to !!Malak??, and he will",
                false,
            )?;
            j.crossed("provide me with some !!fresh blood??", false)?;
            j.crossed(
                "I then need to add !!garlic?? and !!spices?? to the pot in order to",
                false,
            )?;
            j.crossed("lure Dessous from his tomb.", false)?;
            j.crossed(
                "When I have done all of this, I must !!kill Dessous!??",
                false,
            )?;
        } else if j.sub(ATTR_BLOOD_STAGE)? >= 1 {
            j.crossed(
                "I should speak to !!Malek?? again and find out how exactly I",
                false,
            )?;
            j.crossed("can kill !!Dessous??.", false)?;
        }
    } else if j.sub(ATTR_BLOOD_STAGE)? == 0 {
        j.crossed("I can use the !!scrying glasses?? to help find the", false)?;
        j.crossed("!!Diamond of Blood??.", false)?;
    }

    j.skip();
    // DIAMOND OF SMOKE (FAREED)
    if j.sub(ATTR_SMOKE_STAGE)? == 100 {
        j.crossed(
            "I defeated a fire warrior, and now have the Diamond of",
            true,
        )?;
        j.crossed("Smoke.", true)?;
    } else if j.sub(ATTR_SMOKE_STAGE)? >= 1 {
        j.crossed(
            "I entered a smokey well and lit up the path. I found a",
            true,
        )?;
        j.crossed("key in a chest.", true)?;
        j.crossed("I should find out what the !!key?? unlocks.", false)?;
    } else if j.sub(ATTR_SMOKE_STAGE)? == 0 {
        j.crossed("I can use the !!scrying glasses?? to help find the", false)?;
        j.crossed("!!Diamond of Smoke??.", false)?;
    }

    j.skip();
    // DIAMOND OF ICE (KAMIL)
    if j.sub(ATTR_ICE_STAGE)? == 100 {
        j.crossed("I defeated a warrior named Kamil, and now have the", true)?;
        j.crossed("Diamond of Ice.", true)?;
    } else if j.sub(ATTR_ICE_STAGE)? >= 1 {
        j.crossed(
            "I met a crying ice troll child to the North of Trollheim.",
            true,
        )?;
        if j.sub(ATTR_ICE_STAGE)? >= 3 {
            j.crossed(
                "I managed to cheer him up slightly with a sweet treat.",
                true,
            )?;
            j.crossed(
                "After speaking with him, I discovered that his parents had",
                true,
            )?;
            j.crossed(
                "been hurt by a 'bad man' who had the Diamond of Ice, and I",
                true,
            )?;
            j.crossed("agreed to help him rescue them.", true)?;
            j.crossed(
                "While heading through the icy area, I was attacked by an",
                true,
            )?;
            j.crossed("ice warrior named Kamil, and managed to defeat him.", true)?;
            j.crossed(
                "Was this the 'bad man' the troll child has spoken of?",
                true,
            )?;
            j.crossed(
                "I should head further into the icy area to try and find",
                false,
            )?;
            j.crossed("them.", false)?;
        } else if j.sub(ATTR_ICE_STAGE)? >= 2 {
            j.crossed(
                "I managed to cheer him up slightly with a sweet treat.",
                true,
            )?;
            j.crossed(
                "After speaking with him, I discovered that his parents had",
                true,
            )?;
            j.crossed(
                "been hurt by a 'bad man' who had the Diamond of Ice, and I",
                true,
            )?;
            j.crossed("agreed to help him rescue them.", true)?;
            j.crossed(
                "I should head further into the icy area to try and find",
                false,
            )?;
            j.crossed("them.", false)?;
        } else if j.sub(ATTR_ICE_STAGE)? >= 1 {
            j.crossed("I should cheer him up with something sweet.", false)?;
        }
    } else if j.sub(ATTR_ICE_STAGE)? == 0 {
        j.crossed("I can use the !!scrying glasses?? to help find the", false)?;
        j.crossed("!!Diamond of Ice??.", false)?;
    }

    j.skip();
    // DIAMOND OF SHADOW (DAMIS)
    if j.sub(ATTR_SHADOW_STAGE)? == 100 {
        j.crossed("I defeated a warrior named Damis, and now have the", true)?;
        j.crossed("Diamond of Shadow.", true)?;
    } else if j.sub(ATTR_SHADOW_STAGE)? >= 1 {
        j.crossed(
            "A travelling merchant named Rasolo had some information",
            true,
        )?;
        j.crossed("about the Diamond of Shadow.", true)?;
        j.crossed(
            "Apparently it was owned by an invisible warrior, who I",
            true,
        )?;
        j.crossed("needed a special ring to see.", true)?;
        j.crossed(
            "Rasolo owned such a ring, but would only trade it in return",
            true,
        )?;
        j.crossed(
            "for a gilded cross stolen from him by a bandit named.",
            true,
        )?;
        j.crossed("Laheeb.", true)?;
        if j.sub(ATTR_SHADOW_STAGE)? >= 3 {
            j.crossed(
                "I found Laheeb's treasure chest, and managed to bypass",
                true,
            )?;
            j.crossed(
                "the traps on it to take the gilded cross, which I returned to",
                true,
            )?;
            j.crossed("Rasolo.", true)?;
            j.crossed("In return, he gave me the Ring of Visibility.", true)?;
            j.crossed(
                "I should put the !!Ring of Visibility?? on and try and find the",
                false,
            )?;
            j.crossed(
                "hidden home of !!Damis?? - Rasolo suggested it was very",
                false,
            )?;
            j.crossed("close by to where he is...", false)?;
        } else if j.sub(ATTR_SHADOW_STAGE)? >= 2 {
            j.crossed(
                "I found Laheeb's treasure chest, and managed to bypass",
                true,
            )?;
            j.crossed("the traps on it to take the gilded cross.", true)?;
            j.crossed(
                "I need to return the !!gilded cross?? to !!Rasolo??.",
                false,
            )?;
        } else if j.sub(ATTR_SHADOW_STAGE)? >= 1 {
            j.crossed(
                "I need to find !!Laheeb's loot?? and retrieve the stolen !!gilded??",
                false,
            )?;
            j.crossed("!!cross??.", false)?;
        }
    } else if j.sub(ATTR_SHADOW_STAGE)? == 0 {
        j.crossed("I can use the !!scrying glasses?? to help find the", false)?;
        j.crossed("!!Diamond of Shadow??.", false)?;
    }
    Ok(())
}

/// `setVarbit(player, varbit, if (getAttribute(player, attribute, 0) == 1) 1 else 0)`.
fn obelisk(h: &mut dyn QuestHost, player: Player, attribute: &str, varbit: i32) -> Result<()> {
    let value = i32::from(h.api_attribute_int(player, attribute, 0)? == 1);
    h.varbit(player, varbit, value, false)
}

impl Quest for DesertTreasure {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body; then `var stage = getStage(player)` shadows the argument, and
    /// `getQuestStage(player, questName) > 0` chooses between the requirements and the stages' lines.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let stage = quest::get_stage(h, &self.definition, player)?;
        let started = api::get_quest_stage(h, player, self.definition.quest)? > 0;
        let mut j = Journal { h, player, at: 12 };
        if !started {
            j.plain("I can start this quest by speaking to !!The Archaeologist??")?;
            j.plain("who is exploring the !!Bedabin Camp?? South West of the")?;
            j.plain("!!Shantay Pass??.")?;
            j.plain("To complete this quest I will need:")?;
            for (text, skill, level) in REQUIRED_SKILLS {
                let at = j.at;
                j.skip();
                let met = has_level_stat(j.h, player, skill, level)?;
                quest::line_crossed(j.h, player, text, at, met)?;
            }
            j.plain("I must have completed the following quests:")?;
            for (text, name) in REQUIRED_QUESTS {
                let at = j.at;
                j.skip();
                let done = api::is_quest_complete(j.h, player, ordinal(name)?)?;
                quest::line_crossed(j.h, player, text, at, done)?;
            }
            return Ok(());
        }

        if stage >= 2 {
            j.crossed(
                "I took some etchings of a stone tablet discovered by the",
                true,
            )?;
            j.crossed("archaeologist in the desert to Terry Balando at the", true)?;
            j.crossed("Varrock digsite.", true)?;
        } else if stage >= 1 {
            j.crossed(
                "The !!archaeologist?? has given me some !!etchings from a??",
                false,
            )?;
            j.crossed(
                "!!stone tablet?? that he discovered in the desert somewhere,",
                false,
            )?;
            j.crossed(
                "and asked me to take it to an archaeological expert called",
                false,
            )?;
            j.crossed("!!Terry Balando?? at the Varrock !!digsite??.", false)?;
        }

        if stage >= 4 {
            j.crossed("He made a rough translation, which I returned to the", true)?;
            j.crossed("archaeologist.", true)?;
        } else if stage == 3 {
            j.crossed(
                "Terry Balando made some quick !!translation notes?? of the",
                false,
            )?;
            j.crossed(
                "tablet and asked me to return them to the !!archaeologist?? in",
                false,
            )?;
            j.crossed("the !!Bedabin Camp??.", false)?;
        } else if stage == 2 {
            j.crossed(
                "I should get the !!translation notes?? from !!Terry Balando??",
                false,
            )?;
        }

        if stage >= 5 {
            j.crossed(
                "The archaeologist I met in the desert seemed to think that",
                true,
            )?;
            j.crossed(
                "there was some hidden treasure in the desert somewhere,",
                true,
            )?;
            j.crossed(
                "I agreed to help him find it in return for a fifty percent",
                true,
            )?;
            j.crossed("share of whatever we found.", true)?;
        } else if stage == 4 {
            j.crossed(
                "I should find out what the !!archaeologist?? has to say about",
                false,
            )?;
            j.crossed("the !!translation notes??.", false)?;
        }

        if stage >= 6 {
            j.crossed("I headed South and found a Bandit Camp.", true)?;
        } else if stage >= 5 {
            j.crossed(
                "I should head South to the !!Bandit Camp?? and try to find out",
                false,
            )?;
            j.crossed("more about this !!treasure??.", false)?;
        }

        if stage >= 7 {
            j.crossed(
                "I asked around the Bandit Camp and discovered someone",
                true,
            )?;
            j.crossed(
                "who was willing to help me find the diamonds, by using a",
                true,
            )?;
            j.crossed("magic spell and some scrying glasses.", true)?;
        } else if stage >= 6 {
            j.crossed("After some searching, the barman let slip some", true)?;
            j.crossed("information about the 'Four Diamonds of Azzanadra'.", true)?;
            j.crossed(
                "I should ask around the !!Bandit Camp?? and see if anyone",
                false,
            )?;
            j.crossed(
                "else has any information about the !!Four Diamonds of??",
                false,
            )?;
            j.crossed("!!Azzanadra??", false)?;
        }

        // `stage >= 10 || (stage >= 9 && completedAllSubstages(player))`: the sub-stages are read only at 9.
        if stage >= 10 || (stage >= 9 && j.all_done()?) {
            // This disappears after you find all the diamonds.
        } else if stage >= 8 {
            j.crossed(
                "I brought Eblis the ingredients so that he could cast the",
                true,
            )?;
            j.crossed("spell to see the places touched by the magic of the", true)?;
            j.crossed("diamonds.", true)?;
        } else if stage >= 7 {
            j.crossed(
                "To make the scrying glasses I need to bring the following",
                false,
            )?;
            j.crossed("items to Eblis:", false)?;
            j.crossed("!!12 Magic logs??", false)?;
            j.crossed("!!6 Steel bars??", false)?;
            j.crossed("!!6 Molten glass??", false)?;
            j.crossed("To cast the spell I will need to bring Eblis:", false)?;
            j.crossed("!!Some bones??", false)?;
            j.crossed("!!Some ash??", false)?;
            j.crossed("!!Some charcoal??", false)?;
            j.crossed("!!A blood rune??", false)?;
        }

        if stage >= 10 || (stage >= 9 && j.all_done()?) {
            // This disappears after you find all the diamonds.
        } else if stage >= 9 && !j.all_done()? {
            j.crossed("I headed East into the desert and used the scrying", true)?;
            j.crossed(
                "glasses set up for me there by Eblis to try and find the",
                true,
            )?;
            j.crossed("Four Diamonds of Azzanadra.", true)?;
            j.skip();
        } else if stage >= 8 {
            j.crossed(
                "I should head !!East into the desert?? and meet Eblis where he",
                false,
            )?;
            j.crossed(
                "has set up the scrying glasses, and use them to try and",
                false,
            )?;
            j.crossed("track down the !!Four Diamonds of Azzanadra??.", false)?;
            j.skip();
        }

        if stage >= 9 && j.all_done()? {
            j.crossed("I found all four diamonds using this spell.", true)?;
        } else if stage == 9 {
            diamonds(&mut j)?;
        }

        if stage >= 10 {
            // This disappears after you place all the diamonds.
        } else if stage >= 9 && j.all_done()? {
            j.crossed(
                "Now that I have recovered all of the !!Diamonds of??",
                false,
            )?;
            j.crossed(
                "!!Azzanadra?? I should take them all to !!Eblis?? and find out what.",
                false,
            )?;
            j.crossed("is so special about them.", false)?;
        }

        if stage >= 11 {
            // This disappears at the end of this quest.
        } else if stage >= 10 {
            j.crossed(
                "I should explore the !!pyramid?? and see what !!treasure?? awaits",
                false,
            )?;
            j.crossed("me!", false)?;
        }

        if stage >= 100 {
            j.crossed(
                "At the heart of the pyramid I found a strange being, who",
                true,
            )?;
            j.crossed("gave me some powerful new magic spells.", true)?;
            j.crossed(
                "I can switch between my old spells and my new spells any",
                true,
            )?;
            j.crossed(
                "time by using the altar there, and can avoid the traps by",
                true,
            )?;
            j.crossed("using the secret passage.", true)?;
            j.skip();
            j.skip();
            let at = j.at;
            quest::line(j.h, player, "<col=FF0000>QUEST COMPLETE!</col>", at)?;
        }
        Ok(())
    }

    /// `reset(player)`: the varbits saved at 0 and the attributes removed, in the source's order (varbit 382
    /// first and again among the ice ones).
    fn reset(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        h.varbit(player, VARBIT_CHILD_REUNITE, 0, true)?;
        for a in [
            ATTR_BOUGHT_BEER,
            ATTR_MAGIC_LOGS,
            ATTR_STEEL_BARS,
            ATTR_MOLTEN_GLASS,
            ATTR_BONES,
            ATTR_ASHES,
            ATTR_CHARCOAL,
            ATTR_BLOOD_RUNE,
        ] {
            h.api_remove_attribute(player, a)?;
        }
        h.varbit(player, VARBIT_MIRRORS, 0, true)?;
        h.api_remove_attribute(player, ATTR_BLOOD_STAGE)?;
        h.api_remove_attribute(player, ATTR_DESSOUS_INSTANCE)?;
        h.api_remove_attribute(player, ATTR_SMOKE_STAGE)?;
        h.api_remove_attribute(player, ATTR_FAREED_INSTANCE)?;
        h.api_remove_attribute(player, ATTR_UNLOCKED_GATE)?;
        for v in [
            VARBIT_TORCH_NE,
            VARBIT_TORCH_SE,
            VARBIT_TORCH_SW,
            VARBIT_TORCH_NW,
        ] {
            h.varbit(player, v, 0, true)?;
        }
        h.api_remove_attribute(player, ATTR_ICE_STAGE)?;
        h.api_remove_attribute(player, ATTR_KAMIL_INSTANCE)?;
        h.api_remove_attribute(player, ATTR_TROLL_KILL_COUNT)?;
        for v in [
            VARBIT_FROZEN_FATHER,
            VARBIT_FROZEN_MOTHER,
            VARBIT_CHILD_REUNITE,
            VARBIT_CAVE_ENTRANCE,
        ] {
            h.varbit(player, v, 0, true)?;
        }
        h.api_remove_attribute(player, ATTR_SHADOW_STAGE)?;
        h.api_remove_attribute(player, ATTR_DAMIS_INSTANCE)?;
        h.api_remove_attribute(player, ATTR_DAMIS_WARNING)?;
        h.varbit(player, VARBIT_RING_OF_VISIBILITY, 0, true)?;
        for a in [
            ATTR_BLOOD_INSERTED,
            ATTR_SMOKE_INSERTED,
            ATTR_ICE_INSERTED,
            ATTR_SHADOW_INSERTED,
        ] {
            h.api_remove_attribute(player, a)?;
        }
        for v in [
            VARBIT_BLOOD_OBELISK,
            VARBIT_SMOKE_OBELISK,
            VARBIT_ICE_OBELISK,
            VARBIT_SHADOW_OBELISK,
        ] {
            h.varbit(player, v, 0, true)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the title, the Ancient staff's model, three reward lines from 10 and
    /// 20,000 Magic experience. The spellbook is Azzanadra's dialogue's.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(
            player,
            "You have completed the Desert Treasure Quest!",
            277,
            4,
        )?;
        h.item_zoom(player, ANCIENT_STAFF, 240, 277, 5)?;
        for (ln, text) in (10..).zip(["3 Quest Points", "20,000 Magic XP", "Ancient Magicks"]) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.add_experience(player, MAGIC, 20000.0)
    }

    /// `setStage(player, stage)`: the base body, then `updateVarps`.
    fn set_stage(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::set_stage(h, &self.definition, player, stage)?;
        self.update_varps(h, player)
    }

    /// `updateVarps(player)`: the cave entrance from the troll kill count, the ring's ladder, the four obelisks,
    /// the troll family (ice stage above 5), then the quest's own varbits by the stage.
    fn update_varps(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        let kills = h.api_attribute_int(player, ATTR_TROLL_KILL_COUNT, 0)?;
        h.varbit(player, VARBIT_CAVE_ENTRANCE, kills, false)?;
        let ring = h.api_in_equipment(player, RING_OF_VISIBILITY, 1)?;
        h.varbit(player, VARBIT_RING_OF_VISIBILITY, i32::from(ring), false)?;
        obelisk(h, player, ATTR_BLOOD_INSERTED, VARBIT_BLOOD_OBELISK)?;
        obelisk(h, player, ATTR_SMOKE_INSERTED, VARBIT_SMOKE_OBELISK)?;
        obelisk(h, player, ATTR_ICE_INSERTED, VARBIT_ICE_OBELISK)?;
        obelisk(h, player, ATTR_SHADOW_INSERTED, VARBIT_SHADOW_OBELISK)?;
        let reunite = if h.api_attribute_int(player, ATTR_ICE_STAGE, 0)? > 5 {
            5
        } else {
            0
        };
        h.varbit(player, VARBIT_CHILD_REUNITE, reunite, false)?;
        let q = self.definition.quest;
        let stage = api::get_quest_stage(h, player, q)?;
        if stage == 0 {
            h.varbit(player, VARBIT_DESERT_TREASURE, 0, true)?;
            h.varbit(player, VARBIT_MIRRORS, 0, true)?;
        }
        let stage = api::get_quest_stage(h, player, q)?;
        if (1..=7).contains(&stage) {
            h.varbit(player, VARBIT_DESERT_TREASURE, 1, true)?;
            h.varbit(player, VARBIT_MIRRORS, 0, true)?;
        }
        let stage = api::get_quest_stage(h, player, q)?;
        if (8..=9).contains(&stage) {
            h.varbit(player, VARBIT_DESERT_TREASURE, 10, true)?;
            h.varbit(player, VARBIT_MIRRORS, 1, true)?;
        }
        let stage = api::get_quest_stage(h, player, q)?;
        if stage == 10 {
            h.varbit(player, VARBIT_DESERT_TREASURE, 13, true)?;
            h.varbit(player, VARBIT_MIRRORS, 1, true)?;
        }
        let stage = api::get_quest_stage(h, player, q)?;
        if stage >= 100 {
            h.varbit(player, VARBIT_DESERT_TREASURE, 15, true)?;
            h.varbit(player, VARBIT_MIRRORS, 1, true)?;
        }
        Ok(())
    }
}
