package core.game.dialogue

import core.api.splitLines
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE
import oracle.W

/**
 * Adapter: the DialogueFile members the two job files call, with the original bodies of npcl(msg), playerl and
 * showTopics over the recording interpreter (oracle.W): "npc" and "player" rows are sendDialogues, "dialogue" is
 * sendDialogue, "options" is sendOptions. Not a port.
 */
abstract class DialogueFile {
    var player: Player? = null
    var npc: NPC? = null
    open var stage = START_DIALOGUE

    abstract fun handle(componentID: Int, buttonID: Int)

    open fun npc(vararg messages: String?): Any? {
        if (npc != null) {
            W.emit("npc", npc!!.id, if (npc!!.id > 8591) "OLD_NORMAL" else "FRIENDLY", messages.toList())
        }
        return null
    }

    open fun player(vararg messages: String?): Any? {
        W.emit("player", null, messages.toList())
        return null
    }

    open fun player(expression: FacialExpression?, vararg messages: String?): Any? {
        W.emit("player", expression?.name, messages.toList())
        return null
    }

    open fun npcl(msg: String?): Any? {
        return npc(*splitLines(msg!!))
    }

    open fun playerl(expr: FacialExpression?, msg: String?): Any? {
        return player(expr, *splitLines(msg!!))
    }

    open fun playerl(msg: String?): Any? {
        return player(*splitLines(msg!!))
    }

    open fun options(vararg options: String?, title: String = "Select an Option") {
        W.emit("options", title, options.toList())
    }

    fun dialogue(vararg messages: String) {
        if (player != null) W.emit("dialogue", messages.toList())
    }

    fun showTopics(vararg topics: Topic<*>, title: String = "Select an Option"): Boolean {
        val validTopics = ArrayList<String>()
        topics.filter { if(it is IfTopic) it.showCondition else true }.forEach {
                topic -> W.activeTopics.add(topic)
                validTopics.add(topic.text)
        }
        if(validTopics.size == 0) {
            return true
        }
        else if (validTopics.size == 1) {
            val topic = topics.filter { it.text  == validTopics[0] }[0]
            if(topic.toStage is DialogueFile) {
                throw IllegalStateException("a file topic")
            } else if(topic.toStage is Int) {
                stage = topic.toStage as Int
            }
            player(topic.text)
            W.activeTopics.clear()
            return false
        }
        else { options(*validTopics.toTypedArray(), title = title)
            return false
        }
    }
}
