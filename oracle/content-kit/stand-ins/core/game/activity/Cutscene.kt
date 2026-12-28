// The Kotlin Cutscene utility (core/game/activity/Cutscene.kt) as far as a dialogue reaches it: `start()` is recorded
// ("cutscene.start" with the cutscene's class and the player's oid) and runs nothing (the kit does not play
// cutscenes: setup and the stages are the cutscene's own port). The members a cutscene's stages call exist with the
// original's signatures and defaults so that a dialogue's source file compiles unchanged; each fails if a case
// reaches it. DoricDialogue's PDC is the first user.
package core.game.activity

import core.game.node.entity.Entity
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.game.world.map.Direction
import core.game.world.map.Location

abstract class Cutscene(val player: Player) {
    abstract fun setup()
    abstract fun runStage(stage: Int)
    fun start() {
        oracle.Rec.emit("cutscene.start", this.javaClass.simpleName, player.oid)
    }
    private fun no(member: String): Nothing = throw IllegalStateException("Cutscene.$member is not modelled by the kit")
    fun setExit(location: Location): Unit = no("setExit")
    fun loadRegion(regionId: Int): Unit = no("loadRegion")
    fun addNPC(id: Int, regionX: Int, regionY: Int, direction: Direction, plane: Int = 0): Unit = no("addNPC")
    fun getNPC(id: Int): NPC? = no("getNPC")
    fun fadeToBlack(): Unit = no("fadeToBlack")
    fun fadeFromBlack(): Unit = no("fadeFromBlack")
    fun teleport(entity: Entity, regionX: Int, regionY: Int, plane: Int = 0): Unit = no("teleport")
    fun timedUpdate(ticks: Int, newStage: Int = -1): Unit = no("timedUpdate")
    fun moveCamera(regionX: Int, regionY: Int, height: Int = 300, speed: Int = 100): Unit = no("moveCamera")
    fun rotateCamera(regionX: Int, regionY: Int, height: Int = 300, speed: Int = 100): Unit = no("rotateCamera")
    fun end(fade: Boolean = true, endActions: (() -> Unit)? = null): Unit = no("end")
}
