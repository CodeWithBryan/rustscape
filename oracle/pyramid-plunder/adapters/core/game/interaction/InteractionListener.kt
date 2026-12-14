package core.game.interaction

import core.api.ContentInterface
import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/**
 * Adapter: the two `on` registrations the minigame makes. Each id and option is recorded with the type and the
 * handler's class, and the handler kept under "id:type:option" (options lowercased, as the original's keys).
 */
interface InteractionListener : ContentInterface {
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        on(intArrayOf(id), type, *option, handler = handler)
    }
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        for (id in ids) for (o in option) {
            W.emit("on", id, type.name, o, handler.javaClass.name)
            W.handlers["$id:${type.ordinal}:${o.lowercase()}"] = handler
        }
    }
    fun defineListeners()
}
