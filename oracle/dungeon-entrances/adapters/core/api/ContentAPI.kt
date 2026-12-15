@file:JvmName("ContentAPIKt")
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.scenery.Scenery
import core.game.world.map.Location
import oracle.W

/** Adapter: records the call; the door's walk is DoorActionHandler's, not covered here. */
fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("autowalk", door!!.id, W.tile(door.location))
    return true
}

/** Adapter: the message, recorded. */
fun sendMessage(player: Player, message: String) {
    W.emit("message", message)
}

/** Adapter: the varp write, recorded. */
@JvmOverloads
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) {
    W.emit("setVarp", varpIndex, value, save)
}

/** Adapter: the sound, recorded with the defaults the call leaves (radius: Audio.defaultAudioRadius, 8). */
@JvmOverloads
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    W.emit("playAudio", id, delay, loops, if (location == null) null else W.tile(location), radius)
}

/** Adapter: the option the interaction was made with (the "interact:option" attribute), the case's. */
fun getUsedOption(player: Player): String {
    W.emit("getUsedOption")
    return W.option
}

/** Adapter: the replacement, recorded; it writes the new id into the case's objects. */
@JvmOverloads
fun replaceScenery(toReplace: Scenery, with: Int, forTicks: Int, loc: Location? = null) {
    W.emit("replaceScenery", toReplace.id, W.tile(toReplace.location), with, forTicks, if (loc == null) null else W.tile(loc))
    W.put(toReplace.location, with)
}

/** Adapter: the open, recorded. */
fun openInterface(player: Player, id: Int) {
    W.emit("openInterface", id)
}

/** Adapter: the dialogue, recorded. */
@JvmOverloads
fun sendPlayerDialogue(player: Player, msg: String, expr: core.game.dialogue.FacialExpression = core.game.dialogue.FacialExpression.NEUTRAL, hide: Boolean = false) {
    W.emit("sendPlayerDialogue", msg, expr.name, hide)
}

/** Adapter: the dialogue, recorded. */
fun sendDialogue(player: Player, message: String) {
    W.emit("sendDialogue", message)
}

/** Adapter: the action kept for the case's "dialogueAction" operation. */
fun addDialogueAction(player: Player, action: core.game.dialogue.DialogueAction) {
    W.emit("addDialogueAction")
    W.action = action
}

/** Adapter: the declared answer (the case's inventory). */
@JvmOverloads
fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean {
    W.emit("inInventory", id, amount)
    return W.held(id)
}

/** Adapter: the open, recorded with its arguments. */
fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    W.emit("openDialogue", if (dialogue is Number) dialogue else dialogue.toString(), W.args(args))
}

/** Adapter: the declared free slots. */
fun freeSlots(player: Player): Int {
    W.emit("freeSlots")
    return (W.state.get("freeSlots") as Number?)?.toInt() ?: 28
}

/** Adapter: Location.create. */
fun location(x: Int, y: Int, z: Int): Location = Location.create(x, y, z)

/** Adapter: the declared answer (the case's "hasSpace", default true). */
fun hasSpaceFor(player: Player, item: core.game.node.item.Item): Boolean {
    W.emit("hasSpaceFor", item.id, item.amount)
    return W.state.get("hasSpace") as Boolean? ?: true
}

/** Adapter: the add, recorded, answered by the case ("addSucceeds"). */
@JvmOverloads
fun addItem(player: Player, id: Int, amount: Int = 1, container: Any? = null): Boolean {
    W.emit("addItem", id, amount)
    return W.state.get("addSucceeds") as Boolean? ?: true
}

/** Adapter: the animation, recorded. */
@JvmOverloads
fun animate(entity: Entity, anim: Int, forced: Boolean = false) {
    W.emit("animateApi", anim, forced)
}

/** Adapter: the lock, recorded. */
fun lock(entity: Entity, duration: Int) {
    W.emit("lockApi", duration)
}

/** Adapter: the face, recorded with the node's id and tile. */
@JvmOverloads
fun face(entity: Entity, toFace: core.game.node.Node, duration: Int = -1) {
    W.emit("face", toFace.id, W.tile(toFace.location), duration)
}

/** Adapter: the script kept for the case's "script" operations; the queue recorded. */
@JvmOverloads
fun queueScript(entity: Entity, delay: Int = 1, strength: core.game.interaction.QueueStrength = core.game.interaction.QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.emit("queueScript", delay, strength.name, persist)
    W.script = script
}

/** Adapter: the delay, recorded; the original answers false. */
fun delayScript(entity: Entity, ticks: Int): Boolean {
    W.emit("delayScript", ticks)
    return false
}

/** Adapter: recorded; a script that is not persistent answers true. */
fun stopExecuting(entity: Entity): Boolean {
    W.emit("stopExecuting")
    return true
}

/** Adapter: the declared tile (the case's "pathable"), recorded with the call. */
@JvmOverloads
fun getPathableRandomLocalCoordinate(target: Entity, radius: Int, center: Location, maxAttempts: Int = 3): Location {
    W.emit("pathableRandom", radius, W.tile(center), maxAttempts)
    val at = W.state.get("pathable") as org.json.simple.JSONArray
    return Location.create((at[0] as Number).toInt(), (at[1] as Number).toInt(), (at[2] as Number).toInt())
}

/** Adapter: the ground item, recorded. */
fun produceGroundItem(owner: Player?, id: Int, amount: Int, location: Location): Any? {
    W.emit("produceGroundItem", id, amount, W.tile(location))
    return null
}
