//! `PriestInPerilOptionPlugin`
//! (content/region/misthalin/quest/priestinperil/PriestInPerilOptionPlugin.java):
//! Priest in Peril's scenery and NPC options. `newInstance` stores the
//! handler under its options in 21 scenery definitions and the temple dog's
//! (7711) "option:attack"; `handle` runs the option on the node: the seven
//! monuments' study screen and take-from impact, the temple's locked doors
//! (each opened by `handleDoor` past its stage), the knock that opens
//! DoorPerilDialogue with the door, Drezel's talk-through, the trapdoor and
//! ladders, the holy barrier (passable once the quest is complete), the
//! well, the coffin and the dog.
//!
//! Checked against fixtures/door-peril-dialogue (oracle/door-peril-dialogue
//! compiles it unchanged with DoorPerilDialogue and the PriestInPeril quest
//! class; docs/priest-in-peril.md). Quest calls are the quest framework's
//! (`rune_mysteries::Host::rune_quest`); the rest is [`Host`] and the
//! dialogue services, with no defaults.
use std::sync::Arc;

use crate::world::{
    content::{
        self, SceneryRef,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        minigame::elnock_inquisitor_dialogue::Host as Components,
        misthalin::{
            priest_in_peril::PRIEST_IN_PERIL, priest_in_peril_use_listener::Host as NpcCreate,
        },
    },
    dialogue::{self as d, Arg, Entity, Error, NodeHandle, Result, text},
    dialogue_dsl as dsl,
};

/// The scanned class name.
pub const CLASS: &str = "content.region.misthalin.quest.priestinperil.PriestInPerilOptionPlugin";
/// `getClass().getSimpleName()`.
pub const SIMPLE_NAME: &str = "PriestInPerilOptionPlugin";
/// The temple's guard dog (`NPCDefinition.forId(7711)`).
pub const DOG: i32 = 7711;
/// DoorPerilDialogue's key, which the knock opens with the door.
pub const DOOR_DIALOGUE: i32 = 54584;
/// `NPCs.DREZEL_7690`, whom the talk-through opens.
pub const DREZEL: i32 = 7690;

/// The scenery handler puts of `newInstance`, in order (30575's
/// "climb-up" is put twice, as the original does). The dog's
/// "option:attack" comes between 3443's and 30571's.
pub const SCENERY_KEYS: [(i32, &str); 29] = [
    (3444, "option:open"),
    (3445, "option:open"),
    (30707, "option:open"),
    (30707, "option:knock-at"),
    (30708, "option:open"),
    (30708, "option:knock-at"),
    (30575, "option:climb-up"),
    (30575, "option:climb-up"),
    (30728, "option:open"),
    (3463, "option:open"),
    (3463, "option:talk-through"),
    (3485, "option:search"),
    (3496, "option:study"),
    (3496, "option:take-from"),
    (3498, "option:study"),
    (3498, "option:take-from"),
    (3495, "option:study"),
    (3495, "option:take-from"),
    (3497, "option:study"),
    (3497, "option:take-from"),
    (3494, "option:study"),
    (3494, "option:take-from"),
    (3499, "option:study"),
    (3499, "option:take-from"),
    (3493, "option:study"),
    (3493, "option:take-from"),
    (3443, "option:pass-through"),
    (30573, "option:open"),
    // NPCDefinition.forId(7711) "option:attack" here.
    (30571, "option:open"),
];
/// How many [`SCENERY_KEYS`] come before the dog's put.
const BEFORE_DOG: usize = 28;

/// What the handler reaches that no shared service answers. The recording
/// host (oracle/content-kit/hosts.rs) records each as the quest kit's
/// stand-ins do; the live world (world/live/ported/priest_in_peril_option_plugin.rs)
/// answers each.
pub trait Host: content::Services {
    /// `SceneryDefinition.forId(id).getHandlers().put(key, handler)` of the
    /// `class`'s handler object.
    fn put_scenery_option_handler(&mut self, id: i32, key: &str, class: &'static str)
    -> Result<()>;
    /// ContentAPI `handleDoor(player, door)`: DoorActionHandler.handleDoor.
    fn pip_handle_door(&mut self, player: &NodeHandle, door: &SceneryRef) -> Result<()>;
    /// `player.getProperties().setTeleportLocation(Location.create(x, y, z))`.
    fn pip_teleport(&mut self, player: &NodeHandle, at: [i32; 3]) -> Result<()>;
    /// `player.getImpactHandler().handleImpact(player, hit, CombatStyle.MELEE)`.
    fn pip_melee_impact(&mut self, player: &NodeHandle, hit: i32) -> Result<()>;
    /// `player.getProperties().getCombatPulse().attack(npc)`.
    fn pip_combat_attack(&mut self, player: &NodeHandle, npc: &Self::Npc) -> Result<()>;
    /// `player.getProperties().getCombatPulse().stop()`.
    fn pip_combat_stop(&mut self, player: &NodeHandle) -> Result<()>;
    /// `player.getGameAttributes().getAttribute(key, default)` as an int
    /// (DrezelMonumentDialogue's essence count; another stored type fails
    /// the cast).
    fn pip_game_attribute_int(
        &mut self,
        player: &NodeHandle,
        key: &str,
        default: i32,
    ) -> Result<i32>;
    /// `player.getGameAttributes().setAttribute(key, value)` of an int (a
    /// "/save:" key is stored without the prefix, and saved).
    fn pip_game_set_attribute_int(
        &mut self,
        player: &NodeHandle,
        key: &str,
        value: i32,
    ) -> Result<()>;
    /// `player.getSavedData().getQuestData().isTalkedDrezel()`.
    fn pip_talked_drezel(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `player.getSavedData().getQuestData().setTalkedDrezel(value)`.
    fn pip_set_talked_drezel(&mut self, player: &NodeHandle, value: bool) -> Result<()>;
    /// `NPCDefinition.forId(id).setName(name)` (DrezelDialogue).
    fn pip_npc_definition_set_name(&mut self, id: i32, name: &str) -> Result<()>;
    /// `player.getGameAttributes().getAttribute(key, default)` as a boolean
    /// (another stored type fails the cast).
    fn pip_game_attribute_bool(
        &mut self,
        player: &NodeHandle,
        key: &str,
        default: bool,
    ) -> Result<bool>;
}

/// The scenery node an option runs on: its id and location, as the scenery
/// object carries them ([`SceneryRef`]), passed to DoorPerilDialogue as an
/// [`Arg::Object`] named "Scenery".
pub fn scenery_arg<H: d::Host>(door: SceneryRef) -> Arg<H> {
    Arg::Object("Scenery", Arc::new(door))
}

/// `newInstance(arg)`: the scenery puts, the dog's, then the last scenery's.
pub fn new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    for (id, key) in &SCENERY_KEYS[..BEFORE_DOG] {
        Host::put_scenery_option_handler(host, *id, key, CLASS)?;
    }
    host.put_npc_option_handler(DOG, "option:attack", CLASS)?;
    for (id, key) in &SCENERY_KEYS[BEFORE_DOG..] {
        Host::put_scenery_option_handler(host, *id, key, CLASS)?;
    }
    Ok(())
}

fn message<H: content::Host>(host: &mut H, player: &NodeHandle, line: &str) -> Result<()> {
    let dispatch = d::Host::dispatch(host, player)?;
    dsl::Host::dispatch_message(host, dispatch, text(line))
}

/// `player.getDialogueInterpreter().sendDialogues(player, null, lines...)`.
fn think<H: content::Host>(host: &mut H, player: &NodeHandle, lines: &[&str]) -> Result<()> {
    let interpreter = d::Host::interpreter(host, player)?.ok_or(Error::Null)?;
    let entity = Entity::Player(player.clone());
    let lines = content::java_plugin::lines(lines);
    interpreter.send_dialogues_for(host, Some(&entity), -1, &lines)?;
    Ok(())
}

/// The quest's stage (`quest.getStage(player)`; a null quest fails).
fn stage<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<i32> {
    quest_value(host, player, PRIEST_IN_PERIL, QuestCall::Stage)
}

/// A monument's study: the golden item while its attribute is unset, the
/// plain one after, the zoom and angle, and its line.
struct Monument {
    id: i32,
    key: &'static str,
    golden: i32,
    plain: i32,
    zoom: i32,
    yaw: i32,
    line: &'static str,
}
const MONUMENTS: [Monument; 7] = [
    Monument {
        id: 3496,
        key: "priest_in_peril:hammer",
        golden: 2949,
        plain: 2347,
        zoom: 512,
        yaw: 128,
        line: "Saradomin is the hammer that crushes evil everywhere.",
    },
    Monument {
        id: 3498,
        key: "priest_in_peril:needle",
        golden: 2951,
        plain: 1733,
        zoom: 512,
        yaw: 128,
        line: "Saradomin is the needle that binds our lives together.",
    },
    Monument {
        id: 3495,
        key: "priest_in_peril:pot",
        golden: 2948,
        plain: 1931,
        zoom: 512,
        yaw: 128,
        line: "Saradomin is the vessel that keeps our lives from harm.",
    },
    Monument {
        id: 3497,
        key: "priest_in_peril:feather",
        golden: 2950,
        plain: 314,
        zoom: 512,
        yaw: 128,
        line: "Saradomin is the delicate touch that brushes us with love.",
    },
    Monument {
        id: 3494,
        key: "priest_in_peril:candle",
        golden: 2947,
        plain: 36,
        zoom: 512,
        yaw: 256,
        line: "Saradomin is the light that shines throughout our lives.",
    },
    Monument {
        id: 3499,
        key: "priest_in_peril:key",
        golden: 2945,
        plain: 2944,
        zoom: 512,
        yaw: 256,
        line: "Saradomin is the key that unlocks the mysteries of life.",
    },
    Monument {
        id: 3493,
        key: "priest_in_peril:tinderbox",
        golden: 2946,
        plain: 590,
        zoom: 320,
        yaw: 256,
        line: "Saradomin is the spark that lights the fire in our hearts.",
    },
];

/// The "study" option: the screen (272), the monument's item and angle, and
/// its line in child 17 (an empty line for a scenery that is no monument).
fn study<H: content::Host>(host: &mut H, player: &NodeHandle, id: i32) -> Result<()> {
    Components::open_component(host, player, 272)?;
    let mut line = "";
    for m in MONUMENTS.iter().filter(|m| m.id == id) {
        let item = if !Host::pip_game_attribute_bool(host, player, m.key, false)? {
            m.golden
        } else {
            m.plain
        };
        let dispatch = d::Host::dispatch(host, player)?;
        dsl::Host::send_item_zoom_on_interface(host, dispatch, item, m.zoom, 272, 4)?;
        let dispatch = d::Host::dispatch(host, player)?;
        d::Host::send_angle_on_interface(host, dispatch, 272, 4, m.zoom, m.yaw, 0)?;
        line = m.line;
    }
    let dispatch = d::Host::dispatch(host, player)?;
    d::Host::send_string(host, dispatch, Some(text(line)), 272, 17)
}

/// The option on a node: the option's switch, then the id's.
fn run<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    id: i32,
    option: &str,
    scenery: Option<&SceneryRef>,
    npc: Option<&H::Npc>,
) -> Result<bool> {
    match option {
        "study" => study(host, player, id)?,
        "take-from" => {
            Host::pip_melee_impact(host, player, 2)?;
            message(
                host,
                player,
                "A holy power prevents you stealing from the monument!",
            )?;
        }
        _ => {}
    }
    let door = || scenery.ok_or(Error::Cast);
    match id {
        3444 => {
            if stage(host, player)? <= 13 {
                think(
                    host,
                    player,
                    &[
                        "Hmmm... from the looks of things, it seems as though",
                        "somebody has been trying to force this door open. It's",
                        "still securely locked however.",
                    ],
                )?;
                return Ok(true);
            }
            Host::pip_handle_door(host, player, door()?)?;
        }
        30573 => {
            Host::pip_teleport(host, player, [3440, 9887, 0])?;
            message(host, player, "You cilmb down through the trap door...")?;
        }
        3443 => {
            if quest_value(
                host,
                player,
                PRIEST_IN_PERIL,
                QuestCall::RepositoryIsComplete,
            )? == 0
            {
                message(
                    host,
                    player,
                    "A magic force prevents you from passing through.",
                )?;
            } else {
                Host::pip_teleport(host, player, [3425, 3485, 0])?;
                message(host, player, "You pass through the holy barrier.")?;
            }
        }
        3485 => {
            let interpreter = d::Host::interpreter(host, player)?.ok_or(Error::Null)?;
            let lines = content::java_plugin::lines(&[
                "You look down the well and see the filthy polluted water of the river",
                "Salve moving slowly along.",
            ]);
            interpreter.send_dialogue(host, Some(&lines))?;
        }
        3463 => match option {
            "open" => {
                if stage(host, player)? < 15 {
                    message(host, player, "The door is securely locked shut.")?;
                } else {
                    Host::pip_handle_door(host, player, door()?)?;
                }
            }
            "talk-through" => {
                let interpreter = d::Host::interpreter(host, player)?.ok_or(Error::Null)?;
                let at = dsl::Host::location(host, player)?;
                let drezel = NpcCreate::pip_npc_create(host, DREZEL, at)?;
                interpreter.open(host, DREZEL, &[Arg::Npc(drezel)])?;
            }
            _ => {}
        },
        30728 => think(
            host,
            player,
            &[
                "It sounds like there's something alive inside it. I don't",
                "think it would be a very good idea to open it...",
            ],
        )?,
        3445 => {
            if stage(host, player)? < 17 {
                message(host, player, "The door is locked shut.")?;
            } else {
                Host::pip_handle_door(host, player, door()?)?;
            }
        }
        30707 | 30708 => match option {
            "open" => {
                if stage(host, player)? > 12 {
                    Host::pip_handle_door(host, player, door()?)?;
                } else {
                    message(host, player, "This door is securely locked from inside.")?;
                }
            }
            "knock-at" => {
                if matches!(stage(host, player)?, 10 | 12 | 13) {
                    let interpreter = d::Host::interpreter(host, player)?.ok_or(Error::Null)?;
                    interpreter.open(host, DOOR_DIALOGUE, &[scenery_arg(*door()?)])?;
                }
            }
            _ => {}
        },
        30575 => Host::pip_teleport(host, player, [3405, 3506, 0])?,
        DOG => {
            let npc = npc.ok_or(Error::Cast)?;
            if stage(host, player)? == 10 {
                message(host, player, "You have no reason to attack a helpless dog!")?;
                return Ok(true);
            }
            if stage(host, player)? > 10 {
                Host::pip_combat_attack(host, player, npc)?;
            }
            if stage(host, player)? == 12 {
                message(host, player, "You've already killed that dog!")?;
                return Ok(true);
            }
            if stage(host, player)? >= 13 {
                Host::pip_combat_stop(host, player)?;
                message(
                    host,
                    player,
                    "I'd better not make the King mad at me again!",
                )?;
                return Ok(true);
            }
        }
        30571 => Host::pip_teleport(host, player, [3405, 9906, 0])?,
        _ => {}
    }
    Ok(true)
}

/// `handle(player, scenery, option)`: the quest read first (`getQuest`,
/// unrecorded), the scenery's id, then [`run`].
pub fn handle_scenery<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    scenery: &SceneryRef,
    option: &str,
) -> Result<bool> {
    run(host, player, scenery.id, option, Some(scenery), None)
}

/// `handle(player, npc, option)`: `((NPC) node).getId()`, then [`run`].
pub fn handle_npc<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    npc: &H::Npc,
    option: &str,
) -> Result<bool> {
    let id = d::Host::npc_id(host, npc)?;
    run(host, player, id, option, None, Some(npc))
}
