package core.api

import content.data.Quests
import core.game.dialogue.DialogueFile
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.scenery.Scenery
import core.game.world.map.Location
import oracle.W

/** Adapter: the ContentAPI calls these classes make, recorded; answers come from the case. */
@JvmOverloads
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    W.emit("playAudio", id, delay, loops, location?.let { W.tile(it) }, radius)
}

fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    W.emit("animateApi", anim, forced)
}

@JvmOverloads
fun hasRequirement(player: Player, quest: Quests, message: Boolean = true): Boolean {
    W.emit("hasRequirement", quest.name, message)
    return W.flag("quest")
}

fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("handleAutowalkDoor", W.value(door))
    return true
}

fun sendMessage(player: Player, message: String) {
    W.emit("apiMessage", message)
}

fun sendDialogueLines(player: Player, vararg message: String) {
    W.emit("sendDialogueLines", message.toList())
}

/** openDialogue(player, file): close(), then the file kept for the driver's "file" operations (EmptyPlugin's open is the driver's first). */
fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    player.dialogueInterpreter.close()
    W.emit("openDialogue", dialogue.javaClass.name)
    val file = dialogue as DialogueFile
    file.player = player
    W.file = file
}
