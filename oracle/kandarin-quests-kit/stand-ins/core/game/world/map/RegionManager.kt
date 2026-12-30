// The Kandarin quest kit's RegionManager: the content kit's stand-in (getObject, recorded as "getObject" and answered
// from the case's "objects", a list of [id, x, y, z]) plus getNpc(location, id, distance) (BrotherOmadDialogue's
// party), recorded as "getNpc" with the tile, the id and the distance and answered null (the party's pulse is
// recorded and never run, so nothing reads the NPCs).
package core.game.world.map
import core.game.node.entity.npc.NPC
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
    @JvmStatic fun getNpc(l: Location, id: Int, distance: Int): NPC? {
        Rec.emit("getNpc", listOf(l.x, l.y, l.z), id, distance)
        return null
    }
}
