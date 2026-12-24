//! `EdmondDialogue` (content/region/kandarin/ardougne/quest/plaguecity/dialogue/EdmondDialogue.kt).
//! Edmond (3213, and 3214 in the tunnel), Elena's father: he starts Plague
//! City (stage 1), sends the player digging (2 to 3), starts the grill
//! cutscene at stage 6, finishes the quest at 99 and hands out spare magic
//! scrolls after it.
//!
//! Checked against fixtures/edmond-dialogue (oracle/edmond-dialogue), which
//! compiles the class with the original PlagueCity under the quest kit's
//! overlay; docs/plague-city.md has the scope. Quest calls go through Rune
//! Mysteries' quest service; `UndergroundCutscene(player).start()` is this
//! module's [`Host`]; the rest is the dialogue library's and the shared
//! services.
use super::pc::{self, npc, npcl, options, player, player_of, playerl, show, topic};
use crate::world::{
    content::{
        self,
        ardougne::plague_city::{BUCKET_ATTRIBUTE, DIG_ATTRIBUTE, GAS_MASK, MAGIC_SCROLL},
    },
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// The call Edmond makes that no shared service answers.
pub trait Host: content::Services {
    /// `UndergroundCutscene(player).start()`: the grill-pulling cutscene
    /// (content/region/kandarin/ardougne/quest/plaguecity/UndergroundCutscene.kt),
    /// whose end sets Plague City to stage 7.
    fn underground_cutscene_start(&mut self, player: &NodeHandle) -> Result<()>;
}

/// `NPCs.EDMOND_3213`.
pub const EDMOND: i32 = 3213;
/// `NPCs.TUNNEL_EDMOND_3214`.
pub const TUNNEL_EDMOND: i32 = 3214;
/// `Items.DWELLBERRIES_2126`.
pub const DWELLBERRIES: i32 = 2126;
/// `PlagueCityListeners.ARDOUGNE_TELE_ATTRIBUTE`.
pub const ARDOUGNE_TELE_ATTRIBUTE: &str = "/save:Ardougne:teleport";

const BACK_WAY: &str = "The foresters keep a close eye on it, but there is a back way in.";
const GET_SOME: &str = "Ok, I'll go and get some.";
const FOUND_YET: &str = "Have you found Elena yet?";
const SCROLL: &str = "Here take this magic scroll, I have little use for it but it may help you.";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.ardougne.quest.plaguecity.dialogue.EdmondDialogue",
    topic: "edmond-dialogue",
    live: true,
};

/// `EdmondDialogue`, the registered prototype (ClassScanner: `EdmondDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(EdmondDialogue)
}

/// `EdmondDialogue`.
pub struct EdmondDialogue;
impl<H: content::Host> PluginBody<H> for EdmondDialogue {
    fn class_name(&self) -> &str {
        "EdmondDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![EDMOND, TUNNEL_EDMOND])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        pc::new_instance(host, player, EdmondDialogue)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        let p = player_of(this)?;
        let quest_stage = pc::stage(host, &p)?;
        content::java_plugin::npc_arg(this, args)?;
        if pc::in_equipment_or_inventory(host, &p, GAS_MASK)? && quest_stage == 2 {
            let l = "Hi Edmond, I've got the gas mask now.";
            playerl(host, this, F::Friendly, l, None)?;
        } else if quest_stage == 4 {
            let l = [
                "I think it's the pipe to the south that comes up in West",
                "Ardougne.",
            ];
            npc(host, this, F::Friendly, &l, None)?;
        } else if quest_stage == 5 {
            let l = "Edmond, I can't get through to West Ardougne! There's an iron grill blocking my way, I can't pull it off alone.";
            playerl(host, this, F::Neutral, l, None)?;
        } else if quest_stage == 6 {
            let l = [
                "I've tied a rope to the grill over there, will you help me",
                "pull it off?",
            ];
            player(host, this, F::Neutral, &l, None)?;
        } else if quest_stage > 2 {
            playerl(host, this, F::Friendly, "Hello Edmond.", None)?;
        } else {
            playerl(host, this, F::Friendly, "Hello old man.", None)?;
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        let end = Some(END_DIALOGUE);
        match pc::stage(host, &p)? {
            0 => match this.stage() {
                1 => npcl(
                    host,
                    this,
                    F::Neutral,
                    "Sorry, I can't stop to talk...",
                    None,
                )?,
                2 => playerl(host, this, F::Friendly, "Why, what's wrong?", None)?,
                3 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "I've got to find my daughter. I pray that she is still alive...",
                    None,
                )?,
                4 => {
                    let l = ["What's happened to her?", "Well, good luck finding her."];
                    options(host, this, &l, None)?;
                }
                5 => match button {
                    1 => playerl(host, this, F::Friendly, "What's happened to her?", Some(6))?,
                    2 => playerl(host, this, F::Friendly, "Well, good luck finding her.", end)?,
                    _ => {}
                },
                6 => {
                    let l = [
                        "Elena's a missionary and a healer. Three weeks ago she",
                        "managed to cross the Ardougne wall... No-one's allowed",
                        "to cross the wall in case they spread the plague. But",
                        "after hearing the screams of suffering she felt she had",
                    ];
                    npc(host, this, F::Neutral, &l, None)?;
                }
                7 => npcl(
                    host,
                    this,
                    F::Neutral,
                    "to help. She said she'd be gone for a few days but we've heard nothing since.",
                    None,
                )?,
                8 => {
                    let l = [
                        "Tell me more about the plague.",
                        "Can I help find her?",
                        "I'm sorry, I have to go.",
                    ];
                    options(host, this, &l, None)?;
                }
                9 => match button {
                    1 => playerl(
                        host,
                        this,
                        F::Friendly,
                        "Tell me more about the plague.",
                        Some(10),
                    )?,
                    2 => playerl(host, this, F::Friendly, "Can I help find her?", Some(11))?,
                    3 => playerl(host, this, F::Friendly, "I'm sorry, I have to go.", end)?,
                    _ => {}
                },
                10 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "The mourners can tell you more than me. They're the only ones allowed to cross the border. I do know the plague is a horrible way to go... That's why Elena felt she had to go help.",
                    Some(8),
                )?,
                11 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "Really, would you? I've been working on a plan to get into West Ardougne, but I'm too old and tired to carry it through. If you're going into West Ardougne you'll need protection from the plague. My wife made a",
                    None,
                )?,
                12 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "special gas mask for Elena with dwellberries rubbed into it. Dwellberries help repel the virus! We need some more though...",
                    None,
                )?,
                13 => playerl(
                    host,
                    this,
                    F::Asking,
                    "Where can I find these dwellberries?",
                    None,
                )?,
                14 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "The only place I know of is McGrubor's Wood just north of the Rangers' Guild.",
                    None,
                )?,
                15 => playerl(host, this, F::Friendly, GET_SOME, None)?,
                16 => npcl(host, this, F::Neutral, BACK_WAY, None)?,
                17 => {
                    this.end(host)?;
                    pc::set_stage(host, &p, 1)?;
                }
                _ => {}
            },
            1 => match this.stage() {
                1 => npcl(
                    host,
                    this,
                    F::Neutral,
                    "Have you got the dwellberries yet?",
                    None,
                )?,
                2 => {
                    if !pc::in_inventory(host, &p, DWELLBERRIES)? {
                        playerl(host, this, F::Friendly, "Sorry, I'm afraid not.", Some(3))?;
                    } else {
                        playerl(host, this, F::Friendly, "Yes I've got some here.", Some(6))?;
                    }
                }
                3 => npcl(
                    host,
                    this,
                    F::Neutral,
                    "You'll probably find them in McGrubor's Wood it's just west of Seers village.",
                    None,
                )?,
                4 => playerl(host, this, F::Neutral, GET_SOME, None)?,
                5 => npcl(host, this, F::Neutral, BACK_WAY, end)?,
                6 => npcl(
                    host,
                    this,
                    F::Neutral,
                    "Take them to my wife Alrena, she's inside.",
                    end,
                )?,
                _ => {}
            },
            2 => match this.stage() {
                1 => {
                    let l = [
                        "Good stuff, now for the digging. Beneath us are the",
                        "Ardougne sewers, there you'll find",
                        "access to West Ardougne.",
                    ];
                    npc(host, this, F::Neutral, &l, None)?;
                }
                2 => {
                    let l = [
                        "The problem is the soil is rock hard. You'll need to pour",
                        "on several buckets of water to soften it up. I'll keep an",
                        "eye out for the mourners.",
                    ];
                    npc(host, this, F::Neutral, &l, None)?;
                }
                3 => {
                    this.end(host)?;
                    pc::set_stage(host, &p, 3)?;
                }
                _ => {}
            },
            3 => match this.stage() {
                1 => {
                    if pc::member_attribute_true(host, &p, DIG_ATTRIBUTE)? {
                        let l = "I've soaked the soil with water.";
                        playerl(host, this, F::Neutral, l, Some(3))?;
                    } else {
                        npcl(host, this, F::Friendly, "How's it going?", Some(2))?;
                    }
                }
                2 => {
                    let pours = [
                        "I still need to pour three more buckets of water on the soil.",
                        "I still need to pour two more buckets of water on the soil.",
                        "I still need to pour one more bucket of water on the soil.",
                    ];
                    // Each `else if` reads the attribute again.
                    for (uses, line) in (1..).zip(pours) {
                        if pc::member_attribute_int(host, &p, BUCKET_ATTRIBUTE, 0)? == uses {
                            playerl(host, this, F::Neutral, line, end)?;
                            break;
                        }
                    }
                }
                3 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "That's great, it should be soft enough to dig through now.",
                    end,
                )?,
                _ => {}
            },
            4 if this.stage() == 1 => {
                playerl(host, this, F::Neutral, "Alright I'll check it out.", end)?;
            }
            5 if this.stage() == 1 => npcl(
                host,
                this,
                F::Neutral,
                "If you get some rope you could tie to the grill, then we could both pull it at the same time.",
                end,
            )?,
            6 => match this.stage() {
                1 => npcl(host, this, F::Neutral, "Alright, let's get to it...", None)?,
                2 => {
                    this.end(host)?;
                    Host::underground_cutscene_start(host, &p)?;
                }
                _ => {}
            },
            7 => match this.stage() {
                1 => npcl(host, this, F::Neutral, FOUND_YET, None)?,
                2 => playerl(
                    host,
                    this,
                    F::Neutral,
                    "Not yet, it's a big city over there.",
                    None,
                )?,
                3 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "Don't forget to look for my friend Jethick. He may be able to help.",
                    end,
                )?,
                _ => {}
            },
            8 => match this.stage() {
                1 => npcl(host, this, F::Neutral, FOUND_YET, None)?,
                2 => playerl(
                    host,
                    this,
                    F::Neutral,
                    "Not yet, it's a big city over there. Do you have a picture of Elena?",
                    None,
                )?,
                3 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "There should be a picture of Elena in the house. Please find her quickly, I hope it's not too late.",
                    end,
                )?,
                _ => {}
            },
            9..=98 => match this.stage() {
                1 => npcl(host, this, F::Neutral, FOUND_YET, None)?,
                2 => playerl(host, this, F::Sad, "Not yet.", None)?,
                3 => npcl(
                    host,
                    this,
                    F::Worried,
                    "Please find her quickly, I hope it's not too late.",
                    end,
                )?,
                _ => {}
            },
            99 => match this.stage() {
                1 => npcl(
                    host,
                    this,
                    F::Neutral,
                    "Thank you, thank you! Elena beat you back by minutes.",
                    None,
                )?,
                2 => npcl(
                    host,
                    this,
                    F::Neutral,
                    "Now I said I'd give you a reward. What can I give you as a reward I wonder?",
                    None,
                )?,
                3 => npcl(host, this, F::Neutral, SCROLL, None)?,
                4 => {
                    this.end(host)?;
                    pc::finish(host, &p)?;
                }
                _ => {}
            },
            100 => match this.stage() {
                1 => {
                    let l = "Ah hello again, and thank you again for rescuing my daughter.";
                    // `.also { stage = ... }`: set once the condition is read.
                    npcl(host, this, F::Friendly, l, Some(this.stage()))?;
                    let had = pc::attribute_bool(host, &p, ARDOUGNE_TELE_ATTRIBUTE)?
                        || pc::has_an_item(host, &p, MAGIC_SCROLL)?;
                    this.set_stage(if had { 5 } else { 2 });
                }
                2 => show(
                    host,
                    this,
                    &[
                        topic("Do you have any more of those scrolls?", 3, false),
                        topic("No problem.", END_DIALOGUE, false),
                    ],
                )?,
                3 => {
                    npcl(host, this, F::Friendly, SCROLL, end)?;
                    host.api_add_item_or_drop(&p, MAGIC_SCROLL, 1)?;
                }
                5 => playerl(host, this, F::Neutral, "No problem.", end)?,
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
