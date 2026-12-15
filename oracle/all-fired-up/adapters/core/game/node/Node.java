package core.game.node;

/** Adapter: a node with an id and a location. */
public abstract class Node {
    public abstract int getId();
    public core.game.world.map.Location getLocation() { return null; }
}
