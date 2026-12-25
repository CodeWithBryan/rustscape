package core.game.node.scenery;

import core.game.world.map.Location;

/** Adapter: a scenery node (id and location) and its transform. Not a port. */
public class Scenery extends core.game.node.Node {
    private final int id;
    public Scenery(int id, Location location) { this.id = id; this.location = location; }
    @Override public int getId() { return id; }
    public Scenery transform(int to) { return new Scenery(to, location); }
}
