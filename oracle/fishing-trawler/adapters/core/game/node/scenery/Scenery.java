package core.game.node.scenery;

import core.game.world.map.Location;

/** Adapter: a scenery's id, location and rotation. */
public class Scenery extends core.game.node.Node {
    private final int id, rotation;
    private final Location location;
    public Scenery(int id, Location location) { this(id, location, 0); }
    public Scenery(int id, Location location, int rotation) { this.id = id; this.location = location; this.rotation = rotation; }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    public int getRotation() { return rotation; }
}
