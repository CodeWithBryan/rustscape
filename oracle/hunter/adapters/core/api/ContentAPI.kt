@file:JvmName("ContentAPIKt")
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.TeleportManager
import core.game.world.map.Location
import oracle.W

/** Adapter: records the call. */
@JvmOverloads
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    W.emit("audio", id, delay, loops, W.loc(location), radius)
}

/** Adapter: the original's body, entity.lock(duration). */
fun lock(entity: Entity, duration: Int) { entity.lock(duration) }

/** Adapter: records the call. */
fun log(origin: Class<*>, type: core.tools.Log, message: String) { W.emit("log", type.name, message) }

/** Adapter: the original's body. */
fun getStatLevel(entity: Entity, skill: Int): Int = entity.skills.getStaticLevel(skill)

/** Adapter: records the call; the teleport is not covered. */
@JvmOverloads
fun teleport(entity: Entity, loc: Location, type: TeleportManager.TeleportType = TeleportManager.TeleportType.INSTANT): Boolean {
    W.emit("teleportNpc", W.label(entity), W.loc(loc), type.name)
    return true
}

/** Adapter: the declared answer. */
@JvmOverloads
fun getPathableRandomLocalCoordinate(target: Entity, radius: Int, center: Location, maxAttempts: Int = 3): Location {
    W.emit("pathableRandom", W.label(target), radius, W.loc(center), maxAttempts)
    return W.npcLocation(target, "random")
}

/** Adapter: records the call. */
fun <G> sendGraphics(gfx: G, location: Location) { W.emit("sendGraphics", gfx, W.loc(location)) }
