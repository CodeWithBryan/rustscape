//! The Fremennik Trials' Seer's house (content/region/fremennik/rellekka/
//! quest/thefremenniktrials/SeersHouseListeners.kt and
//! SeerLockInterfaceListener.kt): the doors, ladders and trapdoors, the
//! searches, the bucket, jug and vase puzzle, the mural's disks, the heads'
//! `BullHeadDialogue` and `UnicornHeadDialogue`, the west door's
//! `DoorRiddleDialogue` and its combination lock (interface 298).
//!
//! The bodies are over [`World`] (super::trials_listeners); checked against
//! fixtures/fremennik-trials (docs/fremennik-trials.md).

use super::trials_listeners::{
    Arg, Attr, Cont, Error, File, FileKind, Lambda, Listen, Node, Registration, Result,
    SEER_LOCK_CLASS, SEERS_CLASS, Scen, Type, World, add_item, attr_bool, attr_int, count_vote,
    in_inventory, remove_item,
};

pub const WEST_DOOR: i32 = 4165;
pub const EAST_DOOR: i32 = 4166;
pub const WEST_LADDER: i32 = 4163;
pub const EAST_LADDER: i32 = 4164;
pub const TAP: i32 = 4176;
pub const COOKING_RANGE: i32 = 4172;
pub const DRAIN: i32 = 4175;
pub const CUPBOARD: i32 = 4178;
pub const BALANCE_CHEST: i32 = 4170;
pub const UNICORN_HEAD: i32 = 4181;
pub const SOUTH_BOXES: i32 = 4183;
pub const CHEST: [i32; 2] = [4167, 4168];
pub const SOUTH_CRATES: i32 = 4186;
pub const EAST_CRATES: i32 = 4185;
pub const FROZEN_TABLE: i32 = 4169;
pub const BOOKCASE: i32 = 4171;
pub const BULLS_HEAD: i32 = 4182;
pub const MURAL: i32 = 4179;

pub const OLD_RED_DISK: i32 = 9947;
pub const WOODEN_DISK: i32 = 3744;
pub const RED_HERRING: i32 = 3742;
pub const BLUE_THREAD: i32 = 3719;
pub const PICK: i32 = 3720;
pub const SHIP_TOY: i32 = 3721;
pub const MAGNET: i32 = 3718;
pub const RED_GOOP: i32 = 3746;
pub const RED_DISK: i32 = 3743;
pub const VASE_LID: i32 = 3737;
pub const VASE: i32 = 3734;
pub const FULL_VASE: i32 = 3735;
pub const FROZEN_VASE: i32 = 3736;
pub const SEALED_EMPTY_VASE: i32 = 3738;
pub const SEALED_FULL_VASE: i32 = 3739;
pub const FROZEN_KEY: i32 = 3741;
pub const SEERS_KEY: i32 = 3745;
pub const EMPTY_BUCKET: i32 = 3727;
pub const ONE_FIFTH_BUCKET: i32 = 3726;
pub const TWO_FIFTH_BUCKET: i32 = 3725;
pub const THREE_FIFTH_BUCKET: i32 = 3724;
pub const FOUR_FIFTH_BUCKET: i32 = 3723;
pub const FULL_BUCKET: i32 = 3722;
pub const FROZEN_BUCKET: i32 = 3728;
pub const EMPTY_JUG: i32 = 3732;
pub const ONE_THIRD_JUG: i32 = 3731;
pub const TWO_THIRD_JUG: i32 = 3730;
pub const FULL_JUG: i32 = 3729;
pub const FROZEN_JUG: i32 = 3733;
pub const JUGS: [i32; 4] = [EMPTY_JUG, ONE_THIRD_JUG, TWO_THIRD_JUG, FULL_JUG];
pub const BUCKETS: [i32; 6] = [
    EMPTY_BUCKET,
    ONE_FIFTH_BUCKET,
    TWO_FIFTH_BUCKET,
    THREE_FIFTH_BUCKET,
    FOUR_FIFTH_BUCKET,
    FULL_BUCKET,
];
pub const DISKS: [i32; 2] = [OLD_RED_DISK, RED_DISK];
/// Peer the Seer.
pub const PEER: i32 = 1288;
/// The combination lock.
pub const LOCK_INTERFACE: i32 = 298;
/// Sounds.FRY_2577.
pub const FRY: i32 = 2577;
/// The trapdoors the constructor reads (`getScenery(...)!!`).
pub const WEST_TRAPDOOR_AT: [i32; 3] = [2631, 3663, 2];
pub const EAST_TRAPDOOR_AT: [i32; 3] = [2636, 3663, 2];

/// The interface listener's lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IfaceLambda {
    Open,
    Close,
    Button,
}
impl IfaceLambda {
    pub fn label(self) -> String {
        let n = match self {
            Self::Open => 1,
            Self::Close => 2,
            Self::Button => 3,
        };
        format!("SeerLockInterfaceListener$defineInterfaceListeners${n}")
    }
}

/// The interface registrations (`onOpen`, `onClose`, `on`).
pub trait ListenIface {
    fn listen_iface(&mut self, class: &'static str, iface: i32, lambda: IfaceLambda) -> Result<()>;
}

/// SeersHouseListeners' construction (its two trapdoors read) and
/// `defineListeners`.
pub fn define_seers<W: World + ?Sized>(w: &mut W) -> Result<()> {
    let west = w.get_scenery(WEST_TRAPDOOR_AT)?.ok_or(Error::Null)?;
    let east = w.get_scenery(EAST_TRAPDOOR_AT)?;
    define_seers_with(w, Some(west), east)
}

/// [`define_seers`] once its trapdoors are read (`getScenery` of each, in
/// order: a missing one fails as the constructor's `!!`, before the next is
/// read).
pub fn define_seers_with<W: Listen + ?Sized>(
    w: &mut W,
    west: Option<Scen>,
    east: Option<Scen>,
) -> Result<()> {
    let west = west.ok_or(Error::Null)?[0];
    let east = east.ok_or(Error::Null)?[0];
    for (k, r) in registrations(west, east).into_iter().enumerate() {
        let r = match r {
            R::On(ids, ty, option) => Registration::On {
                ids,
                ty,
                options: option,
                lambda: Lambda::Seers(k as u8 + 1),
            },
            R::Use(ty, used, with) => Registration::UseWith {
                ty,
                used,
                with,
                lambda: Lambda::Seers(k as u8 + 1),
            },
        };
        w.listen(SEERS_CLASS, r)?;
    }
    Ok(())
}

enum R {
    On(Vec<i32>, Type, &'static [&'static str]),
    Use(Type, Vec<i32>, Vec<i32>),
}

/// The registrations in source order (lambda `k + 1`).
fn registrations(west: i32, east: i32) -> Vec<R> {
    use Type::{Item, Scenery};
    let on = |id: &[i32], ty, o| R::On(id.to_vec(), ty, o);
    let us = |ty, used: &[i32], with: &[i32]| R::Use(ty, used.to_vec(), with.to_vec());
    vec![
        on(&[WEST_DOOR], Scenery, &["open"]),
        on(&[WEST_LADDER], Scenery, &["Climb-up"]),
        on(&[west], Scenery, &["Climb-down"]),
        on(&[west], Scenery, &["Close"]),
        on(&[west], Scenery, &["Open"]),
        on(&[east], Scenery, &["Open"]),
        on(&[east], Scenery, &["Close"]),
        on(&[east], Scenery, &["Climb-down"]),
        on(&[EAST_LADDER], Scenery, &["Climb-Up"]),
        on(&[CUPBOARD], Scenery, &["Search"]),
        on(&[BALANCE_CHEST], Scenery, &["Open"]),
        on(&[BOOKCASE], Scenery, &["Search"]),
        on(&[SOUTH_BOXES], Scenery, &["Search"]),
        on(&CHEST, Scenery, &["Open"]),
        on(&CHEST, Scenery, &["Close"]),
        on(&CHEST, Scenery, &["Search"]),
        on(&[EAST_CRATES], Scenery, &["Search"]),
        on(&[SOUTH_CRATES], Scenery, &["Search"]),
        on(&[BULLS_HEAD], Scenery, &["Study"]),
        on(&[UNICORN_HEAD], Scenery, &["Study"]),
        us(Scenery, &[RED_HERRING], &[COOKING_RANGE]),
        us(Item, &[RED_GOOP], &[WOODEN_DISK]),
        on(&[MURAL], Scenery, &["Study"]),
        us(Scenery, &BUCKETS, &[TAP]),
        us(Scenery, &JUGS, &[TAP]),
        us(Scenery, &BUCKETS, &[DRAIN]),
        us(Scenery, &JUGS, &[DRAIN]),
        us(Scenery, &[FOUR_FIFTH_BUCKET], &[BALANCE_CHEST]),
        us(Scenery, &DISKS, &[MURAL]),
        us(Scenery, &BUCKETS, &[BALANCE_CHEST]),
        us(Scenery, &JUGS, &[BALANCE_CHEST]),
        us(Scenery, &BUCKETS, &[FROZEN_TABLE]),
        us(Scenery, &JUGS, &[FROZEN_TABLE]),
        us(Item, &BUCKETS, &JUGS),
        us(Item, &JUGS, &BUCKETS),
        on(&[VASE], Item, &["Shake"]),
        us(Item, &[PICK], &[VASE]),
        us(Item, &[MAGNET], &[VASE]),
        us(Scenery, &[VASE], &[TAP]),
        us(Item, &[FULL_JUG], &[VASE]),
        on(&[FULL_VASE], Item, &["Shake"]),
        us(Item, &[VASE], &[VASE_LID]),
        us(Item, &[FULL_VASE], &[VASE_LID]),
        on(&[SEALED_EMPTY_VASE], Item, &["Remove-lid"]),
        on(&[SEALED_FULL_VASE], Item, &["Remove-lid"]),
        us(Scenery, &[FULL_VASE], &[FROZEN_TABLE]),
        us(Scenery, &[SEALED_FULL_VASE], &[FROZEN_TABLE]),
        us(Scenery, &[FROZEN_BUCKET], &[COOKING_RANGE]),
        us(Scenery, &[FROZEN_JUG], &[COOKING_RANGE]),
        us(Scenery, &[FROZEN_VASE], &[COOKING_RANGE]),
        us(Scenery, &[FROZEN_KEY], &[COOKING_RANGE]),
        on(&[EAST_DOOR], Scenery, &["Open"]),
    ]
}

/// SeerLockInterfaceListener's `defineInterfaceListeners`.
pub fn define_seer_lock<W: ListenIface + ?Sized>(w: &mut W) -> Result<()> {
    for l in [IfaceLambda::Open, IfaceLambda::Close, IfaceLambda::Button] {
        w.listen_iface(SEER_LOCK_CLASS, LOCK_INTERFACE, l)?;
    }
    Ok(())
}

/// `player.animate(Animation(883, Animator.Priority.HIGH))`.
fn reach<W: World + ?Sized>(w: &mut W) -> Result<()> {
    let p = w.player();
    w.animate(&p, 883, "HIGH")
}

/// A search: the message, then the item found unless one is held.
fn search<W: World + ?Sized>(w: &mut W, what: &str, item: i32, found: &str) -> Result<()> {
    w.message(&format!("You search the {what}..."))?;
    if in_inventory(w, item)? {
        w.message("You find nothing of interest.")
    } else {
        add_item(w, item)?;
        w.message(found)
    }
}

/// `removeItem(a); addItem(b); sendMessage(text)`.
fn swap<W: World + ?Sized>(w: &mut W, from: i32, to: i32, text: &str) -> Result<()> {
    remove_item(w, from)?;
    add_item(w, to)?;
    w.message(text)
}

/// A frozen item on the range.
fn thaw<W: World + ?Sized>(w: &mut W, from: i32, to: i32, text: &str) -> Result<()> {
    reach(w)?;
    w.audio(FRY, 0, 1)?;
    swap(w, from, to, text)
}

/// A seer's `on` lambda `(player, node)`.
pub fn on<W: World + ?Sized>(w: &mut W, lambda: Lambda, node: &Node<W::E>) -> Result<bool> {
    let Lambda::Seers(k) = lambda else {
        return Err(Error::Binding(format!("{lambda:?} is not a seer's lambda")));
    };
    let p = w.player();
    match k {
        1 => west_door(w, node)?,
        2 => w.climb(828, [2631, 3664, 2])?,
        3 => {
            let x = w.location(&p)?[0];
            if x < 2634 {
                w.climb(828, [2631, 3664, 0])?;
            } else if x > 2634 {
                w.climb(828, [2636, 3664, 0])?;
            }
        }
        4 | 7 => {
            let s = node.scenery()?;
            w.replace_scenery(s, 4174)?;
        }
        5 | 6 => {
            let s = node.scenery()?;
            w.replace_scenery(s, 4173)?;
        }
        8 => {
            if w.location(&p)?[0] > 2634 {
                w.climb(828, [2636, 3664, 0])?;
            }
        }
        9 => w.climb(828, [2636, 3664, 2])?,
        10 => search(
            w,
            "cupboard",
            EMPTY_BUCKET,
            "You find a bucket with a number five painted on it.",
        )?,
        11 => w.send_dialogue(
            "This chest is securely locked shut. There is some kind of balance attached to the lock, and a number four is painted just above it.",
        )?,
        12 => search(
            w,
            "bookcase",
            RED_HERRING,
            "Hidden behind some old books, you find a red herring.",
        )?,
        13 => search(w, "boxes", BLUE_THREAD, "You find some thread hidden inside.")?,
        14 => {
            let s = node.scenery()?;
            w.replace_scenery(s, 4168)?;
        }
        15 => {
            let s = node.scenery()?;
            w.replace_scenery(s, 4167)?;
        }
        16 => search(
            w,
            "chest",
            EMPTY_JUG,
            "You find a jug with a number three painted on it",
        )?,
        17 => search(w, "crates", PICK, "You find a small pick hidden inside.")?,
        18 => search(w, "crates", SHIP_TOY, "You findd a toy ship hidden inside")?,
        19 => w.open_file(FileKind::BullHead, &[])?,
        20 => w.open_file(FileKind::UnicornHead, &[])?,
        23 => w.message("The mural feels like something is missing.")?,
        36 => w.send_dialogue(
            "You shake the strangely shaped Vase. From the sound of it there is something metallic inside, but the neck of th vase is too narrow for it to come out.",
        )?,
        41 => w.send_dialogue(
            "You shake the strangely shaped vase. The water inside it sloshes a little. Some spills out of the neck of the vase.",
        )?,
        44 | 45 => {
            remove_item(w, if k == 44 { SEALED_EMPTY_VASE } else { SEALED_FULL_VASE })?;
            add_item(w, VASE)?;
            add_item(w, VASE_LID)?;
            w.message("You unscrew the lid from the vase.")?;
        }
        52 => {
            if in_inventory(w, SEERS_KEY)? {
                w.set_attribute(&p, "/save:housepuzzlesolved", Attr::Bool(true))?;
                w.clear_container(Cont::Inventory)?;
                let s = node.scenery()?;
                w.autowalk_door(s)?;
                w.set_attribute(&p, "/save:fremtrials:peer-vote", Attr::Bool(true))?;
                count_vote(w, &p, "fremtrials:votes", "/save:fremtrials:votes")?;
                w.send_npc_dialogue(
                    PEER,
                    "Incredible! To have solved my puzzle so quickly! I have no choice but to vote in your favour!",
                    super::trials_listeners::expr::NEUTRAL,
                    false,
                )?;
            } else {
                w.message("This door is locked tightly shut.")?;
            }
        }
        _ => return Err(Error::Binding(format!("seer's lambda {k} is a use-with lambda"))),
    }
    Ok(true)
}

/// The west door.
fn west_door<W: World + ?Sized>(w: &mut W, node: &Node<W::E>) -> Result<()> {
    let p = w.player();
    if !attr_bool(w, &p, "PeerStarted")? {
        w.send_dialogue("You should probably talk to the owner of this home.")?;
    }
    if w.quest_stage()? > 0 && attr_bool(w, &p, "fremtrials:peer-vote")? {
        w.send_dialogue("I don't need to go through that again.")?;
        return Ok(());
    }
    if attr_int(w, &p, "PeerRiddle", 5)? < 5 {
        // DoorRiddleDialogue(player) reads its riddle at construction.
        let riddle = attr_int(w, &p, "PeerRiddle", 0)?;
        let at = node.location(w)?.ok_or(Error::Null)?;
        w.open_file(
            FileKind::DoorRiddle {
                riddle: usize::try_from(riddle).ok().filter(|r| *r < 4).unwrap_or(0),
                init: true,
            },
            &[Arg::Scenery([WEST_DOOR, at[0], at[1], at[2]])],
        )?;
    } else if attr_bool(w, &p, "riddlesolved")? {
        let inside = w.location(&p)? == [2631, 3666, 0];
        if inside {
            w.autowalk_door(node.scenery()?)?;
            w.clear_container(Cont::Inventory)?;
        } else if w.stacks(Cont::Inventory)?.is_empty() && w.stacks(Cont::Equipment)?.is_empty() {
            w.autowalk_door(node.scenery()?)?;
        } else {
            let peer = w.find_npc(PEER)?.ok_or(Error::Null)?;
            w.close_dialogue()?;
            w.open_id(PEER, &[Arg::Entity(peer)])?;
        }
    }
    Ok(())
}

/// The bucket into jug pourings: (bucket, jug) → (bucket, jug, message);
/// removes the two, then adds the two in this order.
const BUCKET_INTO_JUG: [(i32, i32, i32, i32, &str); 15] = {
    const E: &str = "You empty the bucket into the jug";
    const B: &str = "You fill the jug to the brim.";
    [
        (ONE_FIFTH_BUCKET, EMPTY_JUG, EMPTY_BUCKET, ONE_THIRD_JUG, E),
        (
            ONE_FIFTH_BUCKET,
            ONE_THIRD_JUG,
            EMPTY_BUCKET,
            TWO_THIRD_JUG,
            E,
        ),
        (ONE_FIFTH_BUCKET, TWO_THIRD_JUG, EMPTY_BUCKET, FULL_JUG, B),
        (TWO_FIFTH_BUCKET, EMPTY_JUG, EMPTY_BUCKET, TWO_THIRD_JUG, E),
        (TWO_FIFTH_BUCKET, ONE_THIRD_JUG, EMPTY_BUCKET, FULL_JUG, B),
        (
            TWO_FIFTH_BUCKET,
            TWO_THIRD_JUG,
            ONE_FIFTH_BUCKET,
            FULL_JUG,
            B,
        ),
        (THREE_FIFTH_BUCKET, EMPTY_JUG, EMPTY_BUCKET, FULL_JUG, B),
        (
            THREE_FIFTH_BUCKET,
            ONE_THIRD_JUG,
            ONE_FIFTH_BUCKET,
            FULL_JUG,
            B,
        ),
        (
            THREE_FIFTH_BUCKET,
            TWO_THIRD_JUG,
            TWO_FIFTH_BUCKET,
            FULL_JUG,
            B,
        ),
        (FOUR_FIFTH_BUCKET, EMPTY_JUG, ONE_FIFTH_BUCKET, FULL_JUG, B),
        (
            FOUR_FIFTH_BUCKET,
            ONE_THIRD_JUG,
            TWO_FIFTH_BUCKET,
            FULL_JUG,
            B,
        ),
        (
            FOUR_FIFTH_BUCKET,
            TWO_THIRD_JUG,
            THREE_FIFTH_BUCKET,
            FULL_JUG,
            B,
        ),
        (FULL_BUCKET, EMPTY_JUG, TWO_FIFTH_BUCKET, FULL_JUG, B),
        (FULL_BUCKET, ONE_THIRD_JUG, THREE_FIFTH_BUCKET, FULL_JUG, B),
        (FULL_BUCKET, TWO_THIRD_JUG, FOUR_FIFTH_BUCKET, FULL_JUG, B),
    ]
};

/// The jug into bucket pourings: (jug, bucket) → (first added, second
/// added, message); removes the jug, then the bucket.
const JUG_INTO_BUCKET: [(i32, i32, i32, i32, &str); 15] = {
    const E: &str = "You empty the jug into the bucket.";
    const B: &str = "You fill the bucket to the brim.";
    [
        (ONE_THIRD_JUG, EMPTY_BUCKET, EMPTY_JUG, ONE_FIFTH_BUCKET, E),
        (
            ONE_THIRD_JUG,
            ONE_FIFTH_BUCKET,
            EMPTY_JUG,
            TWO_FIFTH_BUCKET,
            E,
        ),
        (
            ONE_THIRD_JUG,
            TWO_FIFTH_BUCKET,
            EMPTY_JUG,
            THREE_FIFTH_BUCKET,
            E,
        ),
        (
            ONE_THIRD_JUG,
            THREE_FIFTH_BUCKET,
            EMPTY_JUG,
            FOUR_FIFTH_BUCKET,
            E,
        ),
        (ONE_THIRD_JUG, FOUR_FIFTH_BUCKET, EMPTY_JUG, FULL_BUCKET, B),
        (TWO_THIRD_JUG, EMPTY_BUCKET, TWO_FIFTH_BUCKET, EMPTY_JUG, E),
        (
            TWO_THIRD_JUG,
            ONE_FIFTH_BUCKET,
            THREE_FIFTH_BUCKET,
            EMPTY_JUG,
            E,
        ),
        (
            TWO_THIRD_JUG,
            TWO_FIFTH_BUCKET,
            FOUR_FIFTH_BUCKET,
            EMPTY_JUG,
            E,
        ),
        (TWO_THIRD_JUG, THREE_FIFTH_BUCKET, FULL_BUCKET, EMPTY_JUG, B),
        (
            TWO_THIRD_JUG,
            FOUR_FIFTH_BUCKET,
            FULL_BUCKET,
            ONE_THIRD_JUG,
            B,
        ),
        (FULL_JUG, EMPTY_BUCKET, THREE_FIFTH_BUCKET, EMPTY_JUG, E),
        (FULL_JUG, ONE_FIFTH_BUCKET, FOUR_FIFTH_BUCKET, EMPTY_JUG, E),
        (FULL_JUG, TWO_FIFTH_BUCKET, FULL_BUCKET, EMPTY_JUG, B),
        (FULL_JUG, THREE_FIFTH_BUCKET, FULL_BUCKET, ONE_THIRD_JUG, B),
        (FULL_JUG, FOUR_FIFTH_BUCKET, FULL_BUCKET, TWO_THIRD_JUG, B),
    ]
};

/// A seer's `onUseWith` lambda `(player, used, with)`.
pub fn use_with<W: World + ?Sized>(
    w: &mut W,
    lambda: Lambda,
    used: &Node<W::E>,
    with: &Node<W::E>,
) -> Result<bool> {
    let Lambda::Seers(k) = lambda else {
        return Err(Error::Binding(format!("{lambda:?} is not a seer's lambda")));
    };
    let p = w.player();
    match k {
        21 => {
            reach(w)?;
            w.audio(FRY, 0, 1)?;
            remove_item(w, RED_HERRING)?;
            add_item(w, RED_GOOP)?;
            w.send_dialogue(
                "As you cook the herring on the stove, the colouring on it peels off separately as a red sticky goop...",
            )?;
        }
        22 => {
            remove_item(w, WOODEN_DISK)?;
            remove_item(w, RED_GOOP)?;
            add_item(w, RED_DISK)?;
            w.message("You coat the wooden coin with the sticky red goop.")?;
        }
        24 => match used.id(w)? {
            FULL_BUCKET => w.message("The bucket is already full!")?,
            b @ (EMPTY_BUCKET | ONE_FIFTH_BUCKET | TWO_FIFTH_BUCKET | THREE_FIFTH_BUCKET
            | FOUR_FIFTH_BUCKET) => swap(w, b, FULL_BUCKET, "You fill the bucket from the tap.")?,
            _ => w.message("FUCKFUCKFUCKFUCK")?,
        },
        25 => match used.id(w)? {
            FULL_JUG => w.message("The jug is already full!")?,
            j @ (EMPTY_JUG | ONE_THIRD_JUG | TWO_THIRD_JUG) => {
                swap(w, j, FULL_JUG, "You fill the jug from the tap.")?
            }
            _ => {}
        },
        26 => match used.id(w)? {
            EMPTY_BUCKET => w.message("The bucket is already empty!")?,
            b @ (ONE_FIFTH_BUCKET | TWO_FIFTH_BUCKET | THREE_FIFTH_BUCKET | FOUR_FIFTH_BUCKET
            | FULL_BUCKET) => swap(w, b, EMPTY_BUCKET, "You empty the bucket down the drain.")?,
            _ => {}
        },
        27 => match used.id(w)? {
            EMPTY_JUG => w.message("The jug is already empty!")?,
            j @ (ONE_THIRD_JUG | TWO_THIRD_JUG | FULL_JUG) => {
                swap(w, j, EMPTY_JUG, "You empty the jug down the drain.")?
            }
            _ => {}
        },
        28 => {
            remove_item(w, FOUR_FIFTH_BUCKET)?;
            add_item(w, VASE)?;
            w.message("You place the bucket on the scale.")?;
            w.message("It is a perfect counterweight and balances precisely.")?;
            w.message("You take a strange looking vase out of the chest.")?;
        }
        29 => {
            let (disk, mine, other) = match used.id(w)? {
                RED_DISK => (RED_DISK, "reddiskplaced", "olddiskplaced"),
                OLD_RED_DISK => (OLD_RED_DISK, "olddiskplaced", "reddiskplaced"),
                _ => return Ok(true),
            };
            if attr_bool(w, &p, other)? {
                remove_item(w, disk)?;
                add_item(w, VASE_LID)?;
                w.send_dialogue(
                    "You put the red disk into the empty hole on the mural. It is a perfect fit! The centre of the mural appears to have become loose.",
                )?;
            } else if attr_bool(w, &p, mine)? {
                w.message("You already have a disk in that spot")?;
            } else {
                remove_item(w, disk)?;
                w.message("You put the red disk into the empty hold on the mural.")?;
                w.message("It's a perfect fit!")?;
                w.set_attribute(&p, mine, Attr::Bool(true))?;
            }
        }
        30 => {
            let b = used.id(w)?;
            if BUCKETS.contains(&b) {
                reach(w)?;
                w.message("You place the bucket on the scale")?;
                match b {
                    FOUR_FIFTH_BUCKET => {
                        w.message("It is a perfect counterweight and balances precisely.")?;
                        w.message("You take a strange looking vase out of the chest.")?;
                        add_item(w, VASE)?;
                    }
                    FULL_BUCKET => w.message("It is too heavy to balance it properly")?,
                    _ => w.message("It is too light to balance it properly")?,
                }
            }
        }
        31 => {
            if JUGS.contains(&used.id(w)?) {
                reach(w)?;
                w.message("You place the jug on the scale")?;
                w.message("It is too light to balance it properly")?;
            }
        }
        32 => match used.id(w)? {
            EMPTY_BUCKET => w.message("Your empty bucket gets very cold on the icy table.")?,
            FULL_BUCKET => {
                reach(w)?;
                swap(
                    w,
                    FULL_BUCKET,
                    FROZEN_BUCKET,
                    "They icy table immediately freezes the water in your bucket.",
                )?;
            }
            _ => {}
        },
        33 => match used.id(w)? {
            EMPTY_JUG => w.message("Your empty jug gets very cold on the icy table.")?,
            FULL_JUG => {
                reach(w)?;
                swap(
                    w,
                    FULL_JUG,
                    FROZEN_JUG,
                    "The icy table immediately freezes the water in your jug.",
                )?;
            }
            _ => {}
        },
        34 => {
            let (b, j) = (used.id(w)?, with.id(w)?);
            if b == EMPTY_BUCKET || !BUCKETS.contains(&b) {
                return Ok(true);
            }
            if j == FULL_JUG {
                w.message("The jug is already full!")?;
            } else if let Some(&(_, _, nb, nj, text)) =
                BUCKET_INTO_JUG.iter().find(|r| r.0 == b && r.1 == j)
            {
                remove_item(w, b)?;
                remove_item(w, j)?;
                add_item(w, nb)?;
                add_item(w, nj)?;
                w.message(text)?;
            }
        }
        35 => {
            let (j, b) = (used.id(w)?, with.id(w)?);
            if j == EMPTY_JUG || !JUGS.contains(&j) {
                return Ok(true);
            }
            if b == FULL_BUCKET {
                w.message("The bucket is already full!")?;
            } else if let Some(&(_, _, first, second, text)) =
                JUG_INTO_BUCKET.iter().find(|r| r.0 == j && r.1 == b)
            {
                remove_item(w, j)?;
                remove_item(w, b)?;
                add_item(w, first)?;
                add_item(w, second)?;
                w.message(text)?;
            }
        }
        37 => w.message("The pick wouldn't be strong enough to break the vase open.")?,
        38 => {
            w.message("You use the magnet on the vase. The metallic object inside moves.")?;
            w.message("The neck of the vase is too thin for thee object to come out of the vase.")?;
        }
        39 => swap(
            w,
            VASE,
            FULL_VASE,
            "You fill the strange looking vase with water.",
        )?,
        40 => {
            remove_item(w, FULL_JUG)?;
            remove_item(w, VASE)?;
            add_item(w, EMPTY_JUG)?;
            add_item(w, FULL_VASE)?;
            w.message("You fill the vase with water.")?;
        }
        42 | 43 => {
            let (vase, sealed) = if k == 42 {
                (VASE, SEALED_EMPTY_VASE)
            } else {
                (FULL_VASE, SEALED_FULL_VASE)
            };
            remove_item(w, vase)?;
            remove_item(w, VASE_LID)?;
            add_item(w, sealed)?;
            w.message("You screw the lid on tightly.")?;
        }
        46 => {
            reach(w)?;
            swap(
                w,
                FULL_VASE,
                FROZEN_VASE,
                "The icy table immediately freezes the water in your vase.",
            )?;
        }
        47 => {
            reach(w)?;
            swap(
                w,
                SEALED_FULL_VASE,
                FROZEN_KEY,
                "The water expands as it freezes, and shatters the vase.",
            )?;
            w.message("You are left with a key encased in ice.")?;
        }
        48 => thaw(
            w,
            FROZEN_BUCKET,
            EMPTY_BUCKET,
            "You place the frozen bucket on the range. The ice turns to steam.",
        )?,
        49 => thaw(
            w,
            FROZEN_JUG,
            EMPTY_JUG,
            "You place the frozen jug on the range. The ice turns to steam.",
        )?,
        50 => thaw(
            w,
            FROZEN_VASE,
            VASE,
            "You place the frozen vase on the range. The ice turns into steam.",
        )?,
        51 => thaw(
            w,
            FROZEN_KEY,
            SEERS_KEY,
            "The heat of the range melts the ice around the key.",
        )?,
        _ => return Err(Error::Binding(format!("seer's lambda {k} is an on lambda"))),
    }
    Ok(true)
}

/// The seer's dialogue files' `handle(componentID, buttonID)`.
pub fn file<W: World + ?Sized>(w: &mut W, f: &mut File, button: i32) -> Result<()> {
    match &mut f.kind {
        FileKind::BullHead => head(
            w,
            &mut f.stage,
            WOODEN_DISK,
            "You notice there is something unusual about the right eye of this bulls' head...",
            "It is not an eye at all, but some kind of disk made of wood. You take it from the head",
        ),
        FileKind::UnicornHead => head(
            w,
            &mut f.stage,
            OLD_RED_DISK,
            "You notice there is something unusual about the left eye of this unicorn head...",
            "It is not an eye at all, but some kind of redd coloured disk. You take it from the head",
        ),
        FileKind::DoorRiddle { riddle, init } => {
            let riddle = *riddle;
            if *init {
                f.stage = 1;
                *init = false;
            }
            door_riddle(w, &mut f.stage, riddle, button)
        }
        FileKind::CouncilWorker { .. } => Err(Error::Binding(
            "CouncilWorkerFTDialogue is trials_listeners::file's".into(),
        )),
    }
}

/// BullHeadDialogue and UnicornHeadDialogue.
fn head<W: World + ?Sized>(
    w: &mut W,
    stage: &mut i32,
    disk: i32,
    first: &str,
    second: &str,
) -> Result<()> {
    match *stage {
        0 => {
            w.send_dialogue(first)?;
            *stage = if w.amount(Cont::Inventory, disk)? >= 1 {
                10
            } else {
                1
            };
        }
        1 => {
            w.send_dialogue(second)?;
            add_item(w, disk)?;
            *stage = 1000;
        }
        10 => {
            w.message("It's unusual because you've already taken it!")?;
            *stage = 1000;
        }
        1000 => w.close_dialogue()?,
        _ => {}
    }
    Ok(())
}

/// DoorRiddleDialogue's riddles.
pub const RIDDLES: [&[&str]; 4] = [
    &[
        "My first is in the well, but not at sea.",
        "My second in 'I', but not in 'me'.",
        "My third is in flies, but insects not found.",
        "My last is in earth, but not in the ground.",
        "My whole when stolen from you, caused you death.",
        "What am I?",
    ],
    &[
        "My first is in mage, but not in wizard.",
        "My second in goblin, and also in lizard.",
        "My third is in night, but not in the day.",
        "My last is in fields, but not in the hay.",
        "My whole is the most powerful tool you will ever possess.",
        "What am I?",
    ],
    &[
        "My first is in water, and also in tea.",
        "My second in fish, but not in the sea.",
        "My third in mountains, but not underground.",
        "My last is in strike, but not in pound.",
        "My whole crushes mountains, drains rivers, and destroys civilisations.",
        "All that live fear my passing.",
        "What am I?",
    ],
    &[
        "My first is in wizard, but not in a mage.",
        "My second in jail, but not in a cage.",
        "My third is in anger, but not in a rage.",
        "My last in a drawing, but not on a page.",
        "My whole helps to make bread, let birds fly and boats sail.",
        "What am I?",
    ],
];

fn door_riddle<W: World + ?Sized>(
    w: &mut W,
    stage: &mut i32,
    riddle: usize,
    button: i32,
) -> Result<()> {
    let r = RIDDLES[riddle];
    match *stage {
        1 => {
            w.send_dialogue(
                "There is a combination lock on this door. Above the lock you can see that there is a metal plaque with a riddle on it.",
            )?;
            *stage = 5;
        }
        5 => {
            w.options(
                "Select an Option",
                &["Read the riddle", "Solve the riddle", "Forget it"],
            )?;
            *stage = 10;
        }
        10 => match button {
            1 => {
                w.dialogue_lines(&r[..4])?;
                *stage = 20;
            }
            2 => {
                w.open_interface(LOCK_INTERFACE)?;
                w.close_dialogue()?;
            }
            3 => w.close_dialogue()?,
            _ => {}
        },
        15 => {
            w.dialogue_lines(&r[..4])?;
            *stage = 20;
        }
        20 => {
            w.dialogue_lines(&r[4..])?;
            *stage = 1000;
        }
        1000 => w.close_dialogue()?,
        _ => {}
    }
    Ok(())
}

/// The lock's letters.
const LETTERS: [&str; 26] = [
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S",
    "T", "U", "V", "W", "X", "Y", "Z",
];
const LETTER_KEYS: [&str; 4] = [
    "riddle-letter-one",
    "riddle-letter-two",
    "riddle-letter-three",
    "riddle-letter-four",
];
/// The answers by `PeerRiddle`.
const ANSWERS: [&str; 4] = ["LIFE", "MIND", "TIME", "WIND"];

/// The lock's `onOpen`.
pub fn lock_open<W: World + ?Sized>(w: &mut W) -> Result<bool> {
    for v in 618..=621 {
        w.varc(v, 0)?;
    }
    w.iface_settings(0, 2, LOCK_INTERFACE, 0, 1)?;
    let p = w.player();
    for key in LETTER_KEYS {
        w.set_attribute(&p, key, Attr::Int(0))?;
    }
    Ok(true)
}

/// The lock's `onClose`: `remove` is `removeAttribute(player, key)` (the
/// live world runs it inside the interface manager's close).
pub fn lock_close(remove: &mut dyn FnMut(&str) -> Result<()>) -> Result<bool> {
    for key in LETTER_KEYS {
        remove(key)?;
    }
    Ok(true)
}

/// The lock's `on(298)` with a button.
pub fn lock_button<W: World + ?Sized>(w: &mut W, button: i32) -> Result<bool> {
    let p = w.player();
    // (letter, forward) by button.
    let turn = match button {
        39 => Some((0, false)),
        40 => Some((0, true)),
        35 => Some((1, false)),
        36 => Some((1, true)),
        31 => Some((2, false)),
        32 => Some((2, true)),
        27 => Some((3, false)),
        28 => Some((3, true)),
        _ => None,
    };
    if let Some((k, forward)) = turn {
        let key = LETTER_KEYS[k];
        let (edge, wrap, step) = if forward { (25, 0, 1) } else { (0, 25, -1) };
        if attr_int(w, &p, key, 0)? == edge {
            w.set_attribute(&p, key, Attr::Int(wrap))?;
        } else {
            w.increment_attribute(&p, key, step)?;
        }
    } else if button == 1 {
        let mut word = String::new();
        for key in LETTER_KEYS {
            let n = attr_int(w, &p, key, 0)?;
            word.push_str(
                LETTERS
                    .get(usize::try_from(n).map_err(|_| Error::Index)?)
                    .ok_or(Error::Index)?,
            );
        }
        let riddle = attr_int(w, &p, "PeerRiddle", 0)?;
        if let Some(answer) = usize::try_from(riddle).ok().and_then(|r| ANSWERS.get(r)) {
            if word == *answer {
                w.message("You have solved the riddle!")?;
                w.remove_attribute(&p, "PeerRiddle")?;
                w.set_attribute(&p, "/save:riddlesolved", Attr::Bool(true))?;
            } else {
                w.message("You have failed to solve the riddle.")?;
            }
            w.close_interface()?;
        }
    }
    Ok(true)
}
