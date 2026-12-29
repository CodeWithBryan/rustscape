//! `FaladorNodePlugin` (content/region/asgarnia/falador/handlers/FaladorNodePlugin.java):
//! Sir Vyvin's cupboard in Falador Castle (2271 "open", 2272 "shut" and
//! "search": the portrait (666) The Knight's Sword needs, or "a load of
//! junk" when one is held), the Dwarven Mine's crevice (30868
//! "squeeze-through", Agility 42), its mine cart (5020 "ride": Keldagrim
//! first), the park's NPC 2290 ("talk-to": its dialogue) and the estate's
//! door (11708 "close": ContentAPI `handleDoor`).
//!
//! Checked against fixtures/falador-squire-dialogue
//! (oracle/falador-squire-dialogue), which compiles it with
//! FaladorSquireDialogue under the quest kit's overlay;
//! docs/the-knights-sword.md has the scope. The puts and the door are
//! PriestInPerilOptionPlugin's services, the NPC put the tutors', the
//! cupboard's replace The Restless Ghost's, the ground drop Pikkupstix's.
use super::the_knights_sword::PORTRAIT;
use crate::world::{
    content::{
        self, Actor, Anim, Container, SceneryRef,
        lumbridge::{restless_ghost_plugin::Host as Ghost, tutors::Host as Tutors},
        misthalin::priest_in_peril_option_plugin::Host as Options,
        taverley::pikkupstix_dialogue::Host as Ground,
    },
    dialogue::{self as d, Arg, Error, NodeHandle, Result, text},
    dialogue_dsl as dsl,
};

/// FaladorNodePlugin's class name and simple name.
pub const CLASS: &str = "content.region.asgarnia.falador.handlers.FaladorNodePlugin";
pub const SIMPLE_NAME: &str = "FaladorNodePlugin";

/// The cupboard, closed and open.
pub const CUPBOARD: i32 = 2271;
pub const CUPBOARD_OPEN: i32 = 2272;
/// `OPEN_ANIMATION` and `CLOSE_ANIMATION`.
pub const OPEN_ANIM: i32 = 536;
pub const CLOSE_ANIM: i32 = 535;
/// The crevice, the mine cart, the park NPC and the estate door.
pub const CREVICE: i32 = 30868;
pub const MINE_CART: i32 = 5020;
pub const PARK_NPC: i32 = 2290;
pub const ESTATE_DOOR: i32 = 11708;
/// `Skills.AGILITY`.
const AGILITY: i32 = 16;

/// `newInstance`'s scenery puts, in order (the NPC's comes between the cart's
/// and the door's).
pub const PUTS: [(i32, &str); 5] = [
    (CUPBOARD, "option:open"),
    (CUPBOARD_OPEN, "option:shut"),
    (CUPBOARD_OPEN, "option:search"),
    (CREVICE, "option:squeeze-through"),
    (MINE_CART, "option:ride"),
];

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
fn interpreter<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<d::Interpreter<H>> {
    d::Host::interpreter(host, player)?.ok_or(Error::Null)
}
fn send_dialogue<H: content::Host>(host: &mut H, player: &NodeHandle, line: &str) -> Result<()> {
    interpreter(host, player)?.send_dialogue(host, Some(&lines(&[line])))?;
    Ok(())
}

/// `newInstance(arg)`.
pub fn new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    for (id, key) in PUTS {
        Options::put_scenery_option_handler(host, id, key, CLASS)?;
    }
    Tutors::put_npc_option_handler(host, PARK_NPC, "option:talk-to", CLASS)?;
    Options::put_scenery_option_handler(host, ESTATE_DOOR, "option:close", CLASS)?;
    Ok(())
}

/// `handle(player, node, option)` of a scenery.
pub fn handle_scenery<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    object: &SceneryRef,
    option: &str,
) -> Result<bool> {
    match object.id {
        ESTATE_DOOR => Options::pip_handle_door(host, player, object)?,
        MINE_CART => {
            let l = "You must visit Keldagrim before you are allowed to ride mine carts.";
            send_dialogue(host, player, l)?;
        }
        CREVICE => {
            if Tutors::skill_level(host, player, AGILITY)? < 42 {
                let dispatch = d::Host::dispatch(host, player)?;
                dsl::Host::dispatch_message(
                    host,
                    dispatch,
                    text("You need an agility level of 42 to do this."),
                )?;
                return Ok(true);
            }
            return Err(content::refused(
                "FaladorNodePlugin's crevice (30868): ForceMovement.run(player, 8) and its Pulse(7, player) (the squeeze's forced movement is not ported)",
            ));
        }
        CUPBOARD => {
            Ghost::rg_scenery_replace(host, object, CUPBOARD_OPEN)?;
            content::Services::animate(host, Actor::Player(player), Anim::new(OPEN_ANIM))?;
        }
        CUPBOARD_OPEN => match option {
            "shut" => {
                Ghost::rg_scenery_replace(host, object, CUPBOARD)?;
                content::Services::animate(host, Actor::Player(player), Anim::new(CLOSE_ANIM))?;
            }
            "search" => {
                let portrait = Tutors::constant_item(host, PORTRAIT, 1)?;
                if content::Services::container_contains_item(
                    host,
                    player,
                    Container::Inventory,
                    &portrait,
                )? {
                    send_dialogue(host, player, "There is just a load of junk in here.")?;
                    return Ok(true);
                }
                if !content::Services::container_add(host, player, Container::Inventory, &portrait)?
                {
                    Ground::ground_create_player(host, player, &portrait)?;
                }
                send_dialogue(
                    host,
                    player,
                    "You find a small portrait in here which you take.",
                )?;
            }
            _ => {}
        },
        _ => {}
    }
    Ok(true)
}

/// `handle(player, node, option)` of an NPC: the park NPC's dialogue.
pub fn handle_npc<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    npc: &H::Npc,
    _: &str,
) -> Result<bool> {
    let id = d::Host::npc_id(host, npc)?;
    if id == PARK_NPC {
        interpreter(host, player)?.open(host, id, &[Arg::Npc(npc.clone())])?;
    }
    Ok(true)
}

/// `getDestination(node, n)`: the park NPC's tile; the estate door's own
/// tile at 2981, 3370 (`node` is the player there: its location).
pub fn npc_destination(id: i32) -> Option<[i32; 3]> {
    (id == PARK_NPC).then_some([2997, 3374, 0])
}
/// The scenery half: the door's tile when the player stands at 2981, 3370.
pub fn scenery_destination(id: i32, player_at: [i32; 3]) -> Option<[i32; 3]> {
    (id == ESTATE_DOOR && player_at == [2981, 3370, 0]).then_some(player_at)
}
