package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

// Adapter: the members MillingListener calls, each registration recorded with its arguments and the handler kept for
// the driver. The original's registry (InteractionListeners) is not here.
interface InteractionListener {
    val SCENERY
        get() = IntType.SCENERY

    fun defineListeners()

    fun onUseWith(type: IntType, used: Int, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.useWith(type.name, intArrayOf(used), with, handler)
    }
    fun onUseWith(type: IntType, used: IntArray, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.useWith(type.name, used, with, handler)
    }
    fun defineInteraction(type: IntType, ids: IntArray, vararg options: String, persistent: Boolean = false, allowedDistance: Int = 1, handler: (player: Player, node: Node, state: Int) -> Boolean) {
        W.interaction(type.name, ids, options, persistent, allowedDistance, handler)
    }
}
