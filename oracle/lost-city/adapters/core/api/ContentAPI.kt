package core.api

import content.data.Quests
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.TeleportManager
import core.game.node.item.Item
import core.game.node.scenery.Scenery
import core.game.world.map.Location
import oracle.W

/**
 * Adapter: the ContentAPI members LostCityListeners and TreeSpiritNPC call, each recorded; reads answer the case's
 * state ("equipment" ids, "stage", "complete", "remove"). runTask records its delay and repeat count and keeps the
 * task for the driver (one run: repeatTimes 1). Not a port.
 */
fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("handleAutowalkDoor", W.name(entity), door?.id, W.loc(door?.location))
    return true
}

fun inEquipment(player: Player, id: Int, amount: Int = 1): Boolean {
    W.emit("inEquipment", id, amount)
    val held = W.get("equipment") as org.json.simple.JSONArray?
    return held != null && held.any { (it as Number).toInt() == id }
}

fun getQuestStage(player: Player, quest: Quests): Int {
    W.emit("getQuestStage", quest.name)
    return W.integer("stage", 0)
}

fun setQuestStage(player: Player, quest: Quests, stage: Int) = W.emit("setQuestStage", quest.name, stage)

fun isQuestComplete(player: Player, quest: Quests): Boolean {
    W.emit("isQuestComplete", quest.name)
    return W.flag("complete")
}

fun finishQuest(player: Player, quest: Quests) = W.emit("finishQuest", quest.name)

fun sendMessage(player: Player, message: String) = W.emit("message", message)

fun sendDialogue(player: Player, message: String) = W.emit("sendDialogue", message)

fun teleport(entity: Entity, loc: Location, type: TeleportManager.TeleportType = TeleportManager.TeleportType.INSTANT): Boolean {
    W.emit("teleport", W.name(entity), W.loc(loc), type.name)
    return true
}

fun runTask(entity: Entity, delay: Int = 0, repeatTimes: Int = 1, task: () -> Unit) {
    W.emit("runTask", W.name(entity), delay, repeatTimes)
    W.task = task
}

fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    val it = item as Item
    W.emit("removeItem", it.id, it.amount, container.name)
    return W.get("remove") == null || W.flag("remove")
}

fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    W.emit("addItem", id, amount, container.name)
    return true
}
