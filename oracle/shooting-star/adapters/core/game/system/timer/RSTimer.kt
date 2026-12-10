package core.game.system.timer

import core.game.node.entity.Entity

/** Adapter: the constructor's fields and run. */
abstract class RSTimer(var runInterval: Int, val identifier: String, val isSoft: Boolean = false, val isAuto: Boolean = false, val flags: Array<TimerFlag> = arrayOf()) {
    abstract fun run(entity: Entity): Boolean
}
