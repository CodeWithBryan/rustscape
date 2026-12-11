package core.game.node.scenery;
import core.game.node.Node;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: construction recorded with a serial (the order of construction), id and location. */
public class Scenery extends Node {
    private static int serials;
    private final int id;
    public final int serial;
    public Scenery(int id, Location location) {
        this.id = id;
        this.location = location;
        this.serial = serials++;
        W.emit("newScenery", serial, id, location == null ? null : location.json());
    }
    @Override public int getId() { return id; }
}
