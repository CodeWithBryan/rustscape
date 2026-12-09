// Recording shell of InteractionListener (core/game/interaction/InteractionListener.kt): SCENERY and the `on` and
// `onUseWith` overloads BrewingListener and AppleMushListener call, each recorded ("listen" with the overload, the ids,
// the type and the options or the scenery) and its handler kept under its key, as InteractionListeners keys them.
// Not a port of the registry.
package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player

interface InteractionListener {
    val SCENERY
        get() = IntType.SCENERY
    fun defineListeners()
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        oracle.W.emit("listen", "on", ids.toList(), type.ordinal, option.toList())
        for (id in ids) for (o in option) oracle.W.handlers["on:$id:${type.ordinal}:${o.lowercase()}"] = handler
    }
    fun onUseWith(type: IntType, used: Int, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        oracle.W.emit("listen", "useWith", listOf(used), type.ordinal, with.toList())
        for (w in with) oracle.W.handlers["use:$used:$w:${type.ordinal}"] = handler
    }
    fun onUseWith(type: IntType, used: IntArray, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        oracle.W.emit("listen", "useWithArray", used.toList(), type.ordinal, with.toList())
        for (u in used) for (w in with) oracle.W.handlers["use:$u:$w:${type.ordinal}"] = handler
    }
}
