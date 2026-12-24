package core.game.world

import oracle.W

/** Adapter: GameWorld.Pulser, whose submit records the pulse's delay and keeps the pulse for the driver. Not a port. */
object GameWorld {
    class PulseRunner {
        fun submit(pulse: core.game.system.task.Pulse) {
            W.emit("submitPulse", pulse.delay)
            W.pulse = pulse
        }
    }
    @JvmStatic val Pulser = PulseRunner()
}
