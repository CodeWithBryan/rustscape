package core.game.node;

import core.game.world.map.Location;

/** Adapter: a node with an id and a location. */
public class Node {
    protected int id;
    // Private, so the Kotlin `location` reads getLocation(), the declared one.
    private Location location;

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
