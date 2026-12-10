//! CarvedEvilTurnipListener
//! (`content/global/skill/summoning/CarvedEvilTurnipListener.kt`), a listener
//! port (docs/content-porting.md, "The listener kit"): a knife on an evil
//! turnip (12134 with 946) carves it into a carved evil turnip (12153).
//! Checked against fixtures/carved-evil-turnip-listener.
use crate::world::{
    content::{
        ApiContainer, ItemArg,
        listener::{self as l, Listener, ListenerHost, Node, Use},
    },
    dialogue::{NodeHandle, Result},
};

/// `Items.EVIL_TURNIP_12134`, `KNIFE_946`, `CARVED_EVIL_TURNIP_12153`.
pub const EVIL_TURNIP: i32 = 12134;
pub const KNIFE: i32 = 946;
pub const CARVED_EVIL_TURNIP: i32 = 12153;

/// The scanned class name.
/// (The source has no package line.)
pub const CLASS: &str = "CarvedEvilTurnipListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "carved-evil-turnip-listener",
    live: true,
};

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on_use_with(
        host,
        CLASS,
        l::ITEM,
        EVIL_TURNIP,
        &[KNIFE],
        Use::new("defineListeners$1", handler_1::<H>),
    )?;
    Ok(())
}

/// The use-with handler: `removeItem(player, used.asItem())`, the two
/// messages, then `addItem(player, CARVED_EVIL_TURNIP_12153)`'s answer;
/// false when the removal is refused.
fn handler_1<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    _with: &Node<H>,
) -> Result<bool> {
    let item = used.as_item()?.clone();
    if host.api_remove_item(player, ItemArg::Item(&item), ApiContainer::Inventory)? {
        for text in [
            "You carve a scary face into the evil turnip.",
            "Wooo! It's enough to give you nightmares.",
        ] {
            host.api_message(player, text.encode_utf16().collect())?;
        }
        return host.api_add_item(player, CARVED_EVIL_TURNIP, 1, ApiContainer::Inventory);
    }
    Ok(false)
}
