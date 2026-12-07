package core.game.world.map
// Direction.canMove's clipping read (never driven) and getObject, answered from the case's declared "objects".
object RegionManager {
    @JvmStatic fun getClippingFlag(z: Int, x: Int, y: Int): Int = throw IllegalStateException("not driven")
    @JvmStatic fun getObject(l: Location): core.game.node.scenery.Scenery? {
        oracle.W.emit("get_object", oracle.W.loc(l))
        val id = oracle.W.objectAt(l) ?: return null
        return core.game.node.scenery.Scenery(id, l)
    }
}
