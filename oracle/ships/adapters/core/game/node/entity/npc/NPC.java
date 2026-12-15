package core.game.node.entity.npc;
import core.game.world.map.Location;
/** Adapter: an NPC of an id. */
public class NPC extends core.game.node.entity.Entity {
    private final int id;
    public NPC(int id) { this.id = id; }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return null; }
}
