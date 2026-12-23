package core.game.node.entity.npc;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.plugin.Plugin;
import oracle.W;
/**
 * Adapter: an NPC class's shape: the (id, location, autoSpawn) constructor, AbstractNPC's newInstance (the class
 * scan's, recording the ids it registers), and NPC's defaults for isHidden (false here: the base's invisibility is
 * not modelled) and getWalkRadius (the base's is not modelled; LadyKeliNPC overrides both).
 */
public abstract class AbstractNPC extends NPC implements Plugin<Object> {
    public AbstractNPC(int id, Location location, boolean autoSpawn) { super(-1, id, location); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
    public boolean isHidden(Player player) { return false; }
    public int getWalkRadius() { throw new IllegalStateException("NPC.getWalkRadius is not modelled"); }
    @SuppressWarnings("unchecked")
    @Override public Plugin<Object> newInstance(Object arg) throws Throwable {
        org.json.simple.JSONArray ids = new org.json.simple.JSONArray();
        for (int id : getIds()) ids.add(id);
        W.emit("abstractNpc", getClass().getSimpleName(), ids);
        return this;
    }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
