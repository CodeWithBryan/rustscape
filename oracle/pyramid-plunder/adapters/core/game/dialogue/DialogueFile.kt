package core.game.dialogue

import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE

/** Adapter: the DialogueFile members the leave-tomb file uses, with the original's bodies over the recording interpreter. */
abstract class DialogueFile {
    var player: Player? = null
    var interpreter: DialogueInterpreter? = null
    open var stage = START_DIALOGUE
    abstract fun handle(componentID: Int, buttonID: Int)
    open fun end() {
        if (interpreter != null) interpreter!!.close()
    }
    open fun options(vararg options: String?, title: String = "Select an Option") {
        interpreter!!.sendOptions(title, *options.map { it!! }.toTypedArray())
    }
}
