// Shell of core/game/event: the Event interface and the one event the listener dispatches, as the original declares it.
package core.game.event

import core.game.node.Node

interface Event
data class PrayerPointsRechargeEvent(val altar: Node) : Event
