package core.game.world.map;
import core.game.node.entity.npc.NPC;
import java.util.ArrayList;
import java.util.List;
import oracle.W;
/** Adapter: getLocalNPCs answered by the case's declared "localNpcs" (their ids, in order). */
public final class RegionManager {
    public static List<NPC> getLocalNPCs(Location location) {
        W.emit("localNpcs", location.getX(), location.getY(), location.getZ());
        List<NPC> npcs = new ArrayList<>();
        Object ids = W.state.get("localNpcs");
        if (ids != null) for (Object id : (org.json.simple.JSONArray) ids) npcs.add(new NPC(((Number) id).intValue()));
        return npcs;
    }
}
