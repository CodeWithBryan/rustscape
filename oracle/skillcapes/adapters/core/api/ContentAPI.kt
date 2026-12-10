package core.api

import content.data.Quests
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.map.Location
import oracle.W

/** Adapter: the ContentAPI calls the skillcape classes make, recorded. */
fun sendMessage(player: Player, message: String) {
    W.emit("apiMessage", message)
}

fun sendDialogue(player: Player, message: String) {
    W.emit("apiDialogue", message)
}

fun closeDialogue(player: Player) {
    W.emit("closeDialogue")
}

fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    return (entity as Player).getAttribute(attribute, default)
}

fun teleport(entity: Entity, loc: Location): Boolean {
    W.emit("teleport", loc.x, loc.y, loc.z)
    return true
}

fun hasRequirement(player: Player, quest: Quests): Boolean = true
