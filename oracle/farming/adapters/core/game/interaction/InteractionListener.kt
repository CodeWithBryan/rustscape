package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

enum class QueueStrength { WEAK, NORMAL, STRONG, SOFT }
enum class IntType { SCENERY, ITEM, NPC, GROUNDITEM, PLAYER }

/** Adapter: keeps what a listener registers for the driver. */
interface InteractionListener {
    fun onUseWith(type: IntType, used: IntArray, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.register(type.name, used, with, handler)
    }
    fun onUseAnyWith(type: IntType, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.emit("registerAny", type.name, with.size)
        W.useAny = handler
    }
    fun on(type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", type.name, option.joinToString("|"))
        for (o in option) W.onHandlers[o] = handler
    }
    fun defineListeners()
}
