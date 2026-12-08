package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player

/** Adapter: the two registrations IncubatorHandler makes are recorded and their handlers kept for the driver. */
interface InteractionListener {
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        oracle.W.emit("on", type.name, oracle.W.ints(ids), oracle.W.list(*option))
        for (o in option) oracle.W.listeners[o] = handler
    }
    fun onUseWith(type: IntType, used: IntArray, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        oracle.W.emit("onUseWith", type.name, oracle.W.ints(used), oracle.W.ints(with))
        oracle.W.useWith = handler
    }
    fun defineListeners()
}
