package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player

/** Adapter: LunarData's HunterKitInteraction compiles against these (the corpus does not run it); the
 *  id-array form records MagicAltarListener's registration and keeps its handler for the driver. */
enum class IntType { ITEM, SCENERY, NPC, GROUND_ITEM, PLAYER }
interface InteractionListener {
    fun defineListeners()
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) { }
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        oracle.W.registered(ids.toList(), type.name, option.toList())
        oracle.W.interaction = handler
    }
}
