package core.game.node.entity.npc;

import core.game.world.map.Location;
import core.plugin.Plugin;
import java.util.HashMap;
import java.util.Map;

/** Adapter: newInstance registers the class's ids (a later registration of an id replaces an earlier one, as the original's map). */
public abstract class AbstractNPC extends NPC implements Plugin<Object> {
    private static final Map<Integer, AbstractNPC> MAPPING = new HashMap<>();
    public AbstractNPC(int id, Location location) { super(id, location); }
    public AbstractNPC(int id, Location location, boolean autowalk) { super(id, location); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
    @Override public Plugin<Object> newInstance(Object arg) throws Throwable {
        for (int id : getIds()) MAPPING.put(id, this);
        return this;
    }
    public static AbstractNPC forId(int id) { return MAPPING.get(id); }
    public static void clearMapping() { MAPPING.clear(); }
}
