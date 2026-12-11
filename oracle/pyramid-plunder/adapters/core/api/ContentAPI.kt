package core.api

import core.game.dialogue.DialogueFile
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.scenery.Scenery
import core.game.system.task.Pulse
import core.game.world.map.Location
import core.game.world.update.flag.context.Animation
import oracle.W
import org.json.simple.JSONObject

/*
 * Adapter: the ContentAPI functions the minigame calls, each recorded with its arguments and answered from the
 * case's declared state (the ContentAPI bodies have their own corpus, content-api-oracle). runTask is the original's
 * body, so its pulse is the original's anonymous class.
 */

private fun who(entity: Entity): Int = (entity as Player).index

fun sendDialogue(player: Player, message: String) {
    W.emit("sendDialogue", player.index, message)
}

fun sendMessage(player: Player, message: String) {
    W.emit("sendMessage", player.index, message)
}

fun sendNews(message: String) {
    W.emit("sendNews", message)
}

fun animationDuration(animation: Animation): Int {
    W.emit("animationDuration", animation.id)
    val ticks = W.lookup("durations", animation.id, Int.MIN_VALUE)
    if (ticks == Int.MIN_VALUE) throw NullPointerException("no definition")
    return ticks
}

fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    val id = when (anim) {
        is Int -> anim
        is Animation -> anim.id
        else -> throw IllegalStateException("animation")
    }
    W.emit("animate", who(entity), id, forced)
}

fun rewardXP(player: Player, skill: Int, amount: Double) {
    W.emit("rewardXP", player.index, skill, W.bits(amount))
}

fun impact(entity: Entity, amount: Int) {
    W.emit("impact", who(entity), amount)
}

fun sendChat(entity: Entity, message: String, delay: Int = -1) {
    W.emit("sendChat", who(entity), message, delay)
}

fun animateScenery(obj: Scenery, animationId: Int) {
    W.emit("animateScenery", obj.id, W.loc(obj.location), animationId)
}

fun lock(entity: Entity, duration: Int) {
    W.emit("lock", who(entity), duration)
}

fun runTask(entity: Entity, delay: Int = 0, repeatTimes: Int = 1, task: () -> Unit) {
    var cycles = repeatTimes
    entity.pulseManager.run(object : Pulse(delay) {
        override fun pulse(): Boolean {
            task.invoke()
            return --cycles <= 0
        }
    })
}

fun applyPoison(entity: Entity, source: Entity, severity: Int) {
    W.emit("applyPoison", who(entity), who(source), severity)
}

fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) {
    W.emit("addItemOrDrop", player.index, id, amount)
}

fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) {
    W.emit("setVarbit", player.index, varbitId, value, save)
}

fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) {
    W.emit("setVarp", player.index, varpIndex, value, save)
}

fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean {
    W.emit("inInventory", player.index, id, amount)
    return W.lookupIn(W.player(player.index), "inventory", id, 0) >= amount
}

fun getDynLevel(entity: Entity, skill: Int): Int {
    W.emit("dynLevel", who(entity), skill)
    return W.lookupIn(W.player(who(entity)), "dynamic", skill, 1)
}

fun teleport(entity: Entity, loc: Location): Boolean {
    W.emit("teleport", who(entity), W.loc(loc))
    return true
}

private fun attributes(player: Int): JSONObject = W.player(player)["attributes"] as JSONObject

@Suppress("UNCHECKED_CAST")
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    W.emit("getAttribute", who(entity), attribute)
    val value = attributes(who(entity))[attribute.removePrefix("/save:")] ?: return default
    return (if (default is Location) W.location(value) else value) as T
}

@Suppress("UNCHECKED_CAST")
fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    val stored: Any? = if (value is Location) W.loc(value) else value
    W.emit("setAttribute", who(entity), attribute, stored)
    (attributes(who(entity)) as java.util.HashMap<Any, Any?>)[attribute.removePrefix("/save:")] = stored
}

fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    player.dialogueInterpreter.close()
    when (dialogue) {
        is Int -> {
            W.emit("openDialogue", player.index, dialogue)
            oracle.Oracle.openKey(player, dialogue)
        }
        is DialogueFile -> {
            W.emit("openDialogue", player.index, dialogue.javaClass.name)
            oracle.Oracle.openFile(player, dialogue)
        }
        else -> throw IllegalStateException("dialogue")
    }
}
