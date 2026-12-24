//! `MournerEdmondHouseDialogue` (content/region/kandarin/ardougne/quest/plaguecity/dialogue/mourners/MournerEdmondHouseDialogue.kt).
//! The mourner (718) around Edmond's house in East Ardougne: a greeting and
//! a conversation for each Plague City stage up to the dig (0 to 4), then
//! a warning about the wall.
//!
//! Checked against fixtures/mourner-edmond-house-dialogue (oracle/mourner-edmond-house-dialogue), which compiles the
//! class with the original PlagueCity under the quest kit's overlay;
//! docs/plague-city.md has the scope. Quest calls go through Rune Mysteries'
//! quest service; the rest is the dialogue library's and the shared services.
use super::pc::{self, npcl, player_of, playerl, show, topic};
use crate::world::{
    content,
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `NPCs.MOURNER_718`.
pub const MOURNER: i32 = 718;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.ardougne.quest.plaguecity.dialogue.mourners.MournerEdmondHouseDialogue",
    topic: "mourner-edmond-house-dialogue",
    live: true,
};

/// `MournerEdmondHouseDialogue`, the registered prototype (ClassScanner: `MournerEdmondHouseDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MournerEdmondHouseDialogue)
}

/// `MournerEdmondHouseDialogue`.
pub struct MournerEdmondHouseDialogue;
impl<H: content::Host> PluginBody<H> for MournerEdmondHouseDialogue {
    fn class_name(&self) -> &str {
        "MournerEdmondHouseDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MOURNER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        pc::new_instance(host, player, MournerEdmondHouseDialogue)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        let _ = args;
        let p = player_of(this)?;
        let (line, to) = match pc::stage(host, &p)? {
            0 => ("Hello there.", 10),
            1 => ("Hello.", 20),
            2 => ("Hello.", 30),
            3 => ("Hello.", 70),
            4 => ("Hello there.", 80),
            _ => ("Hello.", 90),
        };
        playerl(host, this, F::Neutral, line, Some(to))?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let _ = button;
        let p = player_of(this)?;
        let end = Some(END_DIALOGUE);
        let _ = (&p, end);
        match this.stage() {
            10 => npcl(
                host,
                this,
                F::Neutral,
                "Do you have a problem traveller?",
                None,
            )?,
            11 => playerl(
                host,
                this,
                F::Asking,
                "No, I just wondered why you're wearing that outfit... Is it fancy dress?",
                None,
            )?,
            12 => npcl(host, this, F::Neutral, "No! It's for protection.", None)?,
            13 => playerl(host, this, F::Asking, "Protection from what?", None)?,
            14 => npcl(host, this, F::Neutral, "The plague of course...", end)?,
            20 => npcl(host, this, F::Neutral, "What do you want?", None)?,
            22 => npcl(
                host,
                this,
                F::Neutral,
                "Hmmm, ok then. Be on your way.",
                end,
            )?,
            23 => npcl(
                host,
                this,
                F::Neutral,
                "I'm a mourner. It's my job to help heal the plague victims of West Ardougne and to make sure the disease is contained.",
                None,
            )?,
            24 => playerl(host, this, F::Thinking, "Very noble of you.", None)?,
            25 => npcl(
                host,
                this,
                F::Neutral,
                "If you come down with any symptoms such as flu or nightmares let me know immediately.",
                end,
            )?,
            30 => npcl(host, this, F::Neutral, "Are you ok?", None)?,
            31 => playerl(host, this, F::Neutral, "Yes, I'm fine thanks.", None)?,
            32 => npcl(
                host,
                this,
                F::Neutral,
                "Have you experienced any plague symptoms?",
                None,
            )?,
            40 => npcl(
                host,
                this,
                F::Neutral,
                "First you'll come down with heavy flu, this is usually followed by horrifying nightmares.",
                None,
            )?,
            41 => playerl(
                host,
                this,
                F::HalfWorried,
                "I used to have nightmares when I was younger.",
                None,
            )?,
            42 => npcl(
                host,
                this,
                F::Neutral,
                "Not like these I assure you. Soon after a thick black liquid will seep from your nose and eyes.",
                None,
            )?,
            43 => playerl(host, this, F::HalfWorried, "Yuck!", None)?,
            44 => npcl(
                host,
                this,
                F::HalfWorried,
                "When it gets to that stage there's nothing we can do for you.",
                end,
            )?,
            50 => npcl(
                host,
                this,
                F::Neutral,
                "Well if you take a turn for the worse let me know straight away.",
                None,
            )?,
            51 => playerl(host, this, F::HalfWorried, "Can you cure it then?", None)?,
            52 => npcl(
                host,
                this,
                F::Neutral,
                "No... But you will have to be treated.",
                None,
            )?,
            53 => playerl(host, this, F::Worried, "Treated?", None)?,
            54 => npcl(
                host,
                this,
                F::Neutral,
                "We have to take measures to contain the disease. That's why you must let us know immediately if you take a turn for the worse.",
                end,
            )?,
            60 => npcl(
                host,
                this,
                F::Neutral,
                "It all started when King Tyras of West Ardougne came back from one of his visits to the lands west of here.",
                None,
            )?,
            61 => npcl(
                host,
                this,
                F::Neutral,
                "Some of his men must have unknowingly caught it out there and brought it back with them",
                end,
            )?,
            70 => npcl(
                host,
                this,
                F::Asking,
                "What are you up to with old man Edmond?",
                None,
            )?,
            71 => playerl(
                host,
                this,
                F::HalfGuilty,
                "Nothing, we've just been chatting.",
                None,
            )?,
            72 => npcl(host, this, F::Asking, "What about his daughter?", None)?,
            73 => playerl(
                host,
                this,
                F::HalfGuilty,
                "Oh, you know about that then?",
                None,
            )?,
            74 => npcl(
                host,
                this,
                F::Neutral,
                "We know about everything that goes on in Ardougne. We have to if we are to contain the plague.",
                None,
            )?,
            75 => playerl(
                host,
                this,
                F::HalfAsking,
                "Have you see his daughter recently?",
                None,
            )?,
            76 => npcl(
                host,
                this,
                F::Neutral,
                "I imagine she's caught the plague. Either way she won't be allowed out of West Ardougne, the risk is too great.",
                end,
            )?,
            80 => npcl(host, this, F::Asking, "Been digging have we?", None)?,
            81 => playerl(host, this, F::HalfGuilty, "What do you mean?", None)?,
            82 => npcl(
                host,
                this,
                F::Neutral,
                "Your hands are covered in mud.",
                None,
            )?,
            83 => playerl(host, this, F::HalfGuilty, "Oh that...", None)?,
            84 => npcl(
                host,
                this,
                F::Thinking,
                "Funny, you don't look like the gardening type.",
                None,
            )?,
            85 => playerl(
                host,
                this,
                F::Neutral,
                "Oh no, I love gardening! It's my favorite pastime.",
                end,
            )?,
            90 => npcl(host, this, F::Asking, " What are you up to?", None)?,
            91 => playerl(host, this, F::HalfGuilty, "Nothing.", None)?,
            92 => npcl(host, this, F::Suspicious, "I don't trust you.", None)?,
            93 => playerl(host, this, F::Neutral, "You don't have to.", None)?,
            94 => npcl(
                host,
                this,
                F::Suspicious,
                "If I find you attempting to cross the wall I'll make sure you never return.",
                end,
            )?,
            21 => {
                let topics = [
                    topic("Who are you?", 23, false),
                    topic("Nothing, just being polite.", 22, false),
                ];
                show(host, this, &topics)?;
            }
            33 => {
                let topics = [
                    topic("What are the symptoms?", 40, false),
                    topic("No, I feel fine", 50, false),
                    topic(
                        "No, but can you tell me where the plague came from?",
                        60,
                        false,
                    ),
                ];
                show(host, this, &topics)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
