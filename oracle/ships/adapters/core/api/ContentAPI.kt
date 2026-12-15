@file:JvmName("ContentAPIKt")
package core.api

import core.game.dialogue.DialogueFile
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.game.node.item.Item
import oracle.W

/** Adapter: the ContentAPI members this content calls, recorded; removeItem takes from the case's "inventory". */
@JvmOverloads
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) {
    W.emit("setVarp", varpIndex, value, save)
}

fun playJingle(player: Player, jingleId: Int) {
    W.emit("playJingle", jingleId)
}

fun <T> removeItem(player: Player, item: T): Boolean {
    val i = item as Item
    W.emit("removeItem", i.id, i.amount)
    if (W.flag("removeFails")) return false
    val held = W.entry("inventory", i.id.toString())
    if (held < i.amount) return false
    W.setEntry("inventory", i.id.toString(), (held - i.amount).toLong())
    return true
}

fun sendMessage(player: Player, message: String) {
    W.emit("sendMessage", message)
}

/** openDialogue(player, file, args): recorded with the file's class and the NPC argument; the file is kept. */
fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    val npc = args.firstOrNull() as? NPC
    W.emit("openDialogue", dialogue.javaClass.name, npc?.id)
    val file = dialogue as DialogueFile
    file.player = player
    file.npc = npc
    file.interpreter = player.dialogueInterpreter
    W.file = file
}
