package core.game.system.timer

import core.game.node.entity.Entity

/** RSTimer's members as BrewGrowth and KeldaStoutGrowth use them (no reflection, no manager). */
abstract class RSTimer(var runInterval: Int, val identifier: String = "generictimer", val isSoft: Boolean = false, val isAuto: Boolean = false, val flags: Array<TimerFlag> = arrayOf()) {
    abstract fun run(entity: Entity): Boolean
    open fun getInitialRunDelay(): Int { return runInterval }
    open fun beforeRegister(entity: Entity) {}
    open fun onRegister(entity: Entity) {}
    open fun onRemoval(entity: Entity) {}
    open fun getTimer(vararg args: Any): RSTimer { throw AssertionError("getTimer is not called by the cases") }
    var lastExecution: Int = 0
    var nextExecution: Int = 0
}
