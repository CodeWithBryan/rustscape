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
fun unlock(entity: Entity) { entity.unlock() }
fun closeAllInterfaces(player: Player) { oracle.W.emit("close_all_interfaces", oracle.W.label(player)) }
@JvmOverloads fun hasRequirement(player: Player, quest: content.data.Quests, message: Boolean = true): Boolean {
    oracle.W.emit("has_requirement", quest.name, message)
    return oracle.W.quest(quest.name)
}
// The queued scripts are kept for the driver's "script" operation; the processor is not driven.
fun queueScript(entity: Entity, delay: Int = 1, strength: core.game.interaction.QueueStrength = core.game.interaction.QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    oracle.W.emit("queue_script", oracle.W.label(entity), delay, strength.name, persist, oracle.W.script(script))
}
fun delayScript(entity: Entity, ticks: Int): Boolean {
    oracle.W.emit("delay_script", oracle.W.label(entity), ticks)
    return false
}
fun stopExecuting(entity: Entity): Boolean {
    oracle.W.emit("stop_executing", oracle.W.label(entity))
    return true
}
fun submitWorldPulse(pulse: Pulse) { oracle.W.emit("world_pulse", oracle.W.keep(pulse)) }
