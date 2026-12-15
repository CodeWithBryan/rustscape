package core.game.node.entity.npc;
import core.game.world.map.Location;
import core.plugin.Plugin;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
/** Adapter: AbstractNPC's constructors, its id mapping, newInstance and forId (the original's bodies, recorded). */
public abstract class AbstractNPC extends NPC implements Plugin<Object> {
    private static final Map<Integer, AbstractNPC> mapping = new HashMap<>();
    public AbstractNPC(int id, Location location) { this(id, location, true); }
    public AbstractNPC(int id, Location location, boolean autowalk) {
        super(id, location);
        super.setWalks(autowalk);
    }
    @Override public Plugin<Object> newInstance(Object arg) throws Throwable {
        for (int id : getIds()) {
            W.registerNpc(id);
            mapping.put(id, this);
        }
        return this;
    }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
    public static AbstractNPC forId(int npcId) { return mapping.get(npcId); }
    public static void reset() { mapping.clear(); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
}
