package core.game.world

import core.game.system.task.Pulse
import oracle.W

/** Adapter: the world pulser. A submitted pulse is recorded with its delay and kept, in order, for the driver's rounds. */
class PulseRunner {
    fun submit(pulse: Pulse) {
        W.emit("submit", pulse.delay)
        W.pulses.add(pulse)
    }
}

/** Adapter: the pulser and the world's tick count (the case's "ticks"), each read recorded. */
object GameWorld {
    @JvmStatic
    val Pulser = PulseRunner()
    @JvmStatic
    val ticks: Int
        get() {
            W.emit("ticks")
            return W.ticks()
        }
}
