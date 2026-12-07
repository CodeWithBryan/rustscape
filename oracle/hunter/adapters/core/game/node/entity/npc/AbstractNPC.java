package core.game.node.entity.npc;
import core.game.world.map.Location;
/** Adapter: the subclass framework's constructor and abstract members. */
public abstract class AbstractNPC extends NPC {
    public AbstractNPC(int id, Location location) { super(id, location); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
}
