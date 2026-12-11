@file:JvmName("ContentAPIKt")
package core.api

import content.data.Quests
import core.game.dialogue.DialogueFile
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.TeleportManager
import core.game.node.item.Item
import core.game.system.timer.RSTimer
import core.game.world.map.Location
import core.tools.Log
import oracle.Oracle
import oracle.W

/*
 * Adapter: the ContentAPI members the shooting-star classes call. Each is
 * recorded where it is called, with the answer the case's declared state
 * gives; rewardXP and hasLevelStat are the pinned bodies.
 */

class ContainerisedItem(val container: core.game.container.Container?, val itemId: Int)

fun rewardXP(player: Player, skill: Int, amount: Double) {
    player.skills.addExperience(skill, amount)
}

fun hasLevelStat(player: Player, skill: Int, level: Int): Boolean {
    return player.skills.getStaticLevel(skill) >= level
}

fun hasAnItem(player: Player, id: Int, checkInactiveBank: Boolean = false, checkPOH: Boolean = false): ContainerisedItem {
    val found = W.answer("hasAnItem:$id", false)
    W.emit("hasAnItem", id, found)
    return ContainerisedItem(if (found) core.game.container.Container() else null, if (found) id else -1)
}

fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) {
    W.emit("addItemOrDrop", id, amount)
    W.setAmount("held", id, W.amount("held", id) + amount)
}

fun sendMessage(player: Player, message: String) {
    W.emit("message", message)
}

fun sendNews(message: String) {
    W.emit("news", message)
}

fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean {
    val held = W.amount("held", id) >= amount
    W.emit("inInventory", id, amount, held)
    return held
}

fun inBank(player: Player, id: Int, amount: Int = 1): Boolean {
    val held = W.amount("bank", id) >= amount
    W.emit("inBank", id, amount, held)
    return held
}

fun inEquipment(player: Player, id: Int, amount: Int = 1): Boolean {
    val worn = W.amount("worn", id) >= amount
    W.emit("inEquipment", id, amount, worn)
    return worn
}

fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    return entity.getAttribute(attribute, default)
}

fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    entity.setAttribute(attribute, value)
}

inline fun <reified T : RSTimer> getOrStartTimer(entity: Entity, vararg args: Any): T {
    val existed = Oracle.bonus != null
    if (!existed) Oracle.bonus = T::class.java.getDeclaredConstructor().newInstance() as RSTimer
    W.emit("getOrStartTimer", T::class.java.simpleName, existed)
    return Oracle.bonus as T
}

fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    val (id, amount) = when (item) {
        is Item -> item.id to item.amount
        is Int -> item to 1
        else -> throw IllegalStateException("removeItem of $item")
    }
    val held = W.amount("held", id)
    val removed = held >= amount
    if (removed) W.setAmount("held", id, held - amount)
    W.emit("removeItem", id, amount, container.name, removed)
    return removed
}

fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    val room = W.number("room", -1)
    val added = room != 0
    if (room > 0) W.put("room", (room - 1).toLong())
    if (added) W.setAmount("held", id, W.amount("held", id) + amount)
    W.emit("addItem", id, amount, container.name, added)
    return added
}

fun sendDialogue(player: Player, message: String) {
    W.emit("apiDialogue", message)
}

fun setInterfaceText(player: Player, string: String, iface: Int, child: Int) {
    W.emit("interfaceText", string, iface, child)
}

fun openInterface(player: Player, id: Int) {
    W.emit("openInterface", id)
}

fun teleport(entity: Entity, loc: Location, type: TeleportManager.TeleportType = TeleportManager.TeleportType.INSTANT): Boolean {
    val done = W.answer("teleport", true)
    W.emit("teleport", loc.json(), type.name, done)
    return done
}

fun requireQuest(player: Player, quest: Quests, message: String): Boolean {
    val done = W.answer("quest:" + quest.name, false)
    W.emit("requireQuest", quest.name, message, done)
    return done
}

fun hasRequirement(player: Player, quest: Quests, message: Boolean = true): Boolean {
    val done = W.answer("requirement:" + quest.name, false)
    W.emit("hasRequirement", quest.name, message, done)
    return done
}

fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    W.emit("openDialogue", dialogue.javaClass.simpleName)
    val file = dialogue as DialogueFile
    file.player = player
    Oracle.file = file
}

fun log(origin: Class<*>, type: Log, message: String) {
    W.emit("log", origin.simpleName, type.name, message)
}
