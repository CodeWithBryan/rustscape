//! Black Knights' Fortress's two handlers, both defined by
//! BlackKnightsFortress's `newInstance`:
//!
//! - `BKFortressPlugin` (content/region/asgarnia/falador/quest/blackknightsfortress/BKFortressPlugin.java):
//!   the dossier's "read" (9589: taken, a self-destructing message), the
//!   fortress's doors (73 and 74: only from inside; 2337: the guards' door,
//!   the uniform checked from outside; 2338: the meeting room's), the
//!   secret wall (2341), the ladders (17148, 17149, 17160: fixed
//!   destinations, else ClimbActionHandler.climbLadder) and the grill's
//!   "listen-at" (2342: BKListenDialogue two ticks later).
//! - `BKCabbagePlugin` (BKCabbagePlugin.java): a cabbage (1965) or Draynor
//!   Manor's (1967) on the hole (2336) at stage 20.
//!
//! Checked against fixtures/bk-listen-dialogue (oracle/bk-listen-dialogue);
//! docs/black-knights-fortress.md has the scope. The definition puts are
//! PriestInPerilOptionPlugin's services, the doors' walk Wydin's, the climb
//! the manor plugin's, `Repository.findNPC` the goblin generals', the item
//! puts and the use handler Pirate's Treasure's and The Restless Ghost's
//! kind; the rest is this module's [`Host`].
use super::{bk_listen_dialogue::LISTEN, black_knights_fortress::BLACK_KNIGHTS_FORTRESS};
use crate::world::{
    content::{
        self, Actor, Anim, Container, Gfx, SceneryRef,
        draynor::draynor_manor_plugin::Host as Manor,
        goblinvillage::goblin_general_dialogue::Host as Find,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        misthalin::priest_in_peril_option_plugin::Host as Options,
        portsarim::{pirates_treasure_plugin::Host as Items, wydin_dialogue::Host as Wydin},
    },
    dialogue::{self as d, Arg, Entity, Error, FacialExpression, NodeHandle, Result, text},
    dialogue_dsl as dsl,
};

/// BKFortressPlugin's class name and simple name.
pub const CLASS: &str =
    "content.region.asgarnia.falador.quest.blackknightsfortress.BKFortressPlugin";
pub const SIMPLE_NAME: &str = "BKFortressPlugin";
/// BKCabbagePlugin's.
pub const CABBAGE_CLASS: &str =
    "content.region.asgarnia.falador.quest.blackknightsfortress.BKCabbagePlugin";
pub const CABBAGE_SIMPLE_NAME: &str = "BKCabbagePlugin";

/// The dossier.
pub const DOSSIER: i32 = 9589;
/// `newInstance`'s scenery puts, in order (after the dossier's "read").
pub const PUTS: [(i32, &str); 9] = [
    (74, "option:open"),
    (73, "option:open"),
    (2337, "option:open"),
    (2338, "option:open"),
    (2341, "option:push"),
    (17148, "option:climb-up"),
    (17149, "option:climb-down"),
    (17160, "option:climb-down"),
    (2342, "option:listen-at"),
];
/// `LISTEN_ANIM`, `LOWER_ANIM`, `FIRST_ANIM`, `LAST_ANIM` and `SMOKE`
/// (`Graphics(86, 109, 1)`).
pub const LISTEN_ANIM: i32 = 4195;
pub const LOWER_ANIM: i32 = 4552;
pub const FIRST_ANIM: i32 = 4549;
pub const LAST_ANIM: i32 = 4551;
pub const SMOKE: Gfx = Gfx {
    id: 86,
    height: 109,
    delay: 1,
};
/// The climbs' animation (`new Animation(828)`).
pub const CLIMB_ANIM: i32 = 828;
/// The guards the doors open FortressGuardDialogue with (`findNPC`).
pub const GUARD: i32 = 4605;
pub const DOOR_GUARD: i32 = 4604;
/// The uniform `allInEquipment` checks.
pub const UNIFORM: [i32; 2] = [1139, 1101];
/// The cabbages (BKCabbagePlugin's allowed nodes) and the hole.
pub const CABBAGE: i32 = 1965;
pub const MANOR_CABBAGE: i32 = 1967;
pub const HOLE: i32 = 2336;

/// One of the anonymous pulses the plugin submits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BkPulse {
    /// The grill's `Pulse(2, player)`.
    Listen,
    /// The dossier's `Pulse(1)`: its counter.
    Read { counter: i32 },
}

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// `ClimbActionHandler.climbLadder(player, object, option)`.
    fn bk_climb_ladder(
        &mut self,
        player: &NodeHandle,
        ladder: &SceneryRef,
        option: &str,
    ) -> Result<()>;
    /// ContentAPI `allInEquipment(player, ids...)`: each `inEquipment(player,
    /// id)` in turn, stopping at the first missing.
    fn bk_all_in_equipment(&mut self, player: &NodeHandle, ids: &[i32]) -> Result<bool>;
    /// The `Item` the "read" option was chosen on (the handler's node).
    fn bk_node_item(&mut self, id: i32) -> Result<Self::Item>;
    /// `GameWorld.getPulser().submit(pulse)`: [`pulse`] each tick after its
    /// first delay (2 for Listen, else 1) until it answers true; Listen's
    /// stops when the player leaves.
    fn bk_submit_pulse(&mut self, player: &NodeHandle, pulse: BkPulse) -> Result<()>;
    /// `player.lock()` (no ticks: until `unlock()`).
    fn bk_lock(&mut self, player: &NodeHandle) -> Result<()>;
    /// `player.unlock()`.
    fn bk_unlock(&mut self, player: &NodeHandle) -> Result<()>;
    /// `UseWithHandler.addHandler(HOLE, OBJECT_TYPE, this)` of
    /// BKCabbagePlugin (its allowed nodes: both cabbages).
    fn bk_add_use_handler(&mut self) -> Result<()>;
}

fn message<H: content::Host>(host: &mut H, player: &NodeHandle, line: &str) -> Result<()> {
    let dispatch = d::Host::dispatch(host, player)?;
    dsl::Host::dispatch_message(host, dispatch, text(line))
}
fn interpreter<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<d::Interpreter<H>> {
    d::Host::interpreter(host, player)?.ok_or(Error::Null)
}
fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}

/// BKFortressPlugin's `newInstance`.
pub fn new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    Items::pt_put_item_option_handler(host, DOSSIER, "option:read", CLASS)?;
    for (id, key) in PUTS {
        Options::put_scenery_option_handler(host, id, key, CLASS)?;
    }
    Ok(())
}

/// `isWalk(player, node)`: scenery is walked to, the dossier is not.
pub const WALKS_TO_SCENERY: bool = true;

/// `handle(player, node, option)` of a scenery.
pub fn handle_scenery<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    object: &SceneryRef,
    option: &str,
) -> Result<bool> {
    let climb = |host: &mut H, dest: Option<[i32; 3]>| -> Result<()> {
        match dest {
            Some(dest) => Manor::dm_climb(host, player, CLIMB_ANIM, dest),
            None => Host::bk_climb_ladder(host, player, object, option),
        }
    };
    let at = object.at;
    match object.id {
        2342 => {
            content::Services::animate(host, Actor::Player(player), Anim::new(LISTEN_ANIM))?;
            Host::bk_submit_pulse(host, player, BkPulse::Listen)?;
        }
        17160 => {
            let dest = (at == [3022, 3518, 1]).then_some([3022, 3517, 0]);
            climb(host, dest)?;
        }
        17149 => {
            let dest = match at {
                [3023, 3513, 2] => Some([3023, 3514, 1]),
                [3025, 3513, 2] => Some([3025, 3514, 1]),
                [3016, 3519, 2] => Some([3016, 3518, 1]),
                [3015, 3519, 1] => Some([3015, 3518, 0]),
                [3017, 3516, 2] => Some([3017, 3515, 1]),
                _ => None,
            };
            climb(host, dest)?;
        }
        17148 => {
            let dest = match at {
                [3021, 3510, 0] => Some([3022, 3510, 1]),
                [3015, 3519, 0] => Some([3015, 3518, 1]),
                [3016, 3519, 0] => Some([3016, 3518, 2]),
                _ => None,
            };
            climb(host, dest)?;
        }
        2341 => {
            message(
                host,
                player,
                "You push against the wall. You find a secret passage.",
            )?;
            Wydin::wydin_autowalk_door(host, player, object)?;
            return Ok(true);
        }
        2338 => {
            if Manor::dm_player_location(host, player)?[0] > 3019 {
                Wydin::wydin_autowalk_door(host, player, object)?;
                return Ok(true);
            }
            // getDialogueInterpreter() is read before findNPC, its argument.
            let interpreter = interpreter(host, player)?;
            let guard = Find::general_find_npc(host, GUARD)?;
            let args = [
                guard.map_or(Arg::Null, Arg::Npc),
                Arg::Bool(true),
                Arg::Bool(true),
            ];
            interpreter.open(host, GUARD, &args)?;
        }
        2337 => match Manor::dm_player_location(host, player)?[1] {
            3514 => {
                if Host::bk_all_in_equipment(host, player, &UNIFORM)? {
                    Wydin::wydin_autowalk_door(host, player, object)?;
                } else {
                    let interpreter = interpreter(host, player)?;
                    let guard = Find::general_find_npc(host, DOOR_GUARD)?;
                    let args = [guard.map_or(Arg::Null, Arg::Npc), Arg::Bool(true)];
                    interpreter.open(host, GUARD, &args)?;
                }
            }
            3515 => Wydin::wydin_autowalk_door(host, player, object)?,
            _ => {}
        },
        74 | 73 => {
            if Manor::dm_player_location(host, player)?[0] == 3008 {
                Wydin::wydin_autowalk_door(host, player, object)?;
                return Ok(true);
            }
            message(host, player, "You can't open this door.")?;
        }
        _ => {}
    }
    Ok(true)
}

/// `handle(player, node, option)` of the dossier.
pub fn handle_item<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    id: i32,
    option: &str,
) -> Result<bool> {
    if id == DOSSIER && option == "read" {
        let item = Host::bk_node_item(host, id)?;
        if content::Services::container_remove(host, player, Container::Inventory, &item)? {
            Host::bk_lock(host, player)?;
            Host::bk_submit_pulse(host, player, BkPulse::Read { counter: 0 })?;
        }
    }
    Ok(true)
}

/// Never put on an NPC.
pub fn handle_npc<H: content::Host>(
    _: &mut H,
    _: &NodeHandle,
    _: &H::Npc,
    _: &str,
) -> Result<bool> {
    Err(Error::Cast)
}

/// One run of a submitted pulse: true when it is done.
pub fn pulse<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    pulse: &mut BkPulse,
) -> Result<bool> {
    match pulse {
        BkPulse::Listen => {
            content::Services::animate(host, Actor::Player(player), Anim::new(LOWER_ANIM))?;
            interpreter(host, player)?.open(host, LISTEN, &[])?;
            Ok(true)
        }
        BkPulse::Read { counter } => {
            let at = *counter;
            *counter = counter.wrapping_add(1);
            match at {
                1 => {
                    content::Services::animate(host, Actor::Player(player), Anim::new(FIRST_ANIM))?;
                    let l = [
                        "Infiltrate fortress... sabotage secret weapon... self",
                        "destruct in 3...2...ARG!",
                    ];
                    interpreter(host, player)?.send_dialogue(host, Some(&lines(&l)))?;
                }
                5 => {
                    content::Services::graphics(host, Actor::Player(player), SMOKE)?;
                }
                7 => {
                    let manager = d::Host::manager(host, player)?;
                    d::Host::close_chatbox(host, manager)?;
                    content::Services::animate(host, Actor::Player(player), Anim::new(LAST_ANIM))?;
                    Host::bk_unlock(host, player)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
    }
}

/// BKCabbagePlugin's `newInstance`.
pub fn cabbage_new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    Host::bk_add_use_handler(host)
}

/// BKCabbagePlugin's `handle(event)`: a cabbage used on the hole.
pub fn cabbage_handle<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    used: i32,
    _: &SceneryRef,
) -> Result<bool> {
    if quest_value(host, player, BLACK_KNIGHTS_FORTRESS, QuestCall::Stage)? == 20 {
        if used == MANOR_CABBAGE {
            let l = lines(&["This is the wrong sort of cabbage!"]);
            interpreter(host, player)?.send_dialogue(host, Some(&l))?;
            return Ok(true);
        }
        interpreter(host, player)?.open(host, LISTEN, &[Arg::Bool(true), Arg::Bool(true)])?;
        return Ok(true);
    }
    let l = lines(&["Why exactly would I want to do that?"]);
    let entity = Entity::Player(player.clone());
    let x = FacialExpression::or_unset(None);
    interpreter(host, player)?.send_dialogues_for(host, Some(&entity), x, &l)?;
    Ok(false)
}

/// BKCabbagePlugin on an NPC: never put there.
pub fn cabbage_handle_npc<H: content::Host>(
    _: &mut H,
    _: &NodeHandle,
    _: &H::Npc,
    _: &str,
) -> Result<bool> {
    Err(Error::Cast)
}
