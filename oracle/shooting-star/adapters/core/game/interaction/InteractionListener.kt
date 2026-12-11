package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: on() records the registration and keeps the handler under each option. */
interface InteractionListener {
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        on(intArrayOf(id), type, *option, handler = handler)
    }
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", W.ints(*ids), type.name, W.list(arrayOf<Any>(*option)))
        for (o in option) oracle.Oracle.listeners[type.name + ":" + o] = handler
    }
    fun defineListeners()
}
