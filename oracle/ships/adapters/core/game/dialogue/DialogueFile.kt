package core.game.dialogue

import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE

/**
 * Adapter: DialogueFile's fields and the members this content calls, with the original bodies over the recording
 * interpreter (the line split of npcl/playerl is the dialogue library's: recorded as npcl/playerl with the text).
 */
abstract class DialogueFile {
    var player: Player? = null
    var npc: NPC? = null
    var interpreter: DialogueInterpreter? = null
    open var stage = START_DIALOGUE
    abstract fun handle(componentID: Int, buttonID: Int)
    open fun npc(vararg messages: String?): Any? {
        if (npc != null) {
            return interpreter!!.sendDialogues(npc, if (npc!!.id > 8591) FacialExpression.OLD_NORMAL else FacialExpression.FRIENDLY, *messages)
        }
        return null
    }
    open fun npcl(msg: String?): Any? { oracle.W.emit("npcl", msg!!); return null }
    open fun playerl(msg: String?): Any? { oracle.W.emit("playerl", msg!!); return null }
    open fun end() { if (interpreter != null) interpreter!!.close() }
    open fun options(vararg options: String?, title: String = "Select an Option") {
        interpreter!!.sendOptions(title, *options)
    }
}
