package core.game.node;

import core.game.world.map.Location;

/** Adapter: a node's id and location. */
public abstract class Node {
    protected Location location;
    public abstract int getId();
    public Location getLocation() { return location; }
}
