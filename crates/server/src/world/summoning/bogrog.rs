//! Bogrog's pouch swap in Gu'Tanoth: `BogrogPlugin` (the NPC's "swap"
//! option, `openSwap` and its `BogrogDialogue`, 4472) and
//! `BogrogPouchSwapper` (the item select's callback: a pouch's or scroll's
//! value in spirit shards, and the swap). Checked against the unchanged
//! sources by the `bogrog` corpus (docs/summoning.md).
//!
//! Every call outside the two classes is a [`Host`] service; the tables are
//! `super::data`'s `SummoningPouch` and `SummoningScroll`.
use super::data;

/// Bogrog's NPC id: `NPCDefinition.forId(4472)` and `getIds()`.
pub const BOGROG: i32 = 4472;
/// The handler key `newInstance` puts into Bogrog's definition.
pub const OPTION_KEY: &str = "option:swap";
/// The scanned class (`ClassScanner`'s order and the live handler map).
pub const PLUGIN_CLASS: &str = "content.region.kandarin.feldip.gutanoth.handlers.BogrogPlugin";
/// The dialogue `newInstance` defines (`ClassScanner.definePlugin`).
pub const DIALOGUE_CLASS: &str =
    "content.region.kandarin.feldip.gutanoth.handlers.BogrogPlugin$BogrogDialogue";
/// `Skills.SUMMONING`.
pub const SUMMONING: i32 = 23;
/// `BogrogPouchSwapper.SPIRIT_SHARD`.
pub const SPIRIT_SHARD: i32 = 12183;
/// `openSwap`'s item select options.
pub const OPTIONS: [&str; 5] = ["Value", "Swap 1", "Swap 5", "Swap 10", "Swap X"];
/// The dialogue's FacialExpression for Bogrog (`npc.getId() > 8591`:
/// OLD_NORMAL, else FRIENDLY).
pub const FRIENDLY: &str = "FRIENDLY";
pub const OLD_NORMAL: &str = "OLD_NORMAL";

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// NullPointerException.
    Null,
    /// ClassCastException.
    ClassCast,
    /// ArrayIndexOutOfBoundsException.
    Index,
    /// A service's own failure.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// An `Object... args` entry of the dialogue's `open`.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg<N> {
    Npc(N),
    Other,
}

/// An input dialogue's answer (`value as Int`).
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    Int(i32),
    Text(String),
}

/// The world services the two classes call.
pub trait Host {
    type Node: Clone;
    /// `player.getSkills().getStaticLevel(skill)`.
    fn static_level(&mut self, player: &Self::Node, skill: i32) -> Result<i32>;
    /// `player.sendMessage(text)`.
    fn message(&mut self, player: &Self::Node, text: &str) -> Result<()>;
    /// `sendItemSelect(player, options, keepAlive, callback)`; the callback
    /// is [`select`] for this player.
    fn send_item_select(
        &mut self,
        player: &Self::Node,
        options: &[&str],
        keep_alive: bool,
    ) -> Result<()>;
    /// `sendInputDialogue(player, InputType.AMOUNT, prompt, handler)`; the
    /// handler is [`swap_input`] with the item.
    fn send_input_amount(&mut self, player: &Self::Node, prompt: &str, item: i32) -> Result<()>;
    /// `player.inventory.get(slot)`: the item's id, or `None` (an empty or
    /// out-of-range slot).
    fn inventory_get(&mut self, player: &Self::Node, slot: i32) -> Result<Option<i32>>;
    /// `player.inventory.getAmount(id)`.
    fn inventory_amount(&mut self, player: &Self::Node, id: i32) -> Result<i32>;
    /// `player.inventory.remove(Item(id, amount))`.
    fn inventory_remove(&mut self, player: &Self::Node, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.add(Item(id, amount))`.
    fn inventory_add(&mut self, player: &Self::Node, id: i32, amount: i32) -> Result<bool>;
    /// `Item(id).noteChange`: the definition's note id, or the id.
    fn note_change(&mut self, id: i32) -> Result<i32>;
    /// `npc.openShop(player)`.
    fn open_shop(&mut self, npc: &Self::Node, player: &Self::Node) -> Result<()>;
    /// `npc.getId()`.
    fn npc_id(&mut self, npc: &Self::Node) -> Result<i32>;
    /// `interpreter.sendDialogues(npc, expression, messages)`.
    fn npc_dialogue(&mut self, npc: &Self::Node, expression: &str, lines: &[&str]) -> Result<()>;
    /// `interpreter.sendDialogues(id, expression, messages)` (no NPC).
    fn npc_id_dialogue(&mut self, id: i32, expression: &str, lines: &[&str]) -> Result<()>;
    /// `interpreter.sendDialogues(player, null, messages)`.
    fn player_dialogue(&mut self, player: &Self::Node, lines: &[&str]) -> Result<()>;
    /// `interpreter.sendOptions("Select an Option", options)`.
    fn options(&mut self, player: &Self::Node, options: &[&str]) -> Result<()>;
    /// `DialoguePlugin.end()`: `interpreter.close()`.
    fn end(&mut self, player: &Self::Node) -> Result<()>;
    /// `NPCDefinition.forId(id).getHandlers().put(key, this)`.
    fn put_npc_handler(&mut self, npc: i32, key: &str) -> Result<()>;
    /// `ClassScanner.definePlugin(new BogrogDialogue())`.
    fn define_dialogue(&mut self) -> Result<()>;
}

/// `BogrogPlugin.newInstance(arg)`.
pub fn new_instance<H: Host>(h: &mut H) -> Result<()> {
    h.put_npc_handler(BOGROG, OPTION_KEY)?;
    h.define_dialogue()
}

/// `BogrogPlugin.handle(player, node, option)`: always true.
pub fn handle<H: Host>(h: &mut H, player: &H::Node, option: &str) -> Result<bool> {
    if option == "swap" {
        open_swap(h, player)?;
    }
    Ok(true)
}

/// `openSwap(player)`.
pub fn open_swap<H: Host>(h: &mut H, player: &H::Node) -> Result<()> {
    if h.static_level(player, SUMMONING)? < 21 {
        h.message(
            player,
            "You need a Summoning level of at least 21 in order to do that.",
        )?;
        return Ok(());
    }
    h.send_item_select(player, &OPTIONS, true)
}

/// The item select's callback `(slot, index)`:
/// `BogrogPouchSwapper.handle(player, index, slot)`.
pub fn select<H: Host>(h: &mut H, player: &H::Node, slot: i32, index: i32) -> Result<bool> {
    let Some(item) = h.inventory_get(player, slot)? else {
        return Ok(false);
    };
    match index {
        0 => send_value(h, player, item),
        1 => swap(h, player, 1, item),
        2 => swap(h, player, 5, item),
        3 => swap(h, player, 10, item),
        4 => {
            h.send_input_amount(player, "Enter the amount:", item)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// The Swap X input's handler: `swap(player, value as Int, item.id)`.
pub fn swap_input<H: Host>(h: &mut H, player: &H::Node, item: i32, value: &Input) -> Result<()> {
    let Input::Int(amount) = value else {
        return Err(Error::ClassCast);
    };
    swap(h, player, *amount, item).map(|_| ())
}

fn swap<H: Host>(h: &mut H, player: &H::Node, amount: i32, item: i32) -> Result<bool> {
    let mut amt = amount;
    let value = value(h, item)?;
    if value == 0.0 {
        return Ok(false);
    }
    let held = h.inventory_amount(player, item)?;
    if amount > held {
        amt = held;
    }
    h.inventory_remove(player, item, amt)?;
    h.inventory_add(
        player,
        SPIRIT_SHARD,
        (value * f64::from(amt)).floor() as i32,
    )?;
    Ok(true)
}

fn send_value<H: Host>(h: &mut H, player: &H::Node, item: i32) -> Result<bool> {
    let value = value(h, item)?;
    if value == 0.0 {
        return Ok(false);
    }
    h.message(
        player,
        &format!(
            "Bogrog will give you {} shards for that.",
            value.floor() as i32
        ),
    )?;
    Ok(true)
}

/// `getValue(itemID)`: the pouch's last item's amount (its shards) times
/// 0.7, rounded up for a pouch (or its note) and divided by 20 for a
/// scroll; 0 for anything else.
pub fn value<H: Host>(h: &mut H, id: i32) -> Result<f64> {
    let mut pouch = data::pouch(id);
    let mut is_scroll = false;
    if pouch.is_none() {
        pouch = data::pouch(h.note_change(id)?);
    }
    if pouch.is_none() {
        // `?: -1` then `.also { isScroll = true }`, run whatever get answers.
        pouch = data::pouch(data::scroll_for_item(id).map_or(-1, |s| s.items[0]));
        is_scroll = true;
    }
    let Some(pouch) = pouch else {
        return Ok(0.0);
    };
    let shards = f64::from(pouch.items[pouch.items.len() - 1].1) * 0.7;
    Ok(if is_scroll {
        shards / 20.0
    } else {
        shards.ceil()
    })
}

/// `BogrogDialogue.open(args)`: `npc = (NPC) args[0]`, then the greeting.
pub fn dialogue_open<H: Host>(
    h: &mut H,
    d: &mut Dialogue<H::Node>,
    args: &[Arg<H::Node>],
) -> Result<bool> {
    d.npc = match args.first() {
        None => return Err(Error::Index),
        Some(Arg::Other) => return Err(Error::ClassCast),
        Some(Arg::Npc(n)) => Some(n.clone()),
    };
    npc(h, d, &["Hey, yooman, what you wanting?"])?;
    Ok(true)
}

/// `BogrogDialogue.handle(interfaceId, buttonId)`: always true.
pub fn dialogue_handle<H: Host>(h: &mut H, d: &mut Dialogue<H::Node>, button: i32) -> Result<bool> {
    match d.stage {
        0 => {
            h.options(
                &d.player,
                &[
                    "Can I buy some summoning supplies?",
                    "Are you interested in buying pouch pouches or scrolls?",
                ],
            )?;
            d.stage += 1;
        }
        1 => match button {
            1 => {
                h.player_dialogue(&d.player, &["Can I buy some summoning supplies?"])?;
                d.stage = 10;
            }
            2 => {
                h.player_dialogue(
                    &d.player,
                    &["Are you interested in buying pouch pouches or scrolls?"],
                )?;
                d.stage = 20;
            }
            _ => {}
        },
        10 => {
            npc(
                h,
                d,
                &[
                    "Hur, hur, hur! Yooman's gotta buy lotsa stuff if yooman",
                    "wants ta train good!",
                ],
            )?;
            d.stage += 1;
        }
        11 => {
            let npc = d.npc.clone().ok_or(Error::Null)?;
            h.open_shop(&npc, &d.player)?;
            h.end(&d.player)?;
        }
        20 => {
            npc(
                h,
                d,
                &[
                    "Des other ogre's stealin' Bogrog's stock. Gimmie pouches",
                    "and scrolls and yooman gets da shardies.",
                ],
            )?;
            d.stage += 1;
        }
        21 => {
            h.player_dialogue(&d.player, &["Ok."])?;
            d.stage += 1;
        }
        22 => {
            open_swap(h, &d.player)?;
            h.end(&d.player)?;
        }
        _ => {}
    }
    Ok(true)
}

/// `DialoguePlugin.npc(messages)`.
fn npc<H: Host>(h: &mut H, d: &Dialogue<H::Node>, lines: &[&str]) -> Result<()> {
    match &d.npc {
        None => h.npc_id_dialogue(BOGROG, FRIENDLY, lines),
        Some(npc) => {
            let expression = if h.npc_id(npc)? > 8591 {
                OLD_NORMAL
            } else {
                FRIENDLY
            };
            h.npc_dialogue(npc, expression, lines)
        }
    }
}

/// A `BogrogDialogue` instance's fields.
#[derive(Debug, Clone)]
pub struct Dialogue<N> {
    pub player: N,
    pub npc: Option<N>,
    pub stage: i32,
}
impl<N> Dialogue<N> {
    /// `newInstance(player)`.
    pub fn new(player: N) -> Self {
        Self {
            player,
            npc: None,
            stage: 0,
        }
    }
}
