package core.game.node.scenery;
import core.game.world.map.Location;
// A scenery of the case: its id, location and rotation (Scenery's direction is Direction.get(rotation)).
public class Scenery extends core.game.node.Node {
    public Scenery(int id, Location location) { super(null, location); this.id = id; }
    public Scenery(int id, Location location, int rotation) {
        this(id, location);
        this.direction = core.game.world.map.Direction.get(rotation);
    }
}
