// The tutorial oracle's GameWorld: the content kit's object (its settings read, recorded by caller as there, with
// enable_default_clan read from the case world's "defaultClan") plus Pulser, whose submit(pulse) is recorded as
// "submitPulse" with the pulse's delay and keeps the pulse for the case, and the tasks ContentAPI runTask keeps. The
// `pulses` action (oracle/tutorial/ops/pulses.java) runs what is kept as the ticks pass: always the first kept entry
// of the least delay, a pulse recorded as "runPulse" and a task as "runTaskBody", each with its delay, before its body
// (one kept while they run joins them). Every pulse the tutorial submits returns true, so each runs once.
package core.game.world
import oracle.Rec
import core.game.system.task.Pulse
object GameWorld {
    class Settings(val name: String) {
        val enable_default_clan: Boolean get() = oracle.Oracle.worldFlag("defaultClan")
    }
    class PulseRunner {
        fun submit(pulse: Pulse) { Rec.emit("submitPulse", pulse.delay); kept().add(Pair(pulse.delay, pulse)) }
    }
    private var world: Any? = null
    private var queue = ArrayList<Pair<Int, Any>>()
    private fun kept(): ArrayList<Pair<Int, Any>> {
        val now = oracle.Oracle.worldObject()
        if (now !== world) { world = now; queue = ArrayList() }
        return queue
    }
    @JvmStatic fun keepTask(delay: Int, task: () -> Unit) { kept().add(Pair(delay, task)) }
    @JvmStatic val settings: Settings?
        get() {
            val caller = Thread.currentThread().stackTrace.drop(1)
                .first { !it.className.startsWith("core.game.world.GameWorld") }.className
            Rec.emit(if (caller.startsWith("content.")) "GameWorld.settings" else "settings")
            return oracle.Oracle.settings()
        }
    @JvmStatic val Pulser = PulseRunner()
    /** Runs every kept pulse and task, the least delay first (the first kept among equals); answers how many ran. */
    @JvmStatic fun runPulses(): Int {
        var ran = 0
        while (true) {
            val q = kept()
            if (q.isEmpty()) return ran
            var next = 0
            for (i in 1 until q.size) if (q[i].first < q[next].first) next = i
            val (delay, body) = q.removeAt(next)
            if (body is Pulse) { Rec.emit("runPulse", delay); body.pulse() }
            else { Rec.emit("runTaskBody", delay); @Suppress("UNCHECKED_CAST") (body as () -> Unit)() }
            ran++
        }
    }
}
