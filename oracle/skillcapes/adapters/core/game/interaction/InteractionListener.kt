package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the equip and unequip registrations, kept by the recording world. */
interface InteractionListener {
    fun defineListeners()
    fun onEquip(ids: IntArray, handler: (player: Player, node: Node) -> Boolean) {
        W.equipIds = ids
        W.equip = handler
    }
    fun onUnequip(ids: IntArray, handler: (player: Player, node: Node) -> Boolean) {
        W.unequipIds = ids
        W.unequip = handler
    }
}
