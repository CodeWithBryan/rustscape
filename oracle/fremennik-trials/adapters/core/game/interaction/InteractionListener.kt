package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/**
 * Adapter: the registrations the classes make, recorded with the handler's lambda class and kept under its key
 * ("on:<id>:<option>", "use:<used>:<with>"). The registry itself is world::interaction_listeners' (its own corpus).
 * Not a port.
 */
interface InteractionListener {
    fun defineListeners()
    fun defineDestinationOverrides() {}

    private fun label(f: Any) = f.javaClass.name.substringAfterLast('.')

    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", W.list(id), type.name, W.list(*option), label(handler))
        for (o in option) W.handlers["on:$id:${o.lowercase()}"] = handler
    }
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", W.list(*ids.toTypedArray()), type.name, W.list(*option), label(handler))
        for (id in ids) for (o in option) W.handlers["on:$id:${o.lowercase()}"] = handler
    }
    fun onUseWith(type: IntType, used: Int, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.emit("onUseWith", type.name, W.list(used), W.list(*with.toTypedArray()), label(handler))
        for (w in with) W.handlers["use:$used:$w"] = handler
    }
    fun onUseWith(type: IntType, used: IntArray, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.emit("onUseWith", type.name, W.list(*used.toTypedArray()), W.list(*with.toTypedArray()), label(handler))
        for (u in used) for (w in with) W.handlers["use:$u:$w"] = handler
    }
}
