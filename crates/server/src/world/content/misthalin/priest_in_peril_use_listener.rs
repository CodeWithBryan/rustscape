//! PriestInPerilUseListener
//! (content/region/misthalin/quest/priestinperil/PriestInPerilUseListener.kt),
//! a listener port (docs/content-porting.md, "The listener kit"): Priest in
//! Peril's items used on the temple's scenery.
//!
//! Ten use-with registrations on scenery: the six monuments that swap a
//! tool for its golden copy once (the tinderbox, candle, pot, hammer,
//! feather and needle; a saved attribute each), the seventh that swaps the
//! golden key for the iron key (again when the iron key is lost before
//! stage 16), the well that fills a bucket with murky water, the cell door
//! the iron key unlocks (stage 15, Drezel's thanks) and the coffin the
//! blessed water seals (stage 16). Checked against
//! fixtures/priest-in-peril-use-listener (docs/priest-in-peril.md). Quest
//! calls go through the quest framework (`rune_mysteries::Host::rune_quest`).
use crate::world::{
    content::{
        self, ApiContainer, Attr, ItemArg, everyday,
        listener::{self as l, Listener, ListenerHost, Node, Use},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        misthalin::priest_in_peril::PRIEST_IN_PERIL,
    },
    dialogue::{self as d, FacialExpression as F, NodeHandle, Result},
    dialogue_dsl as dsl,
};

/// The scanned class name.
pub const CLASS: &str = "content.region.misthalin.quest.priestinperil.PriestInPerilUseListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "priest-in-peril-use-listener",
    live: true,
};

/// What the cell door's handler reaches that no shared service answers.
pub trait Host: content::Services {
    /// `NPC.create(id, location)`: a new NPC (the registered class's
    /// `construct`), never initialised.
    fn pip_npc_create(
        &mut self,
        id: i32,
        location: Option<<Self as dsl::Host>::Location>,
    ) -> Result<Self::Npc>;
    /// `npc.setName(name)` (Kotlin `npc.name = ...`).
    fn pip_npc_set_name(&mut self, npc: &Self::Npc, name: &str) -> Result<()>;
}

/// `Items.IRON_KEY_2945`.
pub const IRON_KEY: i32 = 2945;
/// `NPCs.DREZEL_7690`.
pub const DREZEL: i32 = 7690;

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
        l::SCENERY,
        590,
        &[3493],
        Use::new("defineListeners$1", handler_1::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        l::SCENERY,
        36,
        &[3494],
        Use::new("defineListeners$2", handler_2::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        l::SCENERY,
        1931,
        &[3495],
        Use::new("defineListeners$3", handler_3::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        l::SCENERY,
        2347,
        &[3496],
        Use::new("defineListeners$4", handler_4::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        l::SCENERY,
        314,
        &[3497],
        Use::new("defineListeners$5", handler_5::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        l::SCENERY,
        1733,
        &[3498],
        Use::new("defineListeners$6", handler_6::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        l::SCENERY,
        2944,
        &[3499],
        Use::new("defineListeners$7", handler_7::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        l::SCENERY,
        1925,
        &[3485],
        Use::new("defineListeners$8", handler_8::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        l::SCENERY,
        2945,
        &[3463],
        Use::new("defineListeners$9", handler_9::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        l::SCENERY,
        2954,
        &[30728],
        Use::new("defineListeners$10", handler_10::<H>),
    )?;
    Ok(())
}

fn text(s: &str) -> d::Text {
    s.encode_utf16().collect()
}

/// One monument swap: `if (!getAttribute(player, key, false) &&
/// removeItem(player, <item>)) { addItem; sendMessage; setAttribute }`,
/// then true. `fresh` removes `Item(used.id, 1)` instead of `used` (the
/// feather and the needle).
fn swap<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    fresh: bool,
    key: &str,
    golden: i32,
    message: &str,
) -> Result<bool> {
    if everyday::get_attribute_bool(host, player, key, false)? {
        return Ok(true);
    }
    let removed = if fresh {
        let item = used.as_item()?.clone();
        let id = d::Host::item_id(host, &item)?;
        let one = dsl::Host::new_item_amount(host, id, 1)?;
        host.api_remove_item(player, ItemArg::Item(&one), ApiContainer::Inventory)?
    } else {
        let item = used.as_item()?.clone();
        host.api_remove_item(player, ItemArg::Item(&item), ApiContainer::Inventory)?
    };
    if removed {
        host.api_add_item(player, golden, 1, ApiContainer::Inventory)?;
        host.api_message(player, text(message))?;
        host.api_set_attribute(player, &format!("/save:{key}"), Attr::Bool(true))?;
    }
    Ok(true)
}

macro_rules! swap_handler {
    ($name:ident, $fresh:expr, $key:expr, $golden:expr, $message:expr) => {
        fn $name<H: ListenerHost>(
            host: &mut H,
            player: &NodeHandle,
            used: &Node<H>,
            _: &Node<H>,
        ) -> Result<bool> {
            swap(host, player, used, $fresh, $key, $golden, $message)
        }
    };
}

swap_handler!(
    handler_1,
    false,
    "priest_in_peril:tinderbox",
    2946,
    "You swap the tinderbox for the golden tinderbox."
);
swap_handler!(
    handler_2,
    false,
    "priest_in_peril:candle",
    2947,
    "You swap the candle for the golden candle."
);
swap_handler!(
    handler_3,
    false,
    "priest_in_peril:pot",
    2948,
    "You swap the pot for the golden pot."
);
swap_handler!(
    handler_4,
    false,
    "priest_in_peril:hammer",
    2949,
    "You swap the hammer for the golden hammer."
);
swap_handler!(
    handler_5,
    true,
    "priest_in_peril:feather",
    2950,
    "You swap the feather for the golden feather."
);
swap_handler!(
    handler_6,
    true,
    "priest_in_peril:needle",
    2951,
    "You swap the needle for the golden needle."
);

/// The golden key on its monument: the three conditions read in order (no
/// short circuit: they are vals), then the swap when the key was never
/// taken, or the quest still needs it (stage 15 or less) and no iron key is
/// held anywhere (`hasAnItem(player, IRON_KEY, true)`, the inactive bank
/// included).
fn handler_7<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    _: &Node<H>,
) -> Result<bool> {
    let never = !everyday::get_attribute_bool(host, player, "priest_in_peril:key", false)?;
    let needs = quest_value(host, player, PRIEST_IN_PERIL, QuestCall::ApiStage)? <= 15;
    let lost = host
        .api_has_an_item(player, &[IRON_KEY], true, false)?
        .is_none();
    if never || (needs && lost) {
        let item = used.as_item()?.clone();
        if host.api_remove_item(player, ItemArg::Item(&item), ApiContainer::Inventory)? {
            host.api_add_item(player, IRON_KEY, 1, ApiContainer::Inventory)?;
            host.api_message(player, text("You swap the golden key for the iron key."))?;
            host.api_set_attribute(player, "/save:priest_in_peril:key", Attr::Bool(true))?;
        }
    }
    Ok(true)
}

/// The bucket on the well: the bucket of murky water.
fn handler_8<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    _: &Node<H>,
) -> Result<bool> {
    let item = used.as_item()?.clone();
    if !host.api_remove_item(player, ItemArg::Item(&item), ApiContainer::Inventory)? {
        return Ok(false);
    }
    host.api_add_item(player, 2953, 1, ApiContainer::Inventory)?;
    host.api_message(player, text("You fill the bucket from the well."))?;
    Ok(true)
}

/// The iron key on the cell door: stage 15, the message, then Drezel's
/// thanks (a new Drezel at the player's location, named, whose id the
/// chathead uses: `sendNPCDialogue(player, npc.id, ..., HALF_GUILTY)`).
fn handler_9<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    _: &Node<H>,
) -> Result<bool> {
    let item = used.as_item()?.clone();
    if !host.api_remove_item(player, ItemArg::Item(&item), ApiContainer::Inventory)? {
        return Ok(false);
    }
    quest_value(host, player, PRIEST_IN_PERIL, QuestCall::ApiSetStage(15))?;
    host.api_message(player, text("You have unlocked the cell door."))?;
    let at = dsl::Host::location(host, player)?;
    let npc = Host::pip_npc_create(host, DREZEL, at)?;
    Host::pip_npc_set_name(host, &npc, "Drezel")?;
    let id = d::Host::npc_id(host, &npc)?;
    // sendNPCDialogue: player.dialogueInterpreter.sendDialogues(npc, expr,
    // hide, *splitLines(msg)).
    let interpreter = d::Host::interpreter(host, player)?.ok_or(d::Error::Null)?;
    let lines = crate::world::plain_dialogue::split_lines(
        &text("Oh! Thank you! You have found the key!"),
        54,
    )
    .map_err(|e| d::Error::Binding(format!("splitLines: {e:?}")))?;
    let lines = d::Lines::new(lines.into_iter().map(Some).collect());
    interpreter.send_dialogues(host, id, F::HalfGuilty.animation_id(), false, &lines)?;
    Ok(true)
}

/// The blessed water on the coffin: the bucket back and stage 16.
fn handler_10<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    _: &Node<H>,
) -> Result<bool> {
    let item = used.as_item()?.clone();
    if !host.api_remove_item(player, ItemArg::Item(&item), ApiContainer::Inventory)? {
        return Ok(false);
    }
    host.api_add_item(player, 1925, 1, ApiContainer::Inventory)?;
    quest_value(host, player, PRIEST_IN_PERIL, QuestCall::ApiSetStage(16))?;
    host.api_message(
        player,
        text("You pour the blessed water over the coffin..."),
    )?;
    Ok(true)
}
