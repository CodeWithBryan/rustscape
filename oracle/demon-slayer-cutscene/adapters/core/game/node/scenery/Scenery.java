package core.game.node.scenery;
import core.game.node.Node;
import core.game.world.map.Location;
/** Adapter: an id and a location (Scenery(id, location)) and transform(id), the original's (same location). */
public class Scenery extends Node {
    private final int id;
    private final Location location;
    public Scenery(int id, Location location) { this.id = id; this.location = location; }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    public Scenery transform(int id) { return new Scenery(id, location); }
}
