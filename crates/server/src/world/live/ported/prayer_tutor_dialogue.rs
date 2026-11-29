//! The live world's answers to `world::content::lumbridge::prayer_tutor_dialogue::Host`
//! (content/region/misthalin/lumbridge/dialogue/PrayerTutorDialogue.java). An answer that needs a system without a port refuses
//! (and is listed in docs/live-world.md); none fabricates a success.
use super::super::host::Live;
use crate::world::{
    content::lumbridge::prayer_tutor_dialogue,
    dialogue::{Error, Result},
};

impl prayer_tutor_dialogue::Host for Live {
    fn interpreter_send_item_message(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(526,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message_(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(532,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message__(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(536,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn switch(&mut self) -> Result<()> {
        Err(Error::Binding(
            "switch(...) is not answered in the live world yet".into(),
        ))
    }
}
