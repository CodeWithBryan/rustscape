package core.game.world

import core.game.system.task.Pulse
import oracle.W

/** Adapter: the declared tick and a recording pulser. */
object GameWorld {
    @JvmStatic
    val ticks: Int
        get() {
            W.emit("ticks")
            return W.number("ticks")
        }

    @JvmStatic
    val Pulser = PulseRunner()
}

/** Adapter: submit records the pulse's class and delay and keeps it. */
class PulseRunner {
    fun submit(pulse: Pulse) {
        W.emit("submit", pulse.javaClass.name, pulse.delay)
        W.pulses.add(pulse)
    }
}
