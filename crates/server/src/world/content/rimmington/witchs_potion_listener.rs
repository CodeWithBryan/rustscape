//! WitchsPotionListener
//! (content/region/asgarnia/rimmington/quest/witchpotion/WitchsPotionListeners.kt),
//! a listener port (docs/content-porting.md, "The listener kit"): Hetty's
//! cauldron (2024). "Drink from" at Witch's Potion's stage 40 finishes the
//! quest; at any other stage it is declined. Checked against
//! fixtures/witchs-potion-listener (docs/witchs-potion.md). Quest calls go
//! through the quest framework (`rune_mysteries::Host::rune_quest`).
use super::witchs_potion::WITCHS_POTION;
use crate::world::{
    content::{
        burthorpe::files as f,
        listener::{self as l, Listener, ListenerHost, Node, On},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{NodeHandle, Result},
};

/// The scanned class name.
pub const CLASS: &str = "content.region.asgarnia.rimmington.quest.witchpotion.WitchsPotionListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "witchs-potion-listener",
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
    l::on(
        host,
        CLASS,
        2024,
        l::SCENERY,
        &["drink from"],
        On::new("defineListeners$1", handler_1::<H>),
    )?;
    Ok(())
}

/// The `defineListeners$1` lambda: drink from the cauldron.
fn handler_1<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    if quest_value(host, player, WITCHS_POTION, QuestCall::ApiStage)? == 40 {
        let m =
            "You drink from the cauldron, it tastes horrible! You feel yourself imbued with power.";
        f::send_dialogue(host, player, m)?;
        quest_value(host, player, WITCHS_POTION, QuestCall::ApiFinish)?;
    } else {
        let m = "As nice as that looks I think I'll give it a miss for now.";
        f::send_dialogue(host, player, m)?;
    }
    Ok(true)
}
