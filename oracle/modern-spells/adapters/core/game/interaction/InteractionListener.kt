package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player

/** Adapter: LunarData's HunterKitInteraction compiles against these; the corpus does not run it. */
enum class IntType { ITEM, SCENERY, NPC, GROUND_ITEM, PLAYER }
interface InteractionListener {
    fun defineListeners()
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) { }
}
