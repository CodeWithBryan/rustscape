package core.game.activity

import core.game.node.entity.Entity
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.game.node.scenery.Scenery
import core.game.world.map.Direction
import core.game.world.map.Location
import oracle.W

/**
 * Adapter: the Kotlin Cutscene utility's members LostTribeCutscene calls, each recorded ("cs.<member>") with the
 * original's signatures and defaults; the end action is kept for the driver. The utility's own behaviour is
 * world::activities::cutscene's (its own corpus). Not a port.
 */
abstract class Cutscene(val player: Player) {
    private val added = ArrayList<Pair<Int, NPC>>()
    abstract fun setup()
    abstract fun runStage(stage: Int)
    fun setExit(location: Location) = W.emit("cs.setExit", W.loc(location))
    fun loadRegion(regionId: Int) = W.emit("cs.loadRegion", regionId)
    fun addNPC(id: Int, regionX: Int, regionY: Int, direction: Direction, plane: Int = 0) {
        val npc = NPC(id, Location(regionX, regionY, plane))
        added.add(Pair(id, npc))
        W.emit("cs.addNPC", id, regionX, regionY, direction.name, plane, W.name(npc))
    }
    fun getNPC(id: Int): NPC? {
        W.emit("cs.getNPC", id)
        return added.firstOrNull { it.first == id }?.second
    }
    fun getObject(regionX: Int, regionY: Int, plane: Int = 0): Scenery? = Scenery(0, Location(regionX, regionY, plane), Direction.NORTH)
    fun fadeToBlack() = W.emit("cs.fadeToBlack")
    fun fadeFromBlack() = W.emit("cs.fadeFromBlack")
    fun teleport(entity: Entity, regionX: Int, regionY: Int, plane: Int = 0) = W.emit("cs.teleport", W.name(entity), regionX, regionY, plane)
    fun move(entity: Entity, regionX: Int, regionY: Int) = W.emit("cs.move", W.name(entity), regionX, regionY)
    fun dialogueUpdate(npcId: Int, expression: core.game.dialogue.FacialExpression, message: String, onContinue: () -> Unit = {incrementStage()}, hide: Boolean = false) =
        W.emit("cs.dialogueUpdate", npcId, expression.name, message, hide)
    fun playerDialogueUpdate(expression: core.game.dialogue.FacialExpression, message: String, onContinue: () -> Unit = {incrementStage()}) =
        W.emit("cs.playerDialogueUpdate", expression.name, message)
    fun timedUpdate(ticks: Int, newStage: Int = -1) = W.emit("cs.timedUpdate", ticks, newStage)
    fun end(fade: Boolean = true, endActions: (() -> Unit)? = null) {
        W.emit("cs.end", fade, endActions != null)
        if (endActions != null) W.kept["end"] = endActions
    }
    fun moveCamera(regionX: Int, regionY: Int, height: Int = 300, speed: Int = 100) = W.emit("cs.moveCamera", regionX, regionY, height, speed)
    fun rotateCamera(regionX: Int, regionY: Int, height: Int = 300, speed: Int = 100) = W.emit("cs.rotateCamera", regionX, regionY, height, speed)
    fun incrementStage() = W.emit("cs.incrementStage")
}
