// Black Knights' Fortress's copy of the content kit's RegionManager stand-in: getObject(location) and getObject(x, y,
// z) (FortressGuardDialogue's meeting-room door) are recorded as "getObject" and answered from the case's "objects" (a
// list of [id, x, y, z]: the first at that tile, else null); getLocalNPCs(location) is recorded as "localNpcs" with the
// tile and answered with every NPC of the case, in its order (the guard's Black Knight).
package core.game.world.map
import core.game.node.entity.npc.NPC
import core.game.node.scenery.Scenery
import oracle.Rec
object RegionManager {
    @JvmStatic fun getObject(l: Location): Scenery? = find(l.x, l.y, l.z)
    @JvmStatic fun getObject(x: Int, y: Int, z: Int): Scenery? = find(x, y, z)
    private fun find(x: Int, y: Int, z: Int): Scenery? {
        Rec.emit("getObject", listOf(x, y, z))
        val objects = oracle.Oracle.worldValue("objects") as List<*>? ?: return null
        for (o in objects) {
            val s = o as List<*>
            val n = { i: Int -> (s[i] as Number).toInt() }
            if (n(1) == x && n(2) == y && n(3) == z) {
                val make = Scenery::class.java.getConstructor(Int::class.javaPrimitiveType, Location::class.java)
                return make.newInstance(n(0), Location(n(1), n(2), n(3)))
            }
        }
        return null
    }
    @JvmStatic fun getLocalNPCs(l: Location): List<NPC> {
        Rec.emit("localNpcs", listOf(l.x, l.y, l.z))
        return ArrayList(oracle.Oracle.npcs)
    }
}
