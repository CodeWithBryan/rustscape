package core.api

import core.cache.def.impl.VarbitDefinition
import core.game.interaction.QueueStrength
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.scenery.Scenery
import core.game.system.task.Pulse
import core.game.world.map.Location
import core.game.world.update.flag.context.Animation
import oracle.W

// The ContentAPI members CanoeListener calls, each recorded and answered from the case.
fun sendMessage(player: Player, message: String) { W.emit("message", player.name, message) }
fun getStatLevel(entity: Entity, skill: Int): Int {
    W.emit("stat_level", entity.name, skill)
    return W.level("static", skill)
}
fun getDynLevel(entity: Entity, skill: Int): Int {
    W.emit("dyn_level", entity.name, skill)
    return W.level("dynamic", skill)
}
fun getFamiliarBoost(player: Player, skill: Int): Int {
    W.emit("familiar_boost", player.name, skill)
    return W.level("boost", skill)
}
fun lock(entity: Entity, duration: Int) { W.emit("lock", entity.name, duration) }
fun unlock(entity: Entity) { W.emit("unlock", entity.name) }
fun face(entity: Entity, toFace: Location, duration: Int = -1) { W.emit("face", entity.name, W.loc(toFace), duration) }
// ContentAPI's own conversion: an Int is Animation(id).
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    val animation = if (anim is Int) Animation(anim) else anim as Animation
    W.emit("animate", entity.name, animation.id, forced)
}
// The queued scripts are kept for the driver's "script" operation; the processor is not driven.
fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.emit("queue_script", entity.name, delay, strength.name, persist, W.script(script))
}
fun delayScript(entity: Entity, ticks: Int): Boolean {
    W.emit("delay_script", entity.name, ticks)
    return false
}
fun stopExecuting(entity: Entity): Boolean {
    W.emit("stop_executing", entity.name)
    return true
}
@JvmOverloads fun setVarbit(player: Player, def: VarbitDefinition, value: Int, save: Boolean = false) {
    W.emit("set_varbit", player.name, def.id, value, save)
}
@JvmOverloads fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) {
    W.emit("set_varbit", player.name, varbitId, value, save)
}
fun animateScenery(player: Player, obj: Scenery, animationId: Int, global: Boolean = false) {
    W.emit("animate_scenery_for", player.name, obj.id, W.loc(obj.location), animationId, global)
}
fun animateScenery(obj: Scenery, animationId: Int) {
    W.emit("animate_scenery", obj.id, W.loc(obj.location), animationId)
}
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T = W.attr(attribute, default)
fun <T> setAttribute(entity: Entity, attribute: String, value: T) { W.setAttr(attribute, value) }
fun openInterface(player: Player, id: Int) { W.emit("open_interface", player.name, id) }
fun closeInterface(player: Player) { W.emit("close_interface", player.name) }
fun openOverlay(player: Player, id: Int) { W.emit("open_overlay", player.name, id) }
fun closeOverlay(player: Player) { W.emit("close_overlay", player.name) }
@JvmOverloads fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    W.emit("audio", player.name, id, delay, loops, W.loc(location), radius)
}
fun setComponentVisibility(player: Player, iface: Int, child: Int, hide: Boolean) {
    W.emit("component", player.name, iface, child, hide)
}
fun submitIndividualPulse(entity: Entity, pulse: Pulse) {
    W.emit("individual_pulse", entity.name, W.keep(pulse), pulse.delay)
}
fun rewardXP(player: Player, skill: Int, amount: Double) { W.emit("reward_xp", player.name, skill, amount) }
fun teleport(entity: Entity, loc: Location, type: core.game.node.entity.player.link.TeleportManager.TeleportType = core.game.node.entity.player.link.TeleportManager.TeleportType.INSTANT): Boolean {
    W.emit("teleport", entity.name, W.loc(loc), type.name)
    return true
}
fun animateInterface(player: Player, iface: Int, child: Int, anim: Int) {
    W.emit("animate_interface", player.name, iface, child, anim)
}
