package content.global.handlers.item.equipment.fistofguthixgloves

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the gloves' charge update, recorded; the declared bonus. */
class FOGGlovesManager {
    companion object {
        @JvmStatic
        fun updateCharges(player: Player, charges: Int = 1): Int {
            W.emit("fogCharges", charges)
            return W.number("fogBonus")
        }
    }
}
