package core.api.utils

import core.game.node.item.Item
import oracle.W
import org.rs09.consts.Items

/**
 * Adapter: keeps the entries a table is given, in order (the clue slot
 * last), and records excluding and roll; the roll's answer is the case's
 * declared loot. The original table (positions, weights, slots) is the
 * drop-tables corpus's.
 */
open class WeightBasedTable {
    val entries = ArrayList<WeightedItem>()
    var excluded = false

    fun add(element: WeightedItem): Boolean = entries.add(element)

    fun roll(): ArrayList<Item> {
        W.emit("roll", W.jarOf(this), excluded)
        return W.loot()
    }

    fun insertEasyClue(weight: Double): WeightBasedTable {
        this.add(WeightedItem(SLOT_CLUE_EASY, 1, 1, weight, false))
        return this
    }

    fun insertMediumClue(weight: Double): WeightBasedTable {
        this.add(WeightedItem(SLOT_CLUE_MEDIUM, 1, 1, weight, false))
        return this
    }

    fun insertHardClue(weight: Double): WeightBasedTable {
        this.add(WeightedItem(SLOT_CLUE_HARD, 1, 1, weight, false))
        return this
    }

    fun excluding(vararg ids: Int): WeightBasedTable {
        W.emit("excluding", W.jarOf(this), ids.toList())
        val filtered = WeightBasedTable()
        filtered.excluded = true
        W.excludedFrom(filtered, this)
        return filtered
    }

    companion object {
        @JvmStatic
        fun create(vararg items: WeightedItem): WeightBasedTable {
            val table = WeightBasedTable()
            items.forEach { table.add(it) }
            return table
        }

        /* CLUE_SLOTS */
    }
}
