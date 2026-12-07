//! SackBasketOptionHandler in the live world (`world::farming::sacks`,
//! corpus `fixtures/farming`): `newInstance` puts the handler object on the
//! item definitions' "option:fill", "option:empty" and "option:remove-one"
//! of every sack and basket, and "option:fill" of the empty sack and basket,
//! when `scan.initializable` names it; InteractPlugin's item option runs it
//! (super::super::items `handler_handle`). [`Sacks`] is the patch handlers'
//! host: the canonical inventory (`remove(Item)` and `add(Item)` with their
//! listeners) and the player's messages.
use super::{
    super::{P, host::Live},
    farming::Farm,
};
use crate::{
    definitions::{option_handler, property::Property},
    world::farming::{
        Result,
        actions::Actions,
        sacks::{self, Sacks},
    },
};

/// The handler object on the item definitions.
#[derive(Clone, Copy, Debug)]
pub struct SackPlugin;
impl option_handler::NativeOptionHandler for SackPlugin {}

impl Sacks for Farm<'_, '_> {
    fn message(&mut self, text: &str) -> Result<()> {
        Actions::message(self, text)
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.in_inventory(id, amount)
    }
    fn amount(&mut self, id: i32) -> Result<i32> {
        self.amount_in_inventory(id)
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        Actions::has_space_for(self, id, amount)
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.remove_item(id, amount)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.add_item(id, amount)
    }
}

impl Live {
    /// `SackBasketOptionHandler.newInstance(null)`.
    pub fn install_sacks(&mut self) -> std::result::Result<(), String> {
        if !crate::startup::scan::section("scan.initializable").contains(&sacks::CLASS) {
            return Ok(());
        }
        let plugin = option_handler::Handler::new(sacks::CLASS, SackPlugin);
        for (id, key) in sacks::handler_keys() {
            let definition = self.inner.items.for_id(id);
            definition
                .write()
                .handlers
                .insert(key.to_owned(), Property::OptionHandler(plugin.clone()));
        }
        Ok(())
    }
    /// SackBasketOptionHandler's object.
    pub fn is_sack_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<SackPlugin>().is_some()
    }
    /// `SackBasketOptionHandler.handle(player, item, option)`.
    pub fn sack_option(&mut self, p: &P, item: (i32, i32), option: &str) -> Result<bool> {
        self.with_farm_host(p, |h| sacks::handle(h, Some(item), option))
    }
}
