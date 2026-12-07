package content.region.misc.tutisland.handlers

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the tutorial stage loader, recorded. */
object TutorialStage {
    fun load(player: Player, stage: Int, login: Boolean = false) { W.emit("tutorialStage", stage, login) }
}
