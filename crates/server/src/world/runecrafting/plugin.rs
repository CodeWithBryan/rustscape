//! `content.global.skill.runecrafting.RunecraftingPlugin`: its
//! registrations (`newInstance`) and `handle`.
use super::{
    ALTARS, Error, Host, Kind, LOCATE_UNKNOWN, Loc, Node, RUNE_MYSTERIES, Result, TALISMANS,
    WorldPulse, altar_for_object, essence, locate_direction, talisman_for_item,
};

pub const NOT_COMPLETE: &str = "You need to finish the Rune Mysteries Quest in order to do this.";
pub const ASTRAL_ELSEWHERE: &str = "You can only craft Astral runes on Lunar Isle.";
/// The essence mine's exit portal.
pub const MINE_PORTAL: i32 = 2492;

/// One registration `newInstance` makes, in its order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Registration {
    /// `ClassScanner.definePlugin(new <class>())`.
    Define(&'static str),
    /// `SceneryDefinition.forId(id).getHandlers().put(key, this)`.
    Scenery(i32, &'static str),
    /// `NPCDefinition.forId(id).getHandlers().put(key, this)`.
    Npc(i32, &'static str),
    /// `ItemDefinition.forId(id).getHandlers().put(key, this)` (of the
    /// plugin or of RunePouchPlugin).
    Item(i32, &'static str),
    /// `UseWithHandler.addHandler(id, OBJECT_TYPE, this)` of
    /// CombinationRunePlugin.
    UseWith(i32),
}

pub const POUCH_CLASS: &str = "content.global.skill.runecrafting.RunePouchPlugin";
pub const COMBINATION_CLASS: &str = "content.global.skill.runecrafting.CombinationRunePlugin";

/// `RunecraftingPlugin.newInstance`: `addNodes()` (each altar's
/// "craft-rune", each portal's "use", each talisman's "locate"), the two
/// plugins it defines, then its own scenery and NPC options.
pub fn registrations() -> Vec<Registration> {
    let mut out = Vec::new();
    for altar in &ALTARS {
        if altar.object > 0 {
            out.push(Registration::Scenery(altar.object, "option:craft-rune"));
        }
        if altar.portal > 0 {
            out.push(Registration::Scenery(altar.portal, "option:use"));
        }
    }
    for talisman in &TALISMANS {
        out.push(Registration::Item(talisman.item, "option:locate"));
    }
    // RunePouchPlugin.newInstance.
    out.push(Registration::Define(POUCH_CLASS));
    for id in 5509..=5515 {
        for key in ["option:fill", "option:empty", "option:check", "option:drop"] {
            out.push(Registration::Item(id, key));
        }
    }
    // CombinationRunePlugin.newInstance.
    out.push(Registration::Define(COMBINATION_CLASS));
    for altar in &ALTARS {
        out.push(Registration::UseWith(altar.object));
    }
    out.push(Registration::Scenery(MINE_PORTAL, "option:use"));
    out.push(Registration::Npc(553, "option:teleport"));
    out.push(Registration::Npc(2328, "option:teleport"));
    out.push(Registration::Scenery(26849, "option:climb"));
    out.push(Registration::Scenery(26850, "option:climb"));
    out.push(Registration::Scenery(268, "option:climb"));
    out.push(Registration::Scenery(26844, "option:squeeze-through"));
    out.push(Registration::Scenery(26845, "option:squeeze-through"));
    out
}

/// `RunecraftingPlugin.handle(player, node, option)`; `npc` is the node as
/// an NPC when it is one.
pub fn handle<H: Host + ?Sized>(
    h: &mut H,
    node: &Node,
    npc: Option<&H::Npc>,
    option: &str,
) -> Result<bool> {
    if !h.quest_repository_complete(RUNE_MYSTERIES)? && !h.is_administrator()? {
        h.message(NOT_COMPLETE)?;
        return Ok(true);
    }
    // `node.getId()`: an NPC's id is a call.
    let id = match (node.kind, npc) {
        (Kind::Npc, Some(npc)) => h.npc_id(npc)?,
        _ => node.id,
    };
    match id {
        MINE_PORTAL => {
            essence::home(h, node.location.ok_or(Error::Null)?)?;
            return Ok(true);
        }
        26844 | 26845 => {
            let to = if id == 26845 {
                [3309, 4820, 0]
            } else {
                [3311, 4817, 0]
            };
            h.lock(4)?;
            h.open_overlay(115)?;
            h.minimap_state(1)?;
            h.submit(WorldPulse::Squeeze { to })?;
            return Ok(true);
        }
        553 | 2328 | 844 => {
            // `(NPC) node`.
            let npc = npc.filter(|_| node.kind == Kind::Npc).ok_or(Error::Cast)?;
            essence::teleport(h, npc)?;
            return Ok(true);
        }
        _ => {}
    }
    match option {
        "use" => {
            let altar = scenery(node).map(altar_for_object)?;
            if let Some(ruin) = altar.and_then(|a| a.ruin()) {
                h.teleport(ruin.base)?;
            }
        }
        "craft-rune" => {
            if node.location.ok_or(Error::Null)? == [3151, 3484, 0] {
                h.message(ASTRAL_ELSEWHERE)?;
                return Ok(true);
            }
            if let Some(altar) = scenery(node).map(altar_for_object)? {
                if altar.name == "ASTRAL" && !h.has_requirement(super::LUNAR_DIPLOMACY)? {
                    return Ok(true);
                }
                h.run_rune_craft(super::craft::RuneCraftPulse::new(altar, None, false, None))?;
            }
        }
        "locate" => {
            if node.kind != Kind::Item {
                return Err(Error::Cast);
            }
            if let Some(talisman) = talisman_for_item(node.id) {
                locate(h, talisman)?;
            }
        }
        // `int id = (node).getId()`, read again.
        "climb" => match match (node.kind, npc) {
            (Kind::Npc, Some(npc)) => h.npc_id(npc)?,
            _ => node.id,
        } {
            26849 => h.climb([3271, 4861, 0])?,
            26850 => h.climb([2452, 3230, 0])?,
            _ => {}
        },
        _ => {}
    }
    Ok(true)
}

/// `(Scenery) node`'s id.
fn scenery(node: &Node) -> Result<i32> {
    if node.kind == Kind::Scenery {
        Ok(node.id)
    } else {
        Err(Error::Cast)
    }
}

/// `Talisman.locate(player)`.
pub fn locate<H: Host + ?Sized>(h: &mut H, talisman: &super::Talisman) -> Result<()> {
    if talisman.name == "ELEMENTAL" || talisman.ruin().is_none() {
        return h.message(LOCATE_UNKNOWN);
    }
    let at = h.player_location()?;
    match locate_direction(talisman, at) {
        Some(direction) if !direction.is_empty() => {
            h.message(&format!("The talisman pulls towards the {direction}."))
        }
        _ => Ok(()),
    }
}

/// The squeeze-through pulse's body: `player.teleport(to)`, the
/// interfaces and overlay closed, the minimap back.
pub fn squeeze_step<H: Host + ?Sized>(h: &mut H, to: Loc) -> Result<bool> {
    h.teleport(to)?;
    h.close_interfaces()?;
    h.close_overlay()?;
    h.minimap_state(0)?;
    Ok(true)
}
