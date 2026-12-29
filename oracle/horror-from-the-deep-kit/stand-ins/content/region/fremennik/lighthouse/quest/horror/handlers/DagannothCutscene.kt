// DagannothCutscene (content/region/fremennik/lighthouse/quest/horror/handlers/DagannothCutscene.kt), as the
// JossikLighthouseDialogueFile corpus sees it: start() recorded "DagannothCutscene.start" with the player, nothing
// else (the cutscene's scenes are the live world's, world/live/horror_from_the_deep.rs).
package content.region.fremennik.lighthouse.quest.horror.handlers

class DagannothCutscene(val player: core.game.node.entity.player.Player) {
    fun start() {
        oracle.Rec.emit("DagannothCutscene.start", player.oid)
    }
}
