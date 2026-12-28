//! `ArchaeologicalExpertListener` and the file it opens,
//! `ArchaeologicalExpertListenerDialogueFile(itemId)`
//! (content/region/misthalin/digsite/quest/thedigsite/ArchaeologicalExpertListener.kt),
//! a listener port (docs/content-porting.md, "The listener kit"): any item
//! used on the archaeological expert (619). He identifies the barrel's
//! liquid (every unidentified liquid becomes nitroglycerin) and the chest's
//! powder (ammonium nitrate), explains nitroglycerin, takes the ancient
//! talisman for the invitation letter (stage 6 to 7) and the stone tablet
//! for the quest's end (`finishQuest` at stage 11); anything else has no
//! archaeological significance.
//!
//! Checked against fixtures/archaeological-expert-listener
//! (oracle/archaeological-expert-listener); docs/the-dig-site.md has the
//! scope. [`Host`] is the inventory slot calls of `replaceAll`.
use crate::world::{
    content::{
        self,
        desert::dt::Chain,
        digsite::ds,
        listener::{self as l, Listener, ListenerHost, Node, Use},
    },
    dialogue::{self as d, FacialExpression as F, File, NodeHandle, Result},
    dialogue_dsl::{
        self as dsl, Dialogue, api,
        builder::{self, Builder},
    },
};

/// The scanned class name.
pub const CLASS: &str =
    "content.region.misthalin.digsite.quest.thedigsite.ArchaeologicalExpertListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "archaeological-expert-listener",
    live: true,
};

/// `NPCs.ARCHAEOLOGICAL_EXPERT_619`.
pub const EXPERT: i32 = 619;
/// `Items.UNIDENTIFIED_LIQUID_702`, `NITROGLYCERIN_703`, `CHEMICAL_POWDER_700`,
/// `AMMONIUM_NITRATE_701`, `ANCIENT_TALISMAN_681`, `INVITATION_LETTER_696`,
/// `STONE_TABLET_699`, `GOLD_BAR_2357`.
pub const UNIDENTIFIED_LIQUID: i32 = 702;
pub const NITROGLYCERIN: i32 = 703;
pub const CHEMICAL_POWDER: i32 = 700;
pub const AMMONIUM_NITRATE: i32 = 701;
pub const ANCIENT_TALISMAN: i32 = 681;
pub const INVITATION_LETTER: i32 = 696;
pub const STONE_TABLET: i32 = 699;
pub const GOLD_BAR: i32 = 2357;

/// The inventory calls `replaceAll` makes that no shared service answers.
pub trait Host: content::Services {
    /// `player.inventory.getSlot(item)`: the first slot holding the item's
    /// id, -1 for none.
    fn expert_inventory_slot(&mut self, player: &NodeHandle, item: &Self::Item) -> Result<i32>;
    /// ContentAPI `replaceSlot(player, slot, item)` (no current item, the
    /// inventory); its answer is unused.
    fn expert_replace_slot(
        &mut self,
        player: &NodeHandle,
        slot: i32,
        item: &Self::Item,
    ) -> Result<()>;
}

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on_use_any_with(
        host,
        CLASS,
        l::NPC,
        &[EXPERT],
        Use::new("defineListeners$1", used_on_expert::<H>),
    )
}

/// `openDialogue(player, ArchaeologicalExpertListenerDialogueFile(used.id), with as NPC)`, then false.
fn used_on_expert<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    with: &Node<H>,
) -> Result<bool> {
    let item = used.as_item()?.clone();
    let id = d::Host::item_id(host, &item)?;
    let npc = with.as_npc()?.clone();
    api::open_dialogue(
        host,
        player,
        &Dialogue::File(file(id)?),
        &[d::Arg::Npc(npc)],
    )?;
    Ok(false)
}

/// The companion's `replaceAll(player, originalItem, newItem)`: for each of
/// `0..amountInInventory(original)` (inclusive), while one is held, its slot
/// replaced by the new item.
pub fn replace_all<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    original: i32,
    new: i32,
) -> Result<()> {
    let amount = host.api_amount_in_inventory(p, original)?;
    for _ in 0..=amount {
        if ds::held(host, p, original)? {
            let item = dsl::Host::new_item_amount(host, original, 1)?;
            let slot = Host::expert_inventory_slot(host, p, &item)?;
            let replacement = dsl::Host::new_item_amount(host, new, 1)?;
            Host::expert_replace_slot(host, p, slot, &replacement)?;
        }
    }
    Ok(())
}

/// `ArchaeologicalExpertListenerDialogueFile(it)`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>(it: i32) -> Result<File<H>> {
    builder::file(
        "ArchaeologicalExpertListenerDialogueFile",
        move |b: &mut Builder<H>| {
            b.on_predicate(move |_, _| Ok(it == UNIDENTIFIED_LIQUID))
            .px(F::Thinking, &["Do you know what this is?"])?
            .nlx(F::Worried, "Where did you get this?")?
            .p(&["From one of the barrels at the digsite."])?
            .nlx(F::Worried, "This is a VERY dangerous liquid called nitroglycerin. Be careful how you handle it. Don't drop it or it will explode!")?
            .end_with(|host, _, p| replace_all(host, p, UNIDENTIFIED_LIQUID, NITROGLYCERIN))?;

            b.on_predicate(move |_, _| Ok(it == NITROGLYCERIN))
            .px(F::Thinking, &["Can you tell me any more about this?"])?
            .nlx(F::Worried, "Nitroglycerin! This is a dangerous substance. This is normally mixed with other chemicals to produce a potent compound.")?
            .nlx(F::Worried, "Be sure not to drop it! That stuff is highly volatile...")?
            .end()?;

            b.on_predicate(move |_, _| Ok(it == CHEMICAL_POWDER))
            .px(F::Thinking, &["Do you know what this powder is?"])?
            .nlx(F::Worried, "Really, you do find the most unusual items. I know what this is - it's a strong chemical called ammonium nitrate. Why you want this I'll never know...")?
            .end_with(|host, _, p| replace_all(host, p, CHEMICAL_POWDER, AMMONIUM_NITRATE))?;

            b.on_predicate(move |_, _| Ok(it == ANCIENT_TALISMAN))
            .nlx(F::Friendly, "Unusual... This object doesn't appear right...")?
            .nlx(F::Friendly, "Hmmm...")?
            .nlx(F::Friendly, "I wonder... Let me check my guide... Could it be? Surely not!")?
            .nlx(F::Friendly, "From the markings on it, it seems to be a ceremonial ornament to a god named...")?
            .nlx(F::Friendly, "...Zaros? I haven't heard much about him before. This is a great discovery; we know very little of the ancient gods that people worshipped.")?
            .nlx(F::Friendly, "There is some strange writing embossed upon it - it says, 'Zaros will return and wreak his vengeance upon Zamorak the pretender.'")?
            .nlx(F::Friendly, "I wonder what it means by that. Some silly superstition, probably.")?
            .nlx(F::Friendly, "Still, I wonder what this is doing around here. I'll tell you what; as you have found this, I will allow you to use the private dig shafts.")?
            .nlx(F::Friendly, "You obviously have a keen eye. Take this letter and give it to one of the workmen, and they will allow you to use them.")?
            .end_with(|host, _, p| {
                if ds::take(host, p, ANCIENT_TALISMAN)? {
                    ds::give(host, p, INVITATION_LETTER)?;
                }
                ds::advance(host, p, 6, 7)
            })?;

            b.on_predicate(move |_, _| Ok(it == STONE_TABLET))
            .plx(F::Friendly, "I found this in a hidden cavern beneath the site.")?
            .nlx(F::Friendly, "Incredible!")?
            .plx(F::Friendly, "There is an altar down there. The place is crawling with skeletons!")?
            .nlx(F::Friendly, "Yuck! This is an amazing discovery! All this while we were convinced that no other race had lived here.")?
            .nl("It seems the followers of Saradomin have tried to cover up the evidence of this Zaros altar. This whole city must have been built over it!")?
            .nl("Thanks for your help; your sharp eyes have spotted what many have missed. Here, take this gold as your reward.")?
            .item(GOLD_BAR, &[d::text("The expert gives you two gold bars as payment.")])?
            .end_with(|host, _, p| {
                if ds::take(host, p, STONE_TABLET)? && ds::stage(host, p)? == 11 {
                    ds::finish(host, p)?;
                }
                Ok(())
            })?;

            // Fallback when item isn't recognizable.
            b.on_predicate(|_, _| Ok(true))
                .nlx(
                    F::Friendly,
                    "I don't think that has any archaeological significance.",
                )?
                .end()?;
            Ok(())
        },
    )
}
