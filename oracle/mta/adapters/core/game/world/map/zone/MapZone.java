package core.game.world.map.zone;
import core.game.interaction.Option;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import core.game.node.entity.player.link.request.RequestType;
import oracle.W;
/** Adapter: MapZone's base answers; registrations recorded. */
public abstract class MapZone {
    private final String name;
    public MapZone(String name, boolean overlappable, ZoneRestriction... restrictions) { this.name = name; }
    public String getName() { return name; }
    public void setZoneType(int type) { }
    public boolean enter(Entity e) { return true; }
    public boolean leave(Entity e, boolean logout) { return true; }
    public boolean death(Entity e, Entity killer) { return false; }
    public boolean interact(Entity e, Node target, Option option) { return false; }
    public boolean teleport(Entity e, int type, Node node) { return true; }
    public boolean canRequest(RequestType type, Player player, Player target) { return true; }
    public boolean parseCommand(Player player, String name, String[] arguments) { return false; }
    public void configure() { }
    public void register(ZoneBorders b) { W.emit("registerBorders", name, b.x1, b.y1, b.x2, b.y2, b.plane, b.zero); }
    public void registerRegion(int id) { W.emit("registerRegion", name, id); }
    public void setUid(int uid) { W.emit("setUid", name, uid); }
}
