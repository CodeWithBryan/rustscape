package core.game.event

import core.game.node.Node

// Adapter: the one event class of Events.kt these sources dispatch, as declared there.
data class SummoningPointsRechargeEvent(val obelisk: Node) : Event
