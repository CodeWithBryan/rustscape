//! The live world's answers to `world::content::lumbridge::fishing_tutor_dialogue::Host`
//! (content/region/misthalin/lumbridge/dialogue/FishingTutorDialogue.java). An answer that needs a system without a port refuses
//! (and is listed in docs/live-world.md); none fabricates a success.
use super::super::host::Live;
use crate::world::{
    content::lumbridge::fishing_tutor_dialogue,
    dialogue::{Error, Result},
};

impl fishing_tutor_dialogue::Host for Live {
    fn interpreter_send_item_message(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(303,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message_(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(305,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message__(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(307,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message___(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(315,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message____(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(355,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message_____(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(351,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message______(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(309,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message_______(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(329,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn switch(&mut self) -> Result<()> {
        Err(Error::Binding(
            "switch(...) is not answered in the live world yet".into(),
        ))
    }
}
