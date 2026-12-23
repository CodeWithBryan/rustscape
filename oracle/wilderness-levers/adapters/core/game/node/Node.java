package core.game.node;
import core.game.world.map.Location;
/** Adapter: an id and a location. */
public abstract class Node {
    protected int id;
    protected Location location;
    public int getId() { return id; }
    public Location getLocation() { return location; }
    public core.game.node.scenery.Scenery asScenery() { return (core.game.node.scenery.Scenery) this; }
}
