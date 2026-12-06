@file:JvmName("ContentAPIKt")
package core.api

import content.data.Quests
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the player's attribute map of the case. */
@Suppress("UNCHECKED_CAST")
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    W.emit("getAttribute", attribute)
    return (W.attributes[attribute] ?: default) as T
}

/** Adapter: records the call. */
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) { W.emit("setVarp", varpIndex, value, save) }

/** Adapter: the declared equipment. */
fun inEquipment(player: Player, id: Int, amount: Int = 1): Boolean {
    W.emit("inEquipment", id, amount)
    return W.equipped(id)
}

/** Adapter: records the reward. */
fun rewardXP(player: Player, skill: Int, amount: Double) { W.emit("rewardXP", skill, W.bits(amount)) }

/** Adapter: the declared answer for the quest's requirements. */
fun hasRequirement(player: Player, quest: Quests, message: Boolean = true): Boolean {
    W.emit("hasRequirement", quest.name, message)
    return W.questMet(quest.name)
}
