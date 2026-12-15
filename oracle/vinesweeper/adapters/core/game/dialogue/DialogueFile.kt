package core.game.dialogue

import core.game.component.Component
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the DialogueFile members the farm's files use, recorded. */
abstract class DialogueFile {
    var player: Player? = null
    var stage = 0
    abstract fun handle(componentID: Int, buttonID: Int)
    open fun end() { W.emit("end", player?.name) }
    open fun npcl(msg: String?): Component? { W.emit("npcl", player?.name, msg); return null }
    open fun playerl(msg: String?): Component? { W.emit("playerl", player?.name, msg); return null }
    open fun options(vararg options: String?, title: String = "Select an Option") {
        val texts = org.json.simple.JSONArray()
        for (o in options) texts.add(o)
        W.emit("options", player?.name, texts)
    }
}
