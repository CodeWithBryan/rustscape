// Stand-in for UndergroundCutscene (content/region/kandarin/ardougne/quest/plaguecity/UndergroundCutscene.kt), the
// grill-pulling cutscene Edmond's dialogue starts at stage 6: `start()` is recorded ("UndergroundCutscene.start", the
// player), never run (the cutscene is not ported).
package content.region.kandarin.ardougne.quest.plaguecity

import core.game.node.entity.player.Player

class UndergroundCutscene(val player: Player) {
    fun start() {
        oracle.Rec.emit("UndergroundCutscene.start", player.oid)
    }
}
