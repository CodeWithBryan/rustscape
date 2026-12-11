package core.game.world.map.zone;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: register recorded with the zone's name; the base hooks answer as MapZone's. */
public abstract class MapZone {
    private final String name;
    public MapZone(String name, boolean overlappable, ZoneRestriction... restrictions) { this.name = name; }
    public void register(ZoneBorders borders) { W.emit("zone", name, W.ints(borders.corners), borders.plane); }
    public abstract void configure();
    public boolean enter(Entity e) { return true; }
    public boolean leave(Entity e, boolean logout) { return true; }
    public boolean death(Entity e, Entity killer) { return false; }
    public void locationUpdate(Entity e, Location last) {}
}
