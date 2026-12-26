package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: InteractionListener.on(id, type, options, handler), recorded "on", the handler kept. Not a port. */
interface InteractionListener {
    fun defineListeners()
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", id, type.name, option.joinToString(","))
        W.handlers["on:$id:${option.joinToString(",")}"] = handler
    }
}
