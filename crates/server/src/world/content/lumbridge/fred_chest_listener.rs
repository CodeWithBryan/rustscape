//! FredChestListener (content/region/misthalin/lumbridge/handlers/FredChestListener.kt),
//! a listener port (docs/content-porting.md, "The listener kit"): the chest
//! in Fred the Farmer's house opens, shuts and is searched.
//!
//! Open on the closed chest (37009) and Shut on the open one (37010) each
//! replace the chest with the other (`replaceScenery(node.asScenery(), other,
//! -1, node.location)`: permanent, at the chest's own location); Search on
//! the open one sends "You search the chest but find nothing.". Each answers
//! true. Checked against fixtures/fred-chest-listener
//! (docs/fred-chest-listener.md).
use crate::world::{
    content::listener::{self as l, Listener, ListenerHost, Node, On},
    dialogue::{NodeHandle, Result},
};

/// The scanned class name.
pub const CLASS: &str = "content.region.misthalin.lumbridge.handlers.FredChestListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "fred-chest-listener",
    live: true,
};

/// `Scenery.CLOSED_CHEST_37009` (the class's `SHUT`).
pub const SHUT: i32 = 37009;
/// `Scenery.OPEN_CHEST_37010` (the class's `OPEN`).
pub const OPEN: i32 = 37010;

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    let open = On::capturing("defineListeners$1", open::<H>);
    l::on(host, CLASS, SHUT, l::SCENERY, &["open"], open)?;
    let shut = On::capturing("defineListeners$2", shut::<H>);
    l::on(host, CLASS, OPEN, l::SCENERY, &["shut"], shut)?;
    let search = On::new("defineListeners$3", search::<H>);
    l::on(host, CLASS, OPEN, l::SCENERY, &["search"], search)
}

/// `replaceScenery(node.asScenery(), with, -1, node.location)`: the cast,
/// then the location read, then the replacement.
fn replace<H: ListenerHost>(host: &mut H, node: &Node<H>, with: i32) -> Result<bool> {
    let chest = node.as_scenery()?.clone();
    let location = host.scenery_location(&chest)?;
    host.replace_scenery(&chest, with, -1, Some(location))?;
    Ok(true)
}

fn open<H: ListenerHost>(host: &mut H, _: &NodeHandle, node: &Node<H>) -> Result<bool> {
    replace(host, node, OPEN)
}

fn shut<H: ListenerHost>(host: &mut H, _: &NodeHandle, node: &Node<H>) -> Result<bool> {
    replace(host, node, SHUT)
}

/// `sendMessage(player, "You search the chest but find nothing.")`.
fn search<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    let text = "You search the chest but find nothing.";
    host.api_message(player, text.encode_utf16().collect())?;
    Ok(true)
}
