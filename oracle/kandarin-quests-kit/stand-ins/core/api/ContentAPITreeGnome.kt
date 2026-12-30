// Stand-ins for the ContentAPI members (and the extension-shaped calls) Tree Gnome Village's dialogue files name. A
// file no other build has (oracle/kandarin-quests-kit). Not a port of ContentAPI.
// - teleport(entity, loc): recorded "teleport" with the player's oid and [x, y, z], answered true (the original's
//   INSTANT type sets the teleport location and answers true). The TeleportType parameter is not modelled.
// - forceWalk, InterfaceManager.closeOverlay/openOverlay, PacketDispatch.sendGraphic and the three-argument
//   sendSceneryAnimation are named only inside the pulses the files submit (Elkoy's travelCutscene, King Bolren's
//   ceremony), which the quest kit's Pulser records and never runs: compile-only, each throws if it ever is called.
package core.api

import core.game.component.Component
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.InterfaceManager
import core.game.node.entity.player.link.PacketDispatch
import core.game.node.scenery.Scenery
import core.game.world.map.Location
import core.game.world.update.flag.context.Animation
import oracle.Rec

fun teleport(entity: Entity, loc: Location): Boolean {
    Rec.emit("teleport", (entity as Player).oid, listOf(loc.x, loc.y, loc.z))
    return true
}
fun forceWalk(entity: Entity, dest: Location, type: String) { throw IllegalStateException("forceWalk is compile-only here") }
fun InterfaceManager.closeOverlay() { throw IllegalStateException("closeOverlay is compile-only here") }
fun InterfaceManager.openOverlay(component: Component) { throw IllegalStateException("openOverlay is compile-only here") }
fun PacketDispatch.sendGraphic(id: Int) { throw IllegalStateException("sendGraphic is compile-only here") }
fun PacketDispatch.sendSceneryAnimation(scenery: Scenery?, animation: Animation?, global: Boolean) {
    throw IllegalStateException("sendSceneryAnimation is compile-only here")
}
