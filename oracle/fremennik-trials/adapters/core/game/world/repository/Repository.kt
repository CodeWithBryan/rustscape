package core.game.world.repository

import core.game.node.entity.npc.NPC
import oracle.W

/** Adapter: Repository.findNPC(id) from the case ("find": {id: npc index}). Not a port. */
object Repository {
    @JvmStatic fun findNPC(npcId: Int): NPC? {
        val find = W.state["find"] as org.json.simple.JSONObject? ?: return null
        val k = find[npcId.toString()] as Number? ?: return null
        return W.npcs[k.toInt()]
    }
}
