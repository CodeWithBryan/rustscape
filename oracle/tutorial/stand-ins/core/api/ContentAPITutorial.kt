// The ContentAPI members Tutorial Island's classes call beyond the dialogue-dsl adapter, the kit's ContentAPIContent.kt
// and the listener kit's: recording stand-ins (top-level functions of package core.api, with the original
// signatures), each recording one call with the entity's oid. runTask keeps its task for the `pulses` action (as the
// GameWorld stand-in keeps a submitted pulse); queueScript records its script and never runs it. Not a port.
package core.api

import core.game.interaction.QueueStrength
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.TeleportManager
import core.game.world.map.Location
import oracle.Rec

fun teleport(entity: Entity, loc: Location, type: TeleportManager.TeleportType = TeleportManager.TeleportType.INSTANT): Boolean {
    Rec.emit("teleport", entity.oid(), listOf(loc.x, loc.y, loc.z), type.name)
    return true
}

fun lock(entity: Entity, duration: Int) { Rec.emit("lock", entity.oid(), duration) }

fun openOverlay(player: Player, id: Int) { Rec.emit("openOverlay", player.oid, id) }

fun closeOverlay(player: Player) { Rec.emit("closeOverlay", player.oid) }

fun stopWalk(entity: Entity) { Rec.emit("stopWalk", entity.oid()) }

fun setInterfaceText(player: Player, string: String, iface: Int, child: Int) {
    Rec.emit("interfaceText", player.oid, Rec.units(string), iface, child)
}

fun runTask(entity: Entity, delay: Int = 0, repeatTimes: Int = 1, task: () -> Unit) {
    Rec.emit("runTask", entity.oid(), delay, repeatTimes)
    core.game.world.GameWorld.keepTask(delay, task)
}

fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    Rec.emit("queueScript", entity.oid(), delay, strength.name, persist)
}

fun stopExecuting(entity: Entity): Boolean { Rec.emit("stopExecuting", entity.oid()); return false }
