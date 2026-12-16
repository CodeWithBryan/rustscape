package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player

/** Adapter: the one registration KeldagrimListeners makes, recorded with its handler kept for the driver. */
interface InteractionListener {
    fun defineListeners()
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        oracle.W.listen(id, type.name, option, handler)
    }
}
