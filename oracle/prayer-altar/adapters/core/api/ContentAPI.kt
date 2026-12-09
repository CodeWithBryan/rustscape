// Recording ContentAPI members PrayerAltarListener calls (core/api/ContentAPI.kt). getStatLevel and setTempLevel are
// the original bodies over the recording Skills; every other member records its call and answers from the case:
// hasRequirement (the case's "requirement"), getQuestStage (the case's "questStages" by quest name), stopExecuting
// (true). queueScript keeps its script for the case's "queued" action. Not ports of the members.
package core.api

import content.data.Quests
import core.game.interaction.QueueStrength
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.TeleportManager
import core.game.world.map.Location
import oracle.W

fun hasRequirement(player: Player, quest: Quests, message: Boolean = true): Boolean {
    W.emit("hasRequirement", quest.questName, message)
    return W.flag("requirement")
}
/* ORIGINAL_GET_STAT_LEVEL */
/* ORIGINAL_SET_TEMP_LEVEL */
fun sendMessage(player: Player, message: String) { W.emit("message", message) }
fun sendDialogue(player: Player, message: String) { W.emit("dialogue", message) }
fun lock(entity: Entity, duration: Int) { W.emit("lock", duration) }
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) { W.emit("animate", anim, forced) }
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    W.emit("audio", id, delay, loops, location == null, radius)
}
fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.emit("queueScript", delay, strength.name, persist)
    W.queued = script
}
fun teleport(entity: Entity, loc: Location, type: TeleportManager.TeleportType = TeleportManager.TeleportType.INSTANT): Boolean {
    W.emit("teleport", listOf(loc.x, loc.y, loc.z), type.name)
    return true
}
fun stopExecuting(entity: Entity): Boolean { W.emit("stopExecuting"); return true }
fun getQuestStage(player: Player, quest: Quests): Int {
    W.emit("getQuestStage", quest.questName)
    return W.questStage(quest.questName)
}
fun setQuestStage(player: Player, quest: Quests, stage: Int) { W.emit("setQuestStage", quest.questName, stage) }
