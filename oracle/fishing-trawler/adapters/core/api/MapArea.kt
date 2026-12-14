// Adapter: MapArea's members the trawler classes use. `zone` reads ClassScanner's map by the class's simple name plus
// "MapArea" (the driver fills it as the scan does); the hooks default as the original's. Not a port.
package core.api

import core.game.node.entity.Entity
import core.game.world.map.zone.MapZone
import core.game.world.map.zone.ZoneBorders
import core.game.world.map.zone.ZoneRestriction

interface MapArea {
    var zone: MapZone
        get() = zoneMaps[this::class.java.simpleName + "MapArea"]!!
        set(value) {
            zoneMaps[this::class.java.simpleName + "MapArea"] = value
        }

    fun defineAreaBorders(): Array<ZoneBorders>
    fun getRestrictions(): Array<ZoneRestriction> = arrayOf()
    fun areaEnter(entity: Entity) {}
    fun areaLeave(entity: Entity, logout: Boolean) {}

    companion object {
        @JvmField val zoneMaps = HashMap<String, MapZone>()
    }
}
