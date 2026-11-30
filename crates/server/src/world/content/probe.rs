//! A test dialogue for the everyday shared services (world/content/everyday.rs).
//! It is **not original content**: no class of the pinned source is ported
//! here and it has no `PORT`, so the registry never lists it and the live
//! world registers it only when a test asks (`boot::Options::content_probe`,
//! which `rs09-server` leaves unset). It proves the services' live answers end
//! to end (live_world's `everyday` scenario) and their recorded calls over
//! the kit's recording host (the content_services suite).
//!
//! Talk-to: the NPC's line. Continue: the services in one pass (give, take,
//! a check, an attribute round trip, a varp round trip, NPC chat, an NPC and
//! a player animation, experience, a game message with what was read back,
//! an item message). Continue: the closing line. Continue: the end.
use super::{Actor, Anim, Attr, Host, everyday as e, java_plugin as j};
use crate::world::dialogue::{
    self as d, Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
};

/// Given: an empty pot.
pub const POT: i32 = 1931;
/// Given (or dropped): a bucket.
pub const BUCKET: i32 = 1925;
/// Taken: coins.
pub const COINS: i32 = 995;
/// How many coins are taken.
pub const TAKEN: i32 = 10;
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

/// The prototype, registered for `npc` (`init()` adds the id).
pub fn prototype<H: Host>(npc: i32) -> Plugin<H> {
    Plugin::prototype(Probe(npc))
}

/// The game message the services pass ends with: what it read back.
pub fn summary(coins_left: bool, attribute: i32, varp: i32, free: i32) -> String {
    format!(
        "Probe: coins left {coins_left}, attribute {attribute}, varp {varp}, free slots {free}."
    )
}

fn player_of<H: d::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}

/// The services, in the order the scenario checks them.
fn run<H: Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    let player = player_of(this)?;
    let npc = this.npc().ok_or(d::Error::Null)?;
    e::add_item(host, &player, POT, 1, e::ApiContainer::Inventory)?;
    let coins = host.new_item_amount(COINS, TAKEN)?;
    e::remove_item(
        host,
        &player,
        e::ItemArg::Item(&coins),
        e::ApiContainer::Inventory,
    )?;
    e::add_item_or_drop(host, &player, BUCKET, 1)?;
    let coins_left = e::in_inventory(host, &player, COINS, 1)?;
    e::set_attribute(host, &player, ATTRIBUTE, Attr::Int(3))?;
    let attribute = e::get_attribute_int(host, &player, ATTRIBUTE, 0)?;
    host.set_varp(&player, VARP.0, VARP.1, false)?;
    let varp = host.get_varp(&player, VARP.0)?;
    e::send_chat(host, Actor::Npc(&npc), CHAT)?;
    e::animate(host, Actor::Npc(&npc), Anim::new(NPC_ANIMATION), false)?;
    e::animate(
        host,
        Actor::Player(&player),
        Anim::new(PLAYER_ANIMATION),
        false,
    )?;
    e::reward_xp(host, &player, SKILL, EXPERIENCE)?;
    let free = e::free_slots(host, &player)?;
    let message = summary(coins_left, attribute, varp, free);
    e::send_message(host, &player, &message)?;
    j::item(host, this, POT, ITEM_MESSAGE)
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
                run(host, this)?;
                this.set_stage(1);
            }
            1 => {
                j::npc(host, this, Some(F::Happy), &j::lines(&["Probe complete."]))?;
                this.set_stage(2);
            }
            _ => this.end(host)?,
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
