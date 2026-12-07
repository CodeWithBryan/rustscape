package core.game.event

import core.game.node.Node

/** Adapter: the event's pinned fields. */
data class ResourceProducedEvent(val itemId: Int, val amount: Int, val source: Node, val original: Int = -1)
