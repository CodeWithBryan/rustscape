package core.game.interaction

import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.map.Location
import oracle.W

/** Adapter: the two registrations the listener makes, recorded with the handler kept. Not a port. */
interface InteractionListener {
    fun defineListeners()
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", id, type.name, option.toList().toString(), handler.javaClass.name.substringAfterLast('.'))
        W.handlers["on"] = handler
    }
    fun setDest(type: IntType, ids: IntArray, vararg options: String, handler: (Entity, Node) -> Location) {
        W.emit("setDest", type.name, ids.toList().toString(), options.toList().toString(), handler.javaClass.name.substringAfterLast('.'))
        W.handlers["dest"] = handler
    }
}
