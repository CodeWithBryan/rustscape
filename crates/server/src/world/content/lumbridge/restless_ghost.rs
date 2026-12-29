//! `RestlessGhost` (content/region/misthalin/lumbridge/quest/therestlessghost/RestlessGhost.java):
//! Father Aereck in Lumbridge's church sends the player to Father Urhney in the
//! swamp for an Amulet of Ghostspeak; the ghost in the graveyard asks for its
//! skull, found on the altar in the Wizards' Tower's basement, and rests once
//! the skull is in its coffin.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters (its
//! OldCronDialogue a compile-only stand-in). docs/restless-ghost.md has the
//! scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result,
    quest::{self, BLUE, RED},
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.lumbridge.quest.therestlessghost.RestlessGhost";
/// `Quests.THE_RESTLESS_GHOST`.
pub const THE_RESTLESS_GHOST: &str = "THE_RESTLESS_GHOST";
/// The dialogue `newInstance` defines.
pub const PLUGIN: &str = "content.region.misthalin.draynor.quest.anma.OldCronDialogue";
/// `AMULET` (the Amulet of Ghostspeak) and the skull.
pub const AMULET: i32 = 552;
pub const SKULL: i32 = 964;

/// The quest object: `Quest(Quests.THE_RESTLESS_GHOST, 25, 24, 1, 107, 0, 4,
/// 5)`; `newInstance` defines OldCronDialogue and answers itself.
pub struct RestlessGhost {
    definition: Definition,
}

impl Default for RestlessGhost {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(THE_RESTLESS_GHOST).expect("a Quests constant"),
                index: 25,
                button: 24,
                points: 1,
                configs: vec![107, 0, 4, 5],
            },
        }
    }
}

/// The struck lines every stage past 10 repeats, by stage band: each stage
/// draws the ones of the stages before it.
const DONE_10: [&str; 2] = [
    "<str>Father Aereck asked me to help him deal with the Ghost in",
    "<str>the graveyard next to the church.",
];
const DONE_30: [&str; 4] = [
    "<str>I found Father Urhney in the swamp south of Lumbridge.He</str>  ",
    "<str>gave me an Amulet of Ghostspeak to talk to the ghost.</str>",
    "<str>I spoke to the Ghost and he told me he could not rest in</str>",
    "<str>peace because an evil wizard had stolen his skull.</str>",
];
const DONE_40: [&str; 2] = [
    "<str>I found the Ghost's Skull in the basement of the Wizards'",
    "<str>Tower. It was guarded by a skeleton, but I took it anyways.</str>",
];

impl Quest for RestlessGhost {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `newInstance`: `ClassScanner.definePlugin(new OldCronDialogue())`.
    fn new_instance(&self, h: &mut dyn QuestHost) -> Result<()> {
        h.define_plugin(PLUGIN)
    }

    /// `drawJournal(player, stage)`: the base body, then one `if` per stage
    /// (0, 10, 20, 30, 40, 100), each PacketDispatch `sendString` on 275 at
    /// child `n + 7`.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let s = |h: &mut dyn QuestHost, text: &str, n: i32| h.send_string(player, text, 275, n + 7);
        if stage == 0 {
            s(
                h,
                &format!(
                    "{BLUE}I can start this quest by speaking to {RED}Father Aereck</col> {BLUE}in the"
                ),
                4,
            )?;
            s(
                h,
                &format!("{RED}church</col> {BLUE}next to {RED}Lumbridge Castle.{RED}"),
                5,
            )?;
            s(
                h,
                &format!("{BLUE}I must be unafraid of a {RED}Level 13 Skeleton "),
                6,
            )?;
        }
        if stage == 10 {
            s(h, DONE_10[0], 4)?;
            s(h, DONE_10[1], 5)?;
            s(
                h,
                &format!(
                    "{BLUE}I should find {RED}Father Urhney</col>{BLUE} who is an expert on </col>{RED}ghosts.</col>  "
                ),
                6,
            )?;
            s(
                h,
                &format!("{BLUE}He lives in a {RED}shack</col>{BLUE} in {RED}Lumbridge Swamp."),
                7,
            )?;
        }
        if stage == 20 {
            s(h, DONE_10[0], 4)?;
            s(h, DONE_10[1], 5)?;
            s(
                h,
                "<str>I should find Father Urhney who is an expert on ghosts.</str>  ",
                6,
            )?;
            s(h, "<str>He lives in a shack in Lumbridge Swamp.</str>", 7)?;
            s(
                h,
                &format!(
                    "{BLUE}I should talk to the</col> {RED}Ghost</col> {BLUE}to find out why it is haunting the"
                ),
                8,
            )?;
            s(h, &format!("{RED}graveyard crypt"), 9)?;
        }
        if stage == 30 || stage == 40 || stage == 100 {
            s(h, DONE_10[0], 4)?;
            s(h, DONE_10[1], 5)?;
            for (n, text) in (6..).zip(DONE_30) {
                s(h, text, n)?;
            }
        }
        if stage == 30 {
            s(
                h,
                &format!("{BLUE}I should go and search the {RED}Wizard's Tower South West of"),
                10,
            )?;
            s(
                h,
                &format!("{RED}Lumbridge</col> {BLUE}for the {RED}Ghost's Skull."),
                11,
            )?;
        }
        if stage == 40 || stage == 100 {
            s(h, DONE_40[0], 10)?;
            s(h, DONE_40[1], 11)?;
        }
        if stage == 40 {
            s(
                h,
                &format!(
                    "{BLUE}I should take the {RED}Skull</col> {BLUE}back to the {RED}Ghost</col> {BLUE}so it can rest."
                ),
                12,
            )?;
        }
        if stage == 100 {
            s(
                h,
                "<str>I placed the Skull in the Ghost's coffin, and allowed it to",
                12,
            )?;
            s(
                h,
                "<str>rest in peace once more, with gratitude for my help.",
                13,
            )?;
            s(h, "<col=FF0000>QUEST COMPLETE!", 16)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the reward lines, the skull's model at
    /// zoom 240, 1,125 Prayer experience, the chatbox closed, the title, varp
    /// 728 set to 31 (saved) and the game attribute `restless-ghost:urhney`
    /// removed.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "1 Quest Point", 277, 10)?;
        h.send_string(player, "1125 Prayer XP", 277, 11)?;
        h.item_zoom(player, SKULL, 240, 277, 5)?;
        h.add_experience(player, 5, 1125.0)?;
        h.close_chatbox(player)?;
        h.send_string(
            player,
            "You have completed The Restless Ghost Quest!",
            277,
            4,
        )?;
        h.varp(player, 728, 31, true)?;
        h.game_remove_attribute(player, "restless-ghost:urhney")?;
        Ok(())
    }
}
