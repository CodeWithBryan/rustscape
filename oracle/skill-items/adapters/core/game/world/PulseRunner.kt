package core.game.world

import core.game.system.task.Pulse
import oracle.W

/** Adapter: `submit` recorded and kept for the driver. */
class PulseRunner {
    fun submit(pulse: Pulse) { W.submit(pulse) }
}
