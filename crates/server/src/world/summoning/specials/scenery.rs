//! Three familiar classes whose special is used on scenery: `BeaverNPC`
//! (a forager of logs; Multichop on a tree: the beaver walks beside it and
//! chops logs into the owner's inventory for eleven ticks, and its
//! `startFollowing` does nothing meanwhile), `CompostMoundNPC` (a forager
//! of seeds, immune to poison; Generate Compost fills an empty compost bin
//! for its owner with fifteen potatoes, or pineapples one time in ten, and
//! closes it; its `configureFamiliar` defines `CompostBucketPlugin`, a
//! bucket used on the mound, and `CompostMoundDialogue`) and `HydraNPC`
//! (Regrowth regrows the owner's tree stump in a farming patch).
//!
//! A scenery is a node whose kind is [`NodeKind::Scenery`]; the other
//! classes' `(Entity) special.getNode()` fails on it as on any node that is
//! not an entity.
use super::*;

/// `Skills.WOODCUTTING`, `Skills.FARMING`.
pub const WOODCUTTING: i32 = 8;
pub const FARMING: i32 = 19;

/// `BeaverNPC.ITEMS`.
pub const BEAVER_ITEMS: [i32; 11] = [
    1511, 2862, 1521, 1519, 6333, 10810, 1517, 6332, 12581, 960, 8778,
];
/// `BeaverNPC.TREE_NAMES`.
pub const TREE_NAMES: [&str; 10] = [
    "Tree",
    "Oak",
    "Hollow",
    "Willow",
    "Arctic pine",
    "Eucalyptus",
    "Maple",
    "Yew",
    "Magic",
    "Cursed magic",
];
/// `CompostMoundNPC.ITEMS`; the first is the bucket of compost
/// `CompostBucketPlugin` gives.
pub const COMPOST_ITEMS: [i32; 41] = [
    6032, 6034, 5318, 5319, 5324, 5322, 5320, 5323, 5321, 5305, 5307, 5308, 5306, 5309, 5310, 5311,
    5101, 5102, 5103, 5104, 5105, 5106, 5096, 5097, 5098, 5099, 5100, 5291, 5292, 5293, 5294, 5295,
    12176, 5296, 5298, 5299, 5300, 5301, 5302, 5303, 5304,
];
/// `Items.PINEAPPLE_2114`, `Items.POTATO_1942`.
pub const PINEAPPLE: i32 = 2114;
pub const POTATO: i32 = 1942;
/// The bucket `CompostBucketPlugin` handles.
pub const BUCKET: i32 = 1925;
/// `CompostMoundDialogue`'s class.
pub const COMPOST_DIALOGUE: &str =
    "content.global.skill.summoning.familiar.CompostMoundNPC$CompostMoundDialogue";
/// The compost mound's ids (`getIds()`).
pub const COMPOST_MOUND: [i32; 2] = [6871, 6872];

/// The beaver's int field `multiChop` (a boolean: 1 while chopping).
pub const MULTI_CHOP: &str = "multiChop";

pub(super) fn name(class: Class) -> &'static str {
    match class {
        Class::Beaver => "content.global.skill.summoning.familiar.BeaverNPC",
        Class::CompostMound => "content.global.skill.summoning.familiar.CompostMoundNPC",
        Class::Hydra => "content.global.skill.summoning.familiar.HydraNPC",
        other => unreachable!("{other:?} is not named here"),
    }
}

pub(super) fn construction(class: Class) -> Construction {
    let base = |ticks, pouch_id, special_cost, attack_style, ids: &[i32]| Construction {
        ticks,
        pouch_id,
        special_cost,
        attack_style,
        burden: None,
        boosts: Vec::new(),
        ids: ids.to_vec(),
        poison_immune: false,
        style: Style::Magic,
        forager: None,
        prototype: ids[0],
    };
    let forager = |c: Construction, items: &[i32]| Construction {
        burden: Some(30),
        forager: Some(items.iter().map(|&id| (id, 1)).collect()),
        ..c
    };
    match class {
        // Forager(owner, id, 2700, 12021, 6, ITEMS): STYLE_DEFENSIVE.
        Class::Beaver => Construction {
            boosts: vec![(WOODCUTTING, 2.0)],
            ..forager(
                base(2700, 12021, 6, STYLE_DEFENSIVE, &[6808]),
                &BEAVER_ITEMS,
            )
        },
        Class::CompostMound => Construction {
            poison_immune: true,
            ..forager(
                base(2400, 12091, 12, STYLE_AGGRESSIVE, &COMPOST_MOUND),
                &COMPOST_ITEMS,
            )
        },
        Class::Hydra => base(4900, 12025, 6, STYLE_RANGE_ACCURATE, &[6811, 6812]),
        other => unreachable!("{other:?} is not constructed here"),
    }
}

/// `startFollowing()`'s override: `BeaverNPC` returns while `multiChop`
/// (true when the override ran in place of `Familiar`'s body).
pub fn start_following_override(class: Class, multi_chop: i32) -> bool {
    class == Class::Beaver && multi_chop != 0
}

/// `(Scenery) special.getNode()`: null passes (the next member call
/// throws), any other node fails the cast.
fn scenery<H: Host>(h: &mut H, node: Option<&H::Node>) -> Result<H::Node> {
    match node {
        None => Err(Error::Null),
        Some(n) if h.kind(n) == NodeKind::Scenery => Ok(n.clone()),
        Some(_) => Err(Error::Cast),
    }
}

pub(super) fn special_move<H: Host>(
    h: &mut H,
    class: Class,
    node: Option<&H::Node>,
) -> Result<bool> {
    match class {
        Class::Beaver => multichop(h, node),
        Class::CompostMound => generate_compost(h, node),
        Class::Hydra => {
            // `node instanceof Scenery`, then FarmingPatch.forObject.
            if let Some(n) = node
                && h.kind(n) == NodeKind::Scenery
                && h.farming_patch(n)?
            {
                let owner = h.owner()?;
                h.regrow_patch(&owner, n)?;
                return Ok(true);
            }
            Ok(false)
        }
        other => unreachable!("{other:?}'s special is not here"),
    }
}

/// `BeaverNPC.specialMove` (Multichop).
fn multichop<H: Host>(h: &mut H, node: Option<&H::Node>) -> Result<bool> {
    let object = scenery(h, node)?;
    let owner = h.owner()?;
    let name = h.scenery_name(&object)?;
    if !TREE_NAMES.contains(&name.as_str()) {
        h.message(
            &owner,
            "This scroll only works on naturally growing, oak, willow, arctic pine",
        )?;
        h.message(&owner, "teak, mahogany, maple, yew, and magic trees.")?;
        return Ok(false);
    }
    if h.free_slots(&owner)? == 0 {
        return Ok(false);
    }
    let me = h.this()?;
    let at = h.location(&object)?.ok_or(Error::Null)?;
    let here = h.location(&me)?.ok_or(Error::Null)?;
    if distance(at, here) > 5.0 {
        h.message(
            &owner,
            "The beaver is a little too far from the tree for the scroll to work - stand",
        )?;
        h.message(&owner, "closer.")?;
        return Ok(false);
    }
    // Direction.getLogicalDirection(getLocation(), object.getLocation()),
    // then object.getLocation().transform(dir).
    let (dx, dy) = logical_direction(here, at);
    let beside = [at[0].wrapping_add(dx), at[1].wrapping_add(dy), at[2]];
    h.walk_from(&me, here, beside)?;
    let from = h.location(&owner)?.ok_or(Error::Null)?;
    let ticks = 2 + (distance(from, beside) * 0.5).floor() as i32;
    h.lock(&owner, ticks)?;
    h.set_field(MULTI_CHOP, 1)?;
    h.clear_pulses(&me)?;
    h.submit(
        ticks,
        SpecialPulse::Beaver {
            familiar: me,
            owner,
            object: at,
        },
    )?;
    Ok(true)
}

/// Multichop's first pulse, `Pulse(ticks, owner, this)`: both locked for
/// eleven ticks, the chop animation, then the chopping pulse.
pub(super) fn beaver_pulse<H: Host>(
    h: &mut H,
    familiar: &H::Node,
    owner: &H::Node,
    object: Loc,
) -> Result<bool> {
    h.lock(familiar, 11)?;
    h.lock(owner, 11)?;
    h.face_location(familiar, object)?;
    h.animate(familiar, Anim::mid(7722))?;
    h.submit(
        1,
        SpecialPulse::Multichop {
            familiar: familiar.clone(),
            owner: owner.clone(),
            counter: Counter::default(),
            received: Counter::default(),
        },
    )?;
    Ok(true)
}

/// Multichop's `Pulse(1, owner, BeaverNPC.this)`: from the fourth run a
/// log one time in three; at the eleventh a log unless one came, then the
/// beaver follows again.
pub(super) fn multichop_pulse<H: Host>(
    h: &mut H,
    owner: &H::Node,
    counter: &Counter,
    received: &Counter,
) -> Result<bool> {
    let counter = counter.increment();
    if counter == 11 {
        if received.get() == 0 {
            give_log(h, owner)?;
        }
        h.set_field(MULTI_CHOP, 0)?;
        return Ok(true);
    }
    if counter > 3 && h.random(12)? < 4 {
        give_log(h, owner)?;
        received.set(1);
    }
    Ok(false)
}

/// `owner.getInventory().add(ITEMS[random(ITEMS.length)], owner)`.
fn give_log<H: Host>(h: &mut H, owner: &H::Node) -> Result<()> {
    let log = BEAVER_ITEMS[index(h.random(BEAVER_ITEMS.len() as i32)?, BEAVER_ITEMS.len())?];
    h.inventory_add_or_drop(owner, Item::one(log))?;
    Ok(())
}

/// `CompostMoundNPC.specialMove` (Generate Compost).
fn generate_compost<H: Host>(h: &mut H, node: Option<&H::Node>) -> Result<bool> {
    let object = scenery(h, node)?;
    let owner = h.owner()?;
    if h.scenery_name(&object)? != "Compost Bin" {
        h.message(
            &owner,
            "This scroll can only be used on an empty compost bin.",
        )?;
        return Ok(false);
    }
    // CompostBins.forObject(node), then getBinForPlayer(owner).
    let Some(bin) = h.compost_bin(&owner, &object)? else {
        return Ok(false);
    };
    if bin.finished || bin.full || bin.closed {
        return Ok(false);
    }
    let super_compost = h.random(10)? == 1;
    let me = h.this()?;
    let at = h.location(&object)?.ok_or(Error::Null)?;
    h.face_location(&me, at)?;
    // new Item(id), then setAmount(15).
    let item = Item::new(if super_compost { PINEAPPLE } else { POTATO }, 15);
    h.compost_bin_fill(&owner, &object, item)?;
    h.animate(&me, Anim::mid(7775))?;
    h.graphics(&me, Gfx::of(1424), 0)?;
    Ok(true)
}

/// What `CompostBin`'s getters answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bin {
    pub finished: bool,
    pub full: bool,
    pub closed: bool,
}

/// `CompostBucketPlugin.handle(event)`: an empty bucket (in `slot`) used on
/// the compost mound (`this`, the NPC used with cast to `Familiar`).
pub fn compost_bucket<H: Host>(h: &mut H, player: &H::Node, slot: i32) -> Result<bool> {
    if !h.is_owner(player)? {
        return Ok(true);
    }
    let familiar = h.this()?;
    h.animate(player, Anim::mid(895))?;
    h.animate(&familiar, Anim::mid(7775))?;
    h.inventory_replace(player, Item::one(COMPOST_ITEMS[0]), slot)?;
    h.manual_hit(&familiar, player, 2)?;
    Ok(true)
}

/// The dialogue calls of `CompostMoundDialogue` (a `DialoguePlugin` whose
/// `npc` is never set: `npc(...)` speaks as `getIds()[0]`, 6871).
pub trait Dialogue {
    type Node;
    fn player(&mut self) -> Result<Self::Node>;
    fn options(&mut self, options: &[&str]) -> Result<()>;
    fn npc(&mut self, lines: &[&str]) -> Result<()>;
    fn say(&mut self, lines: &[&str]) -> Result<()>;
    fn end(&mut self) -> Result<()>;
    /// `((Forager) player.getFamiliarManager().getFamiliar()).openInterface()`.
    fn open_forager_interface(&mut self) -> Result<()>;
    fn level(&mut self, player: &Self::Node, skill: i32) -> Result<i32>;
    fn static_level(&mut self, player: &Self::Node, skill: i32) -> Result<i32>;
    fn update_level_by(&mut self, player: &Self::Node, skill: i32, amount: i32) -> Result<()>;
    /// `getPacketDispatch().sendMessage(text)`.
    fn message(&mut self, player: &Self::Node, text: &str) -> Result<()>;
}

/// `CompostMoundDialogue.open(args)`.
pub fn compost_dialogue_open<D: Dialogue>(d: &mut D) -> Result<bool> {
    d.options(&["Chat", "Withdraw", "Farming boost"])?;
    Ok(true)
}

/// `CompostMoundDialogue.handle(interfaceId, buttonId)` at `stage`: the
/// next stage (unchanged when the body leaves it).
pub fn compost_dialogue_handle<D: Dialogue>(d: &mut D, stage: i32, button: i32) -> Result<i32> {
    Ok(match stage {
        0 => match button {
            1 => {
                d.npc(&[
                    "Schlorp, splort, splort, splutter shclorp?",
                    "(What we be doin' 'ere, zur?)",
                ])?;
                10
            }
            2 => {
                d.end()?;
                d.open_forager_interface()?;
                stage
            }
            3 => {
                d.say(&["Can you boost my Farming stat, please?"])?;
                30
            }
            _ => stage,
        },
        10 => {
            d.say(&["Oh, I have a few things to take care of here, is all."])?;
            11
        }
        11 => {
            d.npc(&[
                "Schorp, splutter, splutter. Schlup schorp.",
                "(Aye, right ye are, zur. Oi'll be roight there.)",
            ])?;
            12
        }
        12 => {
            d.end()?;
            stage
        }
        30 => {
            d.npc(&["Schlup glorp sputter!", "(Oi do believe oi can!)"])?;
            31
        }
        31 => {
            let player = d.player()?;
            if d.level(&player, FARMING)? > d.static_level(&player, FARMING)? {
                d.end()?;
                d.message(&player, "Your stat cannot be boosted this way right now.")?;
                return Ok(stage);
            }
            let level = d.static_level(&player, FARMING)?;
            let amount = (1.0 + f64::from(level) * 0.02) as i32;
            d.update_level_by(&player, FARMING, amount)?;
            d.message(&player, "The Compost mound has boosted your Farming stat.")?;
            d.end()?;
            stage
        }
        _ => stage,
    })
}
