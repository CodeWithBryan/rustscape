//! `PriestInPeril` (content/region/misthalin/quest/priestinperil/PriestInPeril.java):
//! the quest that opens Morytania. Its journal and its reward screen. The
//! dialogues that drive it are King Roald's quest file (`KingRoaldPIPDialogue`,
//! in `world::all_fired_up`), the temple door's (`door_peril_dialogue`),
//! Drezel's in his cell (`drezel_dialogue`) and at the monument
//! (`drezel_monument_dialogue`); the monument, the well, the cell door and the
//! coffin are `priest_in_peril_use_listener`'s.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters.
//! docs/priest-in-peril.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.quest.priestinperil.PriestInPeril";
/// `Quests.PRIEST_IN_PERIL`.
pub const PRIEST_IN_PERIL: &str = "PRIEST_IN_PERIL";
/// `Skills.PRAYER`.
pub const PRAYER: i32 = 5;
/// The Wolfbane dagger, the reward.
pub const WOLFBANE: i32 = 2952;
/// The essence still owed to Drezel (stage 18); 50 when unset.
pub const RUNE_ATTRIBUTE: &str = "priest-in-peril:rune";
/// Set when the iron key was taken from the monument.
pub const KEY_ATTRIBUTE: &str = "priest_in_peril:key";

/// The quest object: `super(Quests.PRIEST_IN_PERIL, 99, 98, 1, 302, 0, 1,
/// 100)`; `newInstance` answers itself.
pub struct PriestInPeril {
    definition: Definition,
}

impl Default for PriestInPeril {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(PRIEST_IN_PERIL).expect("a Quests constant"),
                index: 99,
                button: 98,
                points: 1,
                configs: vec![302, 0, 1, 100],
            },
        }
    }
}

/// `drawJournal`'s lines for a stage (the text and its child, `n + 7`), in
/// the order sent. Stage 18's last two lines follow the attribute read
/// ([`journal`]).
fn lines(stage: i32) -> &'static [(&'static str, i32)] {
    match stage {
        0 => &[
            (
                "<col=08088A>I can start this quest by speaking to <col=8A0808>King Roald</col> <col=08088A>in <col=8A0808>Varrock",
                4 + 7,
            ),
            ("<col=8A0808>Palace</col>", 5 + 7),
            (
                "<col=08088A>I must be able to defeat a <col=8A0808>level 30 enemy</col>",
                7 + 7,
            ),
        ],
        10 => &[
            (
                "<str>I spoke to King Roald who asked me to investigate why his",
                4 + 7,
            ),
            (
                "<str>friend Priest Drezel has stopped communicating with him.",
                5 + 7,
            ),
            (
                "<col=8A0808>Drezel</col> <col=08088A>lives in a <col=8A0808>temple</col> <col=08088A>to the east of Varrock Palace. I",
                7 + 7,
            ),
            (
                "<col=08088A>should head there and <col=8A0808>investigate</col> <col=08088A>what's happened to him",
                8 + 7,
            ),
        ],
        11 => &[
            (
                "<str>I spoke to King Roald who asked me to investigate why his",
                4 + 7,
            ),
            (
                "<str>friend Priest Drezel has stopped communicating with him.",
                5 + 7,
            ),
            (
                "<str>I headed to the temple where Drezel lives, but it was all",
                6 + 7,
            ),
            (
                "<str>locked shut. I spoke through the locked door to Drezel.",
                7 + 7,
            ),
            (
                "<col=08088A>He told me that there was an annoying <col=8A0808>dog</col> <col=08088A>below the",
                8 + 7,
            ),
            (
                "<col=08088A>temple, and has asked me to <col=8A0808>kill it</col> <col=08088A>for him.",
                9 + 7,
            ),
        ],
        12 => &[
            (
                "<str>I spoke to King Roald who asked me to investigate why his",
                4 + 7,
            ),
            (
                "<str>friend Priest Drezel has stopped communicating with him.",
                5 + 7,
            ),
            (
                "<str>I headed to the temple where Drezel lives, but it was all",
                6 + 7,
            ),
            (
                "<str>locked shut. I spoke through the locked door to Drezel.",
                7 + 7,
            ),
            (
                "<str>He told me that there was an annoying dog below the",
                8 + 7,
            ),
            (
                "<str>temple, and asked me to kill it, which I did easily.",
                9 + 7,
            ),
            (
                "<col=08088A>I should tell <col=8A0808>King Roald <col=08088A>everything's fine with <col=8A0808>Drezel <col=08088A>now I",
                11 + 7,
            ),
            (
                "<col=08088A>have killed that <col=8A0808>dog <col=08088A>for him, and claim my <col=8A0808>reward.",
                12 + 7,
            ),
        ],
        13 => &[
            (
                "<str>I spoke to King Roald who asked me to investigate why his",
                4 + 7,
            ),
            (
                "<str>friend Priest Drezel has stopped communicating with him.",
                5 + 7,
            ),
            (
                "<str>I headed to the temple where Drezel lives, but it was all",
                6 + 7,
            ),
            (
                "<str>locked shut. I spoke through the locked door to Drezel.",
                7 + 7,
            ),
            (
                "<str>He told me that there was an annoying dog below the",
                8 + 7,
            ),
            (
                "<str>temple, and asked me to kill it, which I did easily.",
                9 + 7,
            ),
            (
                "<str>When I told Roald what I had done, he was furious. The",
                10 + 7,
            ),
            (
                "<str>person who told me to kill the dog wasn't Drezel at all!",
                11 + 7,
            ),
            (
                "<col=08088A>I must return to the <col=8A0808>temple <col=08088A>and find out what happened to",
                13 + 7,
            ),
            (
                "<col=08088A>the real <col=8A0808>Drezel<col=08088A>, or the King will have me executed!",
                14 + 7,
            ),
        ],
        14 => &[
            (
                "<str>I spoke to King Roald who asked me to investigate why his",
                4 + 7,
            ),
            (
                "<str>friend Priest Drezel has stopped communicating with him.",
                5 + 7,
            ),
            (
                "<str>I headed to the temple where Drezel lives, but it was all",
                6 + 7,
            ),
            (
                "<str>locked shut. I spoke through the locked door to Drezel.",
                7 + 7,
            ),
            (
                "<str>He told me that there was an annoying dog below the",
                8 + 7,
            ),
            (
                "<str>temple, and asked me to kill it, which I did easily.",
                9 + 7,
            ),
            (
                "<str>When I told Roald what I had done, he was furious. The",
                10 + 7,
            ),
            (
                "<str>person who told me to kill the dog wasn't Drezel at all!",
                11 + 7,
            ),
            (
                "<str>I returned to the temple and found the real Drezel locked",
                12 + 7,
            ),
            (
                "<str>in a makeshift cell upstairs, guarded by a vampire.",
                13 + 7,
            ),
            (
                "<col=08088A>I need to find the <col=8A0808>key</col> <col=08088A>to his cell and free him!",
                15 + 7,
            ),
        ],
        15 => &[
            (
                "<str>I spoke to King Roald who asked me to investigate why his",
                4 + 7,
            ),
            (
                "<str>friend Priest Drezel has stopped communicating with him.",
                5 + 7,
            ),
            (
                "<str>I headed to the temple where Drezel lives, but it was all",
                6 + 7,
            ),
            (
                "<str>locked shut. I spoke through the locked door to Drezel.",
                7 + 7,
            ),
            (
                "<str>He told me that there was an annoying dog below the",
                8 + 7,
            ),
            (
                "<str>temple, and asked me to kill it, which I did easily.",
                9 + 7,
            ),
            (
                "<str>When I told Roald what I had done, he was furious. The",
                10 + 7,
            ),
            (
                "<str>person who told me to kill the dog wasn't Drezel at all!",
                11 + 7,
            ),
            (
                "<str>I returned to the temple and found the real Drezel locked",
                12 + 7,
            ),
            (
                "<str>in a makeshift cell upstairs, guarded by a vampire.",
                13 + 7,
            ),
            (
                "<str>I used a key from the monument to open the cell door",
                14 + 7,
            ),
            (
                "<col=08088A>but I still have to do something about that <col=8A0808>vampire",
                15 + 7,
            ),
        ],
        16 => &[
            (
                "<str>I spoke to King Roald who asked me to investigate why his",
                4 + 7,
            ),
            (
                "<str>friend Priest Drezel has stopped communicating with him.",
                5 + 7,
            ),
            (
                "<str>I headed to the temple where Drezel lives, but it was all",
                6 + 7,
            ),
            (
                "<str>locked shut. I spoke through the locked door to Drezel.",
                7 + 7,
            ),
            (
                "<str>He told me that there was an annoying dog below the",
                8 + 7,
            ),
            (
                "<str>temple, and asked me to kill it, which I did easily.",
                9 + 7,
            ),
            (
                "<str>When I told Roald what I had done, he was furious. The",
                10 + 7,
            ),
            (
                "<str>person who told me to kill the dog wasn't Drezel at all!",
                11 + 7,
            ),
            (
                "<str>I returned to the temple and found the real Drezel locked",
                12 + 7,
            ),
            (
                "<str>in a makeshift cell upstairs, guarded by a vampire.",
                13 + 7,
            ),
            (
                "<str>I used a key from the monument to open the cell door and",
                14 + 7,
            ),
            (
                "<str>used Holy Water to trap the vampire in his coffin.",
                15 + 7,
            ),
            (
                "<col=08088A>I should speak to <col=8A0808>Drezel <col=08088A>again.",
                16 + 7,
            ),
        ],
        17 => &[
            (
                "<str>I spoke to King Roald who asked me to investigate why his",
                4 + 7,
            ),
            (
                "<str>friend Priest Drezel has stopped communicating with him.",
                5 + 7,
            ),
            (
                "<str>I headed to the temple where Drezel lives, but it was all",
                6 + 7,
            ),
            (
                "<str>locked shut. I spoke through the locked door to Drezel.",
                7 + 7,
            ),
            (
                "<str>He told me that there was an annoying dog below the",
                8 + 7,
            ),
            (
                "<str>temple, and asked me to kill it, which I did easily.",
                9 + 7,
            ),
            (
                "<str>When I told Roald what I had done, he was furious. The",
                10 + 7,
            ),
            (
                "<str>person who told me to kill the dog wasn't Drezel at all!",
                11 + 7,
            ),
            (
                "<str>I returned to the temple and found the real Drezel locked",
                12 + 7,
            ),
            (
                "<str>in a makeshift cell upstairs, guarded by a vampire.",
                13 + 7,
            ),
            (
                "<str>I used a key from the monument to open the cell door and",
                14 + 7,
            ),
            (
                "<str>used Holy Water to trap the vampire in his coffin.",
                15 + 7,
            ),
            (
                "<col=08088A>I should head downstairs to the <col=8A0808>monument <col=08088A>like <col=8A0808>Drezel",
                16 + 7,
            ),
            (
                "<col=08088A>asked me to, and asses what <col=08088A>damage <col=08088A>has been done.",
                17 + 7,
            ),
        ],
        18 => &[
            (
                "<str>I spoke to King Roald who asked me to investigate why his",
                4 + 7,
            ),
            (
                "<str>friend Priest Drezel has stopped communicating with him.",
                5 + 7,
            ),
            (
                "<str>I headed to the temple where Drezel lives, but it was all",
                6 + 7,
            ),
            (
                "<str>locked shut. I spoke through the locked door to Drezel.",
                7 + 7,
            ),
            (
                "<str>He told me that there was an annoying dog below the",
                8 + 7,
            ),
            (
                "<str>temple, and asked me to kill it, which I did easily.",
                9 + 7,
            ),
            (
                "<str>When I told Roald what I had done, he was furious. The",
                10 + 7,
            ),
            (
                "<str>person who told me to kill the dog wasn't Drezel at all!",
                11 + 7,
            ),
            (
                "<str>I returned to the temple and found the real Drezel locked",
                12 + 7,
            ),
            (
                "<str>in a makeshift cell upstairs, guarded by a vampire.",
                13 + 7,
            ),
            (
                "<str>I used a key from the monument to open the cell door and",
                14 + 7,
            ),
            (
                "<str>used Holy Water to trap the vampire in his coffin.",
                15 + 7,
            ),
            (
                "<str>I followed Drezel downstairs only to find that the Salve",
                16 + 7,
            ),
            (
                "<str>had been contaminated and now needed purifying",
                17 + 7,
            ),
        ],
        100 => &[
            (
                "<str>I spoke to King Roald who asked me to investigate why his",
                4 + 7,
            ),
            (
                "<str>friend Priest Drezel has stopped communicating with him.",
                5 + 7,
            ),
            (
                "<str>I headed to the temple where Drezel lives, but it was all",
                6 + 7,
            ),
            (
                "<str>locked shut. I spoke through the locked door to Drezel.",
                7 + 7,
            ),
            (
                "<str>He told me that there was an annoying dog below the",
                8 + 7,
            ),
            (
                "<str>temple, and asked me to kill it, which I did easily.",
                9 + 7,
            ),
            (
                "<str>When I told Roald what I had done, he was furious. The",
                10 + 7,
            ),
            (
                "<str>person who told me to kill the dog wasn't Drezel at all!",
                11 + 7,
            ),
            (
                "<str>I returned to the temple and found the real Drezel locked",
                12 + 7,
            ),
            (
                "<str>in a makeshift cell upstairs, guarded by a vampire.",
                13 + 7,
            ),
            (
                "<str>I used a key from the monument to open the cell door and",
                14 + 7,
            ),
            (
                "<str>used Holy Water to trap the vampire in his coffin.",
                15 + 7,
            ),
            (
                "<str>I followed Drezel downstairs only to find that the Salve",
                16 + 7,
            ),
            (
                "<str>had been contaminated and now needed purifying",
                17 + 7,
            ),
            ("<str>I brought Drezel fifty rune essences and the", 18 + 7),
            (
                "<str>contaminants were dissolved from the Salve, and Drezel",
                19 + 7,
            ),
            (
                "<str>Rewarded me for all of my help with an ancient holy weapon",
                20 + 7,
            ),
            ("<str>to fight with.", 21 + 7),
            ("<col=FF0000>QUEST COMPLETE!", 23 + 7),
        ],
        _ => &[],
    }
}

impl Quest for PriestInPeril {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the lines of the
    /// argument's stage (`switch (stage)`; a stage without a case draws
    /// nothing more). Stage 18 reads the essence still owed
    /// (`getGameAttributes().getAttribute("priest-in-peril:rune", 50)`)
    /// before its last two lines.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        for &(text, child) in lines(stage) {
            h.send_string(player, text, 275, child)?;
        }
        if stage == 18 {
            let amt = h.game_attribute_int(player, RUNE_ATTRIBUTE, 50)?;
            let text = format!(
                "<col=08088A>I need to bring <col=8A0808>{amt} <col=08088A>rune essence to undo the damage"
            );
            h.send_string(player, &text, 275, 19 + 7)?;
            h.send_string(
                player,
                "<col=08088A>done by the Zamorakians and <col=8A0808>purify the salve",
                275,
                20 + 7,
            )?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the essence attribute removed from
    /// the game attributes, the four reward lines, the Wolfbane dagger
    /// (`getInventory().add(new Item(2952, 1))`, else dropped where the
    /// player stands: `GroundItemManager.create(item, getLocation(),
    /// player)`), the key and essence attributes removed from the player,
    /// 1406 Prayer experience and the dagger's model.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.game_remove_attribute(player, RUNE_ATTRIBUTE)?;
        h.send_string(player, "1 Quest Point", 277, 8 + 2)?;
        h.send_string(player, "1406 Prayer XP", 277, 9 + 2)?;
        h.send_string(player, "Wolfbane dagger", 277, 10 + 2)?;
        h.send_string(player, "Route to Canifis", 277, 11 + 2)?;
        if !h.inventory_add_item(player, WOLFBANE, 1)? {
            h.ground_create_here(player, WOLFBANE, 1, false)?;
        }
        h.remove_attribute(player, KEY_ATTRIBUTE)?;
        h.remove_attribute(player, RUNE_ATTRIBUTE)?;
        h.add_experience(player, PRAYER, 1406.0)?;
        h.item_zoom(player, WOLFBANE, 240, 277, 3 + 2)
    }
}
