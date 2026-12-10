package core.game.dialogue

import core.game.node.entity.Entity
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE
import oracle.W

/** Adapter: the player, the stage and the file members the two dialogues call, recorded (the line split is the interpreter's). */
abstract class DialogueFile {
    var player: Player? = null
    open var stage = START_DIALOGUE
    abstract fun handle(componentID: Int, buttonID: Int)
    open fun npcl(expr: FacialExpression?, msg: String?): Any? { W.emit("npcl", null, expr?.name, msg!!); return null }
    open fun npcl(id: Int, expr: FacialExpression?, msg: String?): Any? { W.emit("npcl", id, expr?.name, msg!!); return null }
    open fun playerl(expr: FacialExpression?, msg: String?): Any? { W.emit("playerl", expr?.name, msg!!); return null }
    open fun end() { W.emit("end") }
    open fun sendNormalDialogue(entity: Entity?, expression: FacialExpression?, vararg messages: String?) {
        W.emit("sendNormalDialogue", (entity as NPC).id, expression?.name, arrayOf<Any?>(*messages))
    }
    open fun options(vararg options: String?, title: String = "Select an Option") {
        W.emit("options", title, arrayOf<Any?>(*options))
    }
}
