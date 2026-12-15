package core.game.node;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
/** Adapter: an id, a location and the scenery cast. */
public abstract class Node {
    public abstract int getId();
    public abstract Location getLocation();
    public Scenery asScenery() { return (Scenery) this; }
}
