package core.game.node.entity.npc;
import core.game.world.map.Location;
import java.util.HashMap;
import java.util.Map;
/** Adapter: the constructors, construct, getIds, init (NPC's), forId and newInstance's body (the original's: each id
 * mapped to the class unless another class holds it), with each id's mapping recorded. */
public abstract class AbstractNPC extends NPC {
    protected static Map<Integer, AbstractNPC> mapping = new HashMap<>();
    public AbstractNPC(int id, Location location) { super(id, location); }
    public AbstractNPC(int id, Location location, boolean autowalk) { super(id, location); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
    public core.plugin.Plugin<Object> newInstance(Object arg) throws Throwable {
        for (int id : getIds()) {
            if (mapping.containsKey(id)) {
                String name = mapping.get(id).getClass().getSimpleName();
                if (name != getClass().getSimpleName()) {
                    continue;
                }
            }
            oracle.W.emit("npcClassAdd", id, getClass().getName());
            mapping.put(id, this);
        }
        return null;
    }
    public static AbstractNPC forId(int npcId) {
        return mapping.get(npcId);
    }
    public static void oracleReset() { mapping.clear(); }
}
