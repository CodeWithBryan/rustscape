package core.game.world.map;
import core.game.node.scenery.Scenery;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
/** Adapter: the declared `objects` ([id, x, y, z, type, rotation] rows) answer getObject. */
public final class RegionManager {
    public static Scenery getObject(Location l) {
        Object objects = oracle.W.state.get("objects");
        if (objects == null) return null;
        for (Object o : (JSONArray) objects) {
            JSONArray a = (JSONArray) o;
            Location at = new Location(n(a, 1), n(a, 2), n(a, 3));
            if (at.equals(l)) return new Scenery(n(a, 0), at, n(a, 4), n(a, 5));
        }
        return null;
    }
    public static Scenery getObject(int x, int y, int z) { return getObject(new Location(x, y, z)); }
    private static int n(JSONArray a, int i) { return ((Number) a.get(i)).intValue(); }
    public static Chunk getRegionChunk(Location l) { return new Chunk(); }
    public static final class Chunk {
        public void flag(core.game.world.update.flag.chunk.AnimateObjectUpdateFlag flag) { flag.record(); }
    }
}
