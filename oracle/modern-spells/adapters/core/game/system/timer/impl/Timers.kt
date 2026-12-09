package core.game.system.timer.impl

import core.game.node.entity.Entity
import core.game.system.timer.RSTimer
import oracle.W

/** Adapter: the timers the lunar spells name; SkillRestore's heal amount is recorded and answered by the case. */
class SkillRestore : RSTimer(1, "skillrestore") {
    override fun run(entity: Entity): Boolean = true
    fun getHealAmount(entity: Entity): Int { W.emit("healAmount"); return W.number("healAmount") }
}
class SpellbookSwap : RSTimer(200, "spellbook:swap") {
    override fun run(entity: Entity): Boolean = throw IllegalStateException("not covered")
}
class PoisonImmunity : RSTimer(1, "poison:immunity") {
    override fun run(entity: Entity): Boolean = true
}
