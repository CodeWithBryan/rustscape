package core.api

import content.data.Quests
import core.game.dialogue.DialogueFile
import core.game.dialogue.FacialExpression
import core.game.interaction.QueueStrength
import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.combat.ImpactHandler
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.TeleportManager
import core.game.node.item.Item
import core.game.node.scenery.Scenery
import core.game.world.map.Direction
import core.game.world.map.Location
import core.game.world.update.flag.context.Graphics
import oracle.W

/**
 * Adapter: the ContentAPI members the Plague City classes call, with the original signatures and defaults, each
 * recorded; reads answer the case's declared state (oracle.W). The attribute store strips "/save:" as GameAttributes
 * does. queueScript keeps the script for the driver; delayScript and stopExecuting answer false and true. Not a port.
 */
class ContainerisedItem(val container: String?, val itemId: Int) {
    fun exists(): Boolean = container != null && itemId > -1
}

private fun itemOf(item: Any?): Item = when (item) {
    is Item -> item
    is Int -> Item(item)
    else -> throw IllegalStateException("Invalid value passed for item")
}

fun sendMessage(player: Player, message: String) = W.emit("message", message)

fun sendDialogue(player: Player, message: String) = W.emit("sendDialogue", message)

fun sendDialogueLines(player: Player, vararg message: String) = W.emit("sendDialogueLines", W.list(*message))

fun sendItemDialogue(player: Player, item: Any, message: String) {
    val id = when (item) {
        is Item -> item.id
        is Int -> item
        else -> throw java.lang.IllegalArgumentException("Expected an Item or an Int, got ${item::class.java.simpleName}.")
    }
    W.emit("sendItemDialogue", id, message)
}

fun sendPlayerDialogue(player: Player, msg: String, expr: FacialExpression = FacialExpression.NEUTRAL, hide: Boolean = false) =
    W.emit("sendPlayerDialogue", msg, expr.name, hide)

fun sendNPCDialogue(player: Player, npc: Int, msg: String, expr: FacialExpression = FacialExpression.NEUTRAL, hide: Boolean = false) =
    W.emit("sendNPCDialogue", npc, msg, expr.name, hide)

fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    val what: Any = if (dialogue is DialogueFile) dialogue.javaClass.name.substringAfterLast('.') else dialogue
    W.emit("openDialogue", what, W.list(*args.map { W.name(it) }.toTypedArray()))
    if (dialogue is DialogueFile) {
        dialogue.player = player
        dialogue.npc = args.firstOrNull() as? NPC
        W.file = dialogue
    }
}

fun openInterface(player: Player, id: Int) = W.emit("openInterface", id)

fun setInterfaceText(player: Player, string: String, iface: Int, child: Int) = W.emit("setInterfaceText", string, iface, child)

fun getQuestStage(player: Player, quest: Quests): Int {
    W.emit("getQuestStage", quest.name)
    return W.stage
}

fun setQuestStage(player: Player, quest: Quests, stage: Int) {
    W.emit("setQuestStage", quest.name, stage)
    W.stage = stage
}

fun isQuestComplete(player: Player, quest: Quests): Boolean {
    W.emit("isQuestComplete", quest.name)
    return W.flag("complete")
}

fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("handleAutowalkDoor", W.name(entity), W.name(door))
    return true
}

fun replaceScenery(toReplace: Scenery, with: Int, forTicks: Int, loc: Location? = null) =
    W.emit("replaceScenery", W.name(toReplace), with, forTicks, W.loc(loc))

fun addScenery(sceneryId: Int, location: Location, rotation: Int = 0, type: Int = 22): Scenery {
    W.emit("addScenery", sceneryId, W.loc(location), rotation, type)
    return Scenery(sceneryId, location)
}

fun removeScenery(scenery: Scenery) = W.emit("removeScenery", W.name(scenery))

fun getScenery(x: Int, y: Int, z: Int): Scenery? = getScenery(Location(x, y, z))

fun getScenery(loc: Location): Scenery? {
    W.emit("getScenery", W.loc(loc))
    val all = W.state["scenery"] as org.json.simple.JSONArray? ?: return null
    for (o in all) {
        val a = o as org.json.simple.JSONArray
        val n = { k: Int -> (a[k] as Number).toInt() }
        if (n(1) == loc.x && n(2) == loc.y && n(3) == loc.z) return Scenery(n(0), loc)
    }
    return null
}

fun location(x: Int, y: Int, z: Int): Location = Location.create(x, y, z)

fun teleport(entity: Entity, loc: Location, type: TeleportManager.TeleportType = TeleportManager.TeleportType.INSTANT): Boolean {
    W.emit("teleport", W.name(entity), W.loc(loc), type.name)
    return true
}

fun face(entity: Entity, toFace: Node, duration: Int = -1) = W.emit("face", W.name(entity), W.name(toFace), duration)

fun resetFace(entity: Entity) = W.emit("resetFace", W.name(entity))

fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) = W.emit("animate", W.name(entity), anim, forced)

fun animateScenery(player: Player, obj: Scenery, animationId: Int, global: Boolean = false) =
    W.emit("animateScenery", W.name(obj), animationId, global)

fun sendChat(entity: Entity, message: String, delay: Int = -1) = W.emit("sendChat", W.name(entity), message, delay)

fun <G> sendGraphics(gfx: G, location: Location) {
    val g = gfx as Graphics
    W.emit("sendGraphics", g.id, g.height, W.loc(location))
}

fun impact(entity: Entity, amount: Int, type: ImpactHandler.HitsplatType = ImpactHandler.HitsplatType.NORMAL) =
    W.emit("impact", W.name(entity), amount, type.name)

fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) = W.emit("setVarbit", varbitId, value, save)

fun forceWalk(entity: Entity, dest: Location, type: String) = W.emit("forceWalk", W.name(entity), W.loc(dest), type)

fun forceMove(player: Player, start: Location, dest: Location, startArrive: Int, destArrive: Int, dir: Direction? = null, anim: Int = 819, callback: (() -> Unit)? = null) =
    W.emit("forceMove", W.loc(start), W.loc(dest), startArrive, destArrive, dir?.name, anim, callback != null)

fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.emit("queueScript", W.name(entity), delay, strength.name, persist, W.scripts.size)
    W.scripts.add(script)
}

fun delayScript(entity: Entity, ticks: Int): Boolean {
    W.emit("delayScript", W.name(entity), ticks)
    return false
}

fun stopExecuting(entity: Entity): Boolean {
    W.emit("stopExecuting", W.name(entity))
    return true
}

@Suppress("UNCHECKED_CAST")
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    W.emit("getAttribute", W.name(entity), attribute, default)
    return (W.attributes[W.strip(attribute)] ?: default) as T
}

fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    W.emit("setAttribute", W.name(entity), attribute, value)
    W.attributes[W.strip(attribute)] = value
}

fun removeAttribute(entity: Entity, attribute: String) {
    W.emit("removeAttribute", W.name(entity), attribute)
    W.attributes.remove(W.strip(attribute))
}

fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    item ?: return false
    val it = itemOf(item)
    W.emit("removeItem", it.id, it.amount, container.name)
    if (container != Container.INVENTORY || W.amount(it.id) < it.amount) return false
    var left = it.amount
    val stacks = W.inventory.iterator()
    while (left > 0 && stacks.hasNext()) {
        val s = stacks.next()
        if (s[0] != it.id) continue
        val take = minOf(left, s[1])
        s[1] -= take
        left -= take
        if (s[1] == 0) stacks.remove()
    }
    return true
}

fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    W.emit("addItem", id, amount, container.name)
    if (W.flag("addFails")) return false
    W.inventory.add(intArrayOf(id, amount))
    return true
}

fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean {
    W.emit("inInventory", id, amount)
    return W.amount(id) >= amount
}

fun inEquipment(player: Player, id: Int, amount: Int = 1): Boolean {
    W.emit("inEquipment", id, amount)
    return W.holds("equipment", id)
}

fun hasAnItem(player: Player, id: Int, checkInactiveBank: Boolean = false, checkPOH: Boolean = false): ContainerisedItem {
    W.emit("hasAnItem", id, checkInactiveBank, checkPOH)
    val where = when {
        W.amount(id) > 0 -> "inventory"
        W.holds("equipment", id) -> "equipment"
        W.holds("elsewhere", id) -> "bank"
        else -> null
    }
    return ContainerisedItem(where, if (where == null) -1 else id)
}

fun hasSpaceFor(player: Player, item: Item): Boolean {
    W.emit("hasSpaceFor", item.id, item.amount)
    return W.integer("freeSlots", 10) > 0
}

fun freeSlots(player: Player): Int {
    W.emit("freeSlots")
    return W.integer("freeSlots", 10)
}
