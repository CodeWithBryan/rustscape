package core.api

import content.data.Quests
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import oracle.W

/*
 * Adapter: the ContentAPI functions this content calls. getQuestStage, setQuestStage, animate and sendMessage are
 * recorded with their arguments and answered from the case's declared state (the ContentAPI bodies have their own
 * corpus, content-api-oracle); removeItem and addItem go to the recording inventory's remove and add (their
 * INVENTORY branch, the only one these classes reach) and sendChat to the entity's (its delay -1 branch).
 */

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

fun <T> removeItem(player: Player, item: T): Boolean {
    item ?: return false
    val it = when (item) {
        is Item -> item
        is Int -> Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    return player.inventory.remove(it)
}

fun addItem(player: Player, id: Int, amount: Int = 1): Boolean {
    return player.inventory.add(Item(id, amount))
}

fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    W.emit("apiAnimate", entity.who(), anim, forced)
}

fun sendChat(entity: Entity, message: String, delay: Int = -1) {
    if (delay > -1) throw IllegalStateException("sendChat with a delay is not modelled")
    entity.sendChat(message)
}

fun sendMessage(player: Player, message: String) {
    W.emit("apiSendMessage", player.index, message)
}
