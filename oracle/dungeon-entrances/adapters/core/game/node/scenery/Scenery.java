package core.game.node.scenery;
import core.cache.def.impl.SceneryDefinition;
import core.game.node.Node;
import core.game.world.map.Location;
/** Adapter: a scenery's id, location and rotation; transform keeps the location and rotation. */
public class Scenery extends Node {
    private final int id;
    private final Location location;
    private final int rotation;
    public Scenery(int id, Location location) { this(id, location, 0); }
    public Scenery(int id, Location location, int rotation) { this.id = id; this.location = location; this.rotation = rotation; }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    public int getRotation() { return rotation; }
    public SceneryDefinition getDefinition() { return SceneryDefinition.forId(id); }
    public Scenery transform(int id) { return new Scenery(id, location, rotation); }
    @Override public String toString() { return "Scenery " + id; }
}
