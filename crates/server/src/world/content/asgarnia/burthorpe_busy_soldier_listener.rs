//! BurthorpeBusySoldierListener
//! (content/region/asgarnia/burthorpe/dialogue/BurthorpeBusySoldierListener.kt),
//! a listener port (docs/content-porting.md, "The listener kit"): Talk-to on
//! Burthorpe's sergeants, soldiers, archers and guards sends one message and
//! nothing else ("These NPCs do not talk to you as they are busy").
//!
//! Five `on(intArrayOf(...), IntType.NPC, "talk-to")` registrations, in the
//! source's order, each with a lambda of its own; every handler calls
//! ContentAPI `sendMessage(player, text)` and answers true. Checked against
//! fixtures/burthorpe-busy-soldier-listener (docs/burthorpe-busy-soldier-listener.md).
use crate::world::{
    content::listener::{self as l, Listener, ListenerHost, Node, On},
    dialogue::{NodeHandle, Result},
};

/// The scanned class name.
pub const CLASS: &str = "content.region.asgarnia.burthorpe.dialogue.BurthorpeBusySoldierListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "burthorpe-busy-soldier-listener",
    live: true,
};

/// `NPCs.SERGEANT_1061`, `NPCs.SERGEANT_1062`.
pub const SERGEANTS: [i32; 2] = [1061, 1062];
/// `NPCs.SOLDIER_1063`, `NPCs.SOLDIER_1064`: training.
pub const TRAINING: [i32; 2] = [1063, 1064];
/// `NPCs.SOLDIER_1066` to `NPCs.SOLDIER_1068`: around the fire.
pub const EATING: [i32; 3] = [1066, 1067, 1068];
/// `NPCs.ARCHER_1073`, `NPCs.ARCHER_1074`: at the castle.
pub const ARCHERS: [i32; 2] = [1073, 1074];
/// `NPCs.GUARD_1076`, `NPCs.GUARD_1077`: at the castle.
pub const GUARDS: [i32; 2] = [1076, 1077];

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    let groups: [(&[i32], On<H>); 5] = [
        (
            &SERGEANTS,
            On {
                name: "defineListeners$1",
                run: sergeant::<H>,
            },
        ),
        (
            &TRAINING,
            On {
                name: "defineListeners$2",
                run: training::<H>,
            },
        ),
        (
            &EATING,
            On {
                name: "defineListeners$3",
                run: eating::<H>,
            },
        ),
        (
            &ARCHERS,
            On {
                name: "defineListeners$4",
                run: archer::<H>,
            },
        ),
        (
            &GUARDS,
            On {
                name: "defineListeners$5",
                run: guard::<H>,
            },
        ),
    ];
    for (ids, handler) in groups {
        l::on_ids(host, CLASS, ids, l::NPC, &["talk-to"], handler)?;
    }
    Ok(())
}

/// `sendMessage(player, text)`, then `return@on true`.
fn busy<H: ListenerHost>(host: &mut H, player: &NodeHandle, text: &str) -> Result<bool> {
    host.api_message(player, text.encode_utf16().collect())?;
    Ok(true)
}

fn sergeant<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    busy(host, player, "The Sergeant is busy training the soldiers.")
}

fn training<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    busy(host, player, "The soldier is busy training.")
}

fn eating<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    busy(host, player, "The soldier is busy eating.")
}

fn archer<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    busy(host, player, "The archer won't talk whilst on duty.")
}

fn guard<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    busy(host, player, "The guard won't talk whilst on duty.")
}
