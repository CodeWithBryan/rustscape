//! DeathPlateauInteractionListener
//! (content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateauInteractionListener.kt)
//! and the two DialogueFiles it opens, DeathPlateauDoorDialogueFile and
//! IOUNoteDialogueFile: a listener port (docs/content-porting.md, "The
//! listener kit") of Death Plateau's doors and items.
//!
//! - Harold's door (3747 "open"): from the three tiles in front of it, the
//!   knock (the door file's door 1: "Come on in!", then through the door at
//!   2906, 3543, 1); from anywhere else, straight through.
//! - Tenzing's doors (3745 "open"): the first door (2823, 3555) knocks
//!   (door 2: "No milk today!" before stage 20, let in at stage 20, through
//!   from 21), the chicken pen (2820, 3558) is private property before stage
//!   25 (door 3); any other is straight through.
//! - The IOU's "read" (3103): at stages 15 and 16 the combination found on
//!   its back (the IOU taken, the combination given, stage 16), then the
//!   combination read through InteractionListeners.run.
//! - The combination's "read" (3102): the scroll on interface 222.
//! - A stone ball on a stone mechanism (3676, 3677): the ball laid on the
//!   plate as a ground item; with all five in the combination's order at
//!   stage 16, the equipment room door unlocks (stage 19).
//! - The large door (3743 "open"): through past stage 16, else locked.
//!
//! Checked against fixtures/death-plateau-interaction-listener
//! (docs/death-plateau.md), with SecretWayLocation (super::secret_way_location).
use super::files::{
    self as f, player_of, send_dialogue, send_item_dialogue, set_stage_of, stage_of,
};
use crate::world::{
    content::{
        self, ApiContainer, ItemArg,
        listener::{self as l, Listener, ListenerHost, Node, On, Use},
    },
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Result,
    },
    dialogue_dsl::{Dialogue, api},
};

/// The scanned class name.
pub const CLASS: &str =
    "content.region.asgarnia.burthorpe.quest.deathplateau.DeathPlateauInteractionListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "death-plateau-interaction-listener",
    live: true,
};

/// `Scenery.DOOR_3747`, Harold's door.
pub const HAROLD_DOOR: i32 = 3747;
/// `Scenery.DOOR_3745`, Tenzing's doors.
pub const TENZING_DOOR: i32 = 3745;
/// `Scenery.LARGE_DOOR_3743`, the equipment room.
pub const LARGE_DOOR: i32 = 3743;
/// `Items.IOU_3103`.
pub const IOU: i32 = 3103;
/// `Items.COMBINATION_3102`.
pub const COMBINATION: i32 = 3102;
/// `stoneBalls`: red, blue, yellow, purple, green.
pub const STONE_BALLS: [i32; 5] = [3109, 3110, 3111, 3112, 3113];
/// `stoneMechanisms`: the four outer plates, the two inner ones.
pub const STONE_MECHANISMS: [i32; 2] = [3676, 3677];
/// The order the check reads: each ball and the plate it must lie on.
pub const ORDER: [(i32, [i32; 3]); 5] = [
    (3109, [2894, 3563, 0]),
    (3110, [2894, 3562, 0]),
    (3111, [2895, 3562, 0]),
    (3112, [2895, 3563, 0]),
    (3113, [2895, 3564, 0]),
];
/// `combinationScroll.joinToString("<br>")`.
pub const SCROLL: &str = "Red is North of Blue. Yellow is South of Purple.<br>Green is North of Purple. Blue is West of<br>Yellow. Purple is East of Red.";
/// `NPCs.HAROLD_1078`.
const HAROLD: i32 = 1078;
/// `NPCs.TENZING_1071`.
const TENZING: i32 = 1071;

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on(
        host,
        CLASS,
        HAROLD_DOOR,
        l::SCENERY,
        &["open"],
        On::new("defineListeners$1", harold_door::<H>),
    )?;
    l::on(
        host,
        CLASS,
        TENZING_DOOR,
        l::SCENERY,
        &["open"],
        On::new("defineListeners$2", tenzing_door::<H>),
    )?;
    l::on(
        host,
        CLASS,
        IOU,
        l::ITEM,
        &["read"],
        On::new("defineListeners$3", read_iou::<H>),
    )?;
    l::on(
        host,
        CLASS,
        COMBINATION,
        l::ITEM,
        &["read"],
        On::new("defineListeners$4", read_combination::<H>),
    )?;
    l::on_use_with_ids(
        host,
        CLASS,
        l::SCENERY,
        &STONE_BALLS,
        &STONE_MECHANISMS,
        Use::new("defineListeners$5", stone_ball::<H>),
    )?;
    l::on(
        host,
        CLASS,
        LARGE_DOOR,
        l::SCENERY,
        &["open"],
        On::new("defineListeners$6", large_door::<H>),
    )?;
    Ok(())
}

/// `openDialogue(player, file)`.
fn open_file<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    body: impl FileBody<H>,
) -> Result<()> {
    api::open_dialogue(host, player, &Dialogue::File(File::new(body)), &[])
}

/// Harold's door: `when (player.location)`.
fn harold_door<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let at = host.player_location(player)?;
    let front = [[2906, 3543, 1], [2905, 3543, 1], [2907, 3543, 1]];
    if at.is_some_and(|at| front.contains(&at)) {
        open_file(host, player, DoorFile(1))?;
    } else {
        let door = node.as_scenery()?.clone();
        host.handle_autowalk_door(player, Some(&door))?;
    }
    Ok(true)
}

/// Tenzing's doors: `when (node.location)`.
fn tenzing_door<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    node: &Node<H>,
) -> Result<bool> {
    let door = node.as_scenery()?.clone();
    match host.scenery_location(&door)? {
        [2823, 3555, 0] => open_file(host, player, DoorFile(2))?,
        [2820, 3558, 0] => open_file(host, player, DoorFile(3))?,
        _ => {
            host.handle_autowalk_door(player, Some(&door))?;
        }
    }
    Ok(true)
}

/// The IOU read.
fn read_iou<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    open_file(host, player, IouFile)?;
    Ok(true)
}

/// The combination read: interface 222 and the scroll's text on child 5.
fn read_combination<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    _: &Node<H>,
) -> Result<bool> {
    content::Services::api_open_interface(host, player, 222)?;
    // setInterfaceText: player.packetDispatch.sendString(text, 222, 5).
    let dispatch = d::Host::dispatch(host, player)?;
    d::Host::send_string(host, dispatch, Some(d::text(SCROLL)), 222, 5)?;
    Ok(true)
}

/// A stone ball on a mechanism: laid on its plate, then the order check.
fn stone_ball<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    with: &Node<H>,
) -> Result<bool> {
    let ball = used.as_item()?.clone();
    let mechanism = with.as_scenery()?.clone();
    if content::Services::api_remove_item(
        host,
        player,
        ItemArg::Item(&ball),
        ApiContainer::Inventory,
    )? {
        // produceGroundItem(player, stoneBall.id, 1, stoneMechanism.location).
        let id = d::Host::item_id(host, &ball)?;
        let at = host.scenery_location(&mechanism)?;
        let item = crate::world::dialogue_dsl::Host::new_item_amount(host, id, 1)?;
        ListenerHost::ground_create(host, Some(player), &item, at)?;
    }
    let mut ordered = true;
    for (id, at) in ORDER {
        if !host.ground_item_exists(id, at, Some(player))? {
            ordered = false;
            break;
        }
    }
    if ordered && stage_of(host, player)? == 16 {
        content::Services::api_send_message(host, player, "The equipment room door has unlocked.")?;
        set_stage_of(host, player, 19)?;
    }
    Ok(true)
}

/// The large door: through past stage 16.
fn large_door<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    if stage_of(host, player)? > 16 {
        let door = node.as_scenery()?.clone();
        host.handle_autowalk_door(player, Some(&door))?;
    } else {
        content::Services::api_send_message(host, player, "The door is locked.")?;
    }
    Ok(true)
}

/// `end()`, then `handleAutowalkDoor(player, getScenery(x, y, z))`.
fn through<H: ListenerHost>(host: &mut H, this: &File<H>, at: [i32; 3]) -> Result<()> {
    this.end(host)?;
    let p = this.player().ok_or(d::Error::Null)?;
    let door = host.get_scenery(at)?;
    host.handle_autowalk_door(&p, door.as_ref())?;
    Ok(())
}

/// `DeathPlateauDoorDialogueFile(door)`: 1 Harold's, 2 Tenzing's, 3 the
/// chicken pen.
pub struct DoorFile(pub i32);
impl DoorFile {
    fn harold<H: ListenerHost>(&self, host: &mut H, this: &File<H>, stage: i32) -> Result<()> {
        match stage {
            0 => {
                send_dialogue(host, &player_of(this)?, "You knock on the door.")?;
                f::next(host, this)
            }
            1 => {
                f::npcl(host, this, F::Friendly, "Come on in!")?;
                f::next(host, this)
            }
            2 => through(host, this, [2906, 3543, 1]),
            _ => Ok(()),
        }
    }
    fn tenzing<H: ListenerHost>(&self, host: &mut H, this: &File<H>, stage: i32) -> Result<()> {
        let p = player_of(this)?;
        match stage_of(host, &p)? {
            0..=19 => match stage {
                0 => {
                    send_dialogue(host, &p, "You knock on the door.")?;
                    f::next(host, this)
                }
                1 => {
                    f::npcl(host, this, F::Friendly, "No milk today! Thank you!")?;
                    f::goto(host, this, END_DIALOGUE)
                }
                _ => Ok(()),
            },
            20 => match stage {
                0 => {
                    send_dialogue(host, &p, "You knock on the door.")?;
                    f::next(host, this)
                }
                1 => {
                    f::npcl(host, this, F::Friendly, "No milk today! Thank you!")?;
                    f::next(host, this)
                }
                2 => {
                    let m = "I'm not the milkman, I need your help!";
                    f::playerl(host, this, F::Friendly, m)?;
                    f::next(host, this)
                }
                3 => {
                    let m = "Oh...OK. You'd better come in then.";
                    f::npcl(host, this, F::Friendly, m)?;
                    f::next(host, this)
                }
                4 => through(host, this, [2823, 3555, 0]),
                _ => Ok(()),
            },
            21..=100 => through(host, this, [2823, 3555, 0]),
            _ => Ok(()),
        }
    }
    fn pen<H: ListenerHost>(&self, host: &mut H, this: &File<H>, stage: i32) -> Result<()> {
        let p = player_of(this)?;
        match stage_of(host, &p)? {
            0..=24 => {
                if stage == 0 {
                    let m = "Where do you think you're going? This is private property!";
                    f::npcl(host, this, F::Friendly, m)?;
                    f::goto(host, this, END_DIALOGUE)?;
                }
                Ok(())
            }
            25..=100 => through(host, this, [2820, 3558, 0]),
            _ => Ok(()),
        }
    }
}
impl<H: ListenerHost> FileBody<H> for DoorFile {
    fn class_name(&self) -> &str {
        "DeathPlateauDoorDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        // `npc = NPC(...)`, then `when (stage)` reads the stage.
        let npc = match self.0 {
            1 => HAROLD,
            2 | 3 => TENZING,
            _ => return Ok(()),
        };
        let npc = crate::world::dialogue_dsl::Host::new_npc(host, npc)?;
        this.set_npc(Some(npc));
        let stage = this.stage(host)?;
        match self.0 {
            1 => self.harold(host, this, stage),
            2 => self.tenzing(host, this, stage),
            _ => self.pen(host, this, stage),
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `IOUNoteDialogueFile`.
pub struct IouFile;
impl<H: ListenerHost> FileBody<H> for IouFile {
    fn class_name(&self) -> &str {
        "IOUNoteDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = player_of(this)?;
        if !matches!(stage_of(host, &p)?, 15 | 16) {
            return Ok(());
        }
        match this.stage(host)? {
            0 => {
                let m = "The IOU says that Harold owes me some money.";
                f::player(host, this, F::Neutral, &[m])?;
                f::next(host, this)?;
            }
            1 => {
                f::player(host, this, F::ExtremelyShocked, &["Wait just a minute!"])?;
                f::next(host, this)?;
            }
            2 => {
                let m = "The IOU is written on the back of the combination! The stupid guard had it in his back pocket all the time!";
                f::playerl(host, this, F::ExtremelyShocked, m)?;
                f::next(host, this)?;
            }
            3 => {
                let removed = content::Services::api_remove_item(
                    host,
                    &p,
                    ItemArg::Id(IOU),
                    ApiContainer::Inventory,
                )?;
                if removed {
                    f::give(host, &p, COMBINATION, 1)?;
                    set_stage_of(host, &p, 16)?;
                    send_item_dialogue(host, &p, COMBINATION, "You have found the combination!")?;
                    f::next(host, this)?;
                }
            }
            4 => {
                this.end(host)?;
                f::goto(host, this, END_DIALOGUE)?;
                let item = f::new_item(host, COMBINATION, None)?;
                host.run_item_listener(COMBINATION, "read", &p, &item)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
