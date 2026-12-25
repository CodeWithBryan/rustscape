package core.game.node;

import core.game.world.map.Location;

/** Adapter: Node's location, id, activity and casts. Not a port. */
public class Node {
    protected Location location;
    protected boolean active = true;
    public Location getLocation() { return location; }
    /** The location, unrecorded (the trace's names). */
    public Location location() { return location; }
    public void setLocation(Location l) { location = l; }
    public int getId() { return 0; }
    public boolean isActive() { return active; }
    public core.game.node.scenery.Scenery asScenery() { return (core.game.node.scenery.Scenery) this; }
    public core.game.node.entity.npc.NPC asNpc() { return (core.game.node.entity.npc.NPC) this; }
    public core.game.node.item.Item asItem() { return (core.game.node.item.Item) this; }
}
