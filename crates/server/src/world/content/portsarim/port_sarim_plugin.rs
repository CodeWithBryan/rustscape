//! `PortSarimPlugin` (content/region/asgarnia/portsarim/handlers/PortSarimPlugin.java):
//! Port Sarim's option handler. The sleeping jail guard's "talk-to" (2704:
//! a mumble, then "Maybe I should let him sleep." a tick later), the jail
//! doors' "open" and "pick-lock" (9565, 9563: locked), the Entrana monks'
//! "take-boat" (their own dialogue), the banana crate in Wydin's back room
//! ("search" on 2071: the rum Luthas shipped, `wydin-rum`, or a banana a
//! tick later), Wormbrain's "attack" (745, Dragon Slayer stage 20) and the
//! icy cavern's "exit" (a dialogue) and "enter" (a teleport).
//!
//! Checked against fixtures/banana-crate-dialogue
//! (oracle/banana-crate-dialogue compiles it unchanged with
//! BananaCrateDialogue; docs/pirates-treasure.md). The definition puts are
//! the tutors' and PriestInPerilOptionPlugin's, the teleport and the attack
//! PriestInPerilOptionPlugin's, `player.lock` and the quest stage Rune
//! Mysteries'; the pulse hand-off and the player's location are this
//! module's [`Host`].
use crate::world::{
    content::{
        self, Actor, Anim, Container, SceneryRef,
        lumbridge::rune_mysteries::{Host as Rm, QuestCall, quest_value},
        misthalin::priest_in_peril_option_plugin::Host as Options,
    },
    dialogue::{self as d, Arg, Entity, Error, FacialExpression as F, NodeHandle, Result, text},
    dialogue_dsl as dsl,
};

/// The class's name (the class scan).
pub const CLASS: &str = "content.region.asgarnia.portsarim.handlers.PortSarimPlugin";
/// `getClass().getSimpleName()`.
pub const SIMPLE_NAME: &str = "PortSarimPlugin";
/// The sleeping guard.
pub const GUARD: i32 = 2704;
/// The jail doors.
pub const JAIL_DOOR: i32 = 9565;
pub const CELL_DOOR: i32 = 9563;
/// `MONKS`: the Entrana monks.
pub const MONKS: [i32; 6] = [2728, 657, 2729, 2730, 2731, 658];
/// The banana crate in Wydin's back room.
pub const CRATE: i32 = 2071;
/// Wormbrain.
pub const WORMBRAIN: i32 = 745;
/// The icy cavern's exit and entrance.
pub const CAVERN_EXIT: i32 = 33173;
pub const CAVERN_ENTER: i32 = 33174;
/// `KARAMJAN_RUM`.
pub const KARAMJAN_RUM: i32 = 431;
/// `TAKE_ANIM`.
pub const TAKE_ANIM: i32 = 832;
/// BananaCrateDialogue's id.
pub const BANANA_CRATE_DIALOGUE: i32 = 9682749;
/// The icy cavern exit's dialogue.
pub const CAVERN_EXIT_DIALOGUE: i32 = 238284;
/// `MESSAGES`: what the sleeping guard mumbles.
pub const MESSAGES: [&str; 4] = [
    "Hmph... heh heh heh...",
    "Mmmm... big pint of beer... kebab...",
    "Mmmmmm... donuts...",
    "Guh.. mwww... zzzzzz...",
];
const DRAGON_SLAYER: &str = "DRAGON_SLAYER";

/// One of the two anonymous `Pulse(1)` classes the handler submits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SarimPulse {
    /// "talk-to"'s: the player's line.
    Guard,
    /// "search"'s: the rum, or the banana crate dialogue.
    Search,
}

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// `GameWorld.getPulser().submit(new Pulse(1) { ... })`: [`pulse`] once,
    /// a tick later.
    fn psp_submit_pulse(&mut self, player: &NodeHandle, pulse: SarimPulse) -> Result<()>;
    /// `player.getLocation()`'s coordinates.
    fn psp_player_location(&mut self, player: &NodeHandle) -> Result<[i32; 3]>;
}

/// `newInstance(arg)`: the definition puts, in the original's order.
pub fn new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    use content::lumbridge::tutors::Host as Npcs;
    Npcs::put_npc_option_handler(host, GUARD, "option:talk-to", CLASS)?;
    Options::put_scenery_option_handler(host, JAIL_DOOR, "option:open", CLASS)?;
    Options::put_scenery_option_handler(host, JAIL_DOOR, "option:pick-lock", CLASS)?;
    Options::put_scenery_option_handler(host, CELL_DOOR, "option:open", CLASS)?;
    for id in MONKS {
        Npcs::put_npc_option_handler(host, id, "option:take-boat", CLASS)?;
    }
    Options::put_scenery_option_handler(host, CRATE, "option:search", CLASS)?;
    Npcs::put_npc_option_handler(host, WORMBRAIN, "option:attack", CLASS)?;
    Options::put_scenery_option_handler(host, CAVERN_EXIT, "option:exit", CLASS)?;
    Options::put_scenery_option_handler(host, CAVERN_ENTER, "option:enter", CLASS)?;
    Ok(())
}

fn message<H: content::Host>(host: &mut H, player: &NodeHandle, line: &str) -> Result<()> {
    let dispatch = d::Host::dispatch(host, player)?;
    dsl::Host::dispatch_message(host, dispatch, text(line))
}
fn interpreter<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<d::Interpreter<H>> {
    d::Host::interpreter(host, player)?.ok_or(Error::Null)
}

/// The node `handle` was given.
enum Node<'a, H: content::Host> {
    Npc(&'a H::Npc),
    Scenery(&'a SceneryRef),
}

/// `handle(player, node, option)` on an NPC.
pub fn handle_npc<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    npc: &H::Npc,
    option: &str,
) -> Result<bool> {
    handle(host, player, Node::Npc(npc), option)
}

/// `handle(player, node, option)` on a scenery.
pub fn handle_scenery<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    scenery: &SceneryRef,
    option: &str,
) -> Result<bool> {
    handle(host, player, Node::Scenery(scenery), option)
}

fn handle<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    node: Node<'_, H>,
    option: &str,
) -> Result<bool> {
    // `(NPC) node` / `(Scenery) node`: the other kind fails the cast.
    let npc = || match node {
        Node::Npc(n) => Ok(n),
        Node::Scenery(_) => Err(Error::Cast),
    };
    let scenery = || match node {
        Node::Scenery(s) => Ok(s),
        Node::Npc(_) => Err(Error::Cast),
    };
    match option {
        "enter" => {
            Options::pip_teleport(host, player, [3056, 9562, 0])?;
            message(host, player, "You leave the icy cavern.")?;
        }
        "exit" => {
            interpreter(host, player)?.open(host, CAVERN_EXIT_DIALOGUE, &[])?;
        }
        "attack" => {
            if quest_value(host, player, DRAGON_SLAYER, QuestCall::Stage)? != 20 {
                let m = "The goblin is already in prison. You have no reason to attack him.";
                message(host, player, m)?;
            } else {
                let n = npc()?.clone();
                Options::pip_combat_attack(host, player, &n)?;
            }
        }
        "take-boat" => {
            let interpreter = interpreter(host, player)?;
            let n = npc()?.clone();
            let id = d::Host::npc_id(host, &n)?;
            interpreter.open(host, id, &[Arg::Npc(n)])?;
        }
        "open" => {
            if matches!(scenery()?.id, JAIL_DOOR | CELL_DOOR) {
                message(host, player, "The door is securely locked.")?;
            }
        }
        "pick-lock" => {
            if scenery()?.id == JAIL_DOOR && Host::psp_player_location(host, player)?[1] <= 3187 {
                let m = "You simply cannot find a way to pick the lock from this side.";
                message(host, player, m)?;
                return Ok(true);
            }
        }
        "talk-to" => {
            Rm::lock_player(host, player, 2)?;
            let n = npc()?.clone();
            let i = content::random_below(host, MESSAGES.len() as i32)?;
            content::Services::send_chat(host, Actor::Npc(&n), MESSAGES[i as usize])?;
            Host::psp_submit_pulse(host, player, SarimPulse::Guard)?;
        }
        "search" => {
            if content::Services::container_free_slots(host, player, Container::Inventory)? == 0 {
                message(host, player, "Not enough inventory space.")?;
                return Ok(true);
            }
            message(host, player, "There are lots of bananas in the crate.")?;
            Rm::lock_player(host, player, 2)?;
            Host::psp_submit_pulse(host, player, SarimPulse::Search)?;
        }
        _ => {}
    }
    Ok(true)
}

/// `pulse()` of a [`SarimPulse`]: true (done after one run).
pub fn pulse<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    pulse: SarimPulse,
) -> Result<bool> {
    match pulse {
        SarimPulse::Guard => {
            // `sendDialogues(player, null, line)`.
            let lines = content::java_plugin::lines(&["Maybe I should let him sleep."]);
            let entity = Entity::Player(player.clone());
            interpreter(host, player)?.send_dialogues_for(
                host,
                Some(&entity),
                F::or_unset(None),
                &lines,
            )?;
        }
        SarimPulse::Search => {
            if dsl::Host::attribute_bool(host, player, "wydin-rum", false)? {
                let rum = content::lumbridge::tutors::Host::constant_item(host, KARAMJAN_RUM, 1)?;
                if content::Services::container_add(host, player, Container::Inventory, &rum)? {
                    content::Services::remove_attribute_key(host, player, "wydin-rum")?;
                    content::Services::remove_attribute_key(host, player, "stashed-rum")?;
                    content::Services::animate(host, Actor::Player(player), Anim::new(TAKE_ANIM))?;
                    message(
                        host,
                        player,
                        "You find your bottle of rum in amongst the bananas.",
                    )?;
                }
                return Ok(true);
            }
            interpreter(host, player)?.open(host, BANANA_CRATE_DIALOGUE, &[])?;
        }
    }
    Ok(true)
}
