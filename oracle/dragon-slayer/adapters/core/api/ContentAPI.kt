package core.api

import content.data.Quests
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.scenery.Scenery
import oracle.W

/*
 * Adapter: the ContentAPI functions this content calls, recorded with their arguments and answered from the case's
 * declared state (the ContentAPI bodies have their own corpus, content-api-oracle). calculateDragonfireMaxHit is
 * compile-only (Elvarg's swing handler is not driven).
 */

fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("autowalkDoor", (entity as Player).index, door!!.who())
    return true
}

fun getQuestStage(player: Player, quest: Quests): Int {
    W.emit("apiQuestStage", player.index, quest.name)
    val stages = W.player(player.index)["apiStages"] as org.json.simple.JSONObject?
    return (stages?.get(quest.name) as Number?)?.toInt() ?: 0
}

fun sendMessage(player: Player, message: String) {
    W.emit("apiSendMessage", player.index, message)
}

fun setVarp(player: Player, varp: Int, value: Int) {
    W.emit("setVarp", player.index, varp, value)
}

fun calculateDragonfireMaxHit(entity: Entity, maxDamage: Int, wyvern: Boolean = false, unprotectableDamage: Int = 0, sendMessage: Boolean = false): Int {
    throw IllegalStateException("not modelled")
}
