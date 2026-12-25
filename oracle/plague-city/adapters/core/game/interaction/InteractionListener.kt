package core.game.interaction

import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.map.Location
import oracle.W

/**
 * Adapter: the registrations the classes make, recorded with the handler's lambda class and kept under its key
 * ("on:<id>:<option>", "use:<used>:<with>", "dig:<x>,<y>,<z>", "dest:<id>:<option>"). The registry itself is
 * world::interaction_listeners' (its own corpus). Not a port.
 */
interface InteractionListener {
    fun defineListeners()
    fun defineDestinationOverrides() {}

    private fun label(f: Any) = f.javaClass.name.substringAfterLast('.')

    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", W.list(id), type.name, W.list(*option), label(handler))
        for (o in option) W.handlers["on:$id:${o.lowercase()}"] = handler
    }
    fun onUseWith(type: IntType, used: Int, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.emit("onUseWith", type.name, used, W.list(*with.toTypedArray()), label(handler))
        for (w in with) W.handlers["use:$used:$w"] = handler
    }
    fun onDig(location: Location, method: (player: Player) -> Unit) {
        W.emit("onDig", W.loc(location), label(method))
        W.handlers["dig:${location.x},${location.y},${location.z}"] = method
    }
    fun setDest(type: IntType, ids: IntArray, vararg options: String, handler: (Entity, Node) -> Location) {
        W.emit("setDest", type.name, W.list(*ids.toTypedArray()), W.list(*options), label(handler))
        for (id in ids) for (o in options) W.handlers["dest:$id:${o.lowercase()}"] = handler
    }
}
