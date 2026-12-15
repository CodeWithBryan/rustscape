package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: keeps the handlers a listener registers for the driver; each registration is recorded. */
interface InteractionListener {
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        on(intArrayOf(id), type, *option, handler = handler)
    }
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        for (o in option) for (id in ids) {
            W.emit("on", type.name, id, o)
            W.handlers[type.name + "|" + id + "|" + o] = handler
        }
    }
    fun on(type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        for (o in option) {
            W.emit("onOption", type.name, o)
            W.handlers[type.name + "|" + o] = handler
        }
    }
    fun defineListeners()
}
