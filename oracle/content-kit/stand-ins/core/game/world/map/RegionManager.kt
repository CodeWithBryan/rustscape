// Stand-in for RegionManager.getObject(location) (DragonSlayer.handleMagicDoor), recorded as "getObject" and
// answered from the case's "objects" (a list of [id, x, y, z]: the first at that tile, else null). The dialogue kit's
// Scenery(id, location) is made by reflection: the listener kit's Scenery stand-in, which shares this overlay, has
// another constructor (and no case of the listener kit reaches getObject).
package core.game.world.map
import core.game.node.scenery.Scenery
import oracle.Rec
object RegionManager {
    @JvmStatic fun getObject(l: Location): Scenery? {
        Rec.emit("getObject", listOf(l.x, l.y, l.z))
        val objects = oracle.Oracle.worldValue("objects") as List<*>? ?: return null
        for (o in objects) {
            val s = o as List<*>
            val n = { i: Int -> (s[i] as Number).toInt() }
            if (n(1) == l.x && n(2) == l.y && n(3) == l.z) {
                val make = Scenery::class.java.getConstructor(Int::class.javaPrimitiveType, Location::class.java)
                return make.newInstance(n(0), Location(n(1), n(2), n(3)))
            }
        }
        return null
    }
}
