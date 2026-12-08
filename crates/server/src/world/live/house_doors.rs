//! The house doors in the live world: ConstructionDoorPlugin
//! (`world::construction::door`, corpus fixtures/construction-house, cases
//! flagged `doors`) on the definitions of every housing style's two door
//! ids ("open") and the dungeon doors ("open", "pick-lock", "force"),
//! installed when the class scan names the plugin.
//!
//! Opening is `world::doors::open` over the door binding's `Opener`
//! (super::items::doors): the cache scene of the house's dynamic region and
//! SceneryBuilder's temporary replace, whose restore pulse closes the doors
//! again after 500 ticks. The plugin has no getDestination override.
use super::{P, host::Live};
use crate::{
    definitions::{option_handler, property::Property},
    world::{
        construction::door,
        doors::{Handle, Result},
    },
};

/// ConstructionDoorPlugin's handler object on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct HouseDoorPlugin;
impl option_handler::NativeOptionHandler for HouseDoorPlugin {}

impl Live {
    /// `ConstructionDoorPlugin.newInstance(null)`, if the class scan names it.
    pub fn install_house_doors(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&door::CLASS) {
            return Ok(());
        }
        let plugin = option_handler::Handler::new(door::CLASS, HouseDoorPlugin);
        for (id, options) in door::registrations() {
            let definition = self.walk.scene.definitions.for_id(id);
            let handlers = definition.read().handlers.clone();
            for option in options {
                handlers.write().insert(
                    format!("option:{option}"),
                    Property::OptionHandler(plugin.clone()),
                );
            }
        }
        Ok(())
    }

    /// `ConstructionDoorPlugin.handle(player, node, option)`.
    pub fn house_door_handle(&mut self, p: &P, object: &Handle, option: &str) -> Result<bool> {
        let mut opener = super::items::doors::Opener { live: self };
        let handled = door::handle(&mut opener, p.node(), object, option);
        self.inner.drain(p);
        handled
    }
}
