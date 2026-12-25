package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
/** Adapter: create, init and setWalks are recorded; an NPC is labelled by its id and stands where it was made. */
public class NPC extends Entity {
    private final int id;
    private final Location location;
    public NPC(int id, Location location) { this.id = id; this.location = location; }
    public static NPC create(int id, Location location, Object... args) {
        oracle.W.emit("npcCreate", id, location.getX(), location.getY(), location.getZ());
        return new NPC(id, location);
    }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    public void init() { oracle.W.emit("npcInit", oracle.W.label(this)); }
    public void setWalks(boolean walks) { oracle.W.emit("setWalks", oracle.W.label(this), walks); }
}
