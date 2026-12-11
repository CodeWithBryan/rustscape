package core.game.node;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
/** Adapter: the node casts and location the content reads. */
public abstract class Node {
    public abstract Location getLocation();
    public Scenery asScenery() { return (Scenery) this; }
    public boolean isActive() { return true; }
}
