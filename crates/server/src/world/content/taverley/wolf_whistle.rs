//! `WolfWhistle` (content/region/asgarnia/taverley/quest/WolfWhistle.java):
//! the quest that unlocks Summoning. Its journal, its reward screen and its
//! tab config (varp 1178, which also draws the trapdoor in Pikkupstix's
//! house). The dialogue that drives it is Pikkupstix's
//! (`pikkupstix_dialogue`); the training room's scenery (the trapdoor, the
//! ladders, the body) is `world::summoning::training_room`.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by the
//! Pikkupstix corpus (fixtures/pikkupstix-dialogue) under the quest kit's
//! overlay. docs/wolf-whistle.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, quest, repository,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.asgarnia.taverley.quest.WolfWhistle";
/// `Quests.WOLF_WHISTLE`.
pub const WOLF_WHISTLE: &str = "WOLF_WHISTLE";
/// `Skills.SUMMONING`.
pub const SUMMONING: i32 = 23;
/// `Items.WOLF_BONES_2859`.
pub const WOLF_BONES: i32 = 2859;
/// `Items.TRAPDOOR_KEY_12528`.
pub const TRAPDOOR_KEY: i32 = 12528;
/// `Items.SPIRIT_WOLF_POUCH_12047`.
pub const SPIRIT_WOLF_POUCH: i32 = 12047;
/// `Items.HOWL_SCROLL_12425`.
pub const HOWL_SCROLL: i32 = 12425;
/// `Items.POUCH_12155`.
pub const POUCH: i32 = 12155;
/// `Items.GOLD_CHARM_12158`.
pub const GOLD_CHARM: i32 = 12158;
/// `Items.SPIRIT_SHARDS_12183`.
pub const SPIRIT_SHARDS: i32 = 12183;
/// The quest's varp: its tab config and the trapdoor's state.
pub const VARP: i32 = 1178;
/// `VARBIT_SUMMONING_ORB_VISIBILITY`.
pub const ORB_VARBIT: i32 = 4280;

/// The quest object: `super(Quests.WOLF_WHISTLE, 146, 145, 1)` (no configs:
/// `getConfig` is overridden); `newInstance` answers itself.
pub struct WolfWhistle {
    definition: Definition,
}

impl Default for WolfWhistle {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(WOLF_WHISTLE).expect("a Quests constant"),
                index: 146,
                button: 145,
                points: 1,
                configs: vec![],
            },
        }
    }
}

/// The journal's line counter (`var line = 12`) with the two `line` forms.
struct Journal<'a> {
    h: &'a mut dyn QuestHost,
    player: Player,
    at: i32,
}

impl Journal<'_> {
    /// `line(player, text, line++, crossed)`.
    fn crossed(&mut self, text: &str, crossed: bool) -> Result<()> {
        let at = self.at;
        self.at += 1;
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
    /// `line(player, text, line++)`.
    fn plain(&mut self, text: &str) -> Result<()> {
        let at = self.at;
        self.at += 1;
        quest::line(self.h, self.player, text, at)
    }
    /// `line(player, text, line++, inInventory(player, id, amount))`: the
    /// counter is read and bumped before the inventory is.
    fn held(&mut self, text: &str, id: i32, amount: i32) -> Result<()> {
        let at = self.at;
        self.at += 1;
        let crossed = self.h.api_in_inventory(self.player, id, amount)?;
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
    fn inv(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.h.api_in_inventory(self.player, id, amount)
    }
    fn has_key(&mut self) -> Result<bool> {
        self.h.attribute_bool(self.player, "has-key", false)
    }
}

impl Quest for WolfWhistle {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the blocks the
    /// `stage` argument selects (the stage is not read again).
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut j = Journal { h, player, at: 12 };
        if stage == 0 {
            j.crossed(
                "I can begin this quest by talking to !!Pikkupstix??, who lives in",
                false,
            )?;
            j.crossed("!!Taverly??.", false)?;
            let at = j.at;
            return quest::limit_scrolling(j.h, player, at, true);
        }
        if stage >= 10 {
            j.crossed(
                "Having spoken to !!Pikkupstix??, it seems that all I have to do",
                stage >= 20,
            )?;
            j.crossed(
                "is get rid of the !!little rabbit upstairs in his house??.",
                stage >= 20,
            )?;
            j.at += 1;
        }
        if stage >= 20 {
            let done = stage >= 30;
            j.crossed(
                "It appears that I have underestimated the rabbit in this",
                done,
            )?;
            j.crossed(
                "case; it is some !!huge rabbit-wolf-monster-bird-thing??. I",
                done,
            )?;
            j.crossed(
                "think I should speak to !!Pikkupstix?? to find out what is going",
                done,
            )?;
            j.crossed("on.", done)?;
            j.at += 1;
        }
        if stage >= 30 {
            let done = stage >= 40;
            j.crossed(
                "I have spoken to !!Pikkupstix??, who has promised to teach me ",
                done,
            )?;
            j.crossed(
                "the secrets of !!Summoning?? if I can help dismiss the !!giant??",
                done,
            )?;
            j.crossed(
                "!!wolpertinger??. To do this, I need to bring him !!2 lots of wolf??",
                done,
            )?;
            j.crossed("!!bones??.", done)?;
            if stage == 30 {
                j.held("!!I need to get 2 lots of wolf bones.??", WOLF_BONES, 2)?;
            } else {
                j.crossed(
                    "I have given Pikkupstix all of the items he requested.",
                    true,
                )?;
                j.at += 1;
            }
        }
        if stage >= 40 {
            let done = stage >= 50;
            j.crossed(
                "Pikkupstix has given me some !!gold charms??, !!spirit shards??",
                done,
            )?;
            j.crossed(
                "and !!pouches??, with which to make a !!spirit wolf pouch?? and",
                done,
            )?;
            j.crossed(
                "some !!Howl scrolls??. I will then be able to use them to dismiss",
                done,
            )?;
            j.crossed("the !!giant wolpertinger??.", done)?;
        }
        if stage == 40 && j.inv(TRAPDOOR_KEY, 1)? {
            j.crossed(
                "I need to open the !!trapdoor?? with the !!trapdoor key?? that I",
                false,
            )?;
            j.crossed("have been given.", false)?;
        } else if stage >= 50 || j.has_key()? {
            j.crossed("I have unlocked the trapdoor.", true)?;
        }

        if stage >= 50
            || (stage >= 40 && (j.inv(SPIRIT_WOLF_POUCH, 1)? || j.inv(HOWL_SCROLL, 1)?))
        {
            let done = stage >= 50;
            j.crossed(
                "I need to go into Pikkupstix's !!cellar?? and !!infuse a pouch?? at",
                done,
            )?;
            j.crossed("the obelisk, using the items I have been given.", done)?;
            j.at += 1;
            j.crossed(
                "I have infused the spirit wolf pouch and made some Howl",
                done,
            )?;
            j.crossed(
                "scrolls. I should speak with !!Pikkupstix?? about how to use",
                done,
            )?;
            j.crossed("them.", done)?;
            j.at += 1;
        } else if stage >= 40 && j.inv(SPIRIT_WOLF_POUCH, 2)? {
            j.crossed(
                "I have infused the 2 spirit wolf pouches, but I need to",
                false,
            )?;
            j.crossed("transform one of them into scrolls at the obelisk.", false)?;
        } else if stage >= 40 && j.has_key()? {
            j.plain("I need to go into Pikkupstix's !!cellar?? and !!infuse a pouch?? at")?;
            j.plain("the obelisk, using the items I have been given.")?;
            j.held("!!I need to bring 2 lots of wolf bones.??", WOLF_BONES, 2)?;
            j.held("!!I need to bring the pouches.??", POUCH, 2)?;
            j.held("!!I need to bring the gold charms.??", GOLD_CHARM, 2)?;
            j.held("!!I need to bring the spirit shards.??", SPIRIT_SHARDS, 14)?;
        }

        if stage >= 50 {
            let done = stage >= 60;
            j.crossed(
                "I have been told how to use the spirit wolf pouch and Howl",
                done,
            )?;
            j.crossed(
                "scrolls. I should go back upstairs and confront the !!giant??",
                done,
            )?;
            j.crossed("!!wolpertinger??.", done)?;
            j.at += 1;
        }
        if stage == 50 {
            if j.inv(SPIRIT_WOLF_POUCH, 1)? {
                j.crossed("I have the spirit wolf pouch on me.", false)?;
            } else {
                j.crossed("!!I have lost the spirit wolf pouch.??", false)?;
            }
            if j.inv(HOWL_SCROLL, 1)? {
                j.crossed("I have the Howl scroll on me.", false)?;
            } else {
                j.crossed("!!I have lost the Howl scroll.??", false)?;
            }
        }

        if stage >= 60 {
            j.crossed(
                "I have banished the giant !!wolpertinger??. I should speak with",
                true,
            )?;
            j.crossed("!!Pikkupstix?? to get my reward.", true)?;
            j.at += 1;
            let level = j.h.skill_level(player, SUMMONING)?;
            let refreshed = level >= j.h.static_level(player, SUMMONING)? || stage >= 100;
            if refreshed {
                j.crossed(
                    "I am feeling drained of Summoning skill points and need to",
                    true,
                )?;
                j.crossed("recharge at the !!obelisk??.", true)?;
                j.at += 1;
                let done = stage >= 100;
                j.crossed(
                    "I have banished the giant !!wolpertinger?? and refreshed my",
                    done,
                )?;
                j.crossed(
                    "Summoning skill points. I should speak with !!Pikkupstix?? to",
                    done,
                )?;
                j.crossed("get my reward.", done)?;
                j.at += 1;
            } else {
                j.plain("I am feeling drained of Summoning skill points and need to")?;
                j.plain("recharge at the !!obelisk??.")?;
                j.at += 1;
            }
        }

        if stage >= 100 {
            j.crossed(
                "I have been given access to the secrets of Summoning.",
                true,
            )?;
            j.plain("<col=FF0000>QUEST COMPLETE!</col>")?;
            j.plain("!!Reward:??")?;
            j.plain("1 Quest Point,")?;
            j.plain("access to the Summoning skill")?;
            j.plain("275 gold charms")?;
            j.plain("and 276 Summoning XP")?;
        }
        let at = j.at;
        quest::limit_scrolling(j.h, player, at, false)
    }

    /// `finish(player)`: the base body, the reward screen, 276 Summoning
    /// experience, 275 gold charms (dropped when they do not fit), the
    /// "searched-body" attribute removed, the orb varbit, the tab and the
    /// info bars.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "1 Quest Points", 277, 8 + 2)?;
        h.send_string(player, "276 Summoning XP", 277, 9 + 2)?;
        h.send_string(player, "Access to the Summoning", 277, 10 + 2)?;
        h.send_string(player, "skill.", 277, 11 + 2)?;
        h.send_string(player, "275 gold charms.", 277, 12 + 2)?;
        h.item_zoom(player, SPIRIT_WOLF_POUCH, 230, 277, 3 + 2)?;
        h.add_experience(player, SUMMONING, 276.0)?;
        h.inventory_add(player, GOLD_CHARM, 275)?;
        h.remove_attribute(player, "searched-body")?;
        h.varbit(player, ORB_VARBIT, 1, false)?;
        repository::syncronize_tab(h, player)?;
        h.open_info_bars(player)
    }

    /// `getConfig(player, stage)`: varp 1178 keeps the trapdoor's bits
    /// (4096 open, 2048 closed) beside the quest's value.
    fn get_config(
        &self,
        h: &mut dyn QuestHost,
        player: Player,
        stage: i32,
    ) -> Result<Option<Vec<i32>>> {
        let val = h.get_varp(player, VARP)?;
        let open = val >= 4096;
        if stage == 100 {
            if val == 5 || val == 0 {
                return Ok(Some(vec![VARP, 32989]));
            } else if val == 4101 {
                return Ok(Some(vec![VARP, 28893]));
            }
            return Ok(Some(vec![VARP, val]));
        }
        // `stage > 0 ? 5 + (open ? 4096 : 0) : stage >= 100 ? .. : 0`: the
        // middle branch is unreachable for a stage of 0 or less.
        let value = if stage > 0 {
            5 + if open { 4096 } else { 0 }
        } else {
            0
        };
        Ok(Some(vec![VARP, value]))
    }
}
