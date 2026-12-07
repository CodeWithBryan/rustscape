package core.api

import core.game.dialogue.DialogueFile
import core.game.dialogue.SkillDialogueHandler
import core.game.interaction.QueueStrength
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.system.task.Pulse
import core.game.world.map.Location
import oracle.W

// Adapters: each answers from the case's declared state or records its call.
// getDynLevel, hasLevelDyn, amountInInventory, inInventory, freeSlots and runTask
// are the pinned functions, spliced verbatim over these adapters.

fun sendMessage(player: Player, message: String) { W.emit("message", message) }
fun sendDialogue(player: Player, message: String) { W.emit("dialogue", message) }
fun sendItemDialogue(player: Player, item: Any, message: String) {
    val id = when (item) {
        is Item -> item.id
        is Int -> item
        else -> throw IllegalArgumentException("Expected an Item or an Int")
    }
    W.emit("itemDialogue", id, message)
}
fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    item ?: return false
    val it = when (item) {
        is Item -> item
        is Int -> Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    return W.remove(it.id, it.amount)
}
fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean = W.add(id, amount)
fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) { W.addOrDrop(id, amount) }
fun rewardXP(player: Player, skill: Int, amount: Double) { W.emit("rewardXP", skill, W.bits(amount)) }
fun replaceSlot(player: Player, slot: Int, item: Item, currentItem: Item? = null, container: Container = Container.INVENTORY): Item? {
    W.replaceSlot(slot, item.id, currentItem?.id)
    return null
}
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T = W.attribute(attribute, default)
fun <T> setAttribute(entity: Entity, attribute: String, value: T) { W.emit("setAttribute", attribute, value) }
fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    player.dialogueInterpreter.close()
    when (dialogue) {
        is DialogueFile -> player.dialogueInterpreter.open(dialogue, *args)
        else -> throw IllegalStateException("not a DialogueFile")
    }
}
fun getItemName(id: Int): String = W.name(id)
fun stopExecuting(entity: Entity): Boolean { W.emit("stopExecuting"); return true }
fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.queue(delay, strength.name, persist, script)
}
fun delayScript(entity: Entity, ticks: Int): Boolean {
    W.emit("delayScript", ticks)
    return false
}
fun location(x: Int, y: Int, z: Int): Location = Location()
fun Int.asItem(): Item = Item(this)

/* GET_DYN_LEVEL */

/* HAS_LEVEL_DYN */

/* AMOUNT_IN_INVENTORY */

/* IN_INVENTORY */

/* FREE_SLOTS */

/* RUN_TASK */
