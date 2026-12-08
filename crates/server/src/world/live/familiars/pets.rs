//! The pet plugins in the live world (`world::summoning::pets`):
//! `FamiliarFeedPlugin`, use-with handler 29 on the pets' NPC ids, and
//! `FamiliarItemOptionPlugin`, the "option:drop" and "option:release"
//! handler of the pets' item definitions. The manager's `eat` and `summon`
//! are `world::familiars`' (super).
use super::super::{P, host::Live, items::Node};
use crate::{
    definitions::{option_handler, property::Property},
    world::{
        familiars::{self as fm, Familiar},
        packet_handlers::use_with::{Event, HandlerData},
        summoning::pets::{self, Error, Result},
    },
};

/// `FamiliarFeedPlugin`'s use-with handler id in this world.
pub const FEED_HANDLER: usize = 29;

/// `FamiliarItemOptionPlugin`'s handler object.
#[derive(Clone, Copy, Debug)]
pub struct PetItemPlugin;
impl option_handler::NativeOptionHandler for PetItemPlugin {}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The live world for one player's pet plugin call.
struct PetHost<'a> {
    live: &'a mut Live,
    p: P,
    /// `event.getUsedWith()` as a familiar (the feed plugin's).
    familiar: Option<Familiar<Live>>,
}

impl pets::Host for PetHost<'_> {
    fn eat(&mut self, food: i32) -> Result<()> {
        let pet = self.familiar.clone().ok_or(Error::Null)?;
        let manager = self.live.familiar_manager(&self.p).map_err(bind)?;
        let eaten = manager.eat(self.live, food, &pet);
        self.live.inner.drain(&self.p);
        eaten.map_err(bind)
    }
    fn summon(&mut self, item: pets::Item, pet: bool) -> Result<()> {
        // summon(item, pet): summon(item, pet, true).
        let item = fm::Item {
            id: item.id,
            amount: item.amount,
            slot: item.slot,
        };
        let manager = self.live.familiar_manager(&self.p).map_err(bind)?;
        let summoned = manager.summon(self.live, item, pet, true);
        self.live.inner.drain(&self.p);
        summoned.map_err(bind)
    }
    fn inventory_remove(&mut self, item: pets::Item) -> Result<bool> {
        let item = fm::Item {
            id: item.id,
            amount: item.amount,
            slot: item.slot,
        };
        let inventory = fm::Host::inventory(self.live, &self.p).map_err(bind)?;
        let removed = fm::Host::remove(self.live, &inventory, &item, None);
        self.live.inner.drain(&self.p);
        removed.map_err(bind)
    }
    fn send_dialogues(&mut self, lines: &[&str]) -> Result<()> {
        // sendDialogues(player, null, lines...): the player speaks.
        let p = self.p.clone();
        let live = &mut *self.live;
        let interpreter = live.interpreter_of(&p);
        let sent = interpreter.send_dialogues_for(
            live,
            Some(&crate::world::dialogue::Entity::Player(p.0.clone())),
            crate::world::dialogue::FacialExpression::or_unset(None),
            &super::super::talk::lines(lines),
        );
        live.inner.drain(&p);
        sent.map(|_| ()).map_err(bind)
    }
    fn definition_exists(&mut self, _id: i32) -> Result<bool> {
        // Install-time only; `ItemDefinition.forId` never answers null.
        Ok(true)
    }
    fn put_handler(&mut self, _id: i32, _key: &str) -> Result<()> {
        // Install-time only (Live::install_pet_plugins).
        Err(Error::Binding("put_handler outside the install".into()))
    }
}

/// The install's host: `ItemDefinition.forId(id).getHandlers().put`.
struct Install<'a> {
    live: &'a mut Live,
    plugin: option_handler::Handle,
}
impl pets::Host for Install<'_> {
    fn eat(&mut self, _: i32) -> Result<()> {
        Err(Error::Binding("eat at install".into()))
    }
    fn summon(&mut self, _: pets::Item, _: bool) -> Result<()> {
        Err(Error::Binding("summon at install".into()))
    }
    fn inventory_remove(&mut self, _: pets::Item) -> Result<bool> {
        Err(Error::Binding("remove at install".into()))
    }
    fn send_dialogues(&mut self, _: &[&str]) -> Result<()> {
        Err(Error::Binding("dialogue at install".into()))
    }
    fn definition_exists(&mut self, _id: i32) -> Result<bool> {
        // `ItemDefinition.forId` never answers null: an id outside the map
        // gets a fresh definition (`definitions::item::Registry::for_id` too), whose
        // puts are discarded.
        Ok(true)
    }
    fn put_handler(&mut self, id: i32, key: &str) -> Result<()> {
        let definition = self.live.inner.items.for_id(id);
        definition
            .write()
            .handlers
            .insert(key.to_owned(), Property::OptionHandler(self.plugin.clone()));
        Ok(())
    }
}

impl Live {
    /// FamiliarFeedPlugin and FamiliarItemOptionPlugin, each when the class
    /// scan names it.
    pub fn install_pet_plugins(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if scanned.contains(&pets::FEED_CLASS) {
            let handler = crate::definitions::item::Shared::new(HandlerData {
                name: "FamiliarFeedPlugin".into(),
                allowed_nodes: Some(pets::FEED_FOODS.to_vec()),
                dynamic: false,
                handler: FEED_HANDLER,
            });
            for id in pets::FEED_NPCS {
                self.item_actions
                    .use_handlers
                    .add_handler(id, pets::NPC_TYPE, &handler);
            }
        }
        if scanned.contains(&pets::ITEM_OPTION_CLASS) {
            let plugin = option_handler::Handler::new(pets::ITEM_OPTION_CLASS, PetItemPlugin);
            let mut host = Install { live: self, plugin };
            pets::register_item_options(&mut host)
                .map_err(|e| format!("{}: {e:?}", pets::ITEM_OPTION_CLASS))?;
        }
        Ok(())
    }

    /// FamiliarItemOptionPlugin's handler object.
    pub fn is_pet_item_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<PetItemPlugin>().is_some()
    }

    /// `FamiliarFeedPlugin.handle(event)`.
    pub fn pet_feed(&mut self, player: &P, event: &Event<Node>) -> Result<bool> {
        let food = match &event.used {
            Node::Item(item) => item.read().id(),
            _ => return Err(Error::Cast),
        };
        let familiar = match &event.with {
            Node::Npc(npc) => self.familiar_of_npc(P(npc.clone()).node()),
            _ => None,
        };
        let with = match &familiar {
            None => pets::UsedWith::NotFamiliar,
            Some(f) if f.is_pet() => pets::UsedWith::Pet,
            Some(_) => pets::UsedWith::Familiar,
        };
        let mut host = PetHost {
            live: self,
            p: player.clone(),
            familiar,
        };
        pets::feed(&mut host, with, food)
    }

    /// `FamiliarItemOptionPlugin.handle(player, item, option)`.
    pub fn pet_item_option(&mut self, player: &P, item: pets::Item, option: &str) -> Result<bool> {
        let mut host = PetHost {
            live: self,
            p: player.clone(),
            familiar: None,
        };
        pets::item_option(&mut host, item, option)
    }
}
