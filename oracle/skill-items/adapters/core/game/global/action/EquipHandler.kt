package core.game.global.action

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: unequip recorded; the case's `ammo` is taken off unless the case's `unequip` is false. */
class EquipHandler {
    companion object {
        @JvmStatic
        fun unequip(player: Player, slot: Int, itemId: Int) {
            W.emit("unequip", slot, itemId)
            if (W.state["unequip"] != false) W.state.remove("ammo")
        }
    }
}
