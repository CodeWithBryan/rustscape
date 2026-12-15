// Adapter: RSTimer's constructor values and the abstract run (core/game/system/timer/RSTimer.kt). Not a port.
package core.game.system.timer

import core.game.node.entity.Entity

abstract class RSTimer(var runInterval: Int, val identifier: String = "generictimer", val isSoft: Boolean = false, val isAuto: Boolean = false) {
    abstract fun run(entity: Entity): Boolean
}
