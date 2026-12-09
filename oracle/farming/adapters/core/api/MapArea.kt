package core.api

import core.game.node.entity.Entity
import core.game.world.map.zone.ZoneBorders

/**
 * Adapter: the MapArea members FarmingPatchZone overrides, with the
 * original's empty defaults. The zone object, its restrictions and the
 * zoneMaps registry are not here: the driver calls the members directly.
 */
interface MapArea {
    fun defineAreaBorders(): Array<ZoneBorders>
    fun areaEnter(entity: Entity) {}
    fun areaLeave(entity: Entity, logout: Boolean) {}
}
