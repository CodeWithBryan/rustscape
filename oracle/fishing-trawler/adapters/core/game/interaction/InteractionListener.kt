// Adapter: the `on` overloads FishingTrawlerInteractionHandler calls. Each records itself ("listen", the ids, the type
// and the options) and keeps its handler under "on:<id>:<type>:<option>". Not a port of the registry.
package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player

interface InteractionListener {
    fun defineListeners()
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        on(intArrayOf(id), type, *option, handler = handler)
    }
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        oracle.W.emit("listen", ids.toList(), type.name, option.toList())
        for (id in ids) for (o in option) oracle.W.handlers["on:$id:${type.name}:${o.lowercase()}"] = handler
    }
}
