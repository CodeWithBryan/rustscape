package core.game.world
// The pulser and the tick count (recorded, the case's declared "ticks").
object GameWorld {
    @JvmStatic
    val Pulser = PulseRunner()
    @JvmStatic
    val ticks: Int
        get() {
            oracle.W.emit("ticks")
            return oracle.W.number("ticks")
        }
}
