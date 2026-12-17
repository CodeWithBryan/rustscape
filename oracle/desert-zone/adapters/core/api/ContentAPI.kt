@file:JvmName("ContentAPIKt")
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.combat.ImpactHandler
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: recorded (the hit is the impact handler's). */
@JvmOverloads
fun impact(entity: Entity, amount: Int, type: ImpactHandler.HitsplatType = ImpactHandler.HitsplatType.NORMAL) {
    W.emit("impact", (entity as Player).name, amount, type.name)
}

/** Adapter: recorded with the id, delay and loops (the packet is the audio port's). */
@JvmOverloads
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1) {
    W.emit("playAudio", player.name, id, delay, loops)
}
