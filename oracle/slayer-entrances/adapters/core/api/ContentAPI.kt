@file:JvmName("ContentAPIKt")
package core.api

import content.data.Quests
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.scenery.Scenery
import oracle.W

/** Adapter: records the call; the door's walk is DoorActionHandler's, not covered here. */
fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("autowalk", door!!.id)
    return true
}

/** Adapter: the declared answer of the quest framework; it also sends its own messages, not covered here. */
@JvmOverloads
fun hasRequirement(player: Player, quest: Quests, message: Boolean = true): Boolean {
    W.emit("hasRequirement", quest.name, message)
    return W.flag("requirement")
}
