package core.game.node;

import core.game.world.map.Location;

/** Adapter: a node's location, id, name and activity. */
public abstract class Node {
    protected Location location;
    public Location getLocation() { return location; }
    public int getId() { return 0; }
    public String getName() { return ""; }
    public boolean isActive() { return true; }
}
