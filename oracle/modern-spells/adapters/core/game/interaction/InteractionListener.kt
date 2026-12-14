package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player

/** Adapter: each form records its registration (HunterKitInteraction's id, MagicAltarListener's id array,
 *  MTAListeners' setDest) and keeps the handler for the driver. */
enum class IntType { ITEM, SCENERY, NPC, GROUND_ITEM, PLAYER }
interface InteractionListener {
    fun defineListeners()
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        oracle.W.registered(listOf(id), type.name, option.toList())
        oracle.W.interaction = handler
        oracle.W.interactions[id] = handler
    }
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        oracle.W.registered(ids.toList(), type.name, option.toList())
        oracle.W.interaction = handler
    }
    fun setDest(type: IntType, ids: IntArray, vararg options: String, handler: (core.game.node.entity.Entity, Node) -> core.game.world.map.Location) {
        oracle.W.registered(ids.toList(), "setDest:" + type.name, options.toList())
        oracle.W.destination = handler
    }
}
