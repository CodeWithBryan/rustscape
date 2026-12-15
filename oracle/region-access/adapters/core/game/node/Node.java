package core.game.node;
import core.game.world.map.Location;
/** Adapter: an id, a location and the active flag. */
public abstract class Node {
    public abstract int getId();
    public abstract Location getLocation();
    public boolean isActive() { return true; }
    public core.game.node.scenery.Scenery asScenery() { return (core.game.node.scenery.Scenery) this; }
}
