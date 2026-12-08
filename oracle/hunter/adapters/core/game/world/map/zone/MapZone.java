package core.game.world.map.zone;
import core.game.interaction.Option;
import core.game.node.Node;
import core.game.node.entity.Entity;
import oracle.W;
/** Adapter: a zone's name and the members FalconryActivityPlugin overrides; register(borders) is recorded. */
public abstract class MapZone {
    private final String name;
    public MapZone(String name, boolean overlappable, ZoneRestriction... restrictions) { this.name = name; }
    public String getName() { return name; }
    public boolean enter(Entity e) { W.emit("zoneEnter", W.label(e), name); return true; }
    public boolean leave(Entity e, boolean logout) { W.emit("zoneLeave", W.label(e), name, logout); return true; }
    public boolean interact(Entity e, Node target, Option option) { return false; }
    public boolean teleport(Entity e, int type, Node node) { return true; }
    public void register(ZoneBorders borders) { W.emit("zoneRegister", name, borders.json()); }
    public abstract void configure();
}
