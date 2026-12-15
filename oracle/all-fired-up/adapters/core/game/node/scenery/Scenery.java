package core.game.node.scenery;

import core.game.world.map.Location;

/** Adapter: a scenery's id and location. */
public class Scenery extends core.game.node.Node {
    private final int id;
    private final Location location;
    public Scenery(int id, Location location) { this.id = id; this.location = location; }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
}
