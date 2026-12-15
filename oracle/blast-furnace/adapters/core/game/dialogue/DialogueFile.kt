package core.game.dialogue

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the DialogueFile members the furnace's files use; end, options and showTopics are recorded. */
abstract class DialogueFile {
    var player: Player? = null
    var stage = 0
    abstract fun handle(componentID: Int, buttonID: Int)
    open fun end() { W.emit("end", player?.name) }
    open fun options(vararg options: String?, title: String = "Select an Option") {
        val texts = org.json.simple.JSONArray()
        for (o in options) texts.add(o)
        W.emit("options", player?.name, texts)
    }
    fun showTopics(vararg topics: Topic<*>, title: String = "Select an Option"): Boolean {
        val all = org.json.simple.JSONArray()
        for (t in topics) {
            val a = org.json.simple.JSONArray()
            a.add(t.text); a.add(t.toStage); a.add(t.skipPlayer)
            all.add(a)
        }
        W.emit("topics", player?.name, all)
        return true
    }
}
