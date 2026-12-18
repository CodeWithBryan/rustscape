package core.game.dialogue

import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE

/** Adapter: the DialogueFile members WhirlpoolWarningDialogue uses; end() is recorded. */
abstract class DialogueFile {
    var player: Player? = null
    open var stage = START_DIALOGUE
    abstract fun handle(componentID: Int, buttonID: Int)
    open fun end() {
        oracle.W.emit("end", player!!.name)
    }
}
