package core.game.dialogue

import core.game.component.Component
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE
import oracle.W

/**
 * Adapter: DialogueFile's fields and the members the farming files call, each recorded
 * (the interpreter's interfaces and its topic handling are not exercised).
 */
abstract class DialogueFile {
    var player: Player? = null
    var npc: NPC? = null
    open var stage = START_DIALOGUE

    abstract fun handle(componentID: Int, buttonID: Int)

    private fun lines(messages: Array<out String?>) = messages.joinToString("|")

    open fun npc(vararg messages: String?): Component? {
        if (npc != null) {
            W.emit("npc", npc!!.id, (if (npc!!.id > 8591) FacialExpression.OLD_NORMAL else FacialExpression.FRIENDLY).animationId, lines(messages))
        }
        return null
    }

    open fun npc(expression: FacialExpression?, vararg messages: String?): Component? {
        W.emit("npc", npc?.id ?: 0, expression?.animationId ?: -1, lines(messages))
        return null
    }

    open fun npcl(expr: FacialExpression?, msg: String?): Component? {
        W.emit("npcl", npc?.id ?: 0, expr?.animationId ?: -1, msg!!)
        return null
    }

    open fun player(vararg messages: String?): Component? {
        W.emit("player", -1, lines(messages))
        return null
    }

    open fun player(expression: FacialExpression?, vararg messages: String?): Component? {
        W.emit("player", expression?.animationId ?: -1, lines(messages))
        return null
    }

    open fun end() { W.emit("end") }

    fun dialogue(vararg messages: String) { W.emit("plainDialogue", lines(messages)) }

    fun showTopics(vararg topics: Topic<*>, title: String = "Select an Option"): Boolean {
        val valid = topics.filter { if (it is IfTopic) it.showCondition else true }
        val rows = org.json.simple.JSONArray()
        for (t in valid) {
            val row = org.json.simple.JSONArray()
            row.add(t.expr.animationId); row.add(t.text); row.add(t.toStage); row.add(t.skipPlayer)
            rows.add(row)
        }
        W.emit("topics", title, rows)
        if (valid.isEmpty()) return true
        if (valid.size == 1) {
            val topic = topics.filter { it.text == valid[0].text }[0]
            if (topic.toStage is Int) stage = topic.toStage as Int
            player(topic.text)
        }
        return false
    }
}
