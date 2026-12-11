package core.game.world.map;
import core.game.node.entity.npc.NPC;
import oracle.W;
import org.json.simple.JSONObject;
/** Adapter: getNpc answers the case's declared "npcs" (id -> tag). */
public final class RegionManager {
    public static NPC getNpc(Location l, int id, int distance) {
        W.emit("getNpc", l.getX(), l.getY(), l.getZ(), id, distance);
        Object tag = ((JSONObject) W.state.get("npcs")).get(String.valueOf(id));
        return tag == null ? null : new NPC((String) tag, id, l);
    }
}
