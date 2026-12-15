package core.game.system.timer

import core.game.node.entity.Entity

/** Adapter: the timer's interval, identifier and run. */
abstract class RSTimer(var runInterval: Int, val identifier: String = "generictimer", val isSoft: Boolean = false, val isAuto: Boolean = false) {
    abstract fun run(entity: Entity): Boolean
}
