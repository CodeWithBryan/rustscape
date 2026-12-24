// ContentAPI's findLocalNPC (core/api/ContentAPI.kt: `RegionManager.getLocalNPCs(entity.location).firstOrNull { it.id
// == id }`), for content that finds an NPC by id near an entity. A file of its own with nothing a compiler copies out
// of it, so only the ports that call it list it in their provenance. The kit has no regions: every NPC of the case
// (its "npcs", then those the run created, in creation order) counts as local, and the answer is the first of the
// id, or null. It records one call "ContentAPI.findLocalNPC" (the entity: the player's oid or ["npc", oid]; the id).
// The live world runs the original's body over the region index (world/live/ported/bravek_dialogue.rs).
package core.api

import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player

fun findLocalNPC(entity: core.game.node.entity.Entity, id: Int): NPC? {
    oracle.Rec.emit("ContentAPI.findLocalNPC", if (entity is Player) entity.oid else listOf("npc", entity.oid()), id)
    return oracle.Oracle.npcs.firstOrNull { it.rawId == id }
}
