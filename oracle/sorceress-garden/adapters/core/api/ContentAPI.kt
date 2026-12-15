package core.api

import content.data.Quests
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.scenery.Scenery
import oracle.W

/*
 * Adapter: the ContentAPI functions this content calls, recorded with their arguments and answered from the case's
 * declared state (the ContentAPI bodies have their own corpus, content-api-oracle).
 */

fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("autowalkDoor", (entity as Player).index, door!!.id, W.loc(door.location))
    return true
}

@JvmOverloads
fun hasRequirement(player: Player, quest: Quests, message: Boolean = true): Boolean {
    W.emit("hasRequirement", player.index, quest.name, message)
    return W.player(player.index)["requirement"] == true
}
