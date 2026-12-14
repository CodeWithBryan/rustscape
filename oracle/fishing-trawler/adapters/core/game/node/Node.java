package core.game.node;

/** Adapter: a node with an id, a location and the casts the trawler handlers take. */
public abstract class Node {
    public abstract int getId();
    public core.game.world.map.Location getLocation() { return null; }
    public core.game.node.scenery.Scenery asScenery() { return (core.game.node.scenery.Scenery) this; }
    public core.game.node.item.Item asItem() { return (core.game.node.item.Item) this; }
}
