package core.game.dialogue

import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE
import oracle.W

/** Adapter: the DialogueFile members GateDialogue uses; showTopics keeps the original body over the recording interpreter, end is recorded. */
abstract class DialogueFile {
    var player: Player? = null
    open var stage = START_DIALOGUE

    abstract fun handle(componentID: Int, buttonID: Int)

    open fun end() {
        W.emit("fileEnd")
        W.file = null
    }

    open fun options(vararg options: String?, title: String = "Select an Option") {
        W.emit("sendOptions", title, options.toList())
    }

    open fun player(vararg messages: String?): Any? {
        W.emit("player", messages.toList())
        return null
    }

    fun showTopics(vararg topics: Topic<*>, title: String = "Select an Option"): Boolean {
        val validTopics = ArrayList<String>()
        topics.filter { if(it is IfTopic) it.showCondition else true }.forEach {
                topic -> player!!.dialogueInterpreter.activeTopics.add(topic)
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
            player!!.dialogueInterpreter.activeTopics.clear()
            return false
        }
        else { options(*validTopics.toTypedArray(), title = title)
            return false
        }
    }
}
