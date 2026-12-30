//! `BaraekDialogue` (content/region/misthalin/varrock/dialogue/BaraekDialogue.java).
//! Baraek (547), the fur trader in Varrock's square: furs sold for 20 coins
//! and bought for 12, and at Shield of Arrav stage 30 the Phoenix Gang's
//! hideout for a 20-coin bribe (`setStage(40)`).
//!
//! Checked against fixtures/baraek-dialogue (oracle/baraek-dialogue);
//! docs/shield-of-arrav.md has the scope. Every call is a shared service
//! ([`super::arrav`]). As in the original, quest stage 40's branch falls
//! through into stage 30's.
// The matches mirror the original's switch cases: a guard would fall through to the default arm.
#![allow(clippy::collapsible_match)]
use super::arrav::{self as a, npc, options, say, select};
use crate::world::{
    content::{self, lumbridge::rune_mysteries::QuestCall},
    dialogue::{Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Baraek.
pub const BARAEK: i32 = 547;
/// `FUR`, `BUY_COINS` (12), `COINS` (20).
pub const FUR: i32 = 6814;
pub const COINS: i32 = 995;
pub const BUY_AMOUNT: i32 = 12;
pub const PRICE: i32 = 20;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.dialogue.BaraekDialogue",
    topic: "baraek-dialogue",
    live: true,
};

/// `BaraekDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(BaraekDialogue)
}

/// `BaraekDialogue`.
pub struct BaraekDialogue;

const SELL: &str = "Can you sell me some furs?";
const QUEST: &str = "Hello. I am in search of a quest.";
const BUY: &str = "Would you like to buy my fur?";
const PHOENIX: &str = "Can you tell me where I can find the Phoenix Gang?";

impl BaraekDialogue {
    /// `handleFurSelling(buttonId)`.
    fn fur_selling<H: content::Host>(
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        match this.stage() {
            20 => {
                npc(host, this, &["Yeah, sure. They're 20 gold coins each."])?;
                this.set_stage(21);
            }
            21 => {
                options(
                    host,
                    this,
                    &[
                        "Yeah, okay, here you go.",
                        "20 gold coins? That's an outrade!",
                    ],
                )?;
                this.set_stage(22);
            }
            22 => match button {
                1 => {
                    say(host, this, &["Yeah, OK, here you go."])?;
                    this.set_stage(25);
                }
                2 => {
                    say(host, this, &["20 gold coins? That's an outrage!"])?;
                    this.set_stage(23);
                }
                _ => {}
            },
            23 => {
                let l = [
                    "Well, I can't go any cheaper than that mate. I have a",
                    "family to feed.",
                ];
                npc(host, this, &l)?;
                this.set_stage(24);
            }
            24 | 26 => this.end(host)?,
            25 => {
                if a::remove(host, p, COINS, PRICE)? {
                    a::add_or_drop(host, p, FUR, 1)?;
                    a::item_message(host, this, FUR, "Baraeck sells you a fur.")?;
                    this.set_stage(26);
                } else {
                    say(host, this, &["Oops, I dont' seem to have enough coins."])?;
                    this.set_stage(24);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// `handleFurBuy(buttonId)`.
    fn fur_buy<H: content::Host>(
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        match this.stage() {
            80 => {
                say(host, this, &[BUY])?;
                this.set_stage(81);
            }
            81 => {
                npc(host, this, &["Let's have a look at it."])?;
                this.set_stage(82);
            }
            82 => {
                a::item_message(host, this, FUR, "You hand Baraeck your fur to look at.")?;
                this.set_stage(83);
            }
            83 => {
                let l = [
                    "It's not in the best condition. I guess I could give you",
                    "12 coins for it.",
                ];
                npc(host, this, &l)?;
                this.set_stage(84);
            }
            84 => {
                options(
                    host,
                    this,
                    &[
                        "Yeah, that'll do.",
                        "I think I'll keep hold of it actually.",
                    ],
                )?;
                this.set_stage(85);
            }
            85 => match button {
                1 => {
                    say(host, this, &["Yeah, that'll do."])?;
                    this.set_stage(89);
                }
                2 => {
                    say(host, this, &["I think I'll keep hold of it actually!"])?;
                    this.set_stage(87);
                }
                _ => {}
            },
            87 => {
                npc(host, this, &["Oh ok. Didn't want it anyway!"])?;
                this.set_stage(88);
            }
            88 | 90 => this.end(host)?,
            89 => {
                if a::remove(host, p, FUR, 1)? {
                    a::add_or_drop(host, p, COINS, BUY_AMOUNT)?;
                    say(host, this, &["Thanks!"])?;
                    this.set_stage(90);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn defaults<H: content::Host>(
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        Self::fur_buy(host, this, p, button)?;
        Self::fur_selling(host, this, p, button)
    }

    /// Quest stage 30's branch (and 40's after its own).
    fn bribe<H: content::Host>(
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        match this.stage() {
            0 => match button {
                1 => {
                    say(host, this, &[PHOENIX])?;
                    this.set_stage(10);
                }
                2 => {
                    say(host, this, &[SELL])?;
                    this.set_stage(20);
                }
                3 => {
                    say(host, this, &["Hello! I am in search of a quest."])?;
                    this.set_stage(30);
                }
                _ => {}
            },
            10 => {
                npc(
                    host,
                    this,
                    &[
                        "Sh sh sh, not so loud! You don't want to get me in",
                        "trouble!",
                    ],
                )?;
                this.set_stage(11);
            }
            11 => {
                say(host, this, &["So DO you know where they are?"])?;
                this.set_stage(12);
            }
            12 => {
                npc(host, this, &["I may do."])?;
                this.set_stage(13);
            }
            13 => {
                npc(
                    host,
                    this,
                    &[
                        "But I don't to get in trouble for revealing their",
                        "hideout.",
                    ],
                )?;
                this.set_stage(14);
            }
            14 => {
                let l = [
                    "Of course, if I was, say 20 gold coins richer I may",
                    "happen to be more inclined to take that sort of risk...",
                ];
                npc(host, this, &l)?;
                this.set_stage(15);
            }
            15 => {
                let l = [
                    "Okay. Have 20 gold coins.",
                    "No, I don't like things like bribery.",
                    "Yes. I'd like to be 20 gold coins richer too.",
                ];
                options(host, this, &l)?;
                this.set_stage(16);
            }
            16 => match button {
                1 => {
                    say(host, this, &["Okay. Have 20 gold coins."])?;
                    this.set_stage(110);
                }
                2 => {
                    say(host, this, &["No, I don't like things like bribery."])?;
                    this.set_stage(120);
                }
                3 => {
                    say(
                        host,
                        this,
                        &["Yes. I'd like to be 20 gold coins richer too."],
                    )?;
                    this.set_stage(130);
                }
                _ => {}
            },
            110 => {
                if !a::holds(host, p, COINS, PRICE)? {
                    return Ok(());
                }
                if a::remove(host, p, COINS, PRICE)? {
                    a::quest(host, p, QuestCall::SetStage(40))?;
                    let l = [
                        "Ok, to get to the gang hideout, enter Varrock through",
                        "the south gate. Then, if you take the first turning east",
                        "somewhere along there is an alleway to the south. The",
                        "door at the end of there is an entrance to the Phoenix",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(111);
                } else {
                    say(host, this, &["I don't have enough coins."])?;
                    this.set_stage(121);
                }
            }
            121 | 31 => this.end(host)?,
            30 => {
                npc(
                    host,
                    this,
                    &["Sorry kiddo, I'm a fur trader not a damsel in distress."],
                )?;
                this.set_stage(31);
            }
            40 => match button {
                1 => {
                    say(host, this, &[PHOENIX])?;
                    this.set_stage(10);
                }
                2 => {
                    this.set_stage(80);
                    Self::fur_buy(host, this, p, button)?;
                }
                3 => {
                    say(host, this, &["Hello! I am in search of a quest."])?;
                    this.set_stage(30);
                }
                4 => {
                    say(host, this, &[SELL])?;
                    this.set_stage(20);
                }
                _ => {}
            },
            _ => Self::defaults(host, this, p, button)?,
        }
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for BaraekDialogue {
    fn class_name(&self) -> &str {
        "BaraekDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![BARAEK])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, BaraekDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = a::player_of(this)?;
        a::quest(host, &p, QuestCall::Get)?;
        if a::stage(host, &p)? == 30 {
            if !a::holds(host, &p, FUR, 1)? {
                select(host, this, &[PHOENIX, SELL, QUEST])?;
                this.set_stage(0);
            } else {
                select(host, this, &[PHOENIX, SELL, QUEST, BUY])?;
                this.set_stage(40);
            }
        } else if a::holds(host, &p, FUR, 1)? {
            options(host, this, &[SELL, QUEST, BUY])?;
            this.set_stage(40);
        } else {
            options(host, this, &[SELL, QUEST])?;
            this.set_stage(0);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = a::player_of(this)?;
        match a::stage(host, &p)? {
            s @ (40 | 30) => {
                if s == 40 {
                    match this.stage() {
                        111 => {
                            let l = [
                                "Gang. they're operating there under the name of",
                                "VTAM Corporation. Be careful. The Phoenixes ain't",
                                "the type to be messed about.",
                            ];
                            npc(host, this, &l)?;
                            this.set_stage(112);
                        }
                        112 => {
                            say(host, this, &["Thanks!"])?;
                            this.set_stage(113);
                        }
                        113 | 121 | 130 => this.end(host)?,
                        120 => {
                            let l = [
                                "Heh. If you wanna deal with the Phoenix Gand they're",
                                "involved in much worse than a bit of briber.",
                            ];
                            npc(host, this, &l)?;
                            this.set_stage(121);
                        }
                        _ => {}
                    }
                }
                Self::bribe(host, this, &p, button)?;
            }
            _ => match this.stage() {
                0 => match button {
                    1 => {
                        say(host, this, &[SELL])?;
                        this.set_stage(20);
                    }
                    2 => {
                        say(host, this, &["Hello! I am in search of a quest."])?;
                        this.set_stage(30);
                    }
                    _ => {}
                },
                30 => {
                    npc(
                        host,
                        this,
                        &["Sorry kiddo, I'm a fur trader not a damsel in distress."],
                    )?;
                    this.set_stage(31);
                }
                31 => this.end(host)?,
                40 => match button {
                    1 => {
                        say(host, this, &[SELL])?;
                        this.set_stage(20);
                    }
                    2 => {
                        say(host, this, &["Hello! I am in search of a quest."])?;
                        this.set_stage(30);
                    }
                    3 => {
                        this.set_stage(80);
                        Self::fur_buy(host, this, &p, button)?;
                    }
                    _ => {}
                },
                _ => Self::defaults(host, this, &p, button)?,
            },
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
