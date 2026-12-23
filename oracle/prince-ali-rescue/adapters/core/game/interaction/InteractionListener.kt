package core.game.interaction

import core.api.ContentInterface
import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/**
 * Adapter: the `onUseWith` registration the listener makes. Each pair is recorded with the type, and the handler
 * kept under "type:used:with".
 */
interface InteractionListener : ContentInterface {
    fun onUseWith(type: IntType, used: Int, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        for (w in with) {
            W.emit("onUseWith", type.name, used, w)
            W.handlers["${type.ordinal}:$used:$w"] = handler
        }
    }
    fun defineListeners()
}
