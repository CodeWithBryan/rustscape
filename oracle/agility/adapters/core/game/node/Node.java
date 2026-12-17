package core.game.node;
import core.game.world.map.Location;
// A node: its id and location are fields; Pulse's isActive check is recorded and answered true.
public abstract class Node {
    protected String name;
    protected Location location;
    protected int id;
    protected core.game.world.map.Direction direction;
    public Node(String name, Location location) { this.name = name; this.location = location; }
    public Location getLocation() { return location; }
    public int getId() { return id; }
    public core.game.world.map.Direction getDirection() { return direction; }
    public core.game.node.scenery.Scenery asScenery() { return (core.game.node.scenery.Scenery) this; }
    public core.game.node.entity.npc.NPC asNpc() { return (core.game.node.entity.npc.NPC) this; }
    public core.game.node.entity.player.Player asPlayer() { return (core.game.node.entity.player.Player) this; }
    public boolean isActive() {
        oracle.W.emit("active", oracle.W.label(this));
        return true;
    }
}
