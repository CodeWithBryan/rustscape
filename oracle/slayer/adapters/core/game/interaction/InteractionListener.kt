package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: onUseWith records the registration and keeps the handler. */
interface InteractionListener {
    fun defineListeners()
    fun onUseWith(type: IntType, used: Int, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.emit("onUseWith", type.name, used, org.json.simple.JSONArray().also { a -> with.forEach { a.add(it) } })
        W.useWith = handler
    }
}
