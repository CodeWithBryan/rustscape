package core.game.node.scenery;
import core.game.node.Node;
import core.game.world.map.Location;
/** Adapter: a scenery of the id and location a case names. */
public final class Scenery extends Node {
    private final int id; private final Location location;
    public Scenery(int id, Location location) { this.id = id; this.location = location; }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
}
