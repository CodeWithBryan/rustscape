package core.game.dialogue

import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import oracle.W

typealias ChatAnim = FacialExpression

/** Adapter: the original's option fields (the optionIf predicate is not used by the hunter content). */
class DialogueOption(
        val goto: String,
        val option: String,
        val spokenText: String = option,
        val expression: ChatAnim = ChatAnim.NEUTRAL,
        val skipPlayer: Boolean = false,
        val optionIf: ((player: Player, npc: NPC) -> Boolean)? = null
)

/** Adapter: addConversation's calls are recorded in order; an exec's callback is kept for the driver (W.execs). */
abstract class DialogueLabeller {
    abstract fun addConversation()
    fun label(vararg label: String) { W.emit("dl.label", *label) }
    fun goto(label: String) { W.emit("dl.goto", label) }
    fun loadLabel(player: Player, label: String) { W.emit("dl.loadLabel", label) }
    fun exec(callback: (player: Player, npc: NPC) -> Unit) { W.emit("dl.exec", W.execs.size); W.execs.add(callback) }
    fun end() { W.emit("dl.end") }
    fun player(chatAnim: ChatAnim = ChatAnim.NEUTRAL, vararg messages: String, unclosable: Boolean = false) {
        W.emit("dl.player", chatAnim.name, W.array(*messages), unclosable)
    }
    fun player(vararg messages: String) { player(ChatAnim.NEUTRAL, *messages) }
    fun npc(chatAnim: ChatAnim = ChatAnim.NEUTRAL, vararg messages: String, unclosable: Boolean = false) {
        W.emit("dl.npc", chatAnim.name, W.array(*messages), unclosable)
    }
    fun options(vararg options: DialogueOption, title: String = "Select an Option", unclosable: Boolean = false) {
        val all = org.json.simple.JSONArray()
        for (o in options) all.add(W.array(o.goto, o.option, o.spokenText, o.expression.name, o.skipPlayer, o.optionIf != null))
        W.emit("dl.options", all, title, unclosable)
    }
}
