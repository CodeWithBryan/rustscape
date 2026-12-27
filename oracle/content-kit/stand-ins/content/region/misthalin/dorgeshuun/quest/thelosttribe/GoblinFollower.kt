// Stand-in for GoblinFollower (content/region/misthalin/dorgeshuun/quest/thelosttribe/GoblinFollower.kt), the fade and
// teleport through the Dorgeshuun tunnels that Kazgar's and Mistag's dialogues start: each call is recorded
// ("GoblinFollower.sendToMines" / "GoblinFollower.sendToLumbridge", the player), never run (the pulse is the
// lost-tribe corpus's).
package content.region.misthalin.dorgeshuun.quest.thelosttribe

import core.game.node.entity.player.Player

object GoblinFollower {
    fun sendToMines(player: Player) {
        oracle.Rec.emit("GoblinFollower.sendToMines", player.oid)
    }
    fun sendToLumbridge(player: Player) {
        oracle.Rec.emit("GoblinFollower.sendToLumbridge", player.oid)
    }
}
