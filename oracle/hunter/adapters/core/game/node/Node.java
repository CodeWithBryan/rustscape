package core.game.node;
import core.game.world.map.Location;
/** Adapter: a node's id, name, location, direction and attributes are fields of the recording world. */
public abstract class Node {
    protected String name;
    protected Location location;
    protected int id;
    protected core.game.world.map.Direction direction = core.game.world.map.Direction.NORTH;
    private final core.game.node.entity.impl.GameAttributes attributes = new core.game.node.entity.impl.GameAttributes(this);
    public Node(String name, Location location) { this.name = name; this.location = location; }
    public Location getLocation() { return location; }
    public void setLocation(Location location) { this.location = location; }
    public int getId() { return id; }
    public String getName() { return name; }
    public core.game.world.map.Direction getDirection() { return direction; }
    public core.game.node.scenery.Scenery asScenery() { return (core.game.node.scenery.Scenery) this; }
    public core.game.node.entity.player.Player asPlayer() { return (core.game.node.entity.player.Player) this; }
    public core.game.node.item.Item asItem() { return (core.game.node.item.Item) this; }
    public core.game.node.entity.impl.GameAttributes getAttributes() { return attributes; }
    public boolean isActive() { return true; }
}
