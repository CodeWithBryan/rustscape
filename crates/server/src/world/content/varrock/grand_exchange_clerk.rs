//! `GrandExchangeClerk` (content/region/misthalin/varrock/dialogue/GrandExchangeClerk.java).
//! The four Grand Exchange clerks (6528-6531) at the Grand Exchange desk:
//! "Hi there.", a greeting by salutation ("sir" or "madam", read again on
//! every Continue), five options, and for the first four the clerk's answer
//! and, after the chatbox closes, the Grand Exchange (`StockMarket.openFor`),
//! the collection box, the history log or the item sets.
//!
//! Checked against fixtures/grand-exchange-clerk (oracle/grand-exchange-clerk); docs/grand-exchange-clerk.md has
//! the scope and the services. Every call outside the dialogue library is
//! a required [`Host`] or [`content::Services`] service with no default.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{
        self as d, Arg, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// An NPC id of getIds: a Grand Exchange clerk.
pub const NPC_6528: i32 = 6528;
/// An NPC id of getIds.
pub const NPC_6529: i32 = 6529;
/// An NPC id of getIds.
pub const NPC_6530: i32 = 6530;
/// An NPC id of getIds.
pub const NPC_6531: i32 = 6531;

/// The Grand Exchange calls GrandExchangeClerk.java makes, each on the
/// dialogue's `player`.
pub trait Host: content::Services {
    /// `StockMarket.openFor(player)`.
    fn stock_market_open_for(&mut self, player: &NodeHandle) -> Result<()>;
    /// `GrandExchangeRecords.getInstance(player).openCollectionBox()`.
    fn records_open_collection_box(&mut self, player: &NodeHandle) -> Result<()>;
    /// `GrandExchangeRecords.getInstance(player).openHistoryLog(player)`.
    fn records_open_history_log(&mut self, player: &NodeHandle) -> Result<()>;
    /// `ExchangeItemSets.openFor(player)`.
    fn exchange_item_sets_open_for(&mut self, player: &NodeHandle) -> Result<()>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.dialogue.GrandExchangeClerk",
    topic: "grand-exchange-clerk",
    live: true,
};

/// `GrandExchangeClerk`, the registered prototype (ClassScanner: `GrandExchangeClerk()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GrandExchangeClerk)
}

/// The plugin's `player` field (null is a NullPointerException where it is
/// dereferenced).
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}

/// `interpreter.sendDialogues(player, HALF_GUILTY, line)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, line: &str) -> Result<()> {
    j::player(host, this, Some(F::HalfGuilty), &j::lines(&[line]))
}

/// `npc(line)`: DialoguePlugin's `npc(String...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, line: &str) -> Result<()> {
    this.npc_lines(host, &j::lines(&[line]))?;
    Ok(())
}

/// `GrandExchangeClerk`.
pub struct GrandExchangeClerk;
impl<H: content::Host> PluginBody<H> for GrandExchangeClerk {
    fn class_name(&self) -> &str {
        "GrandExchangeClerk"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_6528, NPC_6529, NPC_6530, NPC_6531])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, GrandExchangeClerk).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `if (args.length > 0 && args[0] instanceof NPC) npc = (NPC) args[0];`
        if let Some(Arg::Npc(npc)) = args.first() {
            this.set_npc(Some(npc.clone()));
        }
        say(host, this, "Hi there.")?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        let salutation = if d::Host::is_male(host, &p)? {
            "sir"
        } else {
            "madam"
        };
        let next = match this.stage() {
            0 => {
                npc(
                    host,
                    this,
                    &format!("Good day to you, {salutation}, how can I help?"),
                )?;
                1
            }
            1 => {
                let options = [
                    "I want to access the Grand Exchange, please.",
                    "I want to collect my items.",
                    "Can I see a history of my offers?",
                    "Can you help me with item sets?",
                    "I'm fine, actually.",
                ];
                j::options(host, this, "Select an Option", &options)?;
                2
            }
            2 => {
                let (line, next) = match button {
                    1 => ("I want to access the Grand Exchange, please.", 10),
                    2 => ("I want to collect my items.", 20),
                    3 => ("Can I see history of my offers?", 30),
                    4 => ("Can you help me with item sets?", 40),
                    5 => ("I'm fine, actually.", 50),
                    _ => return Ok(true),
                };
                say(host, this, line)?;
                next
            }
            10 => {
                npc(
                    host,
                    this,
                    &format!("Only too happy to help you, {salutation}."),
                )?;
                11
            }
            11 => {
                this.end(host)?;
                Host::stock_market_open_for(host, &p)?;
                return Ok(true);
            }
            20 => {
                npc(host, this, &format!("As you wish, {salutation}."))?;
                21
            }
            21 => {
                this.end(host)?;
                Host::records_open_collection_box(host, &p)?;
                return Ok(true);
            }
            30 => {
                npc(host, this, "If that is your wish.")?;
                31
            }
            31 => {
                this.end(host)?;
                Host::records_open_history_log(host, &p)?;
                return Ok(true);
            }
            40 => {
                npc(
                    host,
                    this,
                    &format!("It would be my pleasure, {salutation}."),
                )?;
                41
            }
            41 => {
                this.end(host)?;
                Host::exchange_item_sets_open_for(host, &p)?;
                return Ok(true);
            }
            50 => {
                npc(host, this, &format!("If you say so, {salutation}."))?;
                51
            }
            51 => {
                this.end(host)?;
                return Ok(true);
            }
            _ => return Ok(true),
        };
        this.set_stage(next);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
