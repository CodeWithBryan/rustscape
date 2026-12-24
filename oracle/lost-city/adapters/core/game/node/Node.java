package core.game.node;

import core.game.world.map.Location;

/** Adapter: Node's location and id. Not a port. */
public class Node {
    protected Location location;
    public Location getLocation() { return location; }
    public void setLocation(Location l) { location = l; }
    public int getId() { return 0; }
}
