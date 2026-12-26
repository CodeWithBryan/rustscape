package core.game.world.map;

import core.game.node.entity.npc.NPC;
import java.util.ArrayList;
import java.util.List;
import oracle.W;

/** Adapter: getLocalNPCs from the case ("local": npc indices), recorded with the location. Not a port. */
public final class RegionManager {
    public static List<NPC> getLocalNPCs(Location location) {
        W.emit("localNpcs", W.loc(location));
        List<NPC> out = new ArrayList<>();
        for (Object o : W.worldList("local")) out.add(W.npcs.get(((Number) o).intValue()));
        return out;
    }
}
