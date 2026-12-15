package core.api

import core.game.node.entity.Entity
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.TeleportManager
import core.game.node.scenery.Scenery
import core.game.world.map.Location
import core.game.world.map.zone.ZoneBorders
import oracle.W

/** Adapter: the ContentAPI calls the farm makes, recorded over the declared world. */
fun openOverlay(player: Player, id: Int) { W.emit("openOverlay", player.name, id) }

fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) { W.emit("setVarbit", player.name, varbitId, value, save) }

fun sendMessage(player: Player, message: String) { W.emit("message", player.name, message) }

fun sendDialogue(player: Player, message: String) { W.emit("sendDialogue", player.name, message) }

fun teleport(entity: Entity, loc: Location, type: TeleportManager.TeleportType = TeleportManager.TeleportType.INSTANT): Boolean {
    W.emit("teleport", entity.name, W.loc(loc), type.name)
    return true
}

fun getScenery(loc: Location): Scenery? {
    val id = W.scenery(loc.x, loc.y, loc.z) ?: return null
    return Scenery(id, loc)
}

fun getRegionBorders(regionId: Int): ZoneBorders = ZoneBorders.forRegion(regionId)

fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    val file = dialogue as core.game.dialogue.DialogueFile
    file.player = player
    W.dialogue = file
    val npc = if (args.isNotEmpty()) (args[0] as Entity).name else null
    W.emit("openDialogue", player.name, file.javaClass.simpleName, file.stage, npc)
}

fun hasTimerActive(entity: Entity, identifier: String): Boolean {
    val timers = W.entity(entity)["timers"] as org.json.simple.JSONArray?
    val v = timers != null && timers.contains(identifier)
    W.emit("hasTimerActive", entity.name, identifier, v)
    return v
}

fun sendNPCDialogue(player: Player, npc: Int, msg: String, expr: core.game.dialogue.FacialExpression = core.game.dialogue.FacialExpression.NEUTRAL) {
    W.emit("npcDialogue", player.name, npc, msg, expr.name)
}

fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1) { W.emit("playAudio", player.name, id, delay, loops) }

fun findLocalNPCs(entity: Entity, ids: IntArray, distance: Int): List<NPC> {
    val labels = W.local("npcs")
    val out = labels.map { W.npcs[it]!! }.filter { ids.contains(it.id) }
    W.emit("findLocalNPCs", entity.name, org.json.simple.JSONArray().also { a -> ids.forEach { a.add(it) } }, distance)
    return out
}

fun sendInputDialogue(player: Player, type: InputType, prompt: String, handler: (value: Any) -> Unit) {
    W.input = handler
    W.emit("sendInputDialogue", player.name, type.name, prompt)
}
