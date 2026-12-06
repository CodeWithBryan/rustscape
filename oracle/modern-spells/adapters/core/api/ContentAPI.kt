@file:JvmName("ContentAPIKt")
package core.api

import content.data.Quests
import core.game.interaction.QueueStrength
import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.world.map.Location
import core.game.world.update.flag.context.Animation
import core.game.world.update.flag.context.Graphics
import core.tools.Log
import oracle.W

/** Adapters: each ContentAPI function the sources call is one recorded call, answered from the case. */

fun <T> getAttribute(entity: Entity, attribute: String, default: T): T = entity.getAttribute(attribute, default)
fun setAttribute(entity: Entity, attribute: String, value: Any) { entity.setAttribute(attribute, value) }
fun removeAttribute(entity: Entity, attribute: String) { entity.removeAttribute(attribute) }
fun sendDialogue(player: Player, message: String) { W.emit("dialogue", message) }
fun sendMessage(player: Player, message: String) { W.emit("sendMessage", message) }
fun hasRequirement(player: Player, quest: Quests, message: Boolean = true): Boolean {
    W.emit("hasRequirement", quest.questName, message)
    return W.listed("quests", quest.questName)
}
fun getItemFromEquipment(player: Player, slot: EquipmentSlot): Item? = player.equipment.get(slot.ordinal)
fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean { W.emit("inInventory", id, amount); return W.amountOf(id) >= amount }
fun amountInInventory(player: Player, id: Int): Int { W.emit("amountInInventory", id); return W.amountOf(id) }
fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    W.emit("addItem", id, amount, container.name)
    return W.put(id, amount)
}
@JvmOverloads
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    W.emit("playAudio", id, delay, loops, location?.json(), radius)
}
@JvmOverloads
fun playGlobalAudio(location: Location, id: Int, delay: Int = 0, loops: Int = 1, radius: Int = 8) {
    W.emit("globalAudio", location.json(), id, delay, loops, radius)
}
fun <A, G> visualize(entity: Entity, anim: A, gfx: G) {
    val animation = when (anim) {
        is Int -> Animation(anim)
        is Animation -> anim
        else -> throw IllegalStateException("Invalid parameter passed for animation.")
    }
    val graphics = when (gfx) {
        is Int -> Graphics(gfx)
        is Graphics -> gfx
        else -> throw IllegalStateException("Invalid parameter passed for graphics.")
    }
    entity.visualize(animation, graphics)
}
/** The pinned body for duration -1 (the only one the sources pass); a node that is neither a location nor an entity is not faced. */
fun face(entity: Entity, toFace: Node, duration: Int = -1) {
    if (duration == -1) {
        when (toFace) {
            is Location -> entity.faceLocation(toFace)
            is Entity -> entity.face(toFace)
        }
    } else throw IllegalStateException("face with a duration is not covered")
}
fun hasLevelDyn(player: Player, skill: Int, level: Int): Boolean = player.skills.getLevel(skill) >= level
fun hasLineOfSight(entity: Entity, target: Node): Boolean { W.emit("lineOfSight"); return W.flag("los") }
fun log(origin: Class<*>, type: Log, message: String) { }
fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.emit("queueScript", delay, strength.name, persist)
    W.script = script
}
fun delayScript(entity: Entity, ticks: Int): Boolean { W.emit("delayScript", ticks); return false }
fun stopExecuting(entity: Entity): Boolean { W.emit("stopExecuting"); return true }
fun setCurrentScriptState(entity: Entity, state: Int) { W.emit("setScriptState", state) }

enum class Container { INVENTORY, BANK, EQUIPMENT, BoB }

/** The builder's members ModernListeners uses; sendSkillDialogue records the items and keeps the callbacks. */
class SkillDialogueBuilder {
    var player: Player? = null
    val items = ArrayList<Int>()
    fun withItems(vararg item: Int) { items.addAll(item.toList()) }
    fun create(method: (itemId: Int, amount: Int) -> Unit) { W.create = method }
    fun calculateMaxAmount(method: (itemId: Int) -> Int) { W.maxAmount = method }
}
fun sendSkillDialogue(player: Player, init: SkillDialogueBuilder.() -> Unit) {
    val builder = SkillDialogueBuilder()
    builder.player = player
    builder.init()
    W.emit("skillDialogue", *builder.items.toTypedArray())
}
