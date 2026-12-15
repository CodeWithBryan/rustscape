// Adapter: DialogueFile's members the King Roald files use, with the original bodies of load, npc, player, options,
// end and abandonFile over the recording interpreter. Not a port.
package core.game.dialogue

import core.game.component.Component
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE

abstract class DialogueFile {
    var player: Player? = null
    var npc: NPC? = null
    var interpreter: Player.DialogueInterpreter? = null
    open var stage = START_DIALOGUE
    var dialoguePlugin: DialoguePlugin? = null

    abstract fun handle(componentID: Int, buttonID: Int)

    fun load(player: Player, npc: NPC?, interpreter: Player.DialogueInterpreter): DialogueFile {
        this.player = player
        this.npc = npc
        this.interpreter = interpreter
        return this
    }

    open fun npc(vararg messages: String?): Component? {
        if (npc != null) {
            return interpreter!!.sendDialogues(
                npc,
                if (npc!!.id > 8591) FacialExpression.OLD_NORMAL else FacialExpression.FRIENDLY,
                *messages.map { it!! }.toTypedArray()
            )
        }
        return null
    }

    open fun player(vararg messages: String?): Component? {
        return interpreter!!.sendDialogues(player, null, *messages.map { it!! }.toTypedArray())
    }

    open fun options(vararg options: String?, title: String = "Select an Option") {
        interpreter!!.sendOptions(title, *options.map { it!! }.toTypedArray())
    }

    open fun end() {
        if (interpreter != null) interpreter!!.close()
    }

    fun abandonFile() {
        dialoguePlugin!!.file = null
        player("Huh. Nevermind.")
    }

    open fun getCurrentStage(): Int {
        return stage
    }
}
