package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the one registration ChampionsGuildDoor makes, recorded with its handler kept for the case. */
interface InteractionListener {
    fun defineListeners()
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.listen(id, type.name, option.toList(), handler)
    }
}
