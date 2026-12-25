package core.game.dialogue

import core.game.component.Component
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE
import oracle.W

/**
 * Adapter: the DialogueFile members the classes call, recorded as the interpreter calls their originals make
 * (npc(id, ...) is sendDialogues(id, FRIENDLY, ...), player(...) sendDialogues(player, null, ...), options
 * sendOptions, end close). dialogue(...) is the original body. Not a port.
 */
abstract class DialogueFile {
    var player: Player? = null
    var npc: NPC? = null
    open var stage = START_DIALOGUE

    abstract fun handle(componentID: Int, buttonID: Int)

    open fun npc(id: Int, vararg messages: String?): Component? {
        return player!!.dialogueInterpreter.sendDialogues(id, FacialExpression.FRIENDLY, *messages)
    }
    open fun player(vararg messages: String?): Component? {
        return player!!.dialogueInterpreter.sendDialogues(player, null, *messages)
    }
    open fun end() {
        player!!.dialogueInterpreter.close()
    }
    open fun options(vararg options: String?, title: String = "Select an Option") {
        player!!.dialogueInterpreter.sendOptions(title, *options)
    }
    fun dialogue(vararg messages: String){
        player?.dialogueInterpreter?.sendDialogue(*messages)
    }
}
