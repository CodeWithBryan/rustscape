package core.game.dialogue

import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player

/** Adapter: DialogueFile's fields (player, npc, stage) and its handle; the driver sets the player. */
abstract class DialogueFile {
    var player: Player? = null
    var npc: NPC? = null
    var stage = 0
    abstract fun handle(componentID: Int, buttonID: Int)
}
