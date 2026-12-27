package core.game.node;

import core.game.world.map.Location;

/** Adapter: Node's id, location and direction (unrecorded: the case's node). Not a port. */
public class Node {
    protected Location location;
    protected int id;
    protected core.game.world.map.Direction direction = core.game.world.map.Direction.NORTH;
    public Location getLocation() { return location; }
    public int getId() { return id; }
    public core.game.world.map.Direction getDirection() { return direction; }
}
