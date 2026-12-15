package core.game.node.entity.npc;
import core.game.world.map.Location;
import core.plugin.Plugin;
import oracle.W;
/** Adapter: an NPC class's shape; newInstance (the class scan's) records the ids it registers. */
public abstract class AbstractNPC extends NPC implements Plugin<Object> {
    public AbstractNPC(int id, Location location) { super(id, location); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
    @SuppressWarnings("unchecked")
    @Override public Plugin<Object> newInstance(Object arg) throws Throwable {
        org.json.simple.JSONArray ids = new org.json.simple.JSONArray();
        for (int id : getIds()) ids.add(id);
        W.emit("abstractNpc", getClass().getSimpleName(), ids);
        return this;
    }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
