package core.game.interaction

import core.api.ContentInterface
import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/**
 * Adapter: the registrations these listeners make. `onUseWith` records each pair with the type and keeps the handler
 * under "type:used:with"; `defineInteraction` records the type, ids, options and the metadata's distance and
 * persistence, and keeps the handler under "interaction:type:id:option".
 */
interface InteractionListener : ContentInterface {
    fun onUseWith(type: IntType, used: Int, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        for (w in with) {
            W.emit("onUseWith", type.name, used, w)
            W.handlers["${type.ordinal}:$used:$w"] = handler
        }
    }
    fun defineInteraction(type: IntType, ids: IntArray, vararg options: String, persistent: Boolean = false, allowedDistance: Int = 1, handler: (player: Player, node: Node, state: Int) -> Boolean) {
        W.emit("defineInteraction", type.name, ids.toList(), options.toList(), allowedDistance, persistent)
        for (id in ids) for (option in options) W.interactions["${type.ordinal}:$id:$option"] = handler
    }
    fun defineListeners()
}
