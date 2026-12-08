package core.api

import core.game.node.entity.Entity
import core.game.world.map.zone.ZoneBorders

/** Adapter: the MapArea members PiscFalconryListener overrides (the zone the class scan makes is not covered). */
interface MapArea : ContentInterface {
    fun defineAreaBorders(): Array<ZoneBorders>
    fun areaEnter(entity: Entity) {}
    fun areaLeave(entity: Entity, logout: Boolean) {}
}
