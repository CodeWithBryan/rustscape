package core.api

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: sendItemSelect records its options and keepAlive and keeps the callback. */
fun sendItemSelect(player: Player, vararg options: String, keepAlive: Boolean = false, callback: (slot: Int, optionIndex: Int) -> Unit) {
    W.emit("sendItemSelect", W.list(*options), keepAlive)
    W.select = callback
}

/** Adapter: sendInputDialogue records its type and prompt and keeps the handler. */
fun sendInputDialogue(player: Player, type: InputType, prompt: String, handler: (value: Any) -> Unit) {
    W.emit("sendInputDialogue", type.name, prompt)
    W.input = handler
}
