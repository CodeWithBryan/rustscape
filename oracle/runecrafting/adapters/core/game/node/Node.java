package core.game.node;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
/** Adapter: an id, a name, a location and the casts content makes. */
public abstract class Node {
    public abstract int getId();
    public boolean isActive() { return true; }
    public String getName() { return null; }
    public Location getLocation() { return null; }
    public Item asItem() { return (Item) this; }
    public Scenery asScenery() { return (Scenery) this; }
}
