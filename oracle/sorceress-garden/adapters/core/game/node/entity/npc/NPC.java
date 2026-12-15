package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONArray;
/**
 * Adapter: an NPC of an id with its location and direction (the driver's "place" sets them, as the NPC's walk
 * would); configure, the movement path, setWalks and the base tick are recorded.
 */
public class NPC extends Entity {
    private final int id;
    public Direction direction;
    public NPC(int id) { this(id, null); }
    public NPC(int id, Location location) { this.id = id; this.location = location; }
    @Override public Object who() { JSONArray a = new JSONArray(); a.add("npc"); a.add(id); return a; }
    @Override public int getId() { return id; }
    public void place(Location location, Direction direction) { this.location = location; this.direction = direction; }
    public Direction getDirection() { return direction; }
    public void configure() { W.emit("baseConfigure", id); }
    @SuppressWarnings("unchecked")
    public void configureMovementPath(Location... path) {
        JSONArray a = new JSONArray();
        for (Location l : path) a.add(W.loc(l));
        W.emit("movementPath", id, a);
    }
    public void setWalks(boolean walks) { W.emit("setWalks", id, walks); }
    public void tick() { W.emit("baseTick", id); }
}
