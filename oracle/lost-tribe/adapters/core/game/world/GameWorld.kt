package core.game.world

import core.game.system.task.Pulse
import oracle.W

/** Adapter: GameWorld.Pulser.submit(pulse), recorded "submit" with the delay; the driver runs it. Not a port. */
object GameWorld {
    class PulseRunner {
        fun submit(pulse: Pulse) { W.emit("submit", pulse.delay); W.pulses.add(pulse) }
    }
    @JvmStatic val Pulser = PulseRunner()
}
