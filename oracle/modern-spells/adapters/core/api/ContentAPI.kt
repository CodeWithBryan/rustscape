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
fun sendMessage(player: Player, message: String) { W.emitAs(player, "sendMessage", message) }
@JvmOverloads
fun hasRequirement(player: Player, quest: Quests, message: Boolean = true): Boolean {
    W.emit("hasRequirement", quest.questName, message)
    return W.listed("quests", quest.questName)
}
fun isQuestComplete(player: Player, quest: Quests): Boolean {
    W.emit("isQuestComplete", quest.questName)
    return W.listed("completed", quest.questName)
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

/** replaceSlot(player, slot, item): the inventory slot's item becomes the given one (recorded); the old item is answered. */
fun replaceSlot(player: Player, slot: Int, item: Item, currentItem: Item? = null, container: Container = Container.INVENTORY): Item? {
    W.emit("replaceSlot", slot, item.id, item.amount, container.name)
    val inv = W.array("inv")
    val old = inv[slot] as org.json.simple.JSONArray?
    val row = org.json.simple.JSONArray(); row.add(item.id); row.add(item.amount)
    val previous = if (old == null) null else Item.inSlot((old[0] as Number).toInt(), (old[1] as Number).toInt(), slot)
    @Suppress("UNCHECKED_CAST") (inv as java.util.ArrayList<Any?>)[slot] = row
    W.slots.remove(slot)
    return previous
}
fun hasSpaceFor(player: Player, item: Item): Boolean = player.inventory.hasSpaceFor(item)
fun removeTimer(entity: Entity, identifier: String) { W.emit("removeTimer", identifier) }
fun registerTimer(entity: Entity, timer: core.game.system.timer.RSTimer?) {
    if (timer == null) return
    W.emit("registerTimer", timer.identifier, timer.runInterval)
    W.timer = timer
}
/** spawnTimer(identifier): the registry's instance (SpellCharge is the only one the sources spawn), recorded. */
fun spawnTimer(identifier: String, vararg args: Any): core.game.system.timer.RSTimer? {
    W.emit("spawnTimer", identifier)
    return if (identifier == "magic:spellcharge" && !W.flag("noSpellCharge")) content.global.skill.magic.modern.SpellCharge() else null
}
fun hasTimerActive(entity: Entity, identifier: String): Boolean = (entity as Player).timers.getTimer(identifier) != null
fun isStunned(entity: Entity): Boolean { W.emit("stunned"); return W.flag("stunned") }

// ---- the lunar book's ContentAPI calls

fun freeSlots(player: Player): Int { W.emit("freeSlots"); return W.number("freeSlots") }
fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    item ?: return false
    val it = when (item) {
        is Item -> item
        is Int -> Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    W.emit("removeItem", it.id, it.amount, container.name)
    return W.take(it.id, it.amount)
}
fun isPlayer(node: Node): Boolean = node is Player
fun isPoisoned(entity: Entity): Boolean { W.emitAs(entity, "isPoisoned"); return W.flagOf(entity, "poisoned") }
fun curePoison(entity: Entity) { W.emitAs(entity, "curePoison") }
fun openInterface(player: Player, id: Int) { player.interfaceManager.open(core.game.component.Component(id)) }
fun setInterfaceText(player: Player, string: String, iface: Int, child: Int) { W.emitAs(player, "interfaceText", string, iface, child) }
fun openSingleTab(player: Player, component: Int) { player.interfaceManager.openSingleTab(core.game.component.Component(component)) }
fun getDynLevel(entity: Entity, skill: Int): Int = entity.skills.getLevel(skill)
fun getStatLevel(entity: Entity, skill: Int): Int = entity.skills.getStaticLevel(skill)
fun hasLevelStat(player: Player, skill: Int, level: Int): Boolean = player.skills.getStaticLevel(skill) >= level
fun rewardXP(player: Player, skill: Int, amount: Double) { player.skills.addExperience(skill, amount) }
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    val animation = when (anim) {
        is Int -> Animation(anim)
        is Animation -> anim
        else -> throw IllegalStateException("Invalid value passed for anim")
    }
    if (forced) throw IllegalStateException("forced animation is not covered")
    entity.animate(animation)
}
fun <G> sendGraphics(gfx: G, location: Location) {
    val id = when (gfx) {
        is Int -> gfx
        is Graphics -> gfx.id
        else -> throw IllegalStateException("graphics")
    }
    W.emit("sendGraphics", id, location.json())
}
fun heal(entity: Entity, amount: Int) { entity.skills.heal(amount) }
fun impact(entity: Entity, amount: Int, type: core.game.node.entity.combat.ImpactHandler.HitsplatType = core.game.node.entity.combat.ImpactHandler.HitsplatType.NORMAL) {
    W.emitAs(entity, "impact", amount)
}
fun delayEntity(entity: Entity, ticks: Int) { W.emit("delayEntity", ticks) }
fun animationDuration(animation: Animation): Int = animation.duration
fun resetAnimator(player: Player) { W.emit("resetAnimator") }
fun lock(entity: Entity, duration: Int) { entity.lock(duration) }
fun getWorldTicks(): Int = core.game.world.GameWorld.ticks
fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) { W.emit("addItemOrDrop", id, amount); W.put(id, amount) }
fun applyPoison(entity: Entity, source: Entity, severity: Int) { W.emit("applyPoison", severity) }
inline fun <reified T: core.game.system.timer.RSTimer> getOrStartTimer(entity: Entity, vararg args: Any): T {
    val timer = T::class.java.getDeclaredConstructor().newInstance()
    W.emit("getOrStartTimer", timer.identifier)
    return timer
}
inline fun <reified T: core.game.system.timer.RSTimer> removeTimer(entity: Entity) { W.emit("removeTimer", T::class.java.simpleName) }
