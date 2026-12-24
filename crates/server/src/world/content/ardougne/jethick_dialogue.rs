//! `JethickDialogue` (content/region/kandarin/ardougne/quest/plaguecity/dialogue/JethickDialogue.kt).
//! Jethick (725) in West Ardougne: before Plague City stage 12 he points
//! the player shown Elena's picture to the Rehnisons and hands over their
//! book.
//!
//! Checked against fixtures/jethick-dialogue (oracle/jethick-dialogue), which
//! compiles the class with the original PlagueCity under the quest kit's
//! overlay; docs/plague-city.md has the scope. Quest calls go through Rune
//! Mysteries' quest service; the rest is the dialogue library's and the
//! shared services.
use super::pc::{self, npc, npcl, options, player_of, playerl};
use crate::world::{
    content,
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `NPCs.JETHICK_725`.
pub const JETHICK: i32 = 725;
/// `Items.PICTURE_1510`.
pub const PICTURE: i32 = 1510;
/// `Items.BOOK_1509`.
pub const BOOK: i32 = 1509;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.ardougne.quest.plaguecity.dialogue.JethickDialogue",
    topic: "jethick-dialogue",
    live: true,
};

/// `JethickDialogue`, the registered prototype (ClassScanner: `JethickDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(JethickDialogue)
}

/// `JethickDialogue`.
pub struct JethickDialogue;
impl<H: content::Host> PluginBody<H> for JethickDialogue {
    fn class_name(&self) -> &str {
        "JethickDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![JETHICK])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        pc::new_instance(host, player, JethickDialogue)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if (0..=11).contains(&pc::repository_stage(host, &p)?) {
            let l = "Hello I don't recognise you. We don't get many newcomers around here.";
            npcl(host, this, F::Friendly, l, None)?;
        } else if pc::repository_stage(host, &p)? >= 12 {
            let l = "Hello. We don't get many newcomers around here.";
            npcl(host, this, F::Friendly, l, Some(END_DIALOGUE))?;
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        let end = Some(END_DIALOGUE);
        match pc::stage(host, &p)? {
            0..=1 => {
                if this.stage() == 1 {
                    npcl(
                        host,
                        this,
                        F::Friendly,
                        "Well King Tyras has wandered off into the west kingdom. He doesn't care about the mess he's left here. The city warder Bravek is in charge at the moment... He's not much better.",
                        end,
                    )?;
                }
            }
            7..=9 => match this.stage() {
                1 => {
                    let l = [
                        "Hi, I'm looking for a woman from East Ardougne.",
                        "So who's in charge here?",
                    ];
                    options(host, this, &l, None)?;
                }
                2 => match button {
                    1 => playerl(
                        host,
                        this,
                        F::Friendly,
                        "Hi, I'm looking for a woman from East Ardougne called Elena.",
                        Some(3),
                    )?,
                    2 => playerl(host, this, F::Friendly, "So who's in charge here?", end)?,
                    _ => {}
                },
                3 => {
                    let l = [
                        "East Ardougnian women are easier to find in East",
                        "Ardougne. Not many would come to West Ardougne to",
                        "find one. Although the name is familiar, what does she",
                        "look like?",
                    ];
                    npc(host, this, F::Friendly, &l, None)?;
                }
                4 => {
                    if pc::in_inventory(host, &p, PICTURE)? {
                        pc::item_dialogue(host, this, PICTURE, "You show Jethick the picture.")?;
                        this.set_stage(7);
                    } else {
                        let l = "Um... brown hair... in her twenties...";
                        playerl(host, this, F::Neutral, l, None)?;
                    }
                }
                5 => npcl(
                    host,
                    this,
                    F::Neutral,
                    "Hmm, that doesn't narrow it down a huge amount... I'll need to know more than that, or see a picture?",
                    end,
                )?,
                7 => {
                    let l = [
                        "She came over here to help to aid plague victims. I",
                        "think she is staying over with the Rehnison family. They",
                        "live in the small timbered building at the far north side",
                        "of town. I've not seen her around here in a while,",
                    ];
                    npc(host, this, F::Friendly, &l, None)?;
                }
                8 => npcl(host, this, F::Friendly, "mind. ", None)?,
                9 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "I don't suppose you could run me a little errand while you're over there? I borrowed this book from them, can you return it?",
                    None,
                )?,
                10 => {
                    let l = [
                        "Yes, I'll return it for you.",
                        "No, I don't have time for that.",
                    ];
                    options(host, this, &l, None)?;
                }
                11 => match button {
                    1 => playerl(
                        host,
                        this,
                        F::Neutral,
                        "Yes, I'll return it for you.",
                        Some(12),
                    )?,
                    2 => playerl(
                        host,
                        this,
                        F::Neutral,
                        "No, I don't have time for that.",
                        end,
                    )?,
                    _ => {}
                },
                12 => {
                    if pc::free_slots(host, &p)? == 0 {
                        this.end(host)?;
                        let l = "Jethick shows you the book, but you don't have room to take it.";
                        pc::item_dialogue(host, this, BOOK, l)?;
                        this.set_stage(END_DIALOGUE);
                    } else {
                        this.end(host)?;
                        pc::item_dialogue(host, this, BOOK, "Jethick gives you a book.")?;
                        pc::add_item(host, &p, BOOK)?;
                        this.set_stage(END_DIALOGUE);
                    }
                }
                _ => {}
            },
            10..=11 => match this.stage() {
                1 => playerl(
                    host,
                    this,
                    F::Friendly,
                    "I'm looking for a woman from East Ardougne called Elena.",
                    None,
                )?,
                2 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "Ah yes. She came over here to help the plague victims. I think she is staying over with the Rehnison family.",
                    None,
                )?,
                3 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "They live in the small timbered building at the far north side of town. I've not seen her around here in a while, mind.",
                    end,
                )?,
                _ => {}
            },
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
