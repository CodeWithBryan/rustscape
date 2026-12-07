package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.system.timer.RSTimer
import core.tools.Log
import oracle.W

/** Recording stand-ins for the ContentAPI members farming calls. */
fun getVarbit(player: Player, varbitId: Int): Int = W.varbit(varbitId)

fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) {
    W.setVarbit(varbitId, value, save)
}

fun log(origin: Class<*>, type: Log, message: String) {
    W.emit("log", origin.simpleName, type.name, message)
}

fun getWorldTicks(): Int = W.number("ticks")

/** getOrStartTimer: the player's one timer of the class, started (registered) when missing. */
inline fun <reified T : RSTimer> getOrStartTimer(entity: Entity, vararg args: Any): T {
    val existing = W.timers[T::class.java]
    if (existing != null) return existing as T
    val timer = T::class.java.getDeclaredConstructor().newInstance()
    W.emit("startTimer", T::class.java.simpleName)
    W.timers[T::class.java] = timer
    timer.beforeRegister(entity)
    timer.onRegister(entity)
    return timer
}
