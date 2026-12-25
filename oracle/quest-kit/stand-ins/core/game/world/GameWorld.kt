// The quest kit's GameWorld: the content kit's object (its settings read, recorded by caller as there) plus Pulser,
// whose submit(pulse) is recorded as "submitPulse" with the pulse's delay, and GameWorld.submit(pulse), recorded
// the same way (the original's submit is Pulser.submit). The pulse is never run: what it does
// ticks later is not part of the action that submitted it.
package core.game.world
import oracle.Rec
object GameWorld {
    class Settings(val name: String)
    class PulseRunner {
        fun submit(pulse: core.game.system.task.Pulse) { Rec.emit("submitPulse", pulse.delay) }
    }
    @JvmStatic val settings: Settings?
        get() {
            val caller = Thread.currentThread().stackTrace.drop(1)
                .first { !it.className.startsWith("core.game.world.GameWorld") }.className
            Rec.emit(if (caller.startsWith("content.")) "GameWorld.settings" else "settings")
            return oracle.Oracle.settings()
        }
    @JvmStatic val Pulser = PulseRunner()
    @JvmStatic fun submit(pulse: core.game.system.task.Pulse) { Rec.emit("submitPulse", pulse.delay) }
}
