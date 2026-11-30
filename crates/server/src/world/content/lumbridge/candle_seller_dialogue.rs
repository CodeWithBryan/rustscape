//! `CandleSellerDialogue` (content/region/misthalin/lumbridge/dialogue/CandleSellerDialogue.java).
//! The candle seller (1834) by the Lumbridge swamp caves: a lit candle for
//! 1000 coins, the haggle, the lantern lecture and three ways to buy it.
//!
//! Checked against fixtures/candle-seller-dialogue (oracle/candle-seller-dialogue);
//! docs/candle-seller-dialogue.md has the scope. Its calls outside the
//! dialogue library (the inventory's freeSlots, contains, remove and add, a
//! message) are the shared `tutors::Host` services, so it has no `Host` of
//! its own.
use crate::world::{
    content::{
        self, java_plugin as j,
        lumbridge::tutors::{self, Container},
    },
    dialogue::{self as d, Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `CandleSellerDialogue.getIds()`: the candle seller.
pub const CANDLE_SELLER: i32 = 1834;
/// Coins.
pub const COINS: i32 = 995;
/// The price in coins.
pub const PRICE: i32 = 1000;
/// The lit candle.
pub const CANDLE: i32 = 33;
const NO_ROOM: &str = "You don't have enough inventory space to buy a candle.";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.CandleSellerDialogue",
    topic: "candle-seller-dialogue",
    live: true,
};

/// `CandleSellerDialogue`, the registered prototype (ClassScanner: `CandleSellerDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CandleSellerDialogue)
}

/// `player`: the plugin's field.
fn player_of<H: d::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}

/// The purchase of stages 350 and 290 (option 1): the room check (end, then
/// the message), the coin check, `remove(COINS)` (the static constant) and,
/// when it answers true, `add(CANDLE)` (the other constant) and the NPC's
/// line with `expression`. `None` leaves the stage as it is.
fn buy<H: content::Host>(host: &mut H, this: &Plugin<H>, expression: F) -> Result<Option<i32>> {
    let player = player_of(this)?;
    if tutors::Host::free_slots(host, &player, Container::Inventory)? == 0 {
        this.end(host)?;
        let player = player_of(this)?;
        tutors::dispatch_message(host, &player, NO_ROOM)?;
        return Ok(None);
    }
    let player = player_of(this)?;
    if !host.inventory_contains(&player, COINS, PRICE)? {
        let l = j::lines(&["Sorry, I don't seem to have enough coins."]);
        j::player(host, this, Some(F::HalfGuilty), &l)?;
        return Ok(Some(30));
    }
    let player = player_of(this)?;
    let coins = host.constant_item(COINS, PRICE)?;
    if host.inventory_remove(&player, &coins)? {
        let player = player_of(this)?;
        let candle = host.constant_item(CANDLE, 1)?;
        tutors::Host::add_item(host, &player, Container::Inventory, &candle)?;
        j::npc(
            host,
            this,
            Some(expression),
            &j::lines(&["Here you go then."]),
        )?;
        return Ok(Some(400));
    }
    Ok(None)
}

/// The first purchase (stage 800): `contains` is asked twice, `remove`'s
/// answer is discarded and the candle is a new Item.
fn buy_first<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<Option<i32>> {
    let player = player_of(this)?;
    if tutors::Host::free_slots(host, &player, Container::Inventory)? == 0 {
        this.end(host)?;
        let player = player_of(this)?;
        tutors::dispatch_message(host, &player, NO_ROOM)?;
        return Ok(None);
    }
    let player = player_of(this)?;
    if !host.inventory_contains(&player, COINS, PRICE)? {
        let l = j::lines(&["Sorry, I don't seem to have enough coins."]);
        j::player(host, this, Some(F::HalfGuilty), &l)?;
        return Ok(Some(30));
    }
    let player = player_of(this)?;
    if !host.inventory_contains(&player, COINS, PRICE)? {
        return Ok(None);
    }
    let player = player_of(this)?;
    let coins = host.constant_item(COINS, PRICE)?;
    host.inventory_remove(&player, &coins)?;
    let player = player_of(this)?;
    let candle = host.new_item_amount(CANDLE, 1)?;
    tutors::Host::add_item(host, &player, Container::Inventory, &candle)?;
    j::npc(
        host,
        this,
        Some(F::Happy),
        &j::lines(&["Here you go then."]),
    )?;
    Ok(Some(400))
}

/// `CandleSellerDialogue`.
pub struct CandleSellerDialogue;
impl<H: content::Host> PluginBody<H> for CandleSellerDialogue {
    fn class_name(&self) -> &str {
        "CandleSellerDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![CANDLE_SELLER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CandleSellerDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let l = j::lines(&["Do you want a lit candle for 1000 gold?"]);
        j::npc(host, this, Some(F::Happy), &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let (g, n, fr) = (Some(F::HalfGuilty), Some(F::Neutral), Some(F::Friendly));
        let shocked = Some(F::ExtremelyShocked);
        let next = match this.stage() {
            0 => {
                let options = [
                    "Yes please.",
                    "One thousand gold?!",
                    "No thanks, I'd rather curse the darkness.",
                ];
                j::options(host, this, "Select an Option", &options)?;
                Some(1)
            }
            800 => buy_first(host, this)?,
            1 => match button {
                1 => {
                    j::player(host, this, Some(F::Happy), &j::lines(&["Yes please."]))?;
                    Some(800)
                }
                2 => {
                    j::player(host, this, shocked, &j::lines(&["One thousand gold?!"]))?;
                    Some(20)
                }
                3 => {
                    let l = j::lines(&["No thanks, I'd rather curse the darkness."]);
                    j::player(host, this, shocked, &l)?;
                    Some(30)
                }
                _ => None,
            },
            20 => {
                let l = j::lines(&[
                    "Look, you're not going to be able to survive down that",
                    "hole without a light source.",
                ]);
                j::npc(host, this, n, &l)?;
                Some(21)
            }
            21 => {
                let l = j::lines(&[
                    "So you could go off to the candle shop to buy one",
                    "more cheaply. You could even make your own lantern,",
                    "which is a lot better.",
                ]);
                j::npc(host, this, n, &l)?;
                Some(22)
            }
            22 => {
                let l = j::lines(&[
                    "But I bet you want to find out what's down there right",
                    "now, don't you? And you can pay me 1000 gold for",
                    "the privilege!",
                ]);
                j::npc(host, this, Some(F::Happy), &l)?;
                Some(23)
            }
            23 => {
                let options = [
                    "All right, you win, I'll buy a candle.",
                    "No way.",
                    "How do you make lanterns?",
                ];
                j::options(host, this, "Select an Option", &options)?;
                Some(240)
            }
            30 | 402 | 291 => {
                this.end(host)?;
                None
            }
            240 => match button {
                1 => {
                    let l = j::lines(&["All right, you win, I'll buy a candle."]);
                    j::player(host, this, g, &l)?;
                    Some(350)
                }
                2 => {
                    j::player(host, this, Some(F::Annoyed), &j::lines(&["No way."]))?;
                    Some(30)
                }
                3 => {
                    let l = j::lines(&["How do you make lanterns?"]);
                    j::player(host, this, Some(F::HalfAsking), &l)?;
                    Some(230)
                }
                _ => None,
            },
            230 => {
                let l = j::lines(&[
                    "Out of glass. The more advanced lanterns have a",
                    "metal component as well.",
                ]);
                j::npc(host, this, fr, &l)?;
                Some(231)
            }
            231 => {
                let l = j::lines(&[
                    "Firstly you can make a simple candle lantern out of",
                    "glass. It's just like a candle, but the flame isn't exposed,",
                    "so it's safer.",
                ]);
                j::npc(host, this, fr, &l)?;
                Some(232)
            }
            232 => {
                let l = j::lines(&[
                    "Then you can make an oil lamp, which is brighter but",
                    "has an exposed flame. But if you make an iron frame",
                    "for it you can turn it into an oil lantern.",
                ]);
                j::npc(host, this, fr, &l)?;
                Some(233)
            }
            233 => {
                let l = j::lines(&[
                    "Finally there's a Bullseye lantern. You'll need to",
                    "make a frame out of steel and add a glass lens.",
                ]);
                j::npc(host, this, fr, &l)?;
                Some(234)
            }
            234 => {
                let l = j::lines(&[
                    "Oce you've made your lamp or lantern, you'll need to",
                    "make lamp oil for it. The chemist near Reimmington has",
                    "a machine for that.",
                ]);
                j::npc(host, this, fr, &l)?;
                Some(235)
            }
            235 => {
                let l = j::lines(&[
                    "For any light source, you'll need a tinderbox to light it.",
                    "Keep your tinderbox handy in case it goes out!",
                ]);
                j::npc(host, this, fr, &l)?;
                Some(236)
            }
            236 => {
                let l = j::lines(&[
                    "But if all that's to complicated, you can buy a candle",
                    "right here for 1000 gold!",
                ]);
                j::npc(host, this, Some(F::Happy), &l)?;
                Some(237)
            }
            237 => {
                let options = [
                    "All right, you win, I'll buy a candle.",
                    "No thanks, I'd rather curse the darkness.",
                ];
                j::options(host, this, "Select an Option", &options)?;
                Some(290)
            }
            350 => buy(host, this, F::Happy)?,
            400 => {
                let l = j::lines(&[
                    "I should warn you, though, it can be dangerous to take",
                    "a naked flame down there. You'd better off making",
                    "a lantern.",
                ]);
                j::npc(host, this, n, &l)?;
                Some(401)
            }
            401 => {
                j::player(host, this, fr, &j::lines(&["Okay, thanks."]))?;
                Some(402)
            }
            290 => match button {
                1 => buy(host, this, F::Friendly)?,
                2 => {
                    let l = j::lines(&["No thanks, I'd rather curse the darkness."]);
                    j::player(host, this, shocked, &l)?;
                    Some(291)
                }
                _ => None,
            },
            _ => None,
        };
        if let Some(stage) = next {
            this.set_stage(stage);
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
