package core.game.world

import core.game.system.task.Pulse
import oracle.W

/** Adapter: the world pulse runner, which keeps a submitted pulse for the driver. */
object GameWorld {
    var Pulser = PulseRunner()
}

class PulseRunner {
    fun submit(pulse: Pulse) { W.submit(pulse) }
}
