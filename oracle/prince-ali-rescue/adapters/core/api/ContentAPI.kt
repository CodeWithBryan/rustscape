package core.api

import content.data.Quests
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.node.scenery.Scenery
import core.game.world.GameWorld
import oracle.W

/*
 * Adapter: the ContentAPI functions this content calls. handleAutowalkDoor, getQuestStage, setQuestStage,
 * sendDialogue and sendMessage are recorded with their arguments and answered from the case's declared state (the
 * ContentAPI bodies have their own corpus, content-api-oracle); getAttribute, setAttribute, removeItem (its
 * INVENTORY branch) and getWorldTicks are the original text over the recording player and world.
 */

fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("autowalkDoor", (entity as Player).index, door!!.id, W.loc(door.location))
    return true
}

fun getQuestStage(player: Player, quest: Quests): Int {
    W.emit("apiQuestStage", player.index, quest.name)
    return (W.player(player.index)["questStage"] as Number?)?.toInt() ?: 0
}

fun setQuestStage(player: Player, quest: Quests, stage: Int) {
    W.emit("apiSetQuestStage", player.index, quest.name, stage)
    // The repository's monotonic setStage (a lower stage is logged and not stored).
    val now = (W.player(player.index)["questStage"] as Number?)?.toInt() ?: 0
    if (now < stage) W.player(player.index)["questStage"] = stage.toLong()
}

fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    return (entity as Player).getAttribute(attribute, default)
}

fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    (entity as Player).setAttribute(attribute, value)
}

fun <T> removeItem(player: Player, item: T): Boolean {
    item ?: return false
    val it = when (item) {
        is Item -> item
        is Int -> Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    return player.inventory.remove(it)
}

fun getWorldTicks(): Int {
    return GameWorld.ticks
}

fun sendDialogue(player: Player, message: String) {
    W.emit("apiSendDialogue", player.index, message)
}

fun sendMessage(player: Player, message: String) {
    W.emit("apiSendMessage", player.index, message)
}
