//! The costume room's storage and the bookcases in the live world
//! (`world::construction::storage`): StorageOptionPlugin's "search", "open"
//! and "close" on the boxes' definitions and StorageInterface's on(467),
//! each installed when the class scan names it. The containers are the
//! profile's `pohstorage` state, written by the logout save; the
//! treasure chests' choice is a native DialogueAction of the interpreter.
//! ConstructionGuideBook's "read" (`world::construction::guide`) is an
//! interaction listener on the guide (on a dev-mode beta world the
//! resources go to the inventory, else to the ground).
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
};
use crate::{
    definitions::{option_handler, property::Property},
    player::{attributes::AttributeValue, persisted::poh_storage::State},
    world::{
        construction::{
            Error, Result,
            guide::{self, Guide},
            storage::{self, BOXES, Family, Storage},
        },
        dialogue as d,
        doors::Handle as Scenery,
        interface_listeners::Button,
    },
};
use std::{any::Any, sync::Arc};

/// StorageOptionPlugin's handler object on the definitions.
#[derive(Clone, Copy, Debug)]
pub struct StoragePlugin;
impl option_handler::NativeOptionHandler for StoragePlugin {}

/// ConstructionGuideBook's `on(8463, ITEM, "read")` lambda.
#[derive(Clone, Copy, Debug)]
pub struct GuideListener;
impl crate::world::component_objects::NativeObject for GuideListener {}

impl Guide for Visitor<'_> {
    fn dev_beta(&mut self) -> Result<bool> {
        Ok(self.live.inner.settings.dev_mode && self.live.commands.beta)
    }
    fn add_resource(&mut self, player: &P, id: i32, amount: i32) -> Result<()> {
        // Container.add(item, player): add(item, true, -1), else
        // GroundItemManager.create(item, player) at the player's location.
        let canonical = self.live.inner.canonical(player).player.clone();
        let mut inventory = canonical.inventory();
        let inner = &mut self.live.inner;
        let added = canonical
            .apply(
                &mut inner.state,
                &mut inner.frames,
                super::now_millis,
                |_, defs, ctx| {
                    let item = crate::inventory::item::Handle::new(
                        crate::inventory::item::Item::new(id, amount, 0, defs),
                    );
                    inventory.add(Some(&item), true, -1, defs, ctx)
                },
            )
            .map_err(fail)?;
        self.live.inner.drain(player);
        if added {
            return Ok(());
        }
        let at = self
            .live
            .inner
            .state
            .node_location(player.node())
            .map_err(fail)?;
        let item = crate::inventory::item::Handle::new(crate::inventory::item::Item::new(
            id,
            amount,
            0,
            &self.live.inner.items,
        ));
        self.live
            .ground_create(item, at, Some(player.0.clone()))
            .map(|_| ())
            .map_err(fail)
    }
}

/// StorageInterface's on(467).
pub struct StorageButtons;
impl crate::world::component_objects::NativeObject for StorageButtons {}

impl Storage for Visitor<'_> {
    fn with_storage<R>(&mut self, player: &P, f: impl FnOnce(&mut State) -> R) -> Result<R> {
        self.live
            .inner
            .with_profile(player, |profile| f(&mut profile.persisted.poh))
            .map_err(fail)
    }
    fn long_attribute(&mut self, player: &P, key: &str) -> Result<i64> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        Ok(match attributes.get(key) {
            Some(AttributeValue::Long(v)) => v,
            _ => 0,
        })
    }
    fn set_long_attribute(&mut self, player: &P, key: &str, value: i64) -> Result<()> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        attributes.set_value(key, Some(AttributeValue::Long(value)));
        Ok(())
    }
    fn quest_complete(&mut self, player: &P, quest: &str) -> Result<bool> {
        let ordinal = crate::world::quests::quest_ordinal(quest).ok_or(Error::Null)?;
        let done = super::quests::QuestHost::run(&mut self.live.inner, player, None, |h, me| {
            crate::world::quests::repository::is_complete(h, me, ordinal)
        });
        self.live.inner.drain(player);
        done.map_err(fail)
    }
    fn component_visibility(
        &mut self,
        player: &P,
        iface: i32,
        child: i32,
        hide: bool,
    ) -> Result<()> {
        crate::world::player_death::Host::component_visibility(
            self.live, &player.0, iface, child, hide,
        )
        .map_err(fail)
    }
    fn storable_name(&mut self, id: i32) -> Result<String> {
        crate::world::construction::furnish::Furnish::item_name(self, id)
    }
    fn server_name(&mut self) -> Result<String> {
        Ok(self.live.inner.constants.server_name.clone())
    }
    fn set_open_storage(&mut self, player: &P, family: Family, box_index: usize) -> Result<()> {
        // The box is kept as its constant's name.
        let attributes = self.live.inner.canonical(player).player.attributes();
        attributes.set_value(
            storage::TYPE_ATTR,
            Some(AttributeValue::Text(family.name().into())),
        );
        attributes.set_value(
            storage::BOX_ATTR,
            Some(AttributeValue::Text(BOXES[box_index].name.into())),
        );
        Ok(())
    }
    fn open_type(&mut self, player: &P) -> Result<Option<String>> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        Ok(match attributes.get(storage::TYPE_ATTR) {
            Some(AttributeValue::Text(t)) => Some(t),
            _ => None,
        })
    }
    fn open_box(&mut self, player: &P) -> Result<Option<usize>> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        Ok(match attributes.get(storage::BOX_ATTR) {
            Some(AttributeValue::Text(t)) => BOXES.iter().position(|b| b.name == t),
            _ => None,
        })
    }
    fn add_chest_action(&mut self, player: &P, box_index: usize) -> Result<()> {
        let action: d::Action<Live> = Arc::new(ChestAction(box_index));
        self.live.interpreter_of(player).add_action(Some(action));
        Ok(())
    }
}

/// The treasure chests' "What sort of Treasure Trail items do you want to
/// see?" action.
struct ChestAction(usize);
impl d::DialogueAction<Live> for ChestAction {
    fn handle(
        &self,
        live: &mut Live,
        player: &crate::world::player_walk::NodeHandle,
        button: i32,
    ) -> d::Result<()> {
        let p = P(player.clone());
        let handled = storage::chest_action(&mut Visitor { live }, &p, self.0, button);
        live.inner.drain(&p);
        handled.map_err(|e| d::Error::Binding(format!("{e:?}")))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Live {
    /// StorageOptionPlugin.newInstance and StorageInterface's
    /// defineInterfaceListeners, each if the class scan names it.
    pub fn install_storage(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if scanned.contains(&storage::OPTION_CLASS) {
            let plugin = option_handler::Handler::new(storage::OPTION_CLASS, StoragePlugin);
            for (id, option) in storage::registrations() {
                let definition = self.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers.write().insert(
                    format!("option:{option}"),
                    Property::OptionHandler(plugin.clone()),
                );
            }
        }
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        if interfaces.contains(&storage::INTERFACE_CLASS) {
            self.listeners
                .clone()
                .add(
                    storage::INTERFACE,
                    None,
                    crate::world::interface_listeners::Callback::button(StorageButtons),
                )
                .map_err(|e| format!("{}: {e:?}", storage::INTERFACE_CLASS))?;
        }
        if interfaces.contains(&guide::CLASS) {
            let casing = super::global::RootCasing;
            let item = crate::world::interaction_listeners::Kind::Item.ordinal();
            let options: Vec<Vec<u16>> = vec!["read".encode_utf16().collect()];
            let f = crate::world::interaction_listeners::Function::new(
                crate::world::interaction_listeners::FunctionKind::On,
                guide::LAMBDA,
                GuideListener,
            );
            self.item_actions
                .listeners
                .clone()
                .add_ids(&casing, &[guide::CONSTRUCTION_GUIDE], item, &options, f)
                .map_err(|e| format!("{}: {e:?}", guide::CLASS))?;
        }
        Ok(())
    }

    /// ConstructionGuideBook's "read".
    pub fn guide_read(&mut self, p: &P) -> Result<bool> {
        let read = guide::read(&mut Visitor { live: self }, p);
        self.inner.drain(p);
        read
    }

    /// ContentAPI `storeBookInHouse(player, itemId)` (LostTribeOptionHandler's
    /// book, super::lost_tribe).
    pub fn store_book(&mut self, p: &P, item: i32) -> Result<bool> {
        let stored = storage::store_book_in_house(&mut Visitor { live: self }, p, item);
        self.inner.drain(p);
        stored
    }

    /// StorageOptionPlugin.handle.
    pub fn storage_handle(&mut self, p: &P, object: &Scenery, option: &str) -> Result<bool> {
        let handled = storage::handle(&mut Visitor { live: self }, p, object, option);
        self.inner.drain(p);
        handled
    }

    /// StorageInterface's on(467).
    pub fn storage_button(&mut self, p: &P, button: Button) -> Result<bool> {
        let handled = storage::button(&mut Visitor { live: self }, p, button.button);
        self.inner.drain(p);
        handled
    }
}

/// Whether a component object is StorageInterface's on(467).
pub fn is_storage_interface(callback: &crate::world::interface_listeners::Callback) -> bool {
    callback.value::<StorageButtons>().is_some()
}
