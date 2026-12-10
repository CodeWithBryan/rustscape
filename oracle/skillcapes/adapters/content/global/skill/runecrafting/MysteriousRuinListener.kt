package content.global.skill.runecrafting

import core.game.node.entity.player.Player

/** Adapter; not driven. */
class MysteriousRuinListener {
    companion object {
        fun checkReq(player: Player, altar: Altar): Boolean = false
    }
}
