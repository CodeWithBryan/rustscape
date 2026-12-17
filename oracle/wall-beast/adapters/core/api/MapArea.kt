package core.api

import core.game.node.entity.Entity
import core.game.world.map.zone.ZoneBorders

/** The MapArea members WallBeastNTrigger overrides (the zone registration is not reached here). */
interface MapArea : ContentInterface {
    fun defineAreaBorders(): Array<ZoneBorders>
    fun areaEnter(entity: Entity) {}
}
