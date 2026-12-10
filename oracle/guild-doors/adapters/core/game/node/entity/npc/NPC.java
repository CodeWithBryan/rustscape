package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: an NPC made by NPC.create, recorded with its id and location. */
public class NPC extends Entity {
    private final int id;
    private final Location location;
    private NPC(int id, Location location) { this.id = id; this.location = location; }
    public static NPC create(int id, Location location) {
        W.emit("npcCreate", id, W.tile(location));
        return new NPC(id, location);
    }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
}
