// Recording shell of InteractionListener (core/game/interaction/InteractionListener.kt): the two `on` overloads
// PrayerAltarListener calls, each recorded ("listen" with the ids, the type and the options) and its handler kept
// under (id, type, option lowercased), as InteractionListeners.add/addIds key them. Not a port of the registry.
package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player

interface InteractionListener {
    fun defineListeners()
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        on(intArrayOf(id), type, *option, handler = handler)
    }
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        oracle.W.emit("listen", ids.toList(), type.ordinal, option.toList())
        for (id in ids) for (o in option) oracle.W.handlers["$id:${type.ordinal}:${o.lowercase()}"] = handler
    }
}
