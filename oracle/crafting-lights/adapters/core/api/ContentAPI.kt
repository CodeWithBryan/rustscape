package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.map.Location
import core.tools.Log
import oracle.W

// Adapters: each records its call.
fun sendMessage(player: Player, message: String) { W.emit("apiMessage", message) }
/** The INSTANT teleport, the default type: a recorded destination. */
fun teleport(entity: Entity, loc: Location): Boolean { W.emit("teleport", loc.x, loc.y, loc.z); return true }
fun closeDialogue(player: Player) { W.emit("closeDialogue") }
fun log(origin: Class<*>, type: Log, message: String) { W.emit("log", origin.name, type.name, message) }
