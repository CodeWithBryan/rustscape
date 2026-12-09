package core.game.interaction

import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.map.Location
import oracle.W

/** Adapter: keeps the handlers and destination overrides a listener registers for the driver; each registration is recorded. */
interface InteractionListener {
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        for (id in ids) for (o in option) {
            W.register("listener." + type.name, o, id, handler.javaClass.name)
            W.handlers[type.name + "|" + id + "|" + o] = handler
        }
        W.listener = handler
    }
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        on(intArrayOf(id), type, *option, handler = handler)
    }
    fun setDest(type: IntType, ids: IntArray, vararg options: String, handler: (Entity, Node) -> Location) {
        for (id in ids) for (o in options) {
            W.register("dest." + type.name, o, id, handler.javaClass.name)
            W.destinations[type.name + "|" + id + "|" + o] = handler
        }
    }
    fun onUseAnyWith(type: IntType, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        for (id in with) {
            W.register("useAny." + type.name, "", id, handler.javaClass.name)
            W.useAny[type.name + "|" + id] = handler
        }
    }
    fun defineListeners()
}
