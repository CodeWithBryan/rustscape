package core.game.interaction

import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.map.Location
import oracle.W

/** Adapter: keeps the handlers a listener registers for the driver; each registration is recorded. */
interface InteractionListener {
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.register("on", type.name, W.ints(ids), W.strings(option))
        for (o in option) for (id in ids) W.handlers[type.name + "|" + id + "|" + o] = handler
    }
    fun setDest(type: IntType, ids: IntArray, vararg options: String, handler: (Entity, Node) -> Location) {
        W.register("dest", type.name, W.ints(ids), W.strings(options))
        for (o in options) for (id in ids) W.handlers["dest|" + type.name + "|" + id + "|" + o] = handler
    }
    fun defineDestinationOverrides() {}
    fun defineListeners()
}
