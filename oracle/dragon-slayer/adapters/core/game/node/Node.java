package core.game.node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
/** Adapter: the node id, location (the original's protected field, read by subclasses), name, casts and activity. */
public abstract class Node {
    protected Location location;
    public abstract int getId();
    public Location getLocation() { return location; }
    public Location getCenterLocation() { return location; }
    public Scenery asScenery() { return (Scenery) this; }
    public Item asItem() { return (Item) this; }
    public NPC asNpc() { return (NPC) this; }
    public Player asPlayer() { return (Player) this; }
    public String getName() { throw new IllegalStateException("Node.getName is not modelled"); }
    public boolean isActive() { return true; }
}
