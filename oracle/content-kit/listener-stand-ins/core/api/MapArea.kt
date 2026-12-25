// The members of the MapArea interface (core/api/MapArea.kt) a MapArea port overrides, with the original's defaults
// (empty bodies), for the listener kit's `mapArea` action (listener-ops/mapArea.java): defineAreaBorders, areaEnter,
// areaLeave and entityStep. The zone map, restrictions and the PvP and death hooks are not in the kit yet.
package core.api

import core.game.node.entity.Entity
import core.game.world.map.Location
import core.game.world.map.zone.ZoneBorders

interface MapArea : ContentInterface {
    fun defineAreaBorders(): Array<ZoneBorders>
    fun areaEnter(entity: Entity) {}
    fun areaLeave(entity: Entity, logout: Boolean) {}
    fun entityStep(entity: Entity, location: Location, lastLocation: Location) {}
}
