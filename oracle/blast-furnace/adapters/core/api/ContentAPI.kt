@file:JvmName("ContentAPIKt")
package core.api

import core.game.component.Component
import core.game.dialogue.DialogueFile
import core.game.interaction.QueueStrength
import core.game.node.entity.Entity
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.node.scenery.Scenery
import core.game.system.task.Pulse
import core.game.system.timer.RSTimer
import core.game.world.map.Direction
import core.game.world.map.Location
import oracle.W

/** Adapters: every call the furnace makes, recorded; answers come from the declared state. */
fun rewardXP(player: Player, skill: Int, amount: Double) { W.emit("xp", player.name, skill, amount) }
fun impact(entity: Entity, amount: Int) { W.emit("impact", entity.name, amount) }
fun sendMessage(player: Player, message: String) { W.emit("message", player.name, message) }
fun sendDialogue(player: Player, message: String) { W.emit("dialogue", player.name, message) }
// BlastFurnaceForemanNPC's chat: MESSAGES.random() draws from Kotlin's unseeded Random.Default, so a message of
// MESSAGES is recorded as its membership ("MESSAGES"), any other as itself.
fun sendChat(entity: Entity, message: String, delay: Int = -1) {
    val known = content.region.misc.keldagrim.dialogue.BlastFurnaceForemanNPC.MESSAGES.contains(message)
    W.emit("sendChat", entity.name, if (known) "MESSAGES" else message, delay)
}
fun getWorldTicks(): Int = W.ticks()
fun getStatLevel(entity: Entity, skill: Int): Int = entity.skills.getStaticLevel(skill)
fun getDynLevel(entity: Entity, skill: Int): Int = entity.skills.getLevel(skill)
fun freeSlots(player: Player): Int = player.inventory.freeSlots()

@JvmOverloads
fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    item ?: return false
    val it = when (item) {
        is Item -> item
        is Int -> Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    val ok = player.inventory.remove(it.id, it.amount)
    W.emit("removeItem", player.name, it.id, it.amount, ok)
    return ok
}

@JvmOverloads
fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    val ok = player.inventory.add(id, amount)
    W.emit("addItem", player.name, id, amount, ok)
    return ok
}

@JvmOverloads
fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) {
    val ok = player.inventory.add(id, amount)
    W.emit("addItemOrDrop", player.name, id, amount, ok)
}

@JvmOverloads
fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean = player.inventory.total(id) >= amount

@JvmOverloads
fun inEquipment(player: Player, id: Int, amount: Int = 1): Boolean {
    val equip = W.player(player.name)["equip"] as? org.json.simple.JSONArray ?: return false
    return equip.any { (it as Number).toInt() == id }
}

inline fun <reified T : RSTimer> hasTimerActive(entity: Entity): Boolean = W.timerActive(entity)
fun registerTimer(entity: Entity, timer: RSTimer?) { W.emit("registerTimer", entity.name, timer?.identifier, timer?.runInterval) }

fun teleport(entity: Entity, loc: Location): Boolean {
    if (entity is NPC) entity.moveTo(loc)
    W.emit("teleport", entity.name, W.loc(loc))
    return true
}

fun getVarbit(player: Player, varbit: Int): Int = W.varbit(player.name, varbit)
@JvmOverloads
fun setVarbit(player: Player, varbit: Int, value: Int, save: Boolean = false) {
    W.setVarbit(player.name, varbit, value)
    W.emit("varbit", player.name, varbit, value, save)
}

@JvmOverloads
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) { W.emit("animate", entity.name, anim) }
fun resetAnimator(player: Player) { W.emit("resetAnimator", player.name) }
@JvmOverloads
fun <T> face(entity: Entity, toFace: T, duration: Int = 2) { W.emit("face", entity.name, W.loc(toFace as Location)) }

@JvmOverloads
fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.emit("queue", entity.name, delay, strength.name)
}

fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    val file = dialogue as DialogueFile
    file.player = player
    W.dialogue = file
    val fee = file.javaClass.declaredFields.firstOrNull { it.name == "fee" }
    if (fee != null) {
        fee.isAccessible = true
        W.emit("openDialogue", player.name, "Door", fee.getInt(file))
    } else W.emit("openDialogue", player.name, "Belt")
}

@JvmOverloads
fun forceMove(player: Player, start: Location, dest: Location, startArrive: Int, destArrive: Int, dir: Direction? = null, anim: Int = 819, callback: (() -> Unit)? = null) {
    W.emit("forceMove", player.name, W.loc(start), W.loc(dest), startArrive, destArrive)
    W.forceCallback = callback
}

fun getScenery(location: Location): Scenery? {
    val id = W.scenery(location) ?: return null
    return Scenery(id, location)
}
fun removeScenery(scenery: Scenery) {
    W.setScenery(scenery.location, null)
    W.emit("removeScenery", W.loc(scenery.location))
}
fun addScenery(scenery: Scenery) {
    W.setScenery(scenery.location, scenery.id)
    W.emit("addScenery", W.loc(scenery.location), scenery.id)
}
@JvmOverloads
fun replaceScenery(toReplace: Scenery, with: Int, forTicks: Int, loc: Location? = null) {
    W.setScenery(toReplace.location, with)
    W.emit("replaceScenery", W.loc(toReplace.location), with, forTicks)
}
fun animateScenery(obj: Scenery, animationId: Int) { W.emit("animateScenery", W.loc(obj.location), animationId) }

fun submitIndividualPulse(entity: Entity, pulse: Pulse) {
    W.emit("submitPulse", entity.name, W.nextPulse)
    W.pulses[W.nextPulse] = arrayOf(entity.name, pulse)
}
fun lockInteractions(entity: Entity, duration: Int) { W.emit("lockInteractions", entity.name, duration) }
fun lock(entity: Entity, duration: Int) { W.emit("lock", entity.name, duration) }
fun openInterface(player: Player, id: Int) { W.emit("openInterface", player.name, id) }
fun animateInterface(player: Player, iface: Int, child: Int, anim: Int) { W.emit("animateInterface", player.name, iface, child, anim) }
