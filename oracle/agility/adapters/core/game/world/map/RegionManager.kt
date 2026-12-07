package core.game.world.map
// Direction.canMove's clipping read (never driven), getObject (the case's declared "objects"; an [id, rotation]
// entry is a rotated object) and getLocalPlayers.
object RegionManager {
    @JvmStatic fun getClippingFlag(z: Int, x: Int, y: Int): Int = throw IllegalStateException("not driven")
    @JvmStatic fun getObject(l: Location): core.game.node.scenery.Scenery? {
        oracle.W.emit("get_object", oracle.W.loc(l))
        val rotated = oracle.W.rotatedObjectAt(l)
        if (rotated != null) return core.game.node.scenery.Scenery(rotated[0], l, rotated[1])
        val id = oracle.W.objectAt(l) ?: return null
        return core.game.node.scenery.Scenery(id, l)
    }
    // getLocalPlayers(location, distance): the case's player when its "local" is true.
    @JvmStatic fun getLocalPlayers(l: Location, distance: Int): List<core.game.node.entity.player.Player> {
        oracle.W.emit("local_players", oracle.W.loc(l), distance)
        return if (oracle.W.state["local"] == true) listOf(oracle.W.player) else listOf()
    }
}
