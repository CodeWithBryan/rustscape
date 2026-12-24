package core.game.world.map;
import core.game.node.entity.npc.NPC;
import core.game.node.scenery.Scenery;
import java.util.ArrayList;
import java.util.List;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
/**
 * Adapter: getObject(location), answered from the case's "objects" ("x,y,z" -> id; a scenery of that id there, null
 * where none), and getLocalNPCs(location), the case's NPCs listed in its "local" (indices into "npcs"). Both recorded.
 */
public final class RegionManager {
    public static Scenery getObject(Location l) {
        W.emit("getObject", W.loc(l));
        JSONObject objects = (JSONObject) W.state.get("objects");
        Object id = objects == null ? null : objects.get(l.getX() + "," + l.getY() + "," + l.getZ());
        return id == null ? null : new Scenery(((Number) id).intValue(), l);
    }
    public static List<NPC> getLocalNPCs(Location l) {
        W.emit("localNpcs", W.loc(l));
        List<NPC> out = new ArrayList<>();
        JSONArray local = (JSONArray) W.state.get("local");
        if (local != null) for (Object i : local) out.add(W.npcs.get(((Number) i).intValue()));
        return out;
    }
}
