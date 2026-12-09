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
    /** setUid(uid) (ZoneBuilder.configure): recorded. */
    public void setUid(int uid) { W.emit("zoneUid", uid); }
    /** setZoneType(type): the constructor's, kept (no record: no case runs a constructor under a trace). */
    public void setZoneType(int type) {}
    /** registerRegion(id): recorded. */
    public void registerRegion(int regionId) { W.emit("registerRegion", regionId); }
    public abstract void configure();
}
