package core.game.node;
import core.game.world.map.Location;
// The node fields the familiar classes read: the case's key and location (unrecorded getters).
public abstract class Node {
    public String key;
    protected Location location;
    public Location getLocation() { return location; }
    public int size() { return 1; }
    public boolean isActive() { return true; }
    public core.game.node.entity.npc.NPC asNpc() { return (core.game.node.entity.npc.NPC) this; }
    public core.game.node.scenery.Scenery asScenery() { return (core.game.node.scenery.Scenery) this; }
}
