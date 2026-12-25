package core.game.dialogue

import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE
import oracle.W

/**
 * Adapter: the DialogueFile members the classes call, each recorded (the speaker by its trace name). The messages'
 * interpreter calls are the dialogue framework's (world::dialogue), not established here; showTopics is recorded with
 * its topics and answers false. Not a port.
 */
abstract class DialogueFile {
    var player: Player? = null
    var npc: NPC? = null
    open var stage = START_DIALOGUE

    abstract fun handle(componentID: Int, buttonID: Int)

    open fun npc(expression: FacialExpression?, vararg messages: String?) {
        W.emit("npc", W.name(npc), expression?.name, W.list(*messages))
    }
    open fun npcl(expr: FacialExpression?, msg: String?) {
        W.emit("npcl", W.name(npc), expr?.name, msg)
    }
    open fun playerl(expr: FacialExpression?, msg: String?) {
        W.emit("playerl", expr?.name, msg)
    }
    open fun end() {
        W.emit("end")
    }
    open fun options(vararg options: String?, title: String = "Select an Option") {
        W.emit("options", W.list(*options), title)
    }
    fun showTopics(vararg topics: Topic<*>, title: String = "Select an Option"): Boolean {
        val rows = topics.map {
            W.list(it.expr.name, it.text, it.toStage, it.skipPlayer, if (it is IfTopic) it.showCondition else null)
        }
        W.emit("showTopics", W.list(*rows.toTypedArray()), title)
        return false
    }
}
