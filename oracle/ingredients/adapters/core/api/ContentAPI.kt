@file:JvmName("ContentAPIKt")
package core.api

import core.cache.def.impl.ItemDefinition
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.world.update.flag.context.Animation
import oracle.W

// Adapter: the ContentAPI members these classes call. animate, getAttribute, setAttribute, inInventory, getItemName,
// removeItem's inventory branch and addItem's inventory branch are original text (their reads are the recording
// player's); sendMessage (a message under 86 characters is one line), playAudio and setVarp are recorded.

/* ORIGINAL animate */

/* ORIGINAL getAttribute */

/* ORIGINAL setAttribute */

/* ORIGINAL inInventory */

/* ORIGINAL getItemName */

fun <T> removeItem(player: Player, item: T): Boolean {
    item ?: return false
    val it = when (item) {
        is Item -> item
        is Int -> Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    return player.inventory.remove(it)
}

fun addItem(player: Player, id: Int, amount: Int = 1): Boolean {
    val cont = player.inventory
    return cont.add(Item(id, amount))
}

fun sendMessage(player: Player, message: String) {
    W.emit("message", message)
}

@JvmOverloads
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1) {
    W.emit("audio", id, delay, loops)
}

fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) {
    W.emit("varp", varpIndex, value, save)
}
