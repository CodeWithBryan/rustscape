package content.region.misthalin.digsite.quest.thedigsite

import content.data.Quests
import content.global.skill.thieving.ThievingListeners
import core.api.*
import core.api.utils.WeightBasedTable
import core.api.utils.WeightedItem
import core.game.interaction.IntType
import core.game.interaction.InteractionListener
import core.game.interaction.QueueStrength
import core.game.node.entity.combat.ImpactHandler
import core.game.node.entity.skill.Skills
import org.rs09.consts.Items
import org.rs09.consts.NPCs

/**
 * Adapter shell: the pinned class's two workman tables and its "steal-from"
 * listener, spliced word for word from TheDigSiteListeners.kt. The rest of
 * the class (the quest's other listeners) is not compiled.
 */
class TheDigSiteListeners : InteractionListener {
    companion object {
/* WORKMAN_TABLES */
    }

    override fun defineListeners() {
/* STEAL_FROM */
    }
}
