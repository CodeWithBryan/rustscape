package core.game.node.scenery;
import core.game.world.map.Location;
// A scenery of the case: its id and location.
public class Scenery extends core.game.node.Node {
    public Scenery(int id, Location location) { super(null, location); this.id = id; }
}
