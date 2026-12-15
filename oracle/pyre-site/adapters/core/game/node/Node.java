package core.game.node;

import core.game.world.map.Direction;
import core.game.world.map.Location;

/** Adapter: Node's location, direction and casts. Not a port. */
public class Node {
    protected Location location;
    protected Direction direction;
    public Location getLocation() { return location; }
    public void setLocation(Location l) { location = l; }
    public Direction getDirection() { return direction; }
    public core.game.node.scenery.Scenery asScenery() { return (core.game.node.scenery.Scenery) this; }
    public core.game.node.entity.npc.NPC asNpc() { return (core.game.node.entity.npc.NPC) this; }
    public int getId() { return 0; }
}
