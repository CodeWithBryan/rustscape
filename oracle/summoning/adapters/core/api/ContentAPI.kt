package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.system.timer.RSTimer
import oracle.W

// Adapters: each records its call. The Boolean sendInputDialogue is the pinned text, spliced verbatim.

@JvmOverloads
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) { W.emit("setVarp", varpIndex, value, save) }
@JvmOverloads
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1) { W.emit("audio", id, delay, loops) }
fun sendInputDialogue(player: Player, type: InputType, prompt: String, handler: (value: Any) -> Unit) {
    W.emit("input", type.name, prompt)
    W.input = handler
}

/* SEND_INPUT_BOOLEAN */

// Pets.getNpcId's log: recorded.
fun log(origin: Class<*>, type: core.tools.Log, message: String) { W.emit("log", origin.name, type.name, message) }

// IncubatorHandler's and IncubatorTimer's services. sendMessage is the original's body (the dispatch adapter records it).
fun sendMessage(player: Player, message: String) { player.packetDispatch.sendMessage(message) }
/** The original's body for an Item in the inventory: the inventory adapter's remove records and answers. */
fun <T> removeItem(player: Player, item: T): Boolean {
    item ?: return false
    val it = when (item) {
        is Item -> item
        is Int -> Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    return player.inventory.remove(it)
}
/** Recorded; the answer is the case's "adds" (absent: true), and an accepted item is held. */
fun addItem(player: Player, id: Int, amount: Int = 1): Boolean {
    val added = W.state["adds"] != false
    W.emit("addItem", id, amount, added)
    if (added) W.give(id, amount)
    return added
}
/** Recorded; the case's "free". */
fun freeSlots(player: Player): Int { W.emit("freeSlots"); return W.number("free") }
/** Recorded (the definition lookup and the varp arithmetic are not modelled). */
fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) { W.emit("setVarbit", varbitId, value, save) }
/** The player's one timer slot: TimerManager.getTimer's type check. */
inline fun <reified T: RSTimer> getTimer(entity: Entity): T? { return W.timer as? T }
inline fun <reified T: RSTimer> hasTimerActive(entity: Entity): Boolean { return getTimer<T>(entity) != null }
/** TimerManager.registerTimer: recorded, then beforeRegister, the slot and onRegister, as the manager calls them. */
fun registerTimer(entity: Entity, timer: RSTimer?) {
    if (timer == null) return
    W.emit("registerTimer", timer.identifier, timer.runInterval, timer.getInitialRunDelay())
    timer.beforeRegister(entity)
    W.timer = timer
    timer.onRegister(entity)
}
