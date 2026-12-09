// ContentAPI members a door listener calls (CraftingGuildListeners' guild door): hasLevelStat and anyInEquipment are
// the original text (their reads, the static level and inEquipment, are the kit's recorded stand-ins), and
// handleAutowalkDoor is a recording stand-in: "handleAutowalkDoor" with the scenery's oid, answering true (the
// original's DoorActionHandler walk through the door is not modelled; its answer is not read by the listener).
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.scenery.Scenery
import oracle.Rec

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun hasLevelStat(player: Player, skill: Int, level: Int): Boolean { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun anyInEquipment(player: Player, vararg ids: Int): Boolean { */

fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    Rec.emit("handleAutowalkDoor", if (entity is Player) entity.oid else null, door?.oid)
    return true
}
