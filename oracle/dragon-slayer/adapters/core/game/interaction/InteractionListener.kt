package core.game.interaction

import core.api.ContentInterface
import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.map.Location
import oracle.W

/**
 * Adapter: the `on` and `setDest` registrations DSListeners makes. Each is recorded with the type, ids and options,
 * and the handler kept under "type:id:option" (on) or "dest:type:id:option" (setDest).
 */
interface InteractionListener : ContentInterface {
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", type.name, id, option.toList().toString())
        for (o in option) W.listeners["${type.name}:$id:$o"] = handler
    }
    fun setDest(type: IntType, ids: IntArray, vararg options: String, handler: (Entity, Node) -> Location) {
        W.emit("setDest", type.name, ids.toList().toString(), options.toList().toString())
        for (id in ids) for (o in options) W.destinations["${type.name}:$id:$o"] = handler
    }
    fun defineListeners()
}
