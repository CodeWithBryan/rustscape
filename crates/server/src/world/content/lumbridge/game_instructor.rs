//! `GameInstructorPlugin` (content/region/misthalin/lumbridge/handlers/GameInstructorPlugin.java).
//! The Claim option of Mikasi (4707) and Nemarti (1861): `newInstance`
//! stores the handler under "option:claim" in both NPC definitions, and
//! `handle` opens the NPC's dialogue with a second argument,
//! `open(npc.getId(), npc, true)`, which the tutors' `open` reads as Claim.
//!
//! Checked against fixtures/ranged-tutor-dialogue and
//! fixtures/magic-tutor-dialogue (both compile it unchanged); its calls are
//! [`super::tutors::Host`] and dialogue services with no default.
use crate::world::{
    content,
    dialogue::{self as d, Arg, NodeHandle, Result},
};

/// The scanned class name.
pub const CLASS: &str = "content.region.misthalin.lumbridge.handlers.GameInstructorPlugin";
/// `getClass().getSimpleName()`.
pub const SIMPLE_NAME: &str = "GameInstructorPlugin";
/// The NPCs whose definitions get the handler, in `newInstance`'s order.
pub const NPCS: [i32; 2] = [4707, 1861];

/// `newInstance(arg)`: the handler under "option:claim" for each NPC.
pub fn new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    for npc in NPCS {
        host.put_npc_option_handler(npc, "option:claim", CLASS)?;
    }
    Ok(())
}

/// `handle(player, node, option)`: "claim" opens the NPC's dialogue as
/// `player.getDialogueInterpreter().open(((NPC) node).getId(), ((NPC) node),
/// true)`; every option answers true.
pub fn handle<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    npc: &H::Npc,
    option: &str,
) -> Result<bool> {
    if option == "claim" {
        let interpreter = host.interpreter(player)?.ok_or(d::Error::Null)?;
        let id = host.npc_id(npc)?;
        interpreter.open(host, id, &[Arg::Npc(npc.clone()), Arg::Bool(true)])?;
    }
    Ok(true)
}
