// DagannothBossCutscene (content/region/fremennik/lighthouse/quest/horror/handlers/DagannothBossCutscene.kt), as
// the JossikLighthouseDialogueFile corpus sees it: start() recorded "DagannothBossCutscene.start" with the player.
package content.region.fremennik.lighthouse.quest.horror.handlers

class DagannothBossCutscene(val player: core.game.node.entity.player.Player) {
    fun start() {
        oracle.Rec.emit("DagannothBossCutscene.start", player.oid)
    }
}
