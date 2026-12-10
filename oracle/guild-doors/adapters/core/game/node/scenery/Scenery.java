package core.game.node.scenery;
import core.cache.def.impl.SceneryDefinition;
import core.game.node.Node;
import core.game.world.map.Location;
/** Adapter: the scenery of an operation: its id and location. */
public class Scenery extends Node {
    private final int id;
    private final Location location;
    public Scenery(int id, Location location) { this.id = id; this.location = location; }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    public SceneryDefinition getDefinition() { return SceneryDefinition.forId(id); }
}
