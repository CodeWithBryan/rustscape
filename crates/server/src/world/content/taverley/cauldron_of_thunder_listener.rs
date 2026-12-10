//! CauldronOfThunderListener
//! (content/global/handlers/item/withobject/CauldronOfThunderListener.kt), a
//! listener port (docs/content-porting.md, "The listener kit"): Druidic
//! Ritual's raw meats dipped in the Cauldron of Thunder (Taverley Dungeon).
//!
//! One use-with registration on scenery: raw beef, rat meat, bear meat and
//! chicken (2132, 2134, 2136, 2138) on the cauldron (2142). The handler
//! removes the used item (`removeItem(player, used)`: false when refused),
//! animates the player (833), adds the enchanted meat (522-525) and sends
//! "You dip the <name, lowercased> in the cauldron.". Checked against
//! fixtures/cauldron-of-thunder-listener (docs/druidic-ritual.md).
use crate::world::{
    content::{
        Actor, Anim, ApiContainer, ItemArg,
        listener::{self as l, Listener, ListenerHost, Node, Use},
    },
    dialogue::{self as d, NodeHandle, Result},
    dialogue_dsl as dsl,
};

/// The scanned class name.
pub const CLASS: &str = "content.global.handlers.item.withobject.CauldronOfThunderListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "cauldron-of-thunder-listener",
    live: true,
};

/// `Scenery.CAULDRON_OF_THUNDER_2142`.
pub const CAULDRON: i32 = 2142;
/// `ITEM_MAP`: each raw meat and its enchanted meat, in the map's order.
pub const ITEM_MAP: [(i32, i32); 4] = [(2132, 522), (2134, 523), (2136, 524), (2138, 525)];
/// `ANIMATION`.
pub const ANIMATION: i32 = 833;

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    let used = ITEM_MAP.map(|(raw, _)| raw);
    let dip = Use::new("defineListeners$1", dip::<H>);
    l::on_use_with_ids(host, CLASS, l::SCENERY, &used, &[CAULDRON], dip)
}

/// The use-with handler.
fn dip<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    _: &Node<H>,
) -> Result<bool> {
    let item = used.as_item()?.clone();
    if !host.api_remove_item(player, ItemArg::Item(&item), ApiContainer::Inventory)? {
        return Ok(false);
    }
    host.api_animate(Actor::Player(player), Anim::new(ANIMATION), false)?;
    let id = d::Host::item_id(host, &item)?;
    // `ITEM_MAP[used.id]!!`: the registration only fires for the map's keys.
    let enchanted = ITEM_MAP
        .iter()
        .find(|(raw, _)| *raw == id)
        .map(|(_, e)| *e)
        .ok_or(d::Error::Null)?;
    host.api_add_item(player, enchanted, 1, ApiContainer::Inventory)?;
    let name = dsl::Host::item_name(host, &item)?.ok_or(d::Error::Null)?;
    let name = String::from_utf16_lossy(&name).to_lowercase();
    let text = format!("You dip the {name} in the cauldron.");
    host.api_message(player, text.encode_utf16().collect())?;
    Ok(true)
}
