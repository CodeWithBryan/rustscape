@file:JvmName("ContentAPIKt")
package core.api

import core.game.node.entity.Entity
import core.game.node.scenery.Scenery
import oracle.W

/** Adapter: records the call; the door's walk is DoorActionHandler's, not covered here. */
fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("autowalk", door!!.id, W.tile(door.location))
    return true
}
