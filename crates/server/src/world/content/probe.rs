//! A test dialogue for the everyday shared services (`content::Services`).
//! It is **not original content**: no class of the pinned source is ported
//! here and it has no `PORT`, so the registry never lists it and the live
//! world registers it only when a test asks (`boot::Options::content_probe`,
//! which `rs09-server` leaves unset). It proves the services' live answers end
//! to end (live_world's `everyday` scenario) and their recorded calls over
//! the kit's recording host (the content_services suite).
//!
//! Talk-to: the NPC's line. Continue: the first pass (give, take, a check, an
//! attribute, a varp and a varbit round trip, NPC chat, an NPC animation and
//! graphics and a player animation,
//! experience, a game message with what was read back, an item message).
//! Continue: the second pass (an addItemOrDrop that overflows the inventory
//! and drops, the bank, the equipment, a second message) and the closing
//! line. Continue: the end, an interface opened and closed, then `openNpcShop`
//! of the Lumbridge shopkeeper.
use super::{Actor, Anim, ApiContainer, Attr, Gfx, Host, ItemArg, everyday as e, java_plugin as j};
use crate::world::dialogue::{
    self as d, Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
};

/// Given: an empty pot.
pub const POT: i32 = 1931;
/// Given, then given until the inventory overflows: a bucket.
pub const BUCKET: i32 = 1925;
/// Taken, and banked: coins.
pub const COINS: i32 = 995;
/// How many coins are taken.
pub const TAKEN: i32 = 10;
/// How many coins are banked, then one taken back out.
pub const BANKED: i32 = 5;
/// The attribute stored and read back.
pub const ATTRIBUTE: &str = "/save:probe:everyday";
/// The varp set and read back, and its value.
pub const VARP: (i32, i32) = (1000, 77);
/// The NPC's overhead chat.
pub const CHAT: &str = "Services answered.";
/// The NPC's animation (the wave emote).
pub const NPC_ANIMATION: i32 = 863;
/// The player's animation (the yes emote).
pub const PLAYER_ANIMATION: i32 = 855;
/// The experience rewarded, in Cooking.
pub const SKILL: i32 = 7;
pub const EXPERIENCE: f64 = 25.0;
/// The item message's text.
pub const ITEM_MESSAGE: &str = "The probe gave you a pot and a bucket.";
/// What the second pass checks is worn: a bronze dagger.
pub const WORN: i32 = 1205;
/// The shop `openNpcShop` opens: the Lumbridge general store's keeper.
pub const SHOPKEEPER: i32 = 520;
/// The varbit set and read back (the Lumbridge gypsy's morph), and its value.
pub const VARBIT: (i32, i32) = (1850, 1);
/// The NPC's graphics (`visualize`).
pub const GRAPHICS: i32 = 86;
/// The interface opened and closed before the shop (the quest scroll).
pub const INTERFACE: i32 = 275;

/// The prototype, registered for `npc` (`init()` adds the id).
pub fn prototype<H: Host>(npc: i32) -> Plugin<H> {
    Plugin::prototype(Probe(npc))
}

/// The game message the first pass ends with: what it read back.
pub fn summary(coins_left: bool, attribute: i32, varp: i32, varbit: i32, free: i32) -> String {
    format!(
        "Probe: coins left {coins_left}, attribute {attribute}, varp {varp}, varbit {varbit}, free slots {free}."
    )
}

/// The game message of the second pass.
pub fn second_summary(free: i32, before: i32, banked: i32, in_bank: bool, worn: bool) -> String {
    format!("Probe: free slots {free}, bank {before} then {banked} ({in_bank}), worn {worn}.")
}

fn player_of<H: d::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}

/// The first pass, in the order the scenario checks it.
fn first<H: Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    let player = player_of(this)?;
    let npc = this.npc().ok_or(d::Error::Null)?;
    host.api_add_item(&player, POT, 1, ApiContainer::Inventory)?;
    let coins = host.new_item_amount(COINS, TAKEN)?;
    host.api_remove_item(&player, ItemArg::Item(&coins), ApiContainer::Inventory)?;
    host.api_add_item_or_drop(&player, BUCKET, 1)?;
    let coins_left = host.api_in_inventory(&player, COINS, 1)?;
    host.api_set_attribute(&player, ATTRIBUTE, Attr::Int(3))?;
    let attribute = e::get_attribute_int(host, &player, ATTRIBUTE, 0)?;
    host.set_varp(&player, VARP.0, VARP.1, false)?;
    let varp = host.get_varp(&player, VARP.0)?;
    host.set_varbit(&player, VARBIT.0, VARBIT.1, false)?;
    let varbit = host.get_varbit(&player, VARBIT.0)?;
    host.api_send_chat(Actor::Npc(&npc), CHAT, -1)?;
    host.api_animate(Actor::Npc(&npc), Anim::new(NPC_ANIMATION), false)?;
    host.api_visualize(
        Actor::Npc(&npc),
        Anim::new(NPC_ANIMATION),
        Gfx::new(GRAPHICS),
    )?;
    host.api_animate(Actor::Player(&player), Anim::new(PLAYER_ANIMATION), false)?;
    host.api_reward_xp(&player, SKILL, EXPERIENCE)?;
    let free = host.api_free_slots(&player)?;
    let message = summary(coins_left, attribute, varp, varbit, free);
    host.api_send_message(&player, &message)?;
    j::item(host, this, POT, ITEM_MESSAGE)
}

/// The second pass: buckets until one more than fits (the rest drops under
/// the player), coins into the bank and one back out, the equipment read.
fn second<H: Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    let player = player_of(this)?;
    let free = host.api_free_slots(&player)?;
    host.api_add_item_or_drop(&player, BUCKET, free.wrapping_add(1))?;
    let after = host.api_free_slots(&player)?;
    let before = host.api_amount_in_bank(&player, COINS, true)?;
    host.api_add_item(&player, COINS, BANKED, ApiContainer::Bank)?;
    host.api_remove_item(&player, ItemArg::Id(COINS), ApiContainer::Bank)?;
    let banked = host.api_amount_in_bank(&player, COINS, true)?;
    let in_bank = host.api_in_bank(&player, COINS, before + BANKED - 1)?;
    let worn = host.api_in_equipment(&player, WORN, 1)?;
    let message = second_summary(after, before, banked, in_bank, worn);
    host.api_send_message(&player, &message)?;
    j::npc(host, this, Some(F::Happy), &j::lines(&["Probe complete."]))
}

/// The probe dialogue, registered for one NPC id.
struct Probe(i32);
impl<H: Host> PluginBody<H> for Probe {
    fn class_name(&self) -> &str {
        "EverydayServicesProbe"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![self.0])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, Probe(self.0)).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let line = j::lines(&["Everyday services probe."]);
        j::npc(host, this, Some(F::Happy), &line)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        match this.stage() {
            0 => {
                first(host, this)?;
                this.set_stage(1);
            }
            1 => {
                second(host, this)?;
                this.set_stage(2);
            }
            _ => {
                this.end(host)?;
                let player = player_of(this)?;
                host.api_open_interface(&player, INTERFACE)?;
                host.api_close_interface(&player)?;
                host.api_open_npc_shop(&player, SHOPKEEPER)?;
            }
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
