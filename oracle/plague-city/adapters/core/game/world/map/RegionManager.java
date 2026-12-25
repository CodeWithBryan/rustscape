package core.game.world.map;

import core.game.node.entity.npc.NPC;
import java.util.ArrayList;
import java.util.List;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** Adapter: getLocalNPCs (recorded) answers the case's "local" list for the distance. Not a port. */
public class RegionManager {
    public static List<NPC> getLocalNPCs(Location l, int distance) {
        W.emit("getLocalNPCs", W.loc(l), distance);
        List<NPC> out = new ArrayList<>();
        JSONObject local = (JSONObject) W.state.get("local");
        JSONArray ids = local == null ? null : (JSONArray) local.get(Integer.toString(distance));
        if (ids != null) for (Object o : ids) out.add(W.npcs.get(((Number) o).intValue()));
        return out;
    }
}
