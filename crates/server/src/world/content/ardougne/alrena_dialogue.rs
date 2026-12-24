//! `AlrenaDialogue` (content/region/kandarin/ardougne/quest/plaguecity/dialogue/AlrenaDialogue.kt).
//! Alrena (710), Elena's mother: at Plague City stage 1 she makes the gas
//! mask from the player's dwellberries (stage 2), at stage 15 hands over a
//! pestle and mortar, and otherwise talks about the stage the quest is at.
//!
//! Checked against fixtures/alrena-dialogue (oracle/alrena-dialogue), which
//! compiles the class with the original PlagueCity under the quest kit's
//! overlay; docs/plague-city.md has the scope. Quest calls go through Rune
//! Mysteries' quest service; the rest is the dialogue library's and the
//! shared services.
use super::pc::{self, npc, npcl, player, player_of, playerl};
use crate::world::{
    content::{self, ardougne::plague_city::BUCKET_ATTRIBUTE},
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `NPCs.ALRENA_710`.
pub const ALRENA: i32 = 710;
/// `Items.DWELLBERRIES_2126`.
pub const DWELLBERRIES: i32 = 2126;
/// `Items.GAS_MASK_1506`.
pub const GAS_MASK: i32 = 1506;
/// `Items.PESTLE_AND_MORTAR_233`.
pub const PESTLE_AND_MORTAR: i32 = 233;

const WEST_YET: &str = "Hi, have you managed to get through to West Ardougne?";
const NOT_SOON: &str = "Not yet, but I should be going soon.";
const WEAR_MASK: &str =
    "Make sure you wear your mask while you're over there! I can't think of a worse way to die.";
const THANKS_WARNING: &str = "Ok, thanks for the warning.";
const ANY_WORD: &str = "Hello, any word on Elena?";
const NOT_YET: &str = "Not yet I'm afraid.";
const ANYTHING_ELSE: &str = "Is there anything else I can do to help?";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.ardougne.quest.plaguecity.dialogue.AlrenaDialogue",
    topic: "alrena-dialogue",
    live: true,
};

/// `AlrenaDialogue`, the registered prototype (ClassScanner: `AlrenaDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(AlrenaDialogue)
}

/// `AlrenaDialogue`.
pub struct AlrenaDialogue;
impl<H: content::Host> PluginBody<H> for AlrenaDialogue {
    fn class_name(&self) -> &str {
        "AlrenaDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ALRENA])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        pc::new_instance(host, player, AlrenaDialogue)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if pc::repository_stage(host, &p)? == 1 {
            let l = ["Hello, Edmond has asked me to help find your", "daughter."];
            player(host, this, F::Friendly, &l, None)?;
        } else {
            playerl(host, this, F::Friendly, "Hello Madam.", None)?;
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = player_of(this)?;
        let end = Some(END_DIALOGUE);
        match pc::stage(host, &p)? {
            0 => match this.stage() {
                1 => npcl(host, this, F::Neutral, "Oh, hello there.", None)?,
                2 => playerl(host, this, F::Friendly, "Are you ok?", None)?,
                3 => npcl(
                    host,
                    this,
                    F::Neutral,
                    "Not too bad... I've just got some troubles on my mind...",
                    end,
                )?,
                _ => {}
            },
            1 => match this.stage() {
                1 => npcl(
                    host,
                    this,
                    F::Neutral,
                    "Yes he told me. I've begun making your special gas mask, but I need some dwellberries to finish it.",
                    None,
                )?,
                2 => {
                    if pc::in_inventory(host, &p, DWELLBERRIES)? {
                        playerl(host, this, F::Neutral, "Yes I've got some here.", None)?;
                    } else {
                        npcl(
                            host,
                            this,
                            F::Friendly,
                            "The place to look is in McGrubor's Wood to the west of Seers village.",
                            Some(8),
                        )?;
                    }
                }
                3 => {
                    let l = "You give the dwellberries to Alrena.";
                    pc::item_dialogue(host, this, DWELLBERRIES, l)?;
                    this.increment();
                    pc::remove_item(host, &p, DWELLBERRIES)?;
                }
                4 => {
                    let l = [
                        "Alrena crushes the berries into a smooth paste. She then smears the",
                        "paste over a strange mask.",
                    ];
                    pc::dialogue_lines(host, this, &l)?;
                    this.increment();
                }
                5 => {
                    let l = [
                        "There we go, all done. While in West Ardougne you",
                        "must wear this at all times, or you could catch the",
                        "plague.",
                    ];
                    npc(host, this, F::Friendly, &l, None)?;
                }
                6 => {
                    pc::set_stage(host, &p, 2)?;
                    pc::add_item(host, &p, GAS_MASK)?;
                    pc::item_dialogue(host, this, GAS_MASK, "Alrena gives you the mask.")?;
                    this.increment();
                }
                8 => playerl(host, this, F::Neutral, "Ok, I'll go and get some.", end)?,
                _ => {}
            },
            2 => match this.stage() {
                1 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "Hello darling, I think Edmond had a good idea of how to get into West Ardougne, you should hear his idea.",
                    None,
                )?,
                2 => playerl(
                    host,
                    this,
                    F::Friendly,
                    "Alright I'll go and see him now.",
                    end,
                )?,
                7 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "I'll make a spare mask. I'll hide it in the wardrobe in case the mourners come in.",
                    end,
                )?,
                _ => {}
            },
            3 => match this.stage() {
                1 => {
                    if pc::member_attribute_int(host, &p, BUCKET_ATTRIBUTE, 0)? == 1 {
                        let l = "Hello darling, how's that tunnel coming along?";
                        npcl(host, this, F::Friendly, l, Some(5))?;
                    } else {
                        npcl(host, this, F::Friendly, "How's the tunnel going?", None)?;
                    }
                }
                2 => playerl(host, this, F::Friendly, "I'm getting there.", None)?,
                3 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "One of the mourners has been sniffing around asking questions about you and Edmond, you should keep an eye out for him.",
                    None,
                )?,
                4 => playerl(host, this, F::Friendly, THANKS_WARNING, end)?,
                5 => playerl(
                    host,
                    this,
                    F::Friendly,
                    "I just need to soften the soil a little more and then we'll start digging.",
                    end,
                )?,
                _ => {}
            },
            4 => match this.stage() {
                1 => npcl(host, this, F::Friendly, WEST_YET, None)?,
                2 => playerl(host, this, F::Friendly, NOT_SOON, None)?,
                3 => npcl(host, this, F::Friendly, WEAR_MASK, None)?,
                4 => playerl(host, this, F::Friendly, THANKS_WARNING, end)?,
                _ => {}
            },
            5 => match this.stage() {
                1 => npcl(host, this, F::Friendly, ANY_WORD, None)?,
                2 => playerl(host, this, F::Friendly, NOT_YET, None)?,
                3 => npcl(host, this, F::Friendly, ANYTHING_ELSE, None)?,
                4 => playerl(
                    host,
                    this,
                    F::Friendly,
                    "It's alright, I'll get her back soon.",
                    None,
                )?,
                5 => {
                    if pc::in_equipment(host, &p, GAS_MASK)? {
                        npcl(host, this, F::Friendly, "That's the spirit, dear.", end)?;
                    } else {
                        npcl(
                            host,
                            this,
                            F::Friendly,
                            "That's the spirit, dear. Don't forget that there's a spare gas mask in the wardrobe if you need one.",
                            end,
                        )?;
                    }
                }
                _ => {}
            },
            6..=7 => match this.stage() {
                1 => npcl(host, this, F::Friendly, WEST_YET, None)?,
                2 => playerl(host, this, F::Friendly, NOT_SOON, None)?,
                3 => npcl(host, this, F::Friendly, WEAR_MASK, None)?,
                4 => {
                    if pc::in_equipment(host, &p, GAS_MASK)? {
                        let l = "Okay, thanks for the warning.";
                        playerl(host, this, F::Friendly, l, end)?;
                    } else {
                        npcl(
                            host,
                            this,
                            F::Friendly,
                            "Don't forget, I've got a spare one hidden in the wardrobe if you need it.",
                            None,
                        )?;
                    }
                }
                5 => playerl(host, this, F::Friendly, "Great, thanks Alrena!", end)?,
                _ => {}
            },
            8..=14 => match this.stage() {
                1 => npcl(host, this, F::Friendly, ANY_WORD, None)?,
                2 => playerl(host, this, F::Friendly, NOT_YET, None)?,
                3 => npcl(host, this, F::Friendly, ANYTHING_ELSE, None)?,
                4 => playerl(
                    host,
                    this,
                    F::Friendly,
                    "Do you have a picture of Elena?",
                    None,
                )?,
                5 => npcl(
                    host,
                    this,
                    F::Friendly,
                    " Yes. There should be one in the house somewhere. Let me know if you need anything else.",
                    end,
                )?,
                _ => {}
            },
            15 => match this.stage() {
                1 => npcl(host, this, F::Friendly, ANY_WORD, None)?,
                2 => playerl(
                    host,
                    this,
                    F::Friendly,
                    "Not yet I'm afraid, I need to find some Snape grass first, any idea where I'd find some?",
                    None,
                )?,
                3 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "It's not common round here, though I hear it's easy to find by the coast south west of Falador.",
                    None,
                )?,
                4 => playerl(
                    host,
                    this,
                    F::Friendly,
                    "Thanks, I'll go take a look.",
                    None,
                )?,
                5 => playerl(
                    host,
                    this,
                    F::Friendly,
                    "I also need to get some chocolate powder for a hangover cure for the city warder.",
                    None,
                )?,
                6 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "Well I don't have any chocolate, but this may help.",
                    None,
                )?,
                7 => {
                    let l = "Alrena hands you a pestle and mortar.";
                    pc::item_dialogue(host, this, PESTLE_AND_MORTAR, l)?;
                    pc::add_item(host, &p, PESTLE_AND_MORTAR)?;
                    this.increment();
                }
                8 => playerl(host, this, F::Friendly, "Thanks.", end)?,
                _ => {}
            },
            16..=98 => match this.stage() {
                1 => npcl(host, this, F::Worried, ANY_WORD, None)?,
                2 => playerl(host, this, F::Neutral, NOT_YET, None)?,
                3 => npcl(host, this, F::Worried, ANYTHING_ELSE, None)?,
                4 => playerl(host, this, F::Sad, "Sorry but not right now.", end)?,
                _ => {}
            },
            99 => {
                if this.stage() == 1 {
                    npcl(
                        host,
                        this,
                        F::Neutral,
                        "Thank you, thank you! Elena beat you back by minutes.",
                        end,
                    )?;
                }
            }
            100 => {
                if this.stage() == 1 {
                    npcl(
                        host,
                        this,
                        F::Friendly,
                        "Thank you for rescuing my daughter! Elena has told me of your bravery in entering a house that could have been plague infected. I can't thank you enough!",
                        end,
                    )?;
                }
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
