//! `MonksFriend` (content/region/kandarin/ardougne/quest/monksfriend/MonksFriend.kt): Brother Omad of the
//! monastery south of Ardougne. Omad starts it (stage 10), the child's blanket from the thieves' cave moves it to 20,
//! Omad's party talk to 30, Brother Cedric found drunk to 40, the jug of water to 41, the wood asked for to 42, the
//! logs to 50, and Omad's party finishes it (100).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters. docs/monks-friend.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.kandarin.ardougne.quest.monksfriend.MonksFriend";
/// `Quests.MONKS_FRIEND`.
pub const MONKS_FRIEND: &str = "MONKS_FRIEND";
/// `Items.LAW_RUNE_563`.
pub const LAW_RUNE: i32 = 563;
/// `Skills.WOODCUTTING`.
pub const WOODCUTTING: i32 = 8;
/// The reward component.
const REWARD: i32 = 277;

/// The quest object: `Quest(Quests.MONKS_FRIEND, 89, 88, 1, 30, 0, 1, 80)`; `newInstance` answers itself.
pub struct MonksFriend {
    definition: Definition,
}

impl Default for MonksFriend {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(MONKS_FRIEND).expect("a Quests constant"),
                index: 89,
                button: 88,
                points: 1,
                configs: vec![30, 0, 1, 80],
            },
        }
    }
}

impl Quest for MonksFriend {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the argument's stage from line 11.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut ln: i32 = 11;
        let plain = |h: &mut dyn QuestHost, text: &str, ln: &mut i32| -> Result<()> {
            let at = *ln;
            *ln = ln.wrapping_add(1);
            quest::line(h, player, text, at)
        };
        let crossed = |h: &mut dyn QuestHost, text: &str, ln: &mut i32| -> Result<()> {
            let at = *ln;
            *ln = ln.wrapping_add(1);
            quest::line_crossed(h, player, text, at, true)
        };
        if stage == 0 {
            plain(
                h,
                "I can start this quest by speaking to !!Brother Omad?? in the",
                &mut ln,
            )?;
            plain(h, "!!Monastery?? south of !!Ardougne??.", &mut ln)?;
            ln = ln.wrapping_add(1);
        }
        if stage == 10 {
            plain(
                h,
                "Brother Omad asked me to recover a child's blanket.",
                &mut ln,
            )?;
        }
        if stage >= 20 {
            crossed(
                h,
                "Brother Omad asked me to recover a child's blanket, I ",
                &mut ln,
            )?;
            crossed(
                h,
                "found the secret cave and gave back the blanket.",
                &mut ln,
            )?;
        }
        if stage == 30 {
            plain(
                h,
                "I agreed to find !!Brother Cedric.?? he is somewhere in the",
                &mut ln,
            )?;
            plain(h, "!!forest?? south of !!Ardougne??", &mut ln)?;
        }
        if stage >= 50 {
            crossed(
                h,
                "I found Brother Cedric in the forest south of Ardougne.",
                &mut ln,
            )?;
            crossed(
                h,
                "I sobered him up and I helped him fix his cart.",
                &mut ln,
            )?;
        }
        if stage == 100 {
            crossed(
                h,
                "I had a party with the Monks. There were party balloons and we danced the night away!",
                &mut ln,
            )?;
            ln = ln.wrapping_add(1);
            plain(h, "%%QUEST COMPLETE!&&", &mut ln)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the law rune's model (`packetDispatch.sendItemZoomOnInterface`, zoom 230),
    /// three reward lines from 10, 2,000 Woodcutting experience (`rewardXP`), then eight law runes
    /// (`inventory.add`, nothing dropped).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, LAW_RUNE, 230, REWARD, 5)?;
        for (ln, text) in (10..).zip(["1 Quest Point", "8 Law Runes", "2000 Woodcutting XP"]) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.reward_xp(player, WOODCUTTING, 2000.0)?;
        h.inventory_add_item(player, LAW_RUNE, 8).map(|_| ())
    }
}

/// The three Monk's Friend listeners' talk-to:
/// `player.dialogueInterpreter.open(file, NPC(npc))` (the interpreter read, the file, the NPC made, then opened).
pub fn open_file<H: crate::world::content::Host>(
    host: &mut H,
    player: &crate::world::dialogue::NodeHandle,
    body: impl crate::world::dialogue::FileBody<H>,
    npc: i32,
) -> crate::world::dialogue::Result<()> {
    use crate::world::dialogue::{self as d, Arg, Error, File};
    let interpreter = d::Host::interpreter(host, player)?.ok_or(Error::Null)?;
    let file = File::new(body);
    let npc = crate::world::dialogue_dsl::Host::new_npc(host, npc)?;
    interpreter.open_file(host, Some(&file), &[Arg::Npc(npc)])
}
