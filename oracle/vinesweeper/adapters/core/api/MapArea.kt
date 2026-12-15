package core.api

import core.game.node.entity.Entity
import core.game.world.map.zone.ZoneBorders

/** Adapter: the MapArea members the minigame overrides. */
interface MapArea {
    fun defineAreaBorders(): Array<ZoneBorders>
    fun areaEnter(entity: Entity) {}
    fun areaLeave(entity: Entity, logout: Boolean) {}
}
