package content.global.skill.skillcapeperks

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the declared perk. */
enum class SkillcapePerks {
    TRICKS_OF_THE_TRADE;
    companion object {
        @JvmStatic fun isActive(perk: SkillcapePerks, player: Player): Boolean {
            W.emit("perk", perk.name)
            return W.state["tott"] == true
        }
    }
}
