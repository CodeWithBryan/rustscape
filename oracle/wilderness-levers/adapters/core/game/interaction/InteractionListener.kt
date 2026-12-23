package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the registration WildernessGateHandler makes, recorded with its handler kept for the case. */
interface InteractionListener {
    fun defineListeners()
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.listen(ids, type.ordinal, option.toList(), handler)
    }
}
