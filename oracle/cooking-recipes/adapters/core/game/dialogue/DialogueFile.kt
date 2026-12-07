package core.game.dialogue

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the player, the stage, the abstract handle and end(). */
abstract class DialogueFile {
    var player: Player? = null
    open var stage = 0
    abstract fun handle(componentID: Int, buttonID: Int)
    open fun end() { W.emit("end") }
}
