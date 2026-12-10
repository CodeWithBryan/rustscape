package core.game.node;
/** Adapter: an id, a name, the active flag Pulse asks its checks for and the center location. */
public abstract class Node {
    public abstract int getId();
    public String getName() { return null; }
    public boolean isActive() { return true; }
    public core.game.node.entity.npc.NPC asNpc() { return (core.game.node.entity.npc.NPC) this; }
    public core.game.node.item.Item asItem() { return (core.game.node.item.Item) this; }
    public core.game.world.map.Location getCenterLocation() { return null; }
}
