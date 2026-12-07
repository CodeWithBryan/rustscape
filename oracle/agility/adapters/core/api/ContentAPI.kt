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
// The listeners' ContentAPI members (StileShortcut and the grapples), each recorded.
fun forceMove(player: Player, start: Location, dest: Location, startArrive: Int, destArrive: Int, dir: core.game.world.map.Direction? = null, anim: Int = 819, callback: (() -> Unit)? = null) {
    oracle.W.emit("force_move", oracle.W.label(player), oracle.W.loc(start), oracle.W.loc(dest), startArrive, destArrive, dir?.name, anim, callback != null)
}
fun animationCycles(animation: Int): Int {
    oracle.W.emit("animation_cycles", animation)
    return oracle.W.cycles(animation)
}
fun inEquipment(player: Player, id: Int, amount: Int = 1): Boolean {
    oracle.W.emit("in_equipment", id, amount)
    return oracle.W.equipped(id)
}
fun anyInEquipment(player: Player, vararg ids: Int): Boolean {
    oracle.W.emit("any_in_equipment", oracle.W.ints(ids))
    return ids.any { oracle.W.equipped(it) }
}
fun hasLevelDyn(player: Player, skill: Int, level: Int): Boolean {
    oracle.W.emit("has_level_dyn", skill, level)
    return oracle.W.levelOf(skill) >= level
}
// ZoneBorders(swX, swY, neX, neY).insideBorder(entity): the box (min and max of each pair) at any plane, over the
// player's declared location.
fun inBorders(entity: Entity, swX: Int, swY: Int, neX: Int, neY: Int): Boolean {
    oracle.W.emit("in_borders", oracle.W.label(entity), swX, swY, neX, neY)
    val at = oracle.W.at()
    return minOf(swX, neX) <= at.x && minOf(swY, neY) <= at.y && maxOf(swX, neX) >= at.x && maxOf(swY, neY) >= at.y
}
fun forceWalk(entity: Entity, dest: Location, type: String) {
    oracle.W.emit("api_force_walk", oracle.W.label(entity), oracle.W.loc(dest), type)
}
fun sendDialogue(player: Player, message: String) { oracle.W.emit("api_dialogue", message) }
fun sendDialogueLines(player: Player, vararg message: String) { oracle.W.emit("dialogue_lines", oracle.W.list(*message)) }
fun replaceScenery(toReplace: core.game.node.scenery.Scenery, with: Int, forTicks: Int, loc: Location? = null) {
    oracle.W.emit("replace_scenery", toReplace.id, oracle.W.loc(toReplace.location), with, forTicks, oracle.W.loc(loc))
}
fun face(entity: Entity, toFace: core.game.node.Node, duration: Int = -1) {
    oracle.W.emit("api_face", oracle.W.label(entity), oracle.W.label(toFace), duration)
}
fun <A, G> visualize(entity: Entity, anim: A, gfx: G) {
    val g = gfx as core.game.world.update.flag.context.Graphics
    oracle.W.emit("visualize", oracle.W.label(entity), oracle.W.anim(anim as Animation), g.id, g.height)
}
fun getScenery(loc: Location): core.game.node.scenery.Scenery? {
    oracle.W.emit("get_scenery", oracle.W.loc(loc))
    val id = oracle.W.objectAt(loc) ?: return null
    return core.game.node.scenery.Scenery(id, loc)
}
fun closeOverlay(player: Player) { oracle.W.emit("close_overlay", oracle.W.label(player)) }
fun closeInterface(player: Player) { oracle.W.emit("close_interface", oracle.W.label(player)) }
// The pyramid's ContentAPI members, each recorded: the varps (getVarp answered from the case's "varps", else 0), the
// audio and the jingle.
fun getVarp(player: Player, varpIndex: Int): Int {
    oracle.W.emit("varp", varpIndex)
    return oracle.W.intEntry("varps", varpIndex, 0)
}
@JvmOverloads fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) { oracle.W.emit("set_varp", varpIndex, value, save) }
// The pyramid passes no location and the default radius.
@JvmOverloads fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    oracle.W.emit("audio", oracle.W.label(player), id, delay, loops)
}
fun playJingle(player: Player, jingleId: Int) { oracle.W.emit("jingle", jingleId) }
