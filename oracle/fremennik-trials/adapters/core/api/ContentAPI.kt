package core.api

import content.data.Quests
import core.game.dialogue.DialogueFile
import core.game.dialogue.FacialExpression
import core.game.interaction.QueueStrength
import core.game.node.entity.Entity
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.node.scenery.Scenery
import core.game.world.map.Location
import core.game.world.update.flag.context.Animation
import oracle.W

/*
 * Adapter: the ContentAPI members the classes call, each recorded and answered from the case's state (oracle.W):
 * service inputs, not ports. Item changes go through the player's containers (recorded there); the dialogue senders
 * record the message as given (splitLines is world::content_api's, its own corpus).
 */

fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean = player.inventory.contains(id, amount)

fun sendMessage(player: Player, message: String) = player.sendMessage(message)

fun <T> getAttribute(entity: Entity, attribute: String, default: T): T = entity.getAttribute(attribute, default)

fun <T> setAttribute(entity: Entity, attribute: String, value: T) = entity.setAttribute(attribute, value)

fun removeAttribute(entity: Entity, attribute: String) = entity.removeAttribute(attribute)

fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    item ?: return false
    val it = when (item) {
        is Item -> item
        is Int -> Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    return when (container) {
        Container.INVENTORY -> player.inventory.remove(it)
        Container.EQUIPMENT -> player.equipment.remove(it)
        Container.BANK -> throw IllegalStateException("removeItem from the bank is not modelled")
    }
}

fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    val cont = when (container) {
        Container.INVENTORY -> player.inventory
        Container.EQUIPMENT -> player.equipment
        Container.BANK -> throw IllegalStateException("addItem to the bank is not modelled")
    }
    return cont.add(Item(id, amount))
}

fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) {
    W.emit("addItemOrDrop", id, amount)
    W.give(id, amount)
}

fun sendDialogue(player: Player, message: String) {
    W.emit("sendDialogue", message)
}

fun sendNPCDialogue(player: Player, npc: Int, msg: String, expr: FacialExpression = FacialExpression.NEUTRAL, hide: Boolean = false) {
    W.emit("sendNPCDialogue", npc, msg, expr.name, hide)
}

fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    val animation = when (anim) {
        is Int -> Animation(anim)
        is Animation -> anim
        else -> throw IllegalStateException("Invalid value passed for anim")
    }
    W.emit("apiAnimate", W.name(entity), animation.id, forced)
}

fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("autowalkDoor", W.name(entity), W.name(door))
    return true
}

fun isQuestComplete(player: Player, quest: Quests): Boolean = W.flag("complete")

fun getQuestStage(player: Player, quest: Quests): Int = W.integer("stage", 0)

fun getQuestPoints(player: Player): Int = W.integer("questPoints", 0)

@Suppress("UNCHECKED_CAST")
fun getMasteredSkillNames(player: Player): List<String> {
    val m = W.get("mastered") as org.json.simple.JSONArray? ?: return ArrayList()
    return ArrayList(m as List<String>)
}

fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.emit("queueScript", W.name(entity), delay, strength.name, persist)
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

fun sendChat(entity: Entity, message: String, delay: Int = -1) {
    if (delay > -1) throw IllegalStateException("a delayed sendChat is not modelled")
    entity.sendChat(message)
}

fun getScenery(x: Int, y: Int, z: Int): Scenery? {
    W.emit("getScenery", W.list(x, y, z))
    for (o in W.worldList("scenery")) {
        val a = o as org.json.simple.JSONArray
        if (W.n(a, 1) == x && W.n(a, 2) == y && W.n(a, 3) == z) return Scenery(W.n(a, 0), Location(x, y, z))
    }
    return null
}

fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    player.dialogueInterpreter.close()
    when (dialogue) {
        is Int -> player.dialogueInterpreter.open(dialogue, *args)
        is DialogueFile -> player.dialogueInterpreter.open(dialogue, *args)
        else -> throw IllegalStateException("openDialogue of " + dialogue.javaClass.simpleName)
    }
}

fun findNPC(id: Int): NPC? = core.game.world.repository.Repository.findNPC(id)

fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    W.emit("audio", id, delay, loops)
}

fun openInterface(player: Player, id: Int) {
    W.emit("openInterface", id)
}
