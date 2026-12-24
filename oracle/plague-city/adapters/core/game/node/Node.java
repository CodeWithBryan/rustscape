package core.game.node;

import core.game.world.map.Location;

/** Adapter: Node's location, id and scenery cast. Not a port. */
public class Node {
    protected Location location;
    public Location getLocation() { return location; }
    /** The location, unrecorded (the trace's names). */
    public Location location() { return location; }
    public void setLocation(Location l) { location = l; }
    public int getId() { return 0; }
    public core.game.node.scenery.Scenery asScenery() { return (core.game.node.scenery.Scenery) this; }
}
