package core.game.event

import content.global.skill.magic.TeleportMethod
import core.game.node.Node
import core.game.node.entity.player.link.SpellBookManager.SpellBook
import core.game.node.entity.player.link.TeleportManager.TeleportType
import core.game.world.map.Location
import org.json.simple.JSONArray

/** Adapters: the pinned events' fields, described for the trace. */
private fun row(vararg values: Any?): JSONArray { val a = JSONArray(); for (v in values) a.add(v); return a }
data class ResourceProducedEvent(val itemId: Int, val amount: Int, val source: Node, val original: Int = -1) : Event {
    override fun describe() = row("ResourceProducedEvent", itemId, amount, source.id, original)
}
data class TeleportEvent(val type: TeleportType, val method: TeleportMethod, val source: Any, val location: Location) : Event {
    override fun describe() = row("TeleportEvent", type.name, method.name, source, location.json())
}
data class SpellCastEvent(val spellBook: SpellBook, val spellId: Int, val target: Node? = null) : Event {
    override fun describe() = row("SpellCastEvent", spellBook.name, spellId, target?.id)
}
data class SpellbookChangeEvent(val oldSpellBook: SpellBook, val newSpellBook: SpellBook, val source: core.game.node.entity.player.link.SpellBookManager.SpellbookChangeSource) : Event {
    override fun describe() = row("SpellbookChangeEvent", oldSpellBook.name, newSpellBook.name, source.name)
}
data class ItemAlchemizationEvent(val itemId: Int, val isHigh: Boolean) : Event {
    override fun describe() = row("ItemAlchemizationEvent", itemId, isHigh)
}
