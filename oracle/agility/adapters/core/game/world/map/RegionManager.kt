package core.game.world.map
// Direction.canMove's clipping read (never driven), getObject (the case's declared "objects"; an [id, rotation]
// entry is a rotated object, [id, rotation, type] a typed one) and getLocalPlayers.
object RegionManager {
    @JvmStatic fun getClippingFlag(z: Int, x: Int, y: Int): Int = throw IllegalStateException("not driven")
    @JvmStatic fun getObject(l: Location): core.game.node.scenery.Scenery? {
        oracle.W.emit("get_object", oracle.W.loc(l))
        val rotated = oracle.W.rotatedObjectAt(l)
        if (rotated != null && rotated.size > 2) return core.game.node.scenery.Scenery(rotated[0], l, rotated[2], rotated[1])
        if (rotated != null) return core.game.node.scenery.Scenery(rotated[0], l, rotated[1])
        val id = oracle.W.objectAt(l) ?: return null
        return core.game.node.scenery.Scenery(id, l)
    }
    @JvmStatic fun getObject(x: Int, y: Int, z: Int): core.game.node.scenery.Scenery? = getObject(Location(x, y, z))
    @JvmStatic fun forId(id: Int): Region = Region(id)
    // isTeleportPermitted: false at the case's "blocked" tiles ("x,y,z"), else true.
    @JvmStatic fun isTeleportPermitted(l: Location): Boolean {
        oracle.W.emit("teleport_permitted", oracle.W.loc(l))
        val blocked = oracle.W.state["blocked"] as org.json.simple.JSONArray? ?: return true
        return !blocked.contains(l.x.toString() + "," + l.y + "," + l.z)
    }
    // getLocalPlayers(location, distance): the case's player when its "local" is true.
    @JvmStatic fun getLocalPlayers(l: Location, distance: Int): List<core.game.node.entity.player.Player> {
        oracle.W.emit("local_players", oracle.W.loc(l), distance)
        return if (oracle.W.state["local"] == true) listOf(oracle.W.player) else listOf()
    }
}
