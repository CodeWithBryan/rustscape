// Nature Spirit's ContentAPI members (its dialogues and their pulses): a file no other build has
// (oracle/nature-spirit-kit). Not a port of ContentAPI: each is recorded and does nothing else, except as noted.
// lock(entity, duration) is the original's `entity.lock(duration)` on a player (the overlay's "lock"); unlock is
// compile-only (only pulses no case runs call it); submitIndividualPulse is the original's
// `entity.pulseManager.run(pulse)` on a player (the kit's PulseManager: "pulseRun", the pulse kept, never run unless
// a case's pulse action runs it); spawnProjectile (both overloads) and playAudio record their arguments.
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.game.system.task.Pulse
import core.game.world.map.Location
import oracle.Rec

fun lock(entity: Entity, duration: Int) {
    if (entity !is Player) throw IllegalStateException("lock of a non-player is not modelled")
    entity.lock(duration)
}

fun unlock(entity: Entity) { throw IllegalStateException("unlock is compile-only here") }

fun submitIndividualPulse(entity: Entity, pulse: Pulse) {
    if (entity !is Player) throw IllegalStateException("submitIndividualPulse of a non-player is not modelled")
    entity.pulseManager.run(pulse)
}

private fun who(e: Entity): Any? = if (e is NPC) listOf("npc", e.oid()) else "player"

fun spawnProjectile(source: Entity, dest: Entity, projectileId: Int) {
    Rec.emit("spawnProjectile", who(source), who(dest), projectileId)
}

fun spawnProjectile(source: Location, dest: Location, projectile: Int, startHeight: Int, endHeight: Int, delay: Int, speed: Int, angle: Int) {
    Rec.emit("spawnProjectileAt", listOf(source.x, source.y, source.z), listOf(dest.x, dest.y, dest.z), projectile, startHeight, endHeight, delay, speed, angle)
}

fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    Rec.emit("playAudio", id, delay, loops)
}
