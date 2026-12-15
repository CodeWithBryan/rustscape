package core.game.node;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
/** Adapter: the node id, location (the original's protected field, read by subclasses), cast and activity. */
public abstract class Node {
    protected Location location;
    public abstract int getId();
    public Location getLocation() { return location; }
    public Scenery asScenery() { return (Scenery) this; }
    public boolean isActive() { return true; }
}
