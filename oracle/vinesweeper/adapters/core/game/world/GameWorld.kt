package core.game.world

import core.game.system.task.Pulse
import oracle.W

/** Adapter: the world's tick count (declared) and its pulse runner (submissions recorded). */
object GameWorld {
    val ticks: Int get() = W.num(W.state["ticks"] ?: 0)
    val Pulser = PulseRunner()
}

class PulseRunner {
    fun submit(pulse: Pulse) {
        W.emit("submitPulse", W.pulses.size, pulse.delay)
        W.pulses.add(pulse)
    }
}
