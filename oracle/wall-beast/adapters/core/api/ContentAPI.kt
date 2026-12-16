package core.api

import core.game.interaction.QueueStrength
import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.combat.ImpactHandler
import core.game.node.entity.player.Player
import core.game.world.map.Location

// The ContentAPI functions WallBeastBehavior.kt calls, each recording its call (inEquipment answering from the
// player's declared equipment, stopExecuting with the original's non-persistent answer).
fun lock(entity: Entity, duration: Int) {
    oracle.W.emit("lock", entity.key, duration)
}

fun stopWalk(entity: Entity) {
    oracle.W.emit("stopWalk", entity.key)
}

fun face(entity: Entity, toFace: Node, duration: Int = -1) {
    val at = toFace as Location
    oracle.W.emit("face", entity.key, at.x, at.y, at.z, duration)
}

fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    oracle.W.emit("queueScript", entity.key, delay, strength.name, persist, script.javaClass.name)
    oracle.W.queue(entity, script)
}

fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    oracle.W.emit("animate", entity.key, anim, forced)
}

fun delayScript(entity: Entity, ticks: Int): Boolean {
    oracle.W.emit("delayScript", entity.key, ticks)
    return false
}

fun stopExecuting(entity: Entity): Boolean {
    oracle.W.emit("stopExecuting", entity.key)
    return true
}

fun transformNpc(npc: core.game.node.entity.npc.NPC, transformTo: Int, restoreTicks: Int) {
    oracle.W.emit("transformNpc", npc.key, transformTo, restoreTicks)
}

fun impact(entity: Entity, amount: Int, type: ImpactHandler.HitsplatType = ImpactHandler.HitsplatType.NORMAL) {
    oracle.W.emit("impact", entity.key, amount, type.name)
}

fun inEquipment(player: Player, id: Int, amount: Int = 1): Boolean {
    oracle.W.emit("inEquipment", player.key, id, amount)
    return player.equipment.contains(id)
}
