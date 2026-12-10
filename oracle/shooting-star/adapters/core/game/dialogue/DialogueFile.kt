package core.game.dialogue

import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE
import oracle.W

/** Adapter: the player, the stage, end() and dialogue() (pinned: the interpreter's sendDialogue). */
abstract class DialogueFile {
    var player: Player? = null
    open var stage = START_DIALOGUE
    abstract fun handle(componentID: Int, buttonID: Int)
    open fun end() { W.emit("end") }
    fun dialogue(vararg messages: String) {
        player?.dialogueInterpreter?.sendDialogue(*messages)
    }
}
