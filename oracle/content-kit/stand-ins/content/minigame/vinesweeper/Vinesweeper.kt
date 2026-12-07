// Recording stand-in for Vinesweeper.Companion.VinesweeperTeleport.teleport(npc, player) (the tool leprechauns'
// trip to Winkin's Farm), recorded as "vinesweeperTeleport" with the NPC's and the player's oids. Not a port of
// Vinesweeper: its teleport and minigame are not modelled.
package content.minigame.vinesweeper

import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import oracle.Rec

class Vinesweeper {
    companion object {
        object VinesweeperTeleport {
            @JvmStatic
            fun teleport(npc: NPC, player: Player) {
                Rec.emit("vinesweeperTeleport", npc.oid, player.oid)
            }
        }
    }
}
