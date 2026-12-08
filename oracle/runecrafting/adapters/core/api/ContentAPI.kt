@file:JvmName("ContentAPIKt")
package core.api

import content.data.Quests
import core.game.interaction.QueueStrength
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.TeleportManager
import core.game.node.item.Item
import core.game.world.map.Location
import core.game.world.update.flag.context.Animation
import core.game.world.update.flag.context.Graphics
import oracle.W
import org.json.simple.JSONArray

/** Adapter: every ContentAPI member the content calls, recorded; answers come from the declared state. */

private fun inventoryAmount(id: Int): Int {
    var n = 0
    for (o in W.list("inventory")) {
        if (o == null) continue
        val s = o as JSONArray
        if ((s[0] as Number).toInt() == id) n += (s[1] as Number).toInt()
    }
    return n
}

fun amountInInventory(player: Player, id: Int): Int {
    W.emit("amountInInventory", id)
    return inventoryAmount(id)
}

fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean {
    W.emit("inInventory", id, amount)
    return inventoryAmount(id) >= amount
}

/** The worn items: the declared map of slot name to item id. */
fun inEquipment(player: Player, id: Int, amount: Int = 1): Boolean {
    W.emit("inEquipment", id, amount)
    return W.map("equipment").values.any { (it as Number).toInt() == id }
}

fun getItemFromEquipment(player: Player, slot: EquipmentSlot): Item? {
    W.emit("getItemFromEquipment", slot.name)
    val id = W.map("equipment")[slot.name] ?: return null
    return Item((id as Number).toInt())
}

@Suppress("UNCHECKED_CAST")
fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    val (id, amount) = when (item) {
        is Item -> Pair(item.id, item.amount)
        is Int -> Pair(item, 1)
        else -> throw IllegalStateException("removeItem of " + item)
    }
    W.emit("removeItem", id, amount, container.name)
    if (container != Container.INVENTORY || inventoryAmount(id) < amount) return false
    var left = amount
    val slots = W.list("inventory")
    for (i in 0 until slots.size) {
        if (left <= 0) break
        val s = slots[i] as JSONArray? ?: continue
        if ((s[0] as Number).toInt() != id) continue
        val have = (s[1] as Number).toInt()
        val take = Math.min(have, left)
        left -= take
        if (have == take) slots[i] = null else s[1] = have - take
    }
    return true
}

@Suppress("UNCHECKED_CAST")
private fun store(id: Int, amount: Int): Boolean {
    val slots = W.list("inventory")
    for (i in 0 until slots.size) {
        val s = slots[i] as JSONArray? ?: continue
        if ((s[0] as Number).toInt() == id && W.list("stackable").contains(id.toLong())) {
            s[1] = (s[1] as Number).toInt() + amount
            return true
        }
    }
    var left = if (W.list("stackable").contains(id.toLong())) 1 else amount
    val stack = W.list("stackable").contains(id.toLong())
    for (i in 0 until slots.size) {
        if (left <= 0) break
        if (slots[i] == null) {
            val s = JSONArray()
            s.add(id); s.add(if (stack) amount else 1); s.add(1000)
            slots[i] = s
            left--
        }
    }
    return left <= 0
}

fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    W.emit("addItem", id, amount, container.name)
    return store(id, amount)
}

fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) {
    W.emit("addItemOrDrop", id, amount)
    store(id, amount)
}

fun rewardXP(player: Player, skill: Int, amount: Double) { W.emit("rewardXP", skill, W.bits(amount)) }

fun sendMessage(player: Player, message: String) { W.emit("message", message) }

fun sendDialogue(player: Player, message: String) { W.emit("dialogue", message) }

fun sendDialogueOptions(player: Player, title: String, vararg options: String) {
    val all = JSONArray()
    all.addAll(options)
    W.emit("dialogueOptions", title, all)
}

fun addDialogueAction(player: Player, action: core.game.dialogue.DialogueAction) {
    W.emit("addDialogueAction")
    W.actions.add(action)
}

@JvmOverloads
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    W.emit("playAudio", id, delay, loops)
}

@JvmOverloads
fun playGlobalAudio(location: Location, id: Int, delay: Int = 0, loops: Int = 1, radius: Int = 8) {
    W.emit("globalAudio", location.json(), id, delay, loops)
}

@JvmOverloads
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) { W.emit("setVarp", varpIndex, value, save) }

@JvmOverloads
fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) { W.emit("setVarbit", varbitId, value, save) }

fun getVarp(player: Player, varpIndex: Int): Int {
    W.emit("getVarp", varpIndex)
    val v = W.map("varps")[varpIndex.toString()] ?: return 0
    return (v as Number).toInt()
}

fun getDynLevel(entity: Entity, skill: Int): Int {
    W.emit("dynLevel", skill)
    return W.number("level")
}

fun delayScript(entity: Entity, ticks: Int): Boolean {
    W.emit("delayScript", ticks)
    return false
}

fun stopExecuting(entity: Entity): Boolean {
    W.emit("stopExecuting")
    return true
}

fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.emit("queueScript", delay, strength.name, persist)
    W.scripts.add(script)
}

fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    val id = when (anim) {
        is Animation -> anim.id
        is Int -> anim
        else -> throw IllegalStateException("animate of " + anim)
    }
    W.emit("animateApi", id, forced)
}

fun <A, G> visualize(entity: Entity, anim: A, gfx: G) {
    val a = anim as Animation
    val g = gfx as Graphics
    W.emit("visualize", a.id, a.priority.name, g.id, g.height)
}

@JvmOverloads
fun hasRequirement(player: Player, quest: Quests, message: Boolean = true): Boolean {
    W.emit("hasRequirement", quest.questName, message)
    return W.map("requirements")[quest.questName] == true
}

fun isQuestComplete(player: Player, quest: Quests): Boolean {
    W.emit("questComplete", quest.questName)
    return W.map("complete")[quest.questName] == true
}

@Suppress("UNCHECKED_CAST")
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    W.emit("getAttribute", attribute)
    val v = W.map("attr")[attribute] ?: return default
    return v as T
}

fun teleport(entity: Entity, loc: Location, type: TeleportManager.TeleportType = TeleportManager.TeleportType.INSTANT): Boolean {
    if (type == TeleportManager.TeleportType.INSTANT) {
        entity.properties.setTeleportLocation(loc)
        return true
    }
    W.emit("teleporterSend", loc.json(), type.name)
    return true
}

fun lock(entity: Entity, duration: Int) { entity.lock(duration) }

fun unlock(entity: Entity) { entity.unlock() }

fun freeSlots(player: Player): Int {
    W.emit("freeSlots")
    return W.list("inventory").count { it == null }
}

/** The inventory's items of the id are renamed in place (the declared equipment and banks hold no pouches). */
@Suppress("UNCHECKED_CAST")
fun replaceAllItems(player: Player, itemId: Int, replaceId: Int) {
    W.emit("replaceAllItems", itemId, replaceId)
    for (o in W.list("inventory")) {
        val s = o as JSONArray? ?: continue
        if ((s[0] as Number).toInt() == itemId) s[0] = replaceId
    }
}

fun getTool(player: Player, pickaxe: Boolean): content.data.skill.SkillingTool? {
    W.emit("getTool", pickaxe)
    val v = W.state["tool"] ?: return null
    return content.data.skill.SkillingTool((v as Number).toInt())
}

fun getStatLevel(player: Player, skill: Int): Int {
    W.emit("statLevel", skill)
    return W.number("level")
}

fun log(origin: Class<*>, type: core.tools.Log, message: String) { W.emit("log", origin.name, type.name, message) }

fun setAttribute(entity: Entity, attribute: String, value: Any) { W.emit("setAttribute", attribute, value) }

inline fun <reified T : core.game.system.timer.RSTimer> removeTimer(entity: Entity) { W.emit("removeTimer", T::class.java.simpleName) }

inline fun <reified T : core.game.system.timer.RSTimer> spawnTimer(vararg args: Any): T {
    val row = arrayOf<Any>(T::class.java.simpleName, *args)
    W.emit("spawnTimer", *row)
    return T::class.java.getConstructor(List::class.java).newInstance(args.toList())
}

fun registerTimer(entity: Entity, timer: core.game.system.timer.RSTimer?) {
    if (timer == null) return
    W.emit("registerTimer", timer.javaClass.simpleName)
}
