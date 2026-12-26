package core.game.world.map;

import core.game.node.scenery.Scenery;
import java.util.ArrayList;
import java.util.List;
import oracle.W;
import org.json.simple.JSONArray;

/** Adapter: the region's objects on a plane, from the case ("region": [[id, x, y, z]]). Not a port. */
public class Region {
    public List<Scenery> assembleObjectList(int z) {
        W.emit("regionObjects", z);
        List<Scenery> out = new ArrayList<>();
        for (Object o : W.worldList("region")) {
            JSONArray a = (JSONArray) o;
            if (W.n(a, 3) == z) out.add(new Scenery(W.n(a, 0), new Location(W.n(a, 1), W.n(a, 2), W.n(a, 3))));
        }
        return out;
    }
}
