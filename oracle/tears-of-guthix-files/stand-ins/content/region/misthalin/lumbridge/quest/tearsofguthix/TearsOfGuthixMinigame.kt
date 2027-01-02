// Recording stand-in for TearsOfGuthixMinigame (JunaDialogueFile's last endWith): startGame is recorded
// "TearsOfGuthixMinigame.startGame" with the player's oid, never run (the minigame's tab, queued walk, global tick
// and rewards are the live world's refusal, docs/tears-of-guthix.md). Not a port of the minigame. A file no other
// build has (oracle/tears-of-guthix-files).
package content.region.misthalin.lumbridge.quest.tearsofguthix

import core.game.node.entity.player.Player

class TearsOfGuthixMinigame {
    companion object {
        fun startGame(player: Player) {
            oracle.Rec.emit("TearsOfGuthixMinigame.startGame", player.oid)
        }
    }
}
