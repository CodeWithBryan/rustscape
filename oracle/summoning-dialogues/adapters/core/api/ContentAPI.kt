package core.api

import core.game.dialogue.DialogueLabeller
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import oracle.W

/** openDialogue(player, dialogue, args): recorded; a labeller file's declarations are then recorded too. */
fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    W.emit("openDialogue", dialogue.javaClass.simpleName, W.keys(*args))
    if (dialogue is DialogueLabeller) {
        dialogue.player = player
        dialogue.npc = args.firstOrNull() as NPC?
        dialogue.addConversation()
    }
}
