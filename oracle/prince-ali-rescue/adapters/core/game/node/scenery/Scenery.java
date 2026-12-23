package core.game.node.scenery;
import core.game.node.Node;
import core.game.world.map.Location;
/** Adapter: a scenery of the case (id and location). */
public final class Scenery extends Node {
    private final int id;
    public Scenery(int id, Location location) { this.id = id; this.location = location; }
    @Override public int getId() { return id; }
}
