package core.game.dialogue

import core.game.node.entity.player.Player

/** Adapter: the shape KeldagrimPlugin.kt's BlastFurnaceDoorDialogue compiles against (not driven). */
abstract class DialogueFile {
    var player: Player? = null
    open var stage = 0
    abstract fun handle(componentID: Int, buttonID: Int)
    open fun options(vararg options: String?, title: String = "Select an Option") {}
}
