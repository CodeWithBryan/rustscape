package core.game.dialogue

import core.game.node.entity.player.Player
import core.game.node.item.Item
import oracle.W

/**
 * Adapter: the constructor, `open` (recorded with the type and items), the
 * overridable create, and the pinned getAll and SkillDialogue constants
 * with forLength spliced verbatim. Display, buttons and amounts are not here.
 */
open class SkillDialogueHandler(
        val player: Player,
        val type: SkillDialogue?,
        vararg val items: Item) {

    fun open() {
        W.open(this, type?.name, items.map { it.id })
    }

    open fun create(amount: Int, index: Int) {}

    /* GET_ALL */

    enum class SkillDialogue(val interfaceId: Int, private val baseButton: Int, private val length: Int) {
        /* SKILL_DIALOGUE_CONSTANTS */;

        companion object {
            /* FOR_LENGTH */
        }
    }
}
