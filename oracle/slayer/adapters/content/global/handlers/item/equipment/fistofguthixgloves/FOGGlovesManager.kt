package content.global.handlers.item.equipment.fistofguthixgloves

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: records the call. */
class FOGGlovesManager {
    companion object {
        @JvmStatic
        fun updateCharges(player: Player, charges: Int = 1): Int {
            W.emit("fogCharges", charges)
            return charges
        }
    }
}
