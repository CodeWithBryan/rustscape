package core.game.node;

import core.game.world.map.Location;

/** Adapter: a node with the tag the trace names it by and its location field. */
public abstract class Node {
    public String tag;
    protected Location location;

    public Location getLocation() {
        return location;
    }

    public boolean isActive() {
        return oracle.W.flag(tag, "active");
    }
}
