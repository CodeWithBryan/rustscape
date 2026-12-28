//! EblisCollectionsListeners
//! (content/region/desert/quest/deserttreasure/EblisDialogue.kt), a listener
//! port (docs/content-porting.md, "The listener kit"): Desert Treasure's
//! scrying-glass ingredients used on Eblis (1923). Magic logs (up to 12),
//! steel bars and molten glass (up to 6 each) are handed over one at a time
//! in a loop with a message each; bones, ashes, charcoal and a blood rune
//! once each, with Eblis's thanks. Each count is a saved attribute that
//! EblisDialogue's stage 7 reads.
//!
//! Checked against fixtures/eblis-collections-listeners
//! (oracle/eblis-collections-listeners); docs/desert-treasure.md has the
//! scope.
use super::desert_treasure as q;
use crate::world::{
    content::{
        ApiContainer, Attr, ItemArg,
        desert::dt,
        listener::{self as l, Listener, ListenerHost, Node, Use},
    },
    dialogue::{self as d, FacialExpression as F, NodeHandle, Result},
};

/// The scanned class name.
pub const CLASS: &str = "content.region.desert.quest.deserttreasure.EblisCollectionsListeners";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "eblis-collections-listeners",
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
    l::on_use_with_ids(
        host,
        CLASS,
        l::NPC,
        &[1513, 1514],
        &[1923],
        Use::new("defineListeners$1", handler_1::<H>),
    )?;
    l::on_use_with_ids(
        host,
        CLASS,
        l::NPC,
        &[2353, 2354],
        &[1923],
        Use::new("defineListeners$2", handler_2::<H>),
    )?;
    l::on_use_with_ids(
        host,
        CLASS,
        l::NPC,
        &[1775, 1776],
        &[1923],
        Use::new("defineListeners$3", handler_3::<H>),
    )?;
    l::on_use_with_ids(
        host,
        CLASS,
        l::NPC,
        &[526, 527],
        &[1923],
        Use::new("defineListeners$4", handler_4::<H>),
    )?;
    l::on_use_with_ids(
        host,
        CLASS,
        l::NPC,
        &[592, 593],
        &[1923],
        Use::new("defineListeners$5", handler_5::<H>),
    )?;
    l::on_use_with_ids(
        host,
        CLASS,
        l::NPC,
        &[973, 974],
        &[1923],
        Use::new("defineListeners$6", handler_6::<H>),
    )?;
    l::on_use_with_ids(
        host,
        CLASS,
        l::NPC,
        &[565],
        &[1923],
        Use::new("defineListeners$7", handler_7::<H>),
    )?;
    Ok(())
}

fn text(s: &str) -> d::Text {
    s.encode_utf16().collect()
}

fn used_id<H: ListenerHost>(host: &mut H, used: &Node<H>) -> Result<i32> {
    let item = used.as_item()?.clone();
    d::Host::item_id(host, &item)
}

/// The loops of the logs, bars and glass: `for (i in 0..last)`, each pass
/// handing one over while the player holds one and the count is under
/// `limit`, a removal that fails passing on without counting.
fn hand_over<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    passes: i32,
    attribute: &str,
    limit: i32,
    message: &str,
) -> Result<bool> {
    for _ in 0..passes {
        let id = used_id(host, used)?;
        if !host.api_in_inventory(player, id, 1)? {
            break;
        }
        if dt::sub_stage(host, player, attribute)? >= limit {
            break;
        }
        let id = used_id(host, used)?;
        if host.api_remove_item(player, ItemArg::Id(id), ApiContainer::Inventory)? {
            let count = dt::sub_stage(host, player, attribute)?;
            host.api_set_attribute(player, attribute, Attr::Int(count.wrapping_add(1)))?;
            host.api_message(player, text(message))?;
        }
    }
    Ok(true)
}

/// The single ingredients: one handed over while the count is under 1,
/// then `sendNPCDialogue(player, NPCs.EBLIS_1923, thanks)`.
fn hand_one<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    attribute: &str,
    thanks: &str,
) -> Result<bool> {
    if dt::sub_stage(host, player, attribute)? < 1 {
        let id = used_id(host, used)?;
        if host.api_remove_item(player, ItemArg::Id(id), ApiContainer::Inventory)? {
            let count = dt::sub_stage(host, player, attribute)?;
            host.api_set_attribute(player, attribute, Attr::Int(count.wrapping_add(1)))?;
            // sendNPCDialogue: player.dialogueInterpreter.sendDialogues(npc,
            // NEUTRAL, false, *splitLines(msg)).
            let interpreter = d::Host::interpreter(host, player)?.ok_or(d::Error::Null)?;
            let lines = crate::world::plain_dialogue::split_lines(&text(thanks), 54)
                .map_err(|e| d::Error::Binding(format!("splitLines: {e:?}")))?;
            let lines = d::Lines::new(lines.into_iter().map(Some).collect());
            let neutral = F::Neutral.animation_id();
            interpreter.send_dialogues(
                host,
                super::eblis_dialogue::EBLIS,
                neutral,
                false,
                &lines,
            )?;
        }
    }
    Ok(true)
}

macro_rules! handler {
    ($name:ident, $body:expr) => {
        fn $name<H: ListenerHost>(
            host: &mut H,
            player: &NodeHandle,
            used: &Node<H>,
            _: &Node<H>,
        ) -> Result<bool> {
            let f: fn(&mut H, &NodeHandle, &Node<H>) -> Result<bool> = $body;
            f(host, player, used)
        }
    };
}

handler!(handler_1, |h, p, u| hand_over(
    h,
    p,
    u,
    12,
    q::ATTR_MAGIC_LOGS,
    12,
    "You hand over a magic log."
));
handler!(handler_2, |h, p, u| hand_over(
    h,
    p,
    u,
    6,
    q::ATTR_STEEL_BARS,
    6,
    "You hand over a steel bar."
));
handler!(handler_3, |h, p, u| hand_over(
    h,
    p,
    u,
    6,
    q::ATTR_MOLTEN_GLASS,
    6,
    "You hand over some molten glass."
));
handler!(handler_4, |h, p, u| hand_one(
    h,
    p,
    u,
    q::ATTR_BONES,
    "Thank you, those are enough bones for the spell."
));
handler!(handler_5, |h, p, u| hand_one(
    h,
    p,
    u,
    q::ATTR_ASHES,
    "Thank you, that is enough ash for the spell."
));
handler!(handler_6, |h, p, u| hand_one(
    h,
    p,
    u,
    q::ATTR_CHARCOAL,
    "Thank you, that is enough charcoal for the spell."
));
handler!(handler_7, |h, p, u| hand_one(
    h,
    p,
    u,
    q::ATTR_BLOOD_RUNE,
    "Thank you, that blood rune should be sufficient for the spell."
));
