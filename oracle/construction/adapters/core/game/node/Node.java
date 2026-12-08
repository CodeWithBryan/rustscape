package core.game.node;

import core.game.world.map.Location;

/** Adapter: the location a node stands on. */
public class Node {
    protected Location location;
    public Location getLocation() { return location; }
    public void setLocation(Location location) { this.location = location; }
}
