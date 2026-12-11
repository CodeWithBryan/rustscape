package core.game.dialogue

import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE

/** Adapter: the player the interpreter loads and the stage; `handle` is the content's. */
abstract class DialogueFile {
    var player: Player? = null
    open var stage = START_DIALOGUE

    abstract fun handle(componentID: Int, buttonID: Int)
}
