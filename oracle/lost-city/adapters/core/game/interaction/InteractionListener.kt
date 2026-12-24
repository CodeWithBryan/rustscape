package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the two registrations the listener makes, recorded with the handler kept. Not a port. */
interface InteractionListener {
    fun defineListeners()
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", id, type.name, option.toList().toString(), handler.javaClass.name.substringAfterLast('.'))
        W.handlers["on"] = handler
    }
    fun onUseWith(type: IntType, used: Int, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.emit("onUseWith", type.name, used, with.toList().toString(), handler.javaClass.name.substringAfterLast('.'))
        W.handlers["use"] = handler
    }
}
