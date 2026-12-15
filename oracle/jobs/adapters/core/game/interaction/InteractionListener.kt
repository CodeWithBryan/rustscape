package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the two `on` registrations the jobs listeners make, recorded with the handler kept by type. Not a port. */
interface InteractionListener {
    val ITEM: IntType
        get() = IntType.ITEM
    val NPC: IntType
        get() = IntType.NPC
    fun defineListeners()
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", listOf(id), type.name, option.toList(), handler.javaClass.name)
        W.handlers[type.name] = handler
    }
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", ids.toList(), type.name, option.toList(), handler.javaClass.name)
        W.handlers[type.name] = handler
    }
}
