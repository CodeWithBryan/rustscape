package core.api

import content.data.Quests
import core.game.interaction.QueueStrength
import core.game.node.entity.Entity
import core.game.node.item.Item
import core.game.system.task.Pulse
import core.game.world.map.Location
import core.game.world.update.flag.context.Animation
import core.game.node.entity.player.Player
import core.game.system.timer.RSTimer
import core.tools.Log
import oracle.W

/** Recording stand-ins for the ContentAPI members farming calls. */
fun getVarbit(player: Player, varbitId: Int): Int = W.varbit(varbitId)

fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) {
    W.setVarbit(varbitId, value, save)
}

fun log(origin: Class<*>, type: Log, message: String) {
    W.emit("log", origin.simpleName, type.name, message)
}

fun getWorldTicks(): Int = W.number("ticks")

/** getOrStartTimer: the player's one timer of the class, started (registered) when missing. */
inline fun <reified T : RSTimer> getOrStartTimer(entity: Entity, vararg args: Any): T {
    val existing = W.timers[T::class.java]
    if (existing != null) return existing as T
    val timer = T::class.java.getDeclaredConstructor().newInstance()
    W.emit("startTimer", T::class.java.simpleName)
    W.timers[T::class.java] = timer
    timer.beforeRegister(entity)
    timer.onRegister(entity)
    return timer
}

// The handlers' services: each answers from the case's declared state or records its call.
enum class Container { INVENTORY, BANK, EQUIPMENT }

fun sendMessage(player: Player, message: String) { W.emit("message", message) }
fun sendDialogue(player: Player, message: String) { W.emit("dialogue", message) }
fun getAnimation(id: Int): Animation = Animation(id)
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    val animation = when (anim) {
        is Int -> Animation(anim)
        is Animation -> anim
        else -> throw IllegalStateException("Invalid value passed for anim")
    }
    W.emit("animate", animation.id)
}
fun resetAnimator(player: Player) { W.emit("resetAnimator") }
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) { W.emit("audio", id) }
fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean = W.add(id, amount)
fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) { W.emit("addOrDrop", id, amount) }
fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    item ?: return false
    val it = when (item) {
        is Item -> item
        is Int -> Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    return W.remove(it.id, it.amount)
}
fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean = W.amount(id) >= amount
fun amountInInventory(player: Player, id: Int): Int = W.amount(id)
fun hasSpaceFor(player: Player, item: Item): Boolean = W.flag("space")
fun rewardXP(player: Player, skill: Int, amount: Double) { W.emit("xp", skill, W.bits(amount)) }
fun hasLevelDyn(player: Player, skill: Int, level: Int): Boolean = W.number("level") >= level
fun getDynLevel(entity: Entity, skill: Int): Int = W.number("level")
fun hasRequirement(player: Player, quest: Quests, message: Boolean = true): Boolean = W.flag("myArms")
fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    if (dialogue is core.game.dialogue.DialogueFile) {
        val npc = args.getOrNull(0) as? core.game.node.entity.npc.NPC
        W.emit("openDialogue", dialogue.javaClass.simpleName, npc?.id)
        dialogue.player = player
        dialogue.npc = npc
        W.file = dialogue
        return
    }
    W.emit("openDialogue", dialogue)
}
fun sendDialogueOptions(player: Player, title: String, vararg options: String) { W.emit("options", title, options.joinToString("|")) }
fun getQuestStage(player: Player, quest: Quests): Int = (W.state["questStage"] as Number?)?.toInt() ?: 0

/* NOTE */
fun getStatLevel(entity: Entity, skill: Int): Int {
    W.emit("statLevel", skill, W.zoneIndex(entity))
    return W.zoneNumber(entity, "level")
}
fun poofClear(npc: core.game.node.entity.npc.NPC) { W.emit("poofClear", npc.id) }
/* GET_REGION_BORDERS */
fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.queue(delay, strength.name, persist, script)
}
fun delayScript(entity: Entity, ticks: Int): Boolean { W.emit("delayScript", ticks); return false }
fun stopExecuting(entity: Entity): Boolean { W.emit("stopExecuting"); return true }

/* SUBMIT_INDIVIDUAL_PULSE */

/* RUN_TASK */

// The tool leprechauns' services.
fun openSingleTab(player: Player, component: Int) { W.emit("openSingleTab", component) }
fun closeTabInterface(player: Player) { W.emit("closeTabInterface") }
fun freeSlots(player: Player): Int = W.number("freeSlots")
fun getItemName(id: Int): String = W.itemName(id)
fun sendItemDialogue(player: Player, item: Any, message: String) { W.emit("itemDialogue", (item as Int), message) }
fun sendInputDialogue(player: Player, numeric: Boolean, prompt: String, handler: (value: Any) -> Unit) {
    if (numeric) sendInputDialogue(player, InputType.NUMERIC, prompt, handler)
    else sendInputDialogue(player, InputType.STRING_SHORT, prompt, handler)
}
fun sendInputDialogue(player: Player, type: InputType, prompt: String, handler: (value: Any) -> Unit) {
    W.emit("input", type.name, prompt)
    W.input = handler
}
