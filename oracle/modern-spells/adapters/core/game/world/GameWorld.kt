package core.game.world
import oracle.W
/** Adapter: the clock, every read recorded. */
object GameWorld {
    @JvmStatic val ticks: Int get() { W.emit("ticks"); return W.number("ticks") }
}
