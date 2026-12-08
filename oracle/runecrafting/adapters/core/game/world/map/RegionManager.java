package core.game.world.map;
import core.game.node.scenery.Scenery;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: the case's "blocked" locations refuse teleports; its "objects" hold an object. */
public final class RegionManager {
    public static boolean isTeleportPermitted(Location l) {
        W.emit("teleportPermitted", l.json());
        return !listed("blocked", l);
    }
    public static Scenery getObject(Location l) {
        W.emit("getObject", l.json());
        return listed("objects", l) ? new Scenery(1, l) : null;
    }
    private static boolean listed(String key, Location l) {
        JSONArray rows = W.list(key);
        if (rows == null) return false;
        for (Object o : rows) {
            JSONArray a = (JSONArray) o;
            if (((Number) a.get(0)).intValue() == l.getX() && ((Number) a.get(1)).intValue() == l.getY()
                    && ((Number) a.get(2)).intValue() == l.getZ()) return true;
        }
        return false;
    }
}
