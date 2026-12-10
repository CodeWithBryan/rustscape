package core.game.world.map;
import core.game.node.entity.npc.NPC;
import java.util.ArrayList;
import java.util.List;
import oracle.W;
/** getLocalNPCs answers the case's declared local NPCs, in order. */
public final class RegionManager {
    public static List<NPC> getLocalNPCs(Location location, int distance) {
        W.emit("localNPCs", location.list(), distance);
        return new ArrayList<>(W.local);
    }
}
