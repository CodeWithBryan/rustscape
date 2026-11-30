//! SawmillListener (content/region/misthalin/varrock/handlers/SawmillListener.kt),
//! a listener port (docs/content-porting.md, "The listener kit"): the
//! Varrock sawmill operator's Talk-to, Buy-plank and Trade, and the tile in
//! front of his counter that each option walks to.
//!
//! Talk-to opens the operator's dialogue by key
//! (`player.dialogueInterpreter.open(4250, node)`: SawmillOperator, another
//! class, answers it where it is registered), Buy-plank opens the plank
//! interface (`interfaceManager.open(Component(403))`; its buttons are
//! SawmillPlankInterface's, another class) and Trade opens the NPC's shop
//! (`node.asNpc().openShop(player)`); each answers true. The three options'
//! destination is `Location.create(3302, 3491, 0)`. Checked against
//! fixtures/sawmill-listener (docs/sawmill-listener.md).
use crate::world::{
    content::listener::{self as l, Dest, Listener, ListenerHost, Node, On},
    dialogue::{self as d, Arg, NodeHandle, Result},
};

/// The scanned class name.
pub const CLASS: &str = "content.region.misthalin.varrock.handlers.SawmillListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "sawmill-listener",
    live: true,
};

/// `NPCs.SAWMILL_OPERATOR_4250`.
pub const OPERATOR: i32 = 4250;
/// The plank interface (`Component(403)`).
pub const PLANKS: i32 = 403;
/// The tile in front of the counter.
pub const COUNTER: [i32; 3] = [3302, 3491, 0];

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`: the three options, then the destination override
/// (registered here, not in `defineDestinationOverrides`).
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    let options: [(&str, On<H>); 3] = [
        ("talk-to", On::new("defineListeners$1", talk_to::<H>)),
        ("buy-plank", On::new("defineListeners$2", buy_plank::<H>)),
        ("trade", On::new("defineListeners$3", trade::<H>)),
    ];
    for (option, handler) in options {
        l::on(host, CLASS, OPERATOR, l::NPC, &[option], handler)?;
    }
    let counter = Dest::new("defineListeners$4", counter::<H>);
    l::set_dest_ids(
        host,
        CLASS,
        l::NPC,
        &[OPERATOR],
        &["talk-to", "buy-plank", "trade"],
        counter,
    )
}

/// `player.dialogueInterpreter.open(4250, node)`; true.
fn talk_to<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let interpreter = host.interpreter(player)?.ok_or(d::Error::Null)?;
    let npc = node.as_npc()?.clone();
    interpreter.open(host, OPERATOR, &[Arg::Npc(npc)])?;
    Ok(true)
}

/// `player.interfaceManager.open(Component(403))`; true.
fn buy_plank<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    host.open_interface(player, PLANKS)?;
    Ok(true)
}

/// `node.asNpc().openShop(player)`; true whatever it answers.
fn trade<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let npc = node.as_npc()?.clone();
    host.open_shop(&npc, player)?;
    Ok(true)
}

/// `Location.create(3302, 3491, 0)`.
fn counter<H: ListenerHost>(_: &mut H, _: &NodeHandle, _: &Node<H>) -> Result<[i32; 3]> {
    Ok(COUNTER)
}
