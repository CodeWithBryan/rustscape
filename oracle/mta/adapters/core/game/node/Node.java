package core.game.node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
/** Adapter: an id, a name and a location. */
public class Node {
    protected int id; protected String name; protected Location location;
    public Node(int id, Location location) { this.id = id; this.location = location; }
    public int getId() { return id; }
    public String getName() { return name; }
    public Location getLocation() { return location; }
    public void setLocation(Location l) { location = l; }
    public Player asPlayer() { return (Player) this; }
    public NPC asNpc() { return (NPC) this; }
    public Scenery asScenery() { return (Scenery) this; }
    public Item asItem() { return (Item) this; }
    public boolean isActive() { return true; }
}
