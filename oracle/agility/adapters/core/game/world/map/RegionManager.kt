package core.game.world.map
// Direction.canMove's clipping read; never driven.
object RegionManager {
    @JvmStatic fun getClippingFlag(z: Int, x: Int, y: Int): Int = throw IllegalStateException("not driven")
}
