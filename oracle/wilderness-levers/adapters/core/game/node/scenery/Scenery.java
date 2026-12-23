package core.game.node.scenery;
import core.game.world.map.Location;
/** Adapter: the scenery of an operation (id, tile, rotation). */
public class Scenery extends core.game.node.Node {
    private final int rotation;
    public Scenery(int id, Location location, int rotation) { this.id = id; this.location = location; this.rotation = rotation; }
    public int getRotation() { return rotation; }
    public Scenery transform(int id) { return new Scenery(id, location, rotation); }
}
