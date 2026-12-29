// The Restless Ghost's copy of the quest kit's GameWorld (ticks compile-only). The quest kit's GameWorld: the content kit's object (its settings read, recorded by caller as there) plus Pulser,
// whose submit(pulse) is recorded as "submitPulse" with the pulse's delay, and GameWorld.submit(pulse), which is
// Pulser.submit (as the original's). The pulse is kept for the case's pulse action (oracle/content-kit/ops/pulse.java),
// which runs one pulse() as the Pulser would; no case runs it otherwise.
package core.game.world
import oracle.Rec
object GameWorld {
    class Settings(val name: String)
    class PulseRunner {
        fun submit(pulse: core.game.system.task.Pulse) { Rec.emit("submitPulse", pulse.delay); KitPulses.keep(pulse) }
    }
    @JvmStatic val settings: Settings?
        get() {
            val caller = Thread.currentThread().stackTrace.drop(1)
                .first { !it.className.startsWith("core.game.world.GameWorld") }.className
            Rec.emit(if (caller.startsWith("content.")) "GameWorld.settings" else "settings")
            return oracle.Oracle.settings()
        }
    @JvmStatic val Pulser = PulseRunner()
    // ticks: compile-only (RestlessGhostNPC.isHidden, the npc-classes corpus's).
    @JvmStatic val ticks: Int get() = throw IllegalStateException("GameWorld.ticks is not modelled by the kit")
    @JvmStatic fun submit(pulse: core.game.system.task.Pulse) { Pulser.submit(pulse) }
}
// The pulses the Pulser was given in the current case world, in order (ops/pulse.java runs one by its index).
object KitPulses {
    private var world: Any? = null
    private val pulses = ArrayList<core.game.system.task.Pulse>()
    @JvmStatic fun keep(pulse: core.game.system.task.Pulse) { if (world !== oracle.Oracle.npcs) { world = oracle.Oracle.npcs; pulses.clear() }; pulses.add(pulse) }
    @JvmStatic fun get(i: Int): core.game.system.task.Pulse? = if (world === oracle.Oracle.npcs && i < pulses.size) pulses[i] else null
}
