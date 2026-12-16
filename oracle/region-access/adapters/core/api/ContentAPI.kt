@file:JvmName("ContentAPIKt")
package core.api

import core.game.node.entity.Entity
import core.game.node.scenery.Scenery
import oracle.W

/** Adapter: records the call; the door's walk is DoorActionHandler's, not covered here. */
fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("autowalk", door!!.id, W.tile(door.location))
    return true
}

/** Adapter: records the audio id, delay and loops (the packet is not covered here). */
@JvmOverloads
fun playAudio(player: core.game.node.entity.player.Player, id: Int, delay: Int = 0, loops: Int = 1) {
    W.emit("playAudio", id, delay, loops)
}

/** Adapter: recorded (KeldagrimPlugin.kt's BlastFurnaceDoorDialogue; not reached by this corpus). */
fun sendDialogue(player: core.game.node.entity.player.Player, message: String) {
    W.emit("sendDialogue", message)
}

/** Adapter: ContentAPI's removeItem body for an Item or an Int in the inventory (the other containers are not reached). */
fun <T> removeItem(player: core.game.node.entity.player.Player, item: T, container: Container = Container.INVENTORY): Boolean {
    item ?: return false
    val it = when (item) {
        is core.game.node.item.Item -> item
        is Int -> core.game.node.item.Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    if (container != Container.INVENTORY) throw IllegalStateException("container not covered")
    return player.inventory.remove(it)
}

/** Adapter: ContentAPI's inInventory body. */
@JvmOverloads
fun inInventory(player: core.game.node.entity.player.Player, id: Int, amount: Int = 1): Boolean {
    return player.inventory.contains(id, amount)
}

/** Adapter: recorded with the whole message (its splitLines(message, 86) is the native host's). */
fun sendMessage(player: core.game.node.entity.player.Player, message: String) {
    W.emit("sendMessage", message)
}

/** Adapter: recorded with the whole message and the expression's animation (its splitLines is the native host's). */
@JvmOverloads
fun sendNPCDialogue(player: core.game.node.entity.player.Player, npc: Int, msg: String,
                    expr: core.game.dialogue.FacialExpression = core.game.dialogue.FacialExpression.NEUTRAL, hide: Boolean = false) {
    W.emit("sendNPCDialogue", npc, msg, expr.animationId, hide)
}

/** Adapter: recorded with its arguments (the movement itself is the ForceMove port's). */
@JvmOverloads
fun forceMove(player: core.game.node.entity.player.Player, start: core.game.world.map.Location, dest: core.game.world.map.Location,
              startArrive: Int, destArrive: Int, dir: core.game.world.map.Direction? = null, anim: Int = 819, callback: (() -> Unit)? = null) {
    W.emit("forceMoveApi", W.tile(start), W.tile(dest), startArrive, destArrive, dir?.name, anim, callback != null)
}

/** Adapter: recorded (DoorActionHandler.handleDoor is the door port's). */
fun handleDoor(entity: Entity, door: Scenery) {
    W.emit("handleDoor", door.id, W.tile(door.location))
}

/** Adapter: recorded with the quest's name; answered by the case's "requirement" flag (QuestReq is the quest port's). */
@JvmOverloads
fun hasRequirement(player: core.game.node.entity.player.Player, quest: content.data.Quests, message: Boolean = true): Boolean {
    W.emit("hasRequirement", quest.name, message)
    return W.flag("requirement")
}
