package core.game.node.scenery;
import core.game.node.Node;
import core.game.world.map.Location;
/** Adapter: a scenery id at the case's declared center. */
public final class Scenery extends Node {
    private final int id;
    private final Location center;
    public Scenery(int id, Location center) { this.id = id; this.center = center; }
    @Override public int getId() { return id; }
    @Override public Location getCenterLocation() { return center; }
}
