//! What Family Crest's dialogues share (content/region/misthalin/varrock/quest/familycrest): the DialoguePlugin
//! senders, the quest calls, the containers' `containItems`/`remove(Item...)`, the instance field `Item`s and
//! `SwapGauntletsHelper.swapGauntlets` (SwapGauntletsHelper.kt), which Caleb, Avan and Johnathon call to imbue the
//! gauntlets. docs/family-crest.md has the scope.
use super::family_crest::{FAMILY_CREST, FAMILY_GAUNTLETS};
use crate::world::{
    content::{
        self, ApiContainer, Attr, Container, ItemArg,
        everyday::get_attribute_int,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        pisc::mathias_flaconry_dialogue::Host as Remove,
    },
    dialogue::{self as d, FacialExpression as F, NodeHandle, Plugin, Result},
    dialogue_dsl as dsl,
};
use std::sync::Mutex;

/// `Items.COOKING_GAUNTLETS_775`, `GOLDSMITH_GAUNTLETS_776`, `CHAOS_GAUNTLETS_777`.
pub const COOKING_GAUNTLETS: i32 = 775;
pub const GOLDSMITH_GAUNTLETS: i32 = 776;
pub const CHAOS_GAUNTLETS: i32 = 777;
/// `legalGauntlets`, in its `setOf` order.
pub const GAUNTLETS: [i32; 4] = [
    COOKING_GAUNTLETS,
    GOLDSMITH_GAUNTLETS,
    CHAOS_GAUNTLETS,
    FAMILY_GAUNTLETS,
];
/// The crest pieces: Avan's, Caleb's, Johnathon's, and the whole crest.
pub const CREST_AVAN: i32 = 779;
pub const CREST_CALEB: i32 = 780;
pub const CREST_JOHNATHON: i32 = 781;
pub const CREST: i32 = 782;
/// The attribute as the dialogues read it (GameAttributes stores the "/save:" key without its prefix).
pub const GAUNTLETS_KEY: &str = "family-crest:gauntlets";
/// As `swapGauntlets` writes it.
pub const GAUNTLETS_SAVE: &str = "/save:family-crest:gauntlets";
/// `Items.COINS_995` and the swap's fee.
const COINS: i32 = 995;
const FEE: i32 = 25000;

pub fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
pub fn me<H: d::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}
/// `npc = (args[0] as NPC).getShownNPC(player)`: no argument is an ArrayIndexOutOfBoundsException, a null one
/// a NullPointerException, anything but an NPC a ClassCastException.
pub fn shown_npc_arg<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    args: &[d::Arg<H>],
) -> Result<()> {
    let npc = match args.first().ok_or(d::Error::Index)? {
        d::Arg::Npc(npc) => npc.clone(),
        d::Arg::Null => return Err(d::Error::Null),
        _ => return Err(d::Error::Cast),
    };
    let player = this.player();
    let shown = d::Host::shown_npc(host, &npc, player.as_ref())?;
    this.set_npc(Some(shown));
    Ok(())
}
/// DialoguePlugin's `npc(String...)`.
pub fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `npc(FacialExpression, String...)`.
pub fn npcx<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(x), &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(String...)`.
pub fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `options(String...)`.
pub fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `sendDialogue(String...)`.
pub fn send<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.send_dialogue(host, Some(&lines(l)))?;
    Ok(())
}
/// `stage++` (after the line it follows).
pub fn inc<H: d::Host>(this: &Plugin<H>) {
    this.set_stage(this.stage().wrapping_add(1));
}

/// A call on Family Crest (`getQuest(Quests.FAMILY_CREST)`, the repository's or ContentAPI's).
pub fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, FAMILY_CREST, call)
}
/// `player?.questRepository?.getStage(Quests.FAMILY_CREST) ?: -1` (the player is never null here).
pub fn repository_stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest(host, p, QuestCall::RepositoryStage)
}
/// `player.questRepository.getQuest(Quests.FAMILY_CREST).setStage(player, stage)`.
pub fn set_stage<H: content::Host>(host: &mut H, p: &NodeHandle, stage: i32) -> Result<()> {
    quest(host, p, QuestCall::SetStage(stage))?;
    Ok(())
}

/// `container.containItems(ids...)`: each `contains(id, 1)` until one is missing.
pub fn contain_items<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    container: Container,
    ids: &[i32],
) -> Result<bool> {
    for &id in ids {
        if !content::Services::container_contains(host, p, container, id, 1)? {
            return Ok(false);
        }
    }
    Ok(true)
}
/// `player.inventory.remove(Item(id), ...)`: the items built in order, each `remove(item, false)`, then `update()`.
pub fn remove_items<H: content::Host>(host: &mut H, p: &NodeHandle, ids: &[i32]) -> Result<bool> {
    let mut items = Vec::with_capacity(ids.len());
    for &id in ids {
        items.push(d::Host::new_item(host, id)?);
    }
    let mut all = true;
    for item in &items {
        if !Remove::container_remove_fire(host, p, Container::Inventory, item, false)? {
            all = false;
        }
    }
    Remove::container_update(host, p, Container::Inventory)?;
    Ok(all)
}
/// `player.inventory.add(item)`.
pub fn add<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<bool> {
    content::Services::container_add(host, p, Container::Inventory, item)
}
/// `player.inventory.remove(item)`.
pub fn remove<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<bool> {
    content::Services::container_remove(host, p, Container::Inventory, item)
}
/// `getAttribute(player, "family-crest:gauntlets", Items.FAMILY_GAUNTLETS_778)`.
pub fn gauntlets<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    get_attribute_int(host, p, GAUNTLETS_KEY, FAMILY_GAUNTLETS)
}

/// An instance field `val X: Item = Item(id)`: built by the constructor (ClassScanner's, for the prototype, just
/// before `init()` reads the ids; `newInstance`'s for each conversation).
pub struct FieldItem<I> {
    item: Mutex<Option<I>>,
}
impl<I: Clone> Default for FieldItem<I> {
    fn default() -> Self {
        Self {
            item: Mutex::new(None),
        }
    }
}
impl<I: Clone> FieldItem<I> {
    /// The field initialiser, once.
    pub fn init<H: d::Host<Item = I>>(&self, host: &mut H, id: i32) -> Result<()> {
        let mut item = self.item.lock().unwrap();
        if item.is_none() {
            *item = Some(d::Host::new_item(host, id)?);
        }
        Ok(())
    }
    pub fn get(&self) -> Result<I> {
        self.item.lock().unwrap().clone().ok_or(d::Error::Null)
    }
}

/// Stage 6000's first option: `"Yes certainly, though it will cost you 25,000 coins"` and " next time." while the
/// family gauntlets are the ones held (the swap free), otherwise ".".
pub fn fee_line<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    let p = me(this)?;
    let free = gauntlets(host, &p)? == FAMILY_GAUNTLETS;
    let line = format!(
        "Yes certainly, though it will cost you 25,000 coins{}",
        if free { " next time." } else { "." }
    );
    npc(host, this, &[&line])?;
    this.set_stage(6001);
    Ok(())
}

/// The gauntlets' stages (6000 to 6002) of Caleb, Avan and Johnathon: `giving` the gauntlets each imbues.
pub fn gauntlet_stages<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    button: i32,
    giving: i32,
) -> Result<()> {
    match this.stage() {
        6000 => match button {
            1 => fee_line(host, this)?,
            2 => {
                player(host, this, &["Never mind"])?;
                this.set_stage(1000);
            }
            _ => {}
        },
        6001 => {
            options(host, this, &["Great thanks!", "No that's okay thanks."])?;
            inc(this);
        }
        6002 => match button {
            1 => {
                this.set_stage(1000);
                let p = me(this)?;
                let said = swap_gauntlets(host, &p, giving)?;
                if said.is_empty() {
                    this.end(host)?;
                } else {
                    npc(host, this, &[&said])?;
                }
            }
            2 => this.end(host)?,
            _ => {}
        },
        _ => {}
    }
    Ok(())
}

/// `SwapGauntletsHelper.swapGauntlets(player, givingGauntletsId)`: what the son says ("" once swapped).
pub fn swap_gauntlets<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    giving: i32,
) -> Result<String> {
    if !GAUNTLETS.contains(&giving) {
        return Err(d::Error::Null);
    }
    if content::Services::api_in_inventory(host, p, giving, 1)? {
        let item = d::Host::new_item(host, giving)?;
        let name = dsl::Host::item_name(host, &item)?.ok_or(d::Error::Null)?;
        return Ok(format!(
            "You already have the {}.",
            String::from_utf16_lossy(&name)
        ));
    }
    let mut other = -1;
    for id in GAUNTLETS {
        if id != giving && content::Services::api_in_inventory(host, p, id, 1)? {
            other = id;
        }
    }
    if other == -1 {
        return Ok("You do not have the gauntlets with you in your inventory.".into());
    }
    let free = gauntlets(host, p)? == FAMILY_GAUNTLETS;
    if !free && !content::Services::api_in_inventory(host, p, COINS, FEE)? {
        return Ok("You do not have enough coins.".into());
    }
    let paid = free || {
        let coins = crate::world::dialogue_dsl::Host::new_item_amount(host, COINS, FEE)?;
        content::Services::api_remove_item(host, p, ItemArg::Item(&coins), ApiContainer::Inventory)?
    };
    if paid
        && content::Services::api_remove_item(host, p, ItemArg::Id(other), ApiContainer::Inventory)?
    {
        content::Services::api_add_item(host, p, giving, 1, ApiContainer::Inventory)?;
        content::Services::api_set_attribute(host, p, GAUNTLETS_SAVE, Attr::Int(giving))?;
    }
    Ok(String::new())
}
