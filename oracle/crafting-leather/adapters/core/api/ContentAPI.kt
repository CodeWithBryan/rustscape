package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.system.task.Pulse
import oracle.W

// Adapters: each answers from the case's declared state or records its call.
// getAttribute, setAttribute, submitIndividualPulse and the Boolean sendInputDialogue are the pinned
// text, spliced verbatim over the adapter classes they call.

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
fun sendInputDialogue(player: Player, type: InputType, prompt: String, handler: (value: Any) -> Unit) {
    W.emit("input", type.name, prompt)
    W.input = handler
}

/* SEND_INPUT_BOOLEAN */

/* GET_ATTRIBUTE */

/* SET_ATTRIBUTE */

/* SUBMIT_INDIVIDUAL_PULSE */
