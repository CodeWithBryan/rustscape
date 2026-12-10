package core.game.dialogue

import core.game.node.entity.player.Player
import core.game.node.item.Item
import oracle.W

/**
 * Adapter: the constructor, `open` (recorded with the type and items), the
 * three overridable methods and the SkillDialogue constants with the pinned
 * forLength spliced verbatim. Display, buttons and amounts are not here.
 */
open class SkillDialogueHandler(
        val player: Player,
        val type: SkillDialogue?,
        vararg val items: Item) {

    fun open() {
        W.open(this, type?.name, items.map { it.id })
    }

    open fun create(amount: Int, index: Int) {}

    open fun getAll(index: Int): Int {
        return 0
    }

    /** The original's body: formatDisplayName of the name without "Unfired". */
    protected open fun getName(item: Item): String {
        return core.tools.StringUtils.formatDisplayName(item.name.replace("Unfired", ""))
    }

    fun name(item: Item): String = getName(item)

    enum class SkillDialogue(val interfaceId: Int, private val baseButton: Int, private val length: Int) {
        /* SKILL_DIALOGUE_CONSTANTS */;

        companion object {
            /* FOR_LENGTH */
        }
    }
}
