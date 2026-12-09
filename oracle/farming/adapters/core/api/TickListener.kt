package core.api

/** Adapter: the one member; the driver calls it in place of GameWorld's tick listeners. */
interface TickListener {
    fun tick()
}
