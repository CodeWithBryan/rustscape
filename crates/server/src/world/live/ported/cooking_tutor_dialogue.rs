//! The live world's answers to `world::content::lumbridge::cooking_tutor_dialogue::Host`
//! (content/region/misthalin/lumbridge/dialogue/CookingTutorDialogue.java). An answer that needs a system without a port refuses
//! (and is listed in docs/live-world.md); none fabricates a success.
use super::super::host::Live;
use crate::world::{
    content::lumbridge::cooking_tutor_dialogue,
    dialogue::{Error, Result},
};

impl cooking_tutor_dialogue::Host for Live {
    fn interpreter_send_double_item_message(&mut self) -> Result<()> {
        Err(Error::Binding("interpreter.sendDoubleItemMessage(2132,2142,\"\") is not answered in the live world yet".into()))
    }
    fn interpreter_send_double_item_message_(&mut self) -> Result<()> {
        Err(Error::Binding("interpreter.sendDoubleItemMessage(1911,1905,\"\") is not answered in the live world yet".into()))
    }
    fn interpreter_send_double_item_message__(&mut self) -> Result<()> {
        Err(Error::Binding("interpreter.sendDoubleItemMessage(1942,7058,\"\") is not answered in the live world yet".into()))
    }
    fn interpreter_send_double_item_message___(&mut self) -> Result<()> {
        Err(Error::Binding("interpreter.sendDoubleItemMessage(1929,1933,\"\") is not answered in the live world yet".into()))
    }
    fn interpreter_send_double_item_message____(&mut self) -> Result<()> {
        Err(Error::Binding("interpreter.sendDoubleItemMessage(6697,1985,\"\") is not answered in the live world yet".into()))
    }
    fn interpreter_send_double_item_message_____(&mut self) -> Result<()> {
        Err(Error::Binding("interpreter.sendDoubleItemMessage(2313,1953,\"\") is not answered in the live world yet".into()))
    }
    fn switch(&mut self) -> Result<()> {
        Err(Error::Binding(
            "switch(...) is not answered in the live world yet".into(),
        ))
    }
}
