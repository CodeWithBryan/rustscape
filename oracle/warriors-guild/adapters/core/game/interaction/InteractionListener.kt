package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the registrations recorded, each handler kept under its kind and id. */
interface InteractionListener {
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        for (o in option) {
            W.emit("listener", id, o)
            oracle.Oracle.listeners["$o:$id"] = handler
        }
    }
    fun onEquip(id: Int, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("listener", id, "equip")
        oracle.Oracle.listeners["equip:$id"] = handler
    }
    fun onUnequip(id: Int, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("listener", id, "unequip")
        oracle.Oracle.listeners["unequip:$id"] = handler
    }
    fun defineListeners()
}
