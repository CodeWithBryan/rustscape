package core.game.world.map.path;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: find answers the next declared path ([successful, moveNear, points]). */
public final class Pathfinder {
    public static Path find(Location a, Location b) {
        W.emit("find", W.list(a.getX(), a.getY(), a.getZ()), W.list(b.getX(), b.getY(), b.getZ()));
        JSONArray p = (JSONArray) W.next("paths");
        return new Path((Boolean) p.get(0), (Boolean) p.get(1), ((Number) p.get(2)).intValue());
    }
}
