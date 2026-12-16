package core.game.world.map.zone;

import core.game.interaction.Option;
import core.game.node.Node;
import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: a named zone; registrations and the default leave and teleport are recorded (true), death answers false. */
public abstract class MapZone {
    private final String name;
    public MapZone(String name, boolean overlappable, ZoneRestriction... restrictions) { this.name = name; }
    public String getName() { return name; }
    public void register(ZoneBorders borders) { W.emit("zoneRegister", name, borders); }
    public void registerRegion(int id) { W.emit("registerRegion", name, id); }
    public boolean interact(Entity e, Node target, Option option) { return false; }
    public boolean teleport(Entity e, int type, Node node) { W.emit("zoneTeleport", e, type); return true; }
    public boolean leave(Entity e, boolean logout) { W.emit("zoneLeave", e, logout); return true; }
    public boolean death(Entity e, Entity killer) { return false; }
    public void configure() { }
}
