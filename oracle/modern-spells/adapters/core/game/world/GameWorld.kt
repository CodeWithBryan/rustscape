package core.game.world
import core.game.system.task.Pulse
import oracle.W
/** Adapter: the clock, every read recorded; the pulser records a submitted pulse and keeps it. */
object GameWorld {
    @JvmStatic val ticks: Int get() { W.emit("ticks"); return W.number("ticks") }
    @JvmStatic val pulser: Pulser = Pulser()
    class Pulser {
        fun submit(pulse: Pulse) { W.emit("submit", pulse.toString()); W.pulse = pulse }
    }
}
