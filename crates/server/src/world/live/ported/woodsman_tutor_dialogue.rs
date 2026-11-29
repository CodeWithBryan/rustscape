//! The live world's answers to `world::content::lumbridge::woodsman_tutor_dialogue::Host`
//! (content/region/misthalin/lumbridge/dialogue/WoodsmanTutorDialogue.java). An answer that needs a system without a port refuses
//! (and is listed in docs/live-world.md); none fabricates a success.
use super::super::host::Live;
use crate::world::{
    content::lumbridge::woodsman_tutor_dialogue,
    dialogue::{Error, Result},
};

impl woodsman_tutor_dialogue::Host for Live {
    fn player_get_skills(&mut self) -> Result<()> {
        Err(Error::Binding(
            "player.getSkills().getLevel(Skills.WOODCUTTING) is not answered in the live world yet"
                .into(),
        ))
    }
    fn player_get_inventory(&mut self) -> Result<()> {
        Err(Error::Binding(
            "player.getInventory().freeSlots() is not answered in the live world yet".into(),
        ))
    }
    fn player_get_inventory_(&mut self) -> Result<()> {
        Err(Error::Binding(
            "player.getInventory().contains(995,99000) is not answered in the live world yet"
                .into(),
        ))
    }
    fn player_get_inventory__(&mut self) -> Result<()> {
        Err(Error::Binding(
            "player.getInventory().remove is not answered in the live world yet".into(),
        ))
    }
    fn player_get_inventory___(&mut self) -> Result<()> {
        Err(Error::Binding(
            "player.getInventory().add is not answered in the live world yet".into(),
        ))
    }
    fn player_get_skills_(&mut self) -> Result<()> {
        Err(Error::Binding(
            "player.getSkills().getMasteredSkills() is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_double_item_message(&mut self) -> Result<()> {
        Err(Error::Binding("interpreter.sendDoubleItemMessage(1511,1521,\"\") is not answered in the live world yet".into()))
    }
    fn interpreter_send_item_message(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(1517,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message_(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(1513,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message__(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(1351,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_double_item_message_(&mut self) -> Result<()> {
        Err(Error::Binding("interpreter.sendDoubleItemMessage(1349,1353,\"\") is not answered in the live world yet".into()))
    }
    fn interpreter_send_item_message___(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(1359,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message____(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(1515,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn interpreter_send_item_message_____(&mut self) -> Result<()> {
        Err(Error::Binding(
            "interpreter.sendItemMessage(1519,\"\") is not answered in the live world yet".into(),
        ))
    }
    fn switch(&mut self) -> Result<()> {
        Err(Error::Binding(
            "switch(...) is not answered in the live world yet".into(),
        ))
    }
}
