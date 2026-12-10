package core.game.dialogue

import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import oracle.W

typealias ChatAnim = FacialExpression

/**
 * Records the declarations addConversation makes, in order, with exec run at once (the first declaration of the
 * file, which the real labeller runs on its first pass). The labeller's own paging is the dialogue-dsl library's.
 */
abstract class DialogueLabeller {
    var player: Player? = null
    var npc: NPC? = null

    abstract fun addConversation()

    fun label(vararg label: String, nesting: () -> Unit = {}) {
        W.emit("label", W.list(*label))
        nesting()
    }

    fun loadLabel(player: Player, label: String) {
        W.emit("loadLabel", label)
    }

    fun exec(callback: (player: Player, npc: NPC) -> Unit) {
        W.emit("exec")
        callback(player!!, npc!!)
    }

    fun player(chatAnim: ChatAnim = ChatAnim.NEUTRAL, vararg messages: String, unclosable: Boolean = false) {
        W.emit("labelPlayer", chatAnim.name, W.list(*messages))
    }

    fun npc(chatAnim: ChatAnim = ChatAnim.NEUTRAL, vararg messages: String, unclosable: Boolean = false) {
        W.emit("labelNpc", chatAnim.name, W.list(*messages))
    }
}
