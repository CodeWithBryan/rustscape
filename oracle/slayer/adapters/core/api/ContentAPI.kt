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
@JvmOverloads
fun hasRequirement(player: Player, quest: Quests, message: Boolean = true): Boolean {
    W.emit("hasRequirement", quest.name, message)
    return W.questMet(quest.name)
}

/** Adapter: the declared equipment by slot ordinal ("slots"). */
fun getItemFromEquipment(player: Player, slot: EquipmentSlot): core.game.node.item.Item? {
    W.emit("equipment", slot.ordinal)
    val id = (W.state["slots"] as org.json.simple.JSONObject?)?.get(slot.ordinal.toString()) as Number?
    return id?.let { core.game.node.item.Item(it.toInt()) }
}

/** Adapter: the attribute map of the case. */
fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    W.emit("setAttribute", attribute, value)
    W.attributes[attribute] = value as Any
}

/** Adapter: the attribute map of the case. */
fun removeAttribute(entity: Entity, attribute: String) {
    W.emit("removeAttribute", attribute)
    W.attributes.remove(attribute)
}

/** Adapter: records the walk. */
fun forceWalk(entity: Entity, dest: core.game.world.map.Location, type: String) { W.emit("forceWalk", type) }

/** Adapter: the declared answer ("removes"). */
fun <T> removeItem(player: Player, item: T): Boolean {
    W.emit("removeItem", item)
    return W.state["removes"] == true
}

/** Adapter: records the message. */
fun sendMessage(player: Player, message: String) { W.emit("message", message) }

// The pathfinder is not modelled: the call is recorded and answers the centre moved east by the radius.
fun getPathableRandomLocalCoordinate(target: Entity, radius: Int, center: core.game.world.map.Location, maxAttempts: Int = 3): core.game.world.map.Location {
    W.emit("pathableRandom", target.who(), radius, center.x, center.y, center.z, maxAttempts)
    return core.game.world.map.Location(center.x + radius, center.y, center.z)
}
