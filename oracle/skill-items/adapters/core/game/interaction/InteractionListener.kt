package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: keeps what a listener registers, in order, for the driver. */
interface InteractionListener {
    val ITEM
        get() = IntType.ITEM
    fun onUseWith(type: IntType, used: Int, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.registerUse(type.name, intArrayOf(used), with, handler)
    }
    fun onUseWith(type: IntType, used: IntArray, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.registerUse(type.name, used, with, handler)
    }
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.registerOn(type.name, id, option, handler)
    }
    fun defineListeners()
}
