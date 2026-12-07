package core.game.node.scenery;
import core.game.world.map.Location;
// A scenery of the case: its id, location and rotation (0 when not given) (Scenery's direction is Direction.get(rotation)).
public class Scenery extends core.game.node.Node {
    public Scenery(int id, Location location) { super(null, location); this.id = id; }
    private int rotation;
    public Scenery(int id, Location location, int rotation) {
        this(id, location);
        this.rotation = rotation;
        this.direction = core.game.world.map.Direction.get(rotation);
    }
    public int getRotation() { return rotation; }
}
