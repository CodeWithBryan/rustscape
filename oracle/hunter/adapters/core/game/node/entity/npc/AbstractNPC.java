package core.game.node.entity.npc;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the subclass framework's constructor and abstract members; newInstance records each mapped id. */
public abstract class AbstractNPC extends NPC implements core.plugin.Plugin<Object> {
    public AbstractNPC(int id, Location location) { super(id, location); }
    public AbstractNPC(int id, Location location, boolean autoInstance) { super(id, location); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
    @Override public core.plugin.Plugin<Object> newInstance(Object arg) {
        for (int id : getIds()) W.register("npcClass", "", id, getClass().getName());
        return this;
    }
}
