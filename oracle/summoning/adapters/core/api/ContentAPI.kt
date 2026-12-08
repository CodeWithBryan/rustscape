package core.api

import core.game.node.entity.player.Player
import oracle.W

// Adapters: each records its call. The Boolean sendInputDialogue is the pinned text, spliced verbatim.

@JvmOverloads
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) { W.emit("setVarp", varpIndex, value, save) }
@JvmOverloads
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1) { W.emit("audio", id, delay, loops) }
fun sendInputDialogue(player: Player, type: InputType, prompt: String, handler: (value: Any) -> Unit) {
    W.emit("input", type.name, prompt)
    W.input = handler
}

/* SEND_INPUT_BOOLEAN */

// Pets.getNpcId's log: recorded.
fun log(origin: Class<*>, type: core.tools.Log, message: String) { W.emit("log", origin.name, type.name, message) }
