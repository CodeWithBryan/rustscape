package core.api
import core.game.node.entity.Entity
import core.game.node.entity.combat.ImpactHandler
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.TeleportManager
import core.game.system.task.Pulse
import core.game.world.map.Location
import core.game.world.update.flag.context.Animation
// The ContentAPI members the sources call, each recorded.
fun sendMessage(player: Player, message: String) { oracle.W.emit("api_message", message) }
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    val animation = anim as Animation
    if (forced) entity.animator.forceAnimation(animation) else entity.animate(animation)
}
fun animationDuration(animation: Animation): Int {
    oracle.W.emit("duration", animation.id)
    return oracle.W.duration(animation.id)
}
fun teleport(entity: Entity, loc: Location, type: TeleportManager.TeleportType = TeleportManager.TeleportType.INSTANT): Boolean {
    oracle.W.emit("teleport", oracle.W.label(entity), oracle.W.loc(loc), type.name)
    return true
}
fun impact(entity: Entity, amount: Int, type: ImpactHandler.HitsplatType = ImpactHandler.HitsplatType.NORMAL) {
    oracle.W.emit("impact", oracle.W.label(entity), amount, type.name)
}
fun handleAutowalkDoor(entity: Entity?, door: core.game.node.scenery.Scenery?): Boolean {
    oracle.W.emit("autowalk_door", oracle.W.label(entity), door!!.id, oracle.W.loc(door.location))
    return true
}
fun lock(entity: Entity, duration: Int) { entity.lock(duration) }
fun submitWorldPulse(pulse: Pulse) { oracle.W.emit("world_pulse", oracle.W.keep(pulse)) }
