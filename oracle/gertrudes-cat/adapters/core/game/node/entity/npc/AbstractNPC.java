package core.game.node.entity.npc;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.plugin.Plugin;
import oracle.W;
/**
 * Adapter: an NPC class's shape: the (id, location) and (id, location, autoSpawn) constructors, AbstractNPC's
 * newInstance (the class scan's, recording the ids it registers), and NPC's isHidden default (false: the base's
 * invisibility is not modelled; both classes override it).
 */
public abstract class AbstractNPC extends NPC implements Plugin<Object> {
    public AbstractNPC(int id, Location location) { this(id, location, true); }
    public AbstractNPC(int id, Location location, boolean autoSpawn) { super("constructed", W.constructed++, id, location); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
    public boolean isHidden(Player player) { return false; }
    @SuppressWarnings("unchecked")
    @Override public Plugin<Object> newInstance(Object arg) throws Throwable {
        org.json.simple.JSONArray ids = new org.json.simple.JSONArray();
        for (int id : getIds()) ids.add(id);
        W.emit("abstractNpc", getClass().getSimpleName(), ids);
        return this;
    }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
