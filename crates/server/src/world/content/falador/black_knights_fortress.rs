//! `BlackKnightsFortress` (content/region/asgarnia/falador/quest/blackknightsfortress/BlackKnightsFortress.java):
//! Sir Amik Varze in Falador's castle sends the player into the Black
//! Knights' Fortress on Ice Mountain to find and sabotage their secret
//! weapon (an invincibility potion ruined with a normal cabbage).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters (the three
//! plugins `newInstance` defines over compile-only stand-ins), and run by the
//! sir-amik-varze-dialogue corpus under the quest kit's overlay.
//! docs/black-knights-fortress.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result,
    quest::{self, BLUE, RED},
    repository,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str =
    "content.region.asgarnia.falador.quest.blackknightsfortress.BlackKnightsFortress";
/// `Quests.BLACK_KNIGHTS_FORTRESS`.
pub const BLACK_KNIGHTS_FORTRESS: &str = "BLACK_KNIGHTS_FORTRESS";
/// The plugins `newInstance` defines (`definePlugins`, in order).
pub const CABBAGE_PLUGIN: &str =
    "content.region.asgarnia.falador.quest.blackknightsfortress.BKCabbagePlugin";
pub const FORTRESS_PLUGIN: &str =
    "content.region.asgarnia.falador.quest.blackknightsfortress.BKFortressPlugin";
pub const AMIK_DIALOGUE: &str =
    "content.region.asgarnia.falador.quest.blackknightsfortress.SirAmikVarzeDialogue";
/// `DOSSIER`.
pub const DOSSIER: i32 = 9589;
/// The reward screen's model (`sendItemZoomOnInterface(9591, 230, 277, 5)`).
pub const REWARD_MODEL: i32 = 9591;

/// The quest object: `Quest(Quests.BLACK_KNIGHTS_FORTRESS, 14, 13, 3, 130,
/// 0, 1, 4)`; `newInstance` defines its three plugins and answers itself.
pub struct BlackKnightsFortress {
    definition: Definition,
}

impl Default for BlackKnightsFortress {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(BLACK_KNIGHTS_FORTRESS).expect("a Quests constant"),
                index: 14,
                button: 13,
                points: 3,
                configs: vec![130, 0, 1, 4],
            },
        }
    }
}

impl Quest for BlackKnightsFortress {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `newInstance`: `ClassScanner.definePlugins(new BKCabbagePlugin(), new
    /// BKFortressPlugin(), new SirAmikVarzeDialogue())`.
    fn new_instance(&self, h: &mut dyn QuestHost) -> Result<()> {
        h.define_plugin(CABBAGE_PLUGIN)?;
        h.define_plugin(FORTRESS_PLUGIN)?;
        h.define_plugin(AMIK_DIALOGUE)
    }

    /// `drawJournal(player, stage)`: the base body, then the argument's
    /// stage (0, 10, 20, 30, 100); stage 0's lines are PacketDispatch
    /// strings but the crossed points line, which is Quest's `line`.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let lines = |h: &mut dyn QuestHost, from: i32, texts: &[String]| -> Result<()> {
            for (at, text) in (from..).zip(texts) {
                quest::line(h, player, text, at)?;
            }
            Ok(())
        };
        let strike = |s: &str| format!("<str>{s}");
        let done = [
            strike("Sir Amik Varze asked me to investigate the Black Knights'"),
            strike("Fortress. I sneaked inside disguised as a Guard."),
            strike("I eavesdropped on a Witch and the Black Knight Captain"),
            strike("and discovered that their invincibility potion could be"),
            strike("destroyed with a normal cabbage."),
        ];
        match stage {
            0 => {
                let first = "<col=08088A>I can start this quest by speaking to the <col=8A0808>Sir Amik Varze</col> <col=08088A>at the";
                h.send_string(player, first, 275, 4 + 7)?;
                let castle = format!("{RED} White Knight's Castle {BLUE}in {RED}Falador.");
                h.send_string(player, &castle, 275, 12)?;
                if repository::points(h, player)? < 12 {
                    let text = format!("{RED}I must have a total of at least 12 Quest Points");
                    h.send_string(player, &text, 275, 13)?;
                } else {
                    quest::line(
                        h,
                        player,
                        "<str>I have a total of at least 12 Quest Points",
                        13,
                    )?;
                }
                let fight = format!(
                    "{BLUE}I would have an advantage if I could fight {RED}Level 33 Knights"
                );
                h.send_string(player, &fight, 275, 14)?;
                let smith = format!("{BLUE}and if I had a smithing level of {RED}26.");
                h.send_string(player, &smith, 275, 15)?;
            }
            10 => lines(
                h,
                4 + 7,
                &[
                    format!("{RED}Sir Amik Varze {BLUE}has asked me to investigate the {RED}Black"),
                    format!("{RED}Knights' Fortress {BLUE}which is located on {RED}Ice Mountain."),
                    format!("{BLUE}I need to disguise myself to gain entry to the {RED}Black"),
                    format!("{RED}Knights' Fortress."),
                ],
            )?,
            20 => lines(
                h,
                4 + 7,
                &[
                    strike("Sir Amik Varze asked me to investigate the Black Knights'"),
                    strike("Fortress. I sneaked inside disguised as a Guard."),
                    format!("{BLUE}I eavesdropped on a Witch and the Black Knight Captain"),
                    format!("{BLUE}and discovered that their invincibility potion can be"),
                    format!("{BLUE}destroyed with a normal {RED}cabbage."),
                ],
            )?,
            30 => {
                lines(h, 4 + 7, &done)?;
                lines(
                    h,
                    9 + 7,
                    &[
                        format!("{BLUE}Now that I have sabotaged the witch's potion, I can claim"),
                        format!(
                            "{BLUE}my {RED}reward {BLUE}from {RED}Sir Amik Varze {BLUE}in {RED}Falador Castle."
                        ),
                    ],
                )?;
            }
            100 => {
                lines(h, 4 + 7, &done)?;
                lines(
                    h,
                    9 + 7,
                    &[
                        strike("I found a cabbage, and used it to a destroy the potion, then"),
                        strike("claimed my reward for a job well done."),
                    ],
                )?;
                lines(
                    h,
                    12 + 7,
                    &[
                        "<col=FF0000>QUEST COMPLETE!</col>".to_string(),
                        format!("{RED}Reward:"),
                        format!("{BLUE}3 Quest Points"),
                        format!("{BLUE}2500gp"),
                    ],
                )?;
            }
            _ => {}
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the two reward lines and the
    /// reward's model (the 2500 coins are SirAmikVarzeDialogue's).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "3 Quests Points", 277, 10)?;
        h.send_string(player, "2500 Coins", 277, 11)?;
        h.item_zoom(player, REWARD_MODEL, 230, 277, 5)
    }
}
