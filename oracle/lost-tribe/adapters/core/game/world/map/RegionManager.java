package core.game.world.map;

import java.util.ArrayList;
import java.util.List;
import oracle.W;

/** Adapter: getLocalNPCs(location), recorded "localNpcs", answered with the case's NPCs ("local": indices). Not a port. */
public final class RegionManager {
    public static List<core.game.node.entity.npc.NPC> getLocalNPCs(Location l) {
        W.emit("localNpcs");
        List<core.game.node.entity.npc.NPC> out = new ArrayList<>();
        org.json.simple.JSONArray local = (org.json.simple.JSONArray) W.state.get("local");
        if (local != null) for (Object o : local) out.add(W.npcs.get(((Number) o).intValue()));
        return out;
    }
}
