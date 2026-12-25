package core.game.world

import oracle.W

/** Adapter: GameWorld.submit and GameWorld.Pulser.submit record the pulse's class and delay and keep it for the driver. Not a port. */
object GameWorld {
    class PulseRunner {
        fun submit(pulse: core.game.system.task.Pulse) {
            W.emit("submitPulse", pulse.javaClass.simpleName, pulse.delay)
            W.pulses.add(pulse)
        }
    }
    @JvmStatic val Pulser = PulseRunner()
    @JvmStatic fun submit(pulse: core.game.system.task.Pulse) {
        W.emit("submitPulse", pulse.javaClass.simpleName, pulse.delay)
        W.pulses.add(pulse)
    }
}
