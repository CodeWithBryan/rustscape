package core.api

import core.game.dialogue.DialogueFile
import core.game.node.entity.Entity
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.world.map.zone.ZoneBorders
import oracle.W

/**
 * Adapter: the ContentAPI members the jobs classes call. Reads (getStatLevel, getAttribute, amountInInventory,
 * hasAnItem, inBorders) answer the case's state unrecorded; every effect is recorded. openDialogue closes the
 * recording interpreter and opens the file there as EmptyPlugin.open does. The dialogue senders record the lines
 * DialUtils.splitLines makes. Not a port.
 */
fun getStatLevel(player: Player, skill: Int): Int = player.levels[skill] ?: 1

fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    W.emit("setAttribute", attribute, W.repr(value))
    entity.setAttribute(attribute, value)
}

fun <T> getAttribute(entity: Entity, attribute: String, default: T): T = entity.getAttribute(attribute, default)

fun amountInInventory(player: Player, id: Int): Int = player.held[id] ?: 0

fun <T> removeItem(player: Player, item: T): Boolean {
    val it = item as Item
    val have = player.held[it.id] ?: 0
    val ok = have >= it.amount
    if (ok) player.held[it.id] = have - it.amount
    W.emit("removeItem", it.id, it.amount, ok)
    return ok
}

fun addItem(player: Player, id: Int): Boolean {
    val ok = player.room > 0
    if (ok) {
        player.room--
        player.held[id] = (player.held[id] ?: 0) + 1
    }
    W.emit("addItem", id, ok)
    return ok
}

fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) {
    player.held[id] = (player.held[id] ?: 0) + amount
    W.emit("addItemOrDrop", id, amount)
}

class ContainerisedItem(val container: Any?, val itemId: Int) {
    fun exists(): Boolean {
        return this.container != null && this.itemId > -1
    }
}

fun hasAnItem(player: Player, id: Int): ContainerisedItem {
    return if ((player.held[id] ?: 0) > 0 || id in player.elsewhere) ContainerisedItem(player, id) else ContainerisedItem(null, -1)
}

fun inBorders(entity: Entity, borders: ZoneBorders): Boolean = borders.insideBorder(entity)

fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    W.emit("openDialogue", dialogue.javaClass.simpleName, (args[0] as NPC).id)
    W.close()
    W.open(player, dialogue as DialogueFile, args[0] as NPC)
}

fun sendDialogue(player: Player, message: String) {
    W.emit("sendDialogue", splitLines(message).toList())
}

fun sendItemDialogue(player: Player, item: Any, message: String) {
    W.emit("sendItemDialogue", item as Int, splitLines(message).toList())
}

fun sendNPCDialogue(player: Player, npc: Int, msg: String, expr: core.game.dialogue.FacialExpression = core.game.dialogue.FacialExpression.NEUTRAL,
                    hide: Boolean = false) {
    W.emit("sendNPCDialogue", npc, expr.name, hide, splitLines(msg).toList())
}
