//! `MTAListeners.kt`: `MTAListeners` (the maze guardian's "talk-to" and its
//! destination) and `MTASpellListeners` (the Alchemists' Playground's low
//! and high alchemy on the arena's five items).
//!
//! The alchemy runs through `SpellListeners.run` as a standard-book
//! listener ([`crate::world::spells::modern::Listener::MtaAlchemy`]) over
//! the spell listener host; the playground's statics it reads (each item's
//! shuffled cost and the free convert) are that host's `mta_alch_cost` and
//! `mta_free_convert`.
//! Checked by the `mta-` cases of fixtures/modern-spells
//! (oracle/modern-spells).
use super::alchemist::{self, Item};
use crate::world::spells::modern::{
    self as m, Animation, Graphics, Host, ItemNode, Result, add_xp, remove_runes, requires,
    set_delay,
};

pub const CLASS: &str = "content.minigame.mta.MTAListeners";
pub const SPELL_CLASS: &str = "content.minigame.mta.MTASpellListeners";

/// `MTA_ALCH_ITEMS`: every `AlchemistItem`'s item, in ordinal order.
pub const ALCH_ITEMS: [i32; 5] = [6893, 6894, 6895, 6896, 6897];

/// The maze guardian's registrations: `on(MAZE_GUARDIAN_3102, NPC,
/// "talk-to")` and `setDest(NPC, [3102], "talk-to")`.
pub const MAZE_OPTION: &str = "talk-to";

/// The listener's animations and graphics (`Graphics(id, 5)`).
const LOW_ALCH_ANIM: Animation = Animation {
    id: 712,
    priority: "MID",
};
const LOW_ALCH_GFX: Graphics = Graphics {
    id: 112,
    height: 5,
    delay: 0,
};
const HIGH_ALCH_ANIM: Animation = Animation {
    id: 713,
    priority: "MID",
};
const HIGH_ALCH_GFX: Graphics = Graphics {
    id: 113,
    height: 5,
    delay: 0,
};
/// `Sounds.HIGH_ALCHEMY_97` (both bodies play it).
const SOUND: i32 = 97;
const FIRE: i32 = 554;
const NATURE: i32 = 561;

/// The two `onCast` bodies (`high`: HIGH_ALCHEMY's).
pub fn alchemy<H: Host>(h: &mut H, item: Option<ItemNode>, high: bool) -> Result<()> {
    let Some(item) = item else {
        return Ok(());
    };
    let (level, fire, anim, gfx, xp) = if high {
        (55, 5, HIGH_ALCH_ANIM, HIGH_ALCH_GFX, 65.0)
    } else {
        (21, 3, LOW_ALCH_ANIM, LOW_ALCH_GFX, 31.0)
    };
    requires(h, level, &[])?;
    let Some(alch) = Item::for_item(item.id) else {
        return Ok(());
    };
    let cost = h.mta_alch_cost(alch)?;
    let free = h.mta_free_convert()? == Some(alch);
    if h.inventory_amount(alchemist::COINS)?.wrapping_add(cost) > 10000 {
        h.send_dialogue_lines(&["Warning: You can't deposit more than 12000 coins at a time."])?;
    }
    if cost > 1 && !h.has_space_for(alchemist::COINS, cost)? {
        return h.packet_message("Not enough space in your inventory!");
    }
    if !free {
        requires(h, level, &[(FIRE, fire), (NATURE, 1)])?;
    }
    h.lock(3)?;
    h.visualize(anim, gfx)?;
    if h.inventory_remove(&[(item.id, 1)])? {
        h.play_audio(SOUND, 0, 1, 8)?;
        if cost != 0 {
            h.inventory_add(alchemist::COINS, cost)?;
        }
    }
    h.viewed_tab(m::MAGIC_TAB)?;
    add_xp(h, xp)?;
    set_delay(h, 3)?;
    remove_runes(h)
}

/// The maze guardian's world call: `dialogueInterpreter.open(node.id,
/// node)`.
pub trait MazeHost {
    fn open_dialogue(&mut self, id: i32, npc: i32) -> Result<()>;
}

/// `on(MAZE_GUARDIAN_3102, NPC, "talk-to")`'s handler: always true.
pub fn maze_talk<H: MazeHost>(h: &mut H, npc: i32) -> Result<bool> {
    h.open_dialogue(npc, npc)?;
    Ok(true)
}

/// `setDest`'s handler: the tile beyond the guardian, as the plugin's
/// `getDestination` ([`super::destination`]).
pub fn maze_destination(player: super::Loc, guardian: super::Loc) -> super::Loc {
    super::transform(guardian, super::direction(player, guardian), -1)
}
