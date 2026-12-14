package core.game.interaction

import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.map.Location
import oracle.W

/** Adapter: keeps the handlers a listener registers for the driver; each registration is recorded. */
interface InteractionListener {
    val ITEM get() = IntType.ITEM
    val SCENERY get() = IntType.SCENERY
    val NPC get() = IntType.NPC
    val GROUNDITEM get() = IntType.GROUNDITEM

    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        on(intArrayOf(id), type, *option, handler = handler)
    }
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        for (o in option) for (id in ids) {
            W.register("on", type.name, id, o)
            W.handlers[type.name + "|" + id + "|" + o] = handler
        }
    }
    fun onUseWith(type: IntType, used: Int, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        onUseWith(type, intArrayOf(used), *with, handler = handler)
    }
    fun onUseWith(type: IntType, used: IntArray, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        for (u in used) for (w in with) {
            W.register("useWith", type.name, u, w)
            W.handlers["use|" + u + "|" + w] = handler
        }
    }
    fun setDest(type: IntType, id: Int, handler: (Entity, Node) -> Location) {
        W.register("dest", type.name, id)
        W.dests[type.name + "|" + id] = handler
    }
    fun defineListeners()
}
