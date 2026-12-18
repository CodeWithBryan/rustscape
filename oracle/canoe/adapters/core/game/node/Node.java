package core.game.node;

import core.game.world.map.Location;

/** Adapter: a node with an id and a location; asScenery is the original's cast. isActive (Pulse.hasInactiveNode)
 * is never reached: the driver runs pulse() alone. */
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

    public boolean isActive() {
        throw new IllegalStateException("Pulse.update is not driven");
    }

    public core.game.node.scenery.Scenery asScenery() {
        return (core.game.node.scenery.Scenery) this;
    }
}
