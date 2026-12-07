package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: keeps the handler a listener registers for the driver; each id's registration is recorded. */
interface InteractionListener {
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        for (id in ids) for (o in option) W.register("listener." + type.name, o, id, handler.javaClass.name)
        W.listener = handler
    }
    fun defineListeners()
}
