package core.game.event

import content.global.skill.magic.TeleportMethod
import core.game.node.entity.player.link.TeleportManager.TeleportType
import core.game.world.map.Location

/** Adapter: the event interface and the one event the content dispatches. */
interface Event
data class TeleportEvent(val type: TeleportType, val method: TeleportMethod, val source: Any, val location: Location) : Event
