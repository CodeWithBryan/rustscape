@file:JvmName("ContentAPIKt")
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.update.flag.context.Animation
import oracle.W

/** Adapter: records the animation of an entity (an Int or an Animation, as the original accepts). */
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    val animation = when (anim) {
        is Int -> Animation(anim)
        is Animation -> anim
        else -> throw IllegalStateException("Invalid value passed for anim")
    }
    W.emit("animate", if (entity is Player) "player" else "npc", animation.id, animation.priority.name, forced)
}

/** Adapter: records the call. */
fun playAudio(player: Player, id: Int, delay: Int = 0) { W.emit("playAudio", id, delay) }

/** Adapter: records the call; the sound it picks is not covered. */
fun playHurtAudio(player: Player, delay: Int = 0) { W.emit("playHurtAudio", delay) }

/** Adapter: records the call; what a stun does is not covered. */
fun stun(entity: Entity, ticks: Int) { W.emit("stun", ticks) }

/** Adapter: records the call; the declared static level. */
fun getStatLevel(entity: Entity, skill: Int): Int { W.emit("statLevel", skill); return W.number("staticLevel") }

/** Adapter: records the call; the declared stage. */
fun getQuestStage(player: Player, quest: content.data.Quests): Int { W.emit("questStage", quest.name); return W.number("questStage") }

/** Adapter: records the message (ContentAPI's, apart from player.sendMessage). */
fun sendMessage(player: Player, message: String) { W.emit("sendMessage", message) }

/** Adapter: records the queueing and keeps the script for the driver; the script queue is not covered. */
fun queueScript(entity: Entity, delay: Int = 1, strength: core.game.interaction.QueueStrength = core.game.interaction.QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.emit("queueScript", delay, strength.name, persist)
    W.script = script
}

/** Adapter: records the call; a script that is not persistent answers true. */
fun stopExecuting(entity: Entity): Boolean { W.emit("stopExecuting"); return true }

/** Adapter: records the call; the inventory and the ground are not covered. */
fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) { W.emit("addItemOrDrop", id, amount) }

/** Adapter: records the call. */
fun sendItemDialogue(player: Player, item: Any, message: String) { W.emit("sendItemDialogue", item, message) }

/** Adapter: records who says what. */
fun sendChat(entity: Entity, message: String, delay: Int = -1) {
    W.emit("sendChat", if (entity is Player) "player" else "npc", message, delay)
}
