package core.game.node.scenery;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: id, location, type and rotation (the constructors the classes use). */
public class Scenery extends Node {
    private final int id, type, rotation;
    public Scenery(int id, int x, int y, int z) { this(id, Location.create(x, y, z), 10, 0); }
    public Scenery(int id, Location location) { this(id, location, 10, 0); }
    public Scenery(int id, int x, int y, int z, int type, int rotation) { this(id, Location.create(x, y, z), type, rotation); }
    public Scenery(int id, Location location, int type, int rotation) {
        this.id = id;
        this.location = location;
        this.type = type;
        this.rotation = rotation < 0 ? rotation + 4 : rotation;
    }
    @Override public int getId() { return id; }
    public Scenery transform(int id) { return new Scenery(id, location, type, rotation); }
    public void setChildIndex(Player player, int index) { W.emit("childIndex", (long) player.idx, json(), index); }
    public org.json.simple.JSONArray json() {
        return W.ints(id, location.getX(), location.getY(), location.getZ(), type, rotation);
    }
}
