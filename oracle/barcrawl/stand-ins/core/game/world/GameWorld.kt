// The barcrawl oracle's GameWorld: the content kit's object (its settings read, recorded by caller as there) plus
// Pulser, whose submit(pulse) is recorded as "submitPulse" with the pulse's delay and keeps the pulse for the case.
// The `pulses` action (oracle/barcrawl/ops/pulses.java) runs the kept pulses as the ticks pass: always the first
// kept pulse of the least delay, each recorded as "runPulse" with its delay before its pulse() (a pulse submitted
// while they run joins them). Every pulse the barcrawl submits returns true, so each runs once.
package core.game.world
import oracle.Rec
import core.game.system.task.Pulse
object GameWorld {
    class Settings(val name: String)
    class PulseRunner {
        fun submit(pulse: Pulse) { Rec.emit("submitPulse", pulse.delay); kept().add(pulse) }
    }
    private var world: Any? = null
    private var queue = ArrayList<Pulse>()
    private fun kept(): ArrayList<Pulse> {
        val now = oracle.Oracle.worldObject()
        if (now !== world) { world = now; queue = ArrayList() }
        return queue
    }
    @JvmStatic val settings: Settings?
        get() {
            val caller = Thread.currentThread().stackTrace.drop(1)
                .first { !it.className.startsWith("core.game.world.GameWorld") }.className
            Rec.emit(if (caller.startsWith("content.")) "GameWorld.settings" else "settings")
            return oracle.Oracle.settings()
        }
    @JvmStatic val Pulser = PulseRunner()
    /** Runs every kept pulse, the least delay first (the first submitted among equals); answers how many ran. */
    @JvmStatic fun runPulses(): Int {
        var ran = 0
        while (true) {
            val q = kept()
            if (q.isEmpty()) return ran
            var next = 0
            for (i in 1 until q.size) if (q[i].delay < q[next].delay) next = i
            val pulse = q.removeAt(next)
            Rec.emit("runPulse", pulse.delay)
            pulse.pulse()
            ran++
        }
    }
}
