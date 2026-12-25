package core.game.event
import core.game.node.Node
/** Adapter (compile-only shapes): the two events DragonSlayer's hooks take. */
data class PickUpEvent(val itemId: Int) : Event
data class SpellCastEvent(val spellId: Int, val target: Node? = null) : Event
