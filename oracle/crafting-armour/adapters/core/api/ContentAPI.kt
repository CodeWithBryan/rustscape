package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import oracle.W

// Adapters: each answers from the case's declared state or records its call.
// getAttribute and setAttribute are the pinned text, spliced verbatim over the adapter classes they call.

/** A removal succeeds when at least the amount is held. */
fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    val it = when (item) {
        is Item -> item
        is Int -> Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    val removed = W.take(it.id, it.amount)
    W.emit("removeItem", it.id, it.amount, container.name, removed)
    return removed
}
fun sendMessage(player: Player, message: String) { W.emit("sendMessage", message) }
fun amountInInventory(player: Player, id: Int): Int { W.emit("amountInInventory", id); return W.amount(id) }
/** Recorded; the handler is kept for the driver's "input" operation. */
fun sendInputDialogue(player: Player, numeric: Boolean, prompt: String, handler: (value: Any) -> Unit) {
    W.emit("inputDialogue", numeric, prompt)
    W.input = handler
}

/* GET_ATTRIBUTE */

/* SET_ATTRIBUTE */
