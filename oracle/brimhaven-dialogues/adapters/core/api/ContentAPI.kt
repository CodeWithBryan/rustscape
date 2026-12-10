@file:JvmName("ContentAPIKt")
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import oracle.W

/** Adapter: an attribute from the case's declared "attributes"; the coins are the declared "coins", less what was removed. */
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    W.emit("getAttribute", attribute, default)
    val attributes = W.state["attributes"] as org.json.simple.JSONObject
    @Suppress("UNCHECKED_CAST")
    return (attributes[attribute] ?: default) as T
}

/** Adapter: recorded, and kept under the key without its "/save:" prefix, as Entity.setAttribute keeps it. */
fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    W.emit("setAttribute", attribute, value)
    @Suppress("UNCHECKED_CAST")
    (W.state["attributes"] as java.util.HashMap<Any?, Any?>)[attribute.removePrefix("/save:")] = value
}

fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean {
    W.emit("inInventory", id, amount)
    return W.number("coins") >= amount
}

fun <T> removeItem(player: Player, item: T): Boolean {
    val i = item as Item
    W.emit("removeItem", i.id, i.amount)
    if (W.flag("removeFails")) return false
    W.put("coins", (W.number("coins") - i.amount).toLong())
    return true
}

fun sendItemDialogue(player: Player, item: Any, message: String) {
    W.emit("sendItemDialogue", item, message)
}

fun sendMessage(player: Player, message: String) {
    W.emit("sendMessage", message)
}

fun freeSlots(player: Player): Int {
    W.emit("freeSlots")
    return W.number("freeSlots")
}

fun openInterface(player: Player, id: Int) {
    W.emit("openInterface", id)
}
