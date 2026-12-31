// Sir Prysin's copy (Traiborn's, ..., the Restless Ghost's) of the quest kit's ContentAPI (removeItem(player, id, container) for Java
// callers; SirPyrsinDialogue's addItem, removeItem and hasAnItem below). The
// quest kit's ContentAPI: the dialogue-dsl stand-in (its original members inserted through the kit's markers)
// plus the quest calls below.
package core.api

import core.game.dialogue.DialogueFile
import core.game.dialogue.SkillDialogueHandler
import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.IronmanMode
import core.game.node.item.GroundItem
import core.game.node.item.GroundItemManager
import core.game.node.item.Item
import core.game.world.map.Location
import core.game.world.GameWorld.Pulser
import core.game.system.task.Pulse
import core.tools.Log
import content.data.Quests
import core.game.node.entity.player.link.quest.Quest
import core.game.node.entity.player.link.quest.QuestRepository
import core.game.requirement.*
import kotlin.math.max
import kotlin.math.min
import oracle.Rec

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun face(entity: Entity, toFace: Node, duration: Int = -1) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun openDialogue(player: Player, dialogue: Any, vararg args: Any) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendInputDialogue(player: Player, numeric: Boolean, prompt: String, handler: (value: Any) -> Unit) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendInputDialogue(player: Player, type: InputType, prompt: String, handler: (value: Any) -> Unit) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: enum class SecondaryBankAccountActivationResult { */

fun log(origin: Class<*>, type: Log, message: String) { Rec.emit("log", origin.simpleName, type.name, Rec.units(message)) }
fun sendMessage(player: Player, message: String) { Rec.emit("apiMessage", player.oid, Rec.units(message)) }
fun removeItem(player: Player, item: Item): Boolean { Rec.emit("removeItem", player.oid, item.ref); return oracle.Oracle.flag("remove") }
// removeItem(player, id, container) for Java callers (RestlessGhostSkull reaches it through ContentAPIKt): the generic
// ContentAPIContent.kt member, which records it.
fun removeItem(player: Player, item: Int, container: Container): Boolean = removeItem<Int>(player, item, container)
// SirPyrsinDialogue's Java calls through ContentAPIKt (its static import): addItem(player, id, amount, container),
// removeItem(player, item, container) and hasAnItem(player, id), the content kit's members of those names, which
// record them.
@JvmName("addItem") fun addItemFromJava(player: Player, id: Int, amount: Int, container: Container): Boolean = addItem(player, id, amount, container)
@JvmName("removeItem") fun removeItemFromJava(player: Player, item: Item, container: Container): Boolean = removeItem<Item>(player, item, container)
@JvmName("hasAnItem") fun hasAnItemFromJava(player: Player, id: Int): ContainerisedItem = hasAnItem(player, id)
fun hasSealOfPassage(player: Player): Boolean { Rec.emit("seal", player.oid); return oracle.Oracle.flag("seal") }
/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun anyInEquipment(player: Player, vararg ids: Int): Boolean { */

// dumpContainer(player, container): recorded "dumpContainer" with the player's oid and the container's kind; with the
// case's "dumpFails" flag nothing is banked (0), otherwise the container's slots are banked (their count answered,
// the container emptied).
fun dumpContainer(player: Player, container: core.game.container.Container): Int {
    Rec.emit("dumpContainer", player.oid, container.kind)
    if (oracle.Oracle.flag("dumpFails")) return 0
    val n = container.capacity() - container.free()
    container.items.clear()
    return n
}
fun hasIronmanRestriction(player: Player, restriction: IronmanMode): Boolean { Rec.emit("ironman", player.oid, restriction.name); return oracle.Oracle.flag("uim") }
fun hasAwaitingGrandExchangeCollections(player: Player): Boolean { Rec.emit("geAwaiting", player.oid); return oracle.Oracle.flag("ge") }
fun openBankAccount(player: Player) { Rec.emit("openBank", player.oid) }
fun openBankPinSettings(player: Player) { Rec.emit("pinSettings", player.oid) }
fun openGrandExchangeCollectionBox(player: Player) { Rec.emit("collectionBox", player.oid) }
fun activateSecondaryBankAccount(player: Player): SecondaryBankAccountActivationResult { Rec.emit("activate", player.oid); return SecondaryBankAccountActivationResult.valueOf(oracle.Oracle.text("activation")) }
fun hasActivatedSecondaryBankAccount(player: Player): Boolean { Rec.emit("activated", player.oid); return oracle.Oracle.flag("activated") }
fun isUsingSecondaryBankAccount(player: Player): Boolean { Rec.emit("usingSecondary", player.oid); return oracle.Oracle.flag("secondary") }
/** handleDoor (DoorActionHandler.handleDoor): recorded as "handleDoor" with the entity's oid and the door's id and location. */
fun handleDoor(entity: Entity, door: core.game.node.scenery.Scenery) { Rec.emit("handleDoor", (entity as Player).oid, door.id, door.location.x, door.location.y, door.location.z) }
// queueScript is recorded (the player's oid, the delay, the strength's name and persist), never run: no quest kit
// corpus reaches a queued script's body (the quests corpus, oracle/quests, runs DruidicRitual's). stopExecuting is
// unreachable here.
fun queueScript(entity: Entity, delay: Int = 1, strength: core.game.interaction.QueueStrength = core.game.interaction.QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) { Rec.emit("queueScript", (entity as Player).oid, delay, strength.name, persist) }
fun stopExecuting(entity: Entity): Boolean { throw IllegalStateException("stopExecuting is not modelled by the quest kit") }
fun toggleBankAccount(player: Player) { Rec.emit("toggleBank", player.oid); oracle.Oracle.toggle("secondary") }

// Death Plateau (docs/death-plateau.md): the dialogue helpers its DialogueFiles call, original text over the recording
// interpreter and packet dispatch; runTask recorded (the entity, the delay and the repeat count) and its task kept for
// the case's runTask action (oracle/content-kit/ops/runTask.java), which runs it as the pulse would.
/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendItemDialogue(player: Player, item: Any, message: String) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendDoubleItemDialogue(player: Player, item1: Any, item2: Any, message: String) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendDialogue(player: Player, message: String) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendPlayerDialogue(player: Player, msg: String, expr: core.game.dialogue.FacialExpression = core.game.dialogue.FacialExpression.NEUTRAL, hide: Boolean = false) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun setInterfaceText(player: Player, string: String, iface: Int, child: Int) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun location(x: Int, y: Int, z: Int): Location { */

// DiceGameInterfaceListener (docs/death-plateau.md): the interface calls, original text over the recording packet
// dispatch; submitWorldPulse over the quest kit's Pulser (GameWorld.kt), which keeps the pulse for the pulse action.
/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendItemOnInterface(player: Player, iface: Int, child: Int, item: Int, amount: Int = 1) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun setComponentVisibility(player: Player, iface: Int, child: Int, hide: Boolean) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendAnimationOnInterface(player: Player, anim: Int, iface: Int, child: Int) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun submitWorldPulse(pulse: Pulse) { */

// DeathPlateauInteractionListener's ground item (a full inventory's): original text over the overlay's
// GroundItemManager.create.
/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun produceGroundItem(owner: Player?, id: Int, amount: Int, location: Location) : GroundItem { */

fun runTask(entity: Entity, delay: Int = 0, repeatTimes: Int = 1, task: () -> Unit) { Rec.emit("runTask", if (entity is Player) entity.oid else listOf("npc", entity.oid()), delay, repeatTimes); KitTasks.keep(task) }
// The tasks runTask kept for the current case world, in order (ops/runTask.java runs one by its index).
object KitTasks {
    private var world: Any? = null
    private val tasks = ArrayList<() -> Unit>()
    @JvmStatic fun keep(task: () -> Unit) { if (world !== oracle.Oracle.npcs) { world = oracle.Oracle.npcs; tasks.clear() }; tasks.add(task) }
    @JvmStatic fun get(i: Int): (() -> Unit)? = if (world === oracle.Oracle.npcs && i < tasks.size) tasks[i] else null
}

/* ORIGINAL_LINE core/api/ContentAPI.kt :: private class ContentAPI */

// The quest kit: the calls Quest and QuestRepository make, recorded, and the ContentAPI quest functions, original
// text. setVarp, setVarbit and getStatLevel are the content kit's (oracle/content-kit/stand-ins/core/api/
// ContentAPIShared.kt, recorded and answered alike), here because the Java originals reach them through ContentAPIKt:
// this overlay's ContentAPIShared.kt replaces the kit's with nothing.
@JvmOverloads
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) { Rec.emit("setVarp", player.oid, varpIndex, value, save); oracle.Oracle.setKitVar("varps", varpIndex, value) }
@JvmOverloads
fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) { Rec.emit("setVarbit", player.oid, varbitId, value, save); oracle.Oracle.setKitVar("varbits", varbitId, value) }
// Which jingle: Quest.finish draws it from an unseeded `new Random()`, so only the call is recorded (the quests
// corpus, oracle/quests, pins the draw and the jingle).
fun playJingle(player: Player, jingleId: Int) { Rec.emit("jingle", player.oid) }
fun getStatLevel(entity: Entity, skill: Int): Int { Rec.emit("statLevel", skill); return core.game.node.entity.skill.Skills.level("levels", skill) }

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendNPCDialogue(player: Player, npc: Int, msg: String, */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun getQuestPoints(player: Player): Int */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun getQuestStage(player: Player, quest: Quests): Int */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun setQuestStage(player: Player, quest: Quests, stage: Int) */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun isQuestInProgress(player: Player, quest: Quests, startStage: Int, endStage: Int): Boolean */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun isQuestStarted(player: Player, quest: Quests): Boolean */


/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun getQuest(player: Player, quest: Quests): Quest */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun startQuest(player: Player, quest: Quests): Boolean */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun finishQuest(player: Player, quest: Quests) */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun hasRequirement(player: Player, req: QuestReq, message: Boolean = true) : Boolean */

@JvmOverloads
/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun hasRequirement(player: Player, quest: Quests, message: Boolean = true) : Boolean */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun requireQuest(player: Player, quest: Quests, message: String) : Boolean */

// inInventory and getVarp (and freeSlots, below): the content kit's (oracle/content-kit/stand-ins/core/api/ContentAPIContent.kt), moved
// here unchanged because Java quest content (WolfWhistle, PikkupstixDialogue) reaches them through ContentAPIKt; this
// overlay's copy of ContentAPIContent.kt leaves them out, so each has one definition.

fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean {
    oracle.Rec.emit("ContentAPI.inInventory", player.oid, id, amount)
    return player.inventory.held(id) >= amount
}

fun getVarp(player: Player, varpIndex: Int): Int {
    oracle.Rec.emit("ContentAPI.getVarp", player.oid, varpIndex)
    return oracle.Oracle.kitVar("varps", varpIndex)
}

// freeSlots: the content kit's too, moved here for GertrudeDialogue (Java) in the same way.
fun freeSlots(player: Player): Int {
    oracle.Rec.emit("ContentAPI.freeSlots", player.oid)
    return player.inventory.free()
}

// handleAutowalkDoor(entity, door) (DraynorManorPlugin's locked door, through ContentAPIKt; Wydin's overlay's):
// recorded "handleAutowalkDoor" with the player's oid and the door's id and location, answering true (the walk
// through the door is not modelled).
fun handleAutowalkDoor(entity: Entity?, door: core.game.node.scenery.Scenery?): Boolean {
    Rec.emit("handleAutowalkDoor", if (entity is Player) entity.oid else null, door?.id, door?.location?.let { listOf(it.x, it.y, it.z) })
    return true
}

// allInEquipment (BKFortressPlugin's guards' door): the original's body over inEquipment.
fun allInEquipment(player: core.game.node.entity.player.Player, vararg ids: Int): Boolean {
    return ids.all { id ->
        inEquipment(player, id)
    }
}
