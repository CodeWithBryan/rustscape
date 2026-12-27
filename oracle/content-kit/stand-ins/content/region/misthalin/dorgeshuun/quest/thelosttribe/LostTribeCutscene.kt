// Stand-in for LostTribeCutscene (content/region/misthalin/dorgeshuun/quest/thelosttribe/LostTribeCutscene.kt), the
// treaty cutscene Mistag's file starts at stage 50: `start()` is recorded ("LostTribeCutscene.start", the player),
// never run (the cutscene is the lost-tribe corpus's).
package content.region.misthalin.dorgeshuun.quest.thelosttribe

import core.game.node.entity.player.Player

class LostTribeCutscene(val player: Player) {
    fun start() {
        oracle.Rec.emit("LostTribeCutscene.start", player.oid)
    }
}
