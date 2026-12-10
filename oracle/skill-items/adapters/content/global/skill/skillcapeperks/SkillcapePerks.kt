package content.global.skill.skillcapeperks

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the perk constant the handlers read; isActive answers the case's `perk` (recorded). */
enum class SkillcapePerks {
    BAREFISTED_SMITHING;

    companion object {
        @JvmStatic
        fun isActive(perk: SkillcapePerks, player: Player): Boolean {
            val active = W.flag("perk")
            W.emit("perk", perk.name, active)
            return active
        }
    }
}
