package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import oracle.W

// Adapters: each answers from the case's declared state or records its call.

@JvmOverloads
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1) { W.emit("audio", id, delay, loops) }

/** At least the amount held. */
@JvmOverloads
fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean {
    val held = W.amount(id) >= amount
    W.emit("inInventory", id, amount, held)
    return held
}

fun lock(entity: Entity, duration: Int) { W.emit("lock", duration) }

@JvmOverloads
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    val id = when (anim) {
        is Int -> anim
        is core.game.world.update.flag.context.Animation -> anim.id
        else -> throw IllegalStateException("Invalid value passed for anim")
    }
    W.emit("animate", id, forced)
}

/** A removal succeeds when at least the amount is held. */
@JvmOverloads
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

/** An addition succeeds while the case's `room` lasts. */
@JvmOverloads
fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    val added = W.room()
    if (added) W.give(id, amount)
    W.emit("addItem", id, amount, container.name, added)
    return added
}

fun rewardXP(player: Player, skill: Int, amount: Double) { W.emit("rewardXP", skill, W.bits(amount)) }

/** The case's `quests` (names of the complete ones). */
fun isQuestComplete(player: Player, quest: content.data.Quests): Boolean {
    val done = W.listed("quests", quest.name)
    W.emit("isQuestComplete", quest.name, done)
    return done
}

@JvmOverloads
fun face(entity: Entity, toFace: core.game.node.Node, duration: Int = -1) {
    val at = toFace as core.game.world.map.Location
    W.emit("face", at.x, at.y, at.z, duration)
}

fun sendDialogue(player: Player, message: String) { W.emit("sendDialogue", message) }

fun sendMessage(player: Player, message: String) { W.emit("sendMessage", message) }

fun getDynLevel(entity: Entity, skill: Int): Int {
    val level = W.number("level")
    W.emit("getDynLevel", skill, level)
    return level
}

fun amountInInventory(player: Player, id: Int): Int {
    val amount = W.amount(id)
    W.emit("amountInInventory", id, amount)
    return amount
}

/**
 * A skill dialogue is opened; a DialogueFile is kept for the driver's `fileNext` and handled with (0, -1), as the
 * interpreter's open (EmptyPlugin.open's `interpreter.handle(0, 0)`, which hands a file `buttonId - 1`) does once it has
 * loaded the file's player.
 */
fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    W.emit("openDialogue", dialogue.javaClass.superclass.simpleName)
    when (dialogue) {
        is core.game.dialogue.SkillDialogueHandler -> dialogue.open()
        is core.game.dialogue.DialogueFile -> {
            dialogue.player = player
            W.file = dialogue
            dialogue.handle(0, -1)
        }
        else -> throw IllegalStateException("not a skill dialogue")
    }
}

/** ItemDefinition.forId(id).name: the case's `names`. */
fun getItemName(id: Int): String = core.cache.def.impl.ItemDefinition.forId(id).name

/** The packet dispatch's sendString, recorded as the dispatch adapter records it. */
fun setInterfaceText(player: Player, string: String, iface: Int, child: Int) { W.emit("sendString", string, iface, child) }

@JvmOverloads
fun sendItemOnInterface(player: Player, iface: Int, child: Int, item: Int, amount: Int = 1) {
    W.emit("sendItemOnInterface", iface, child, item, amount)
}

fun openInterface(player: Player, id: Int) { W.emit("openInterface", id) }

/** The interface manager's close, recorded as the Player adapter's close. */
fun closeInterface(player: Player) { W.emit("closeInterfaces") }

fun submitIndividualPulse(entity: Entity, pulse: core.game.system.task.Pulse) { W.run(pulse) }

/** The case's `attrs` (key -> Int), recorded. */
@Suppress("UNCHECKED_CAST")
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    val attrs = W.state["attrs"] as org.json.simple.JSONObject?
    val v = attrs?.get(attribute)
    val value = if (v == null) default else if (v is Number) v.toInt() as T else v as T
    W.emit("getAttribute", attribute, value)
    return value
}

@Suppress("UNCHECKED_CAST")
fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    var attrs = W.state["attrs"] as org.json.simple.JSONObject?
    if (attrs == null) {
        attrs = org.json.simple.JSONObject()
        (W.state as java.util.HashMap<Any, Any>)["attrs"] = attrs
    }
    (attrs as java.util.HashMap<Any, Any?>)[attribute] = if (value is Int) value.toLong() else value
    W.emit("setAttribute", attribute, value)
}

fun removeAttributes(entity: Entity, vararg attributes: String) {
    val attrs = W.state["attrs"] as org.json.simple.JSONObject?
    for (a in attributes) attrs?.remove(a)
    W.emit("removeAttributes", attributes.toList())
}

fun stopWalk(entity: Entity) { W.emit("stopWalk") }

fun forceWalk(entity: Entity, dest: core.game.world.map.Location, type: String) { W.emit("forceWalk", dest.x, dest.y, dest.z, type) }

/** The case's `levels` (skill -> level, 1 without one). */
fun hasLevelDyn(player: Player, skill: Int, level: Int): Boolean {
    val levels = W.state["levels"] as org.json.simple.JSONObject?
    val have = (levels?.get(skill.toString()) as Number?)?.toInt() ?: 1
    val met = have >= level
    W.emit("hasLevelDyn", skill, level, met)
    return met
}

fun sendDialogueOptions(player: Player, title: String, vararg options: String) {
    val list = org.json.simple.JSONArray()
    for (o in options) list.add(o)
    W.emit("sendDialogueOptions", title, list)
}

/** Kept for the driver's `action` op. */
fun addDialogueAction(player: Player, action: core.game.dialogue.DialogueAction) {
    W.emit("addDialogueAction")
    W.action = action
}

fun sendItemDialogue(player: Player, item: Any, message: String) {
    val id = when (item) {
        is Item -> item.id
        is Int -> item
        else -> throw java.lang.IllegalArgumentException("Expected an Item or an Int")
    }
    W.emit("sendItemDialogue", id, message)
}

/** The case's `levels` (skill -> level, 1 without one). */
fun getStatLevel(entity: Entity, skill: Int): Int {
    val levels = W.state["levels"] as org.json.simple.JSONObject?
    val level = (levels?.get(skill.toString()) as Number?)?.toInt() ?: 1
    W.emit("getStatLevel", skill, level)
    return level
}

/** Recorded only: the inventory addition or the ground drop is not modelled. */
@JvmOverloads
fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) { W.emit("addItemOrDrop", id, amount) }

/** The case's `varp` (0 without one), recorded. */
fun getVarp(player: Player, varpIndex: Int): Int {
    val v = if (W.state.get("varp") == null) 0 else W.number("varp")
    W.emit("getVarp", varpIndex, v)
    return v
}

/** Recorded, and the case's `varp` set. */
@JvmOverloads
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) {
    W.state.put("varp", value.toLong())
    W.emit("setVarp", varpIndex, value, save)
}

/** The case's `varbits` (0 without one), recorded. */
fun getVarbit(player: Player, varbitId: Int): Int {
    val v = W.varbit(varbitId)
    W.emit("getVarbit", varbitId, v)
    return v
}

/** Recorded, and the case's `varbits` set (the definition's mask is not modelled). */
@JvmOverloads
fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) {
    W.setVarbit(varbitId, value)
    W.emit("setVarbit", varbitId, value, save)
}

/** Recorded with the key given; the case's `attrs` entry of that key removed. */
fun removeAttribute(entity: Entity, attribute: String) {
    (W.state["attrs"] as org.json.simple.JSONObject?)?.remove(attribute)
    W.emit("removeAttribute", attribute)
}

/** Recorded with the location (the GroundItem is not modelled). */
fun produceGroundItem(owner: Player?, id: Int, amount: Int, location: core.game.world.map.Location) {
    W.emit("produceGroundItem", id, amount, location.x, location.y, location.z)
}

/** The case's `ammo` for the AMMO slot (none for another slot), recorded. */
fun getItemFromEquipment(player: Player, slot: EquipmentSlot): Item? {
    val item = if (slot == EquipmentSlot.AMMO) W.ammo() else null
    W.emit("getItemFromEquipment", slot.name, item?.id ?: -1)
    return item
}

/** The case's `ammo` amount when its id is the one asked, else 0, recorded. */
fun amountInEquipment(player: Player, id: Int): Int {
    val ammo = W.ammo()
    val amount = if (ammo != null && ammo.id == id) ammo.amount else 0
    W.emit("amountInEquipment", id, amount)
    return amount
}

/** Recorded; the equipment's AMMO slot sets the case's `ammo`. */
@JvmOverloads
fun replaceSlot(player: Player, slot: Int, item: Item, currentItem: Item? = null, container: Container = Container.INVENTORY): Item? {
    W.emit("apiReplaceSlot", slot, item.id, item.amount, container.name)
    if (container == Container.EQUIPMENT && slot == EquipmentSlot.AMMO.ordinal) W.setAmmo(item.id, item.amount)
    return null
}

/** SystemLogger's entry, recorded with the origin's simple name. */
fun log(origin: Class<*>, type: core.tools.Log, message: String) { W.emit("log", origin.simpleName, type.name, message) }

/** The inventory adapter's freeSlots (the case's `free`). */
fun freeSlots(player: Player): Int = player.inventory.freeSlots()
