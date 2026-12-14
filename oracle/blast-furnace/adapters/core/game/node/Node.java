package core.game.node;

import core.game.world.map.Location;

/** Adapter: a node with an id and a location. */
public class Node {
    protected int id;
    protected Location location;

    public Node(int id, Location location) {
        this.id = id;
        this.location = location;
    }

    public int getId() {
        return id;
    }

    public Location getLocation() {
        return location;
    }
}
