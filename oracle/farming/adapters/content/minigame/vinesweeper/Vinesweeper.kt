package content.minigame.vinesweeper

import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player

/** Adapter: the teleport the leprechauns call, recorded. */
class Vinesweeper {
    companion object {
        object VinesweeperTeleport {
            @JvmStatic
            fun teleport(npc: NPC, player: Player) { oracle.W.emit("vinesweeperTeleport", npc.id) }
        }
    }
}
