package content.global.skill.slayer

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: records the refresh. */
object SlayerEquipmentFlags {
    @JvmStatic
    fun updateFlags(player: Player) {
        W.emit("updateSlayerFlags")
    }
}
