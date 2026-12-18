package core.api

import core.game.dialogue.DialogueFile
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import oracle.W

// The ContentAPI members AncientCavern and WhirlpoolWarningDialogue call, each recorded and answered from the case.
fun sendMessage(player: Player, message: String) { W.emit("message", player.name, message) }
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T = W.attr(entity.name, attribute, default)
fun <T> setAttribute(entity: Entity, attribute: String, value: T) { W.setAttr(entity.name, attribute, value) }
// The original's bodies: the entity's own lock and unlock.
fun lock(entity: Entity, duration: Int) { entity.lock(duration) }
fun unlock(entity: Entity) { entity.unlock() }
fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) { W.emit("add_item_or_drop", player.name, id, amount) }
fun sendDialogueLines(player: Player, vararg message: String) { W.emit("dialogue_lines", player.name, W.strings(arrayOf(*message))) }
fun sendDialogueOptions(player: Player, title: String, vararg options: String) {
    W.emit("dialogue_options", player.name, title, W.strings(arrayOf(*options)))
}
// The file is kept for the driver's "file" operation (the interpreter is not driven).
fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    val file = dialogue as DialogueFile
    file.player = player
    W.file = file
    W.emit("open_dialogue", player.name, dialogue.javaClass.name)
}
