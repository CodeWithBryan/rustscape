// Adapter: the ContentAPI members the beacon classes call (core/api/ContentAPI.kt). Each records its call and answers
// from the case's player state; queueScript keeps the script on the player for the driver's "script" operation and
// getOrStartTimer keeps the timer by class. Not ports of the members.
package core.api

import content.data.Quests
import core.game.interaction.QueueStrength
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.system.timer.RSTimer
import core.tools.Log
import oracle.W

fun setVarbit(player: Player, varbit: Int, value: Int, save: Boolean = false) {
    W.emit("varbit", player.name, varbit, value, save)
    player.varbits[varbit] = value
}
fun getVarbit(player: Player, varbit: Int): Int = player.varbits[varbit] ?: 0
fun lock(entity: Entity, duration: Int) {
    entity.lock(duration)
}
fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.emit("queueScript", entity.name, delay, strength.name, persist)
    (entity as Player).script = script
}
fun delayScript(entity: Entity, ticks: Int): Boolean {
    W.emit("delayScript", entity.name, ticks)
    return false
}
fun stopExecuting(entity: Entity): Boolean {
    W.emit("stopExecuting", entity.name)
    return true
}
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T = (entity as Player).getAttribute(attribute, default)
fun setAttribute(entity: Entity, attribute: String, value: Any) {
    (entity as Player).setAttribute(attribute, value)
}
fun removeAttribute(entity: Entity, attribute: String) {
    (entity as Player).removeAttribute(attribute)
}
fun sendMessage(player: Player, message: String) {
    player.sendMessages(*splitLines(message, 86))
}
fun sendDialogue(player: Player, message: String) {
    player.dialogueInterpreter.sendDialogue(*splitLines(message))
}
inline fun <reified T : RSTimer> getOrStartTimer(entity: Entity, vararg args: Any): T {
    val p = entity as Player
    val existing = p.timers[T::class.java]
    if (existing != null) return existing as T
    W.emit("startTimer", p.name, T::class.java.simpleName)
    val timer = T::class.java.getDeclaredConstructor().newInstance()
    p.timers[T::class.java] = timer
    return timer
}
fun getQuestStage(player: Player, quest: Quests): Int = player.questRepository.getStage(quest)
fun setQuestStage(player: Player, quest: Quests, stage: Int) {
    player.questRepository.setStage(player.questRepository.getQuest(quest), stage)
    player.questRepository.syncronizeTab(player)
}
/** hasRequirement(player, quest): the case's "requirements" answer for the quest (QuestRequirements' evaluation and its messages are the requirement system's). */
fun hasRequirement(player: Player, quest: Quests, message: Boolean = true): Boolean {
    val met = player.requirements.contains(quest.name)
    W.emit("hasRequirement", player.name, quest.name, message, met)
    return met
}
fun getStatLevel(entity: Entity, skill: Int): Int = (entity as Player).skills.getStaticLevel(skill)
fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean = player.inventory.contains(id, amount)
fun removeItem(player: Player, item: Item): Boolean = player.inventory.remove(item)
fun log(origin: Class<*>, type: Log, message: String) {
    W.emit("log", origin.simpleName, type.name, message)
}
