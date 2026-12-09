//! What the tanners' dialogues share: EllisDialogue (Al Kharid, 2824),
//! TannerDialogue (the Crafting Guild, 804) and SbottDialogue (Canifis,
//! 1041) run the same hide check (`TanningProduct.values()` in order,
//! ContentAPI `inInventory` of each hide until the first held) and the same
//! "Yes please." / "No thanks." menu, whose "Yes please." ends the dialogue
//! and opens the tanning interface with `TanningProduct.open(player, npc)`.
//!
//! The ports are alkharid::ellis_dialogue, asgarnia::tanner_dialogue and
//! canifis::sbott_dialogue; each is checked against its own corpus
//! (fixtures/ellis-dialogue, tanner-dialogue, sbott-dialogue). The one call
//! outside the dialogue library and the shared services is this module's
//! [`Host`]: the live world answers it with world::crafting_tanning's
//! `open` (the interface 324), the same body the tanners' "trade" runs.
use crate::world::{
    content,
    crafting_tanning::PRODUCTS,
    dialogue::{Arg, END_DIALOGUE, Error, FacialExpression as F, NodeHandle, Plugin, Result, text},
};

/// The call the tanners' dialogues make outside the dialogue library.
pub trait Host: content::Services {
    /// `TanningProduct.open(player, npc)`.
    fn tanning_product_open(&mut self, player: &NodeHandle, npc: i32) -> Result<()>;
}

/// The dialogue's player (`player`, a platform type: null fails the call
/// that reads it).
pub fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}

/// `npc = args[0] as NPC`: no argument is an ArrayIndexOutOfBoundsException,
/// a null argument fails the Kotlin cast, anything else but an NPC is a
/// ClassCastException.
pub fn npc_arg<H: content::Host>(this: &Plugin<H>, args: &[Arg<H>]) -> Result<()> {
    match args.first().ok_or(Error::Index)? {
        Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
        Arg::Null => return Err(Error::Null),
        _ => return Err(Error::Cast),
    }
    Ok(())
}

/// `npcl(expression, message)`.
pub fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, e: F, message: &str) -> Result<()> {
    this.npcl(host, Some(e), Some(&text(message))).map(drop)
}

/// `playerl(expression, message)`.
pub fn playerl<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    e: F,
    message: &str,
) -> Result<()> {
    this.playerl(host, Some(e), Some(&text(message))).map(drop)
}

/// `options(a, b)`.
pub fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.options(host, &content::java_plugin::lines(lines))
        .map(drop)
}

/// The hide check: `for (tanningProduct in TanningProduct.values())
/// if (inInventory(player, tanningProduct.item)) { hasHides = true; break }`.
/// The player is read on every iteration, as the loop body does.
pub fn has_hides<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<bool> {
    for product in PRODUCTS.iter() {
        let player = player_of(this)?;
        if host.api_in_inventory(&player, product.item, 1)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// After the check: with hides, "I see you have brought me some hides..."
/// (stage 10); `without` runs otherwise.
pub fn after_check<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    without: impl FnOnce(&mut H, &Plugin<H>) -> Result<()>,
) -> Result<()> {
    if has_hides(host, this)? {
        let l = "I see you have brought me some hides. Would you like me to tan them for you?";
        npcl(host, this, F::Friendly, l)?;
        this.set_stage(10);
        Ok(())
    } else {
        without(host, this)
    }
}

/// Stages 10 to 13, the same in the three dialogues: the menu, the answers,
/// the trade (`end()`, then `TanningProduct.open(player, npc)`) and the
/// refusal. Answers whether the stage is one of them.
pub fn trade_stage<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    button: i32,
    npc: i32,
) -> Result<bool> {
    match this.stage() {
        10 => {
            options(host, this, &["Yes please.", "No thanks."])?;
            this.set_stage(11);
        }
        11 => match button {
            1 => {
                playerl(host, this, F::Happy, "Yes please.")?;
                this.set_stage(12);
            }
            2 => {
                playerl(host, this, F::Neutral, "No thanks.")?;
                this.set_stage(13);
            }
            _ => {}
        },
        12 => {
            this.end(host)?;
            let player = player_of(this)?;
            host.tanning_product_open(&player, npc)?;
        }
        13 => {
            npcl(
                host,
                this,
                F::Friendly,
                "Very well, @g[sir,madam], as you wish.",
            )?;
            this.set_stage(END_DIALOGUE);
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// EllisDialogue's and TannerDialogue's stages 20 to 25 (the same text):
/// "Can I buy some leather?" and "Leather is rather weak stuff.". Answers
/// whether the stage is one of them.
pub fn leather_stage<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    button: i32,
) -> Result<bool> {
    match this.stage() {
        20 => match button {
            1 => {
                playerl(host, this, F::Asking, "Can I buy some leather?")?;
                this.set_stage(21);
            }
            2 => {
                playerl(host, this, F::Suspicious, "Leather is rather weak stuff.")?;
                this.set_stage(22);
            }
            _ => {}
        },
        21 => {
            let l = "I make leather from animal hides. Bring me some cowhides and one gold coin per hide, and I'll tan them into soft leather for you.";
            npcl(host, this, F::Friendly, l)?;
            this.set_stage(END_DIALOGUE);
        }
        22 => {
            let l = "Normal leather may be quite weak, but it's very cheap - I make it from cowhides for only 1 gp per hide - and it's so easy to craft that anyone can work with it.";
            npcl(host, this, F::NodYes, l)?;
            this.set_stage(23);
        }
        23 => {
            let l = "Alternatively you could try hard leather. It's not so easy to craft, but I only charge 3 gp per cowhide to prepare it, and it makes much sturdier armour.";
            npcl(host, this, F::HalfThinking, l)?;
            this.set_stage(24);
        }
        24 => {
            let l = "I can also tan snake hides and dragonhides, suitable for crafting into the highest quality armour for rangers.";
            npcl(host, this, F::Friendly, l)?;
            this.set_stage(25);
        }
        25 => {
            playerl(host, this, F::Neutral, "Thanks, I'll bear it in mind.")?;
            this.set_stage(END_DIALOGUE);
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// EllisDialogue's and TannerDialogue's `handle` (the same body, with their
/// own NPC id for the trade).
pub fn leather_handle<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    button: i32,
    npc: i32,
) -> Result<bool> {
    if this.stage() == 0 {
        after_check(host, this, |host, this| {
            let o = ["Can I buy some leather?", "Leather is rather weak stuff."];
            options(host, this, &o)?;
            this.set_stage(20);
            Ok(())
        })?;
        return Ok(true);
    }
    if !trade_stage(host, this, button, npc)? {
        leather_stage(host, this, button)?;
    }
    Ok(true)
}
